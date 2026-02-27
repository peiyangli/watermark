use crate::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use crate::attacks;
use crate::recover;
use image::DynamicImage;
use anyhow;
use std::fs;

pub struct OcclusionTestConfig {
    pub block_counts: Vec<usize>,      // Number of occlusion blocks
    pub block_sizes: Vec<f32>,         // Size ratios of blocks (0.01 = 1% of image size)
    pub test_recovery: bool,           // Whether to test recovery
}

impl Default for OcclusionTestConfig {
    fn default() -> Self {
        OcclusionTestConfig {
            // Test different numbers of blocks
            block_counts: vec![1, 2, 3, 5, 8, 10, 15, 20, 25, 30],
            // Test different block sizes (as ratio of image size)
            block_sizes: vec![0.01, 0.02, 0.03, 0.05, 0.08, 0.10, 0.12, 0.15],
            test_recovery: true,
        }
    }
}

pub struct OcclusionTest {
    pub original_img: DynamicImage,
    pub watermark_text: String,
    pub password_wm: u64,
    pub password_img: u64,
    pub config: OcclusionTestConfig,
}

#[derive(Debug, Clone)]
pub struct OcclusionTestResult {
    pub block_count: usize,
    pub block_size: f32,
    pub coverage_ratio: f32,          // Total coverage percentage
    pub success: bool,
    pub success_with_recovery: bool,
    pub similarity: f32,
    pub similarity_with_recovery: f32,
    pub extracted: String,
    pub extracted_with_recovery: String,
}

impl OcclusionTest {
    pub fn new(img_path: &str, watermark: &str) -> anyhow::Result<Self> {
        let original_img = image::open(img_path)?;
        let occlusion_test = OcclusionTest {
            original_img,
            watermark_text: watermark.to_string(),
            password_wm: 1,
            password_img: 1,
            config: OcclusionTestConfig::default(),
        };
        
        // Quick capacity check
        occlusion_test.check_capacity_hint()?;
        Ok(occlusion_test)
    }
    
    pub fn check_capacity_hint(&self) -> anyhow::Result<()> {
        // Do a quick capacity check without actually embedding
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        wm.read_img(&self.original_img);
        
        let capacity = wm.get_capacity();
        let watermark_bits = self.watermark_text.len() * 8;
        let max_chars = capacity / 8;
        
        println!("Image: {}x{} pixels", self.original_img.width(), self.original_img.height());
        println!("Watermark capacity: {} bits (~{} characters)", capacity, max_chars);
        println!("Watermark size: {} bits ({} characters)", watermark_bits, self.watermark_text.len());
        
        if watermark_bits > capacity {
            return Err(anyhow::anyhow!(
                "Watermark '{}' ({} bits) exceeds image capacity ({} bits). \
                 Try using a larger image or shorter watermark (max ~{} characters).",
                self.watermark_text, watermark_bits, capacity, max_chars
            ));
        }
        
        println!("✓ Capacity check passed");
        Ok(())
    }

    pub fn with_config(mut self, config: OcclusionTestConfig) -> Self {
        self.config = config;
        self
    }

    pub fn embed_watermark(&self) -> anyhow::Result<DynamicImage> {
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        wm.read_img(&self.original_img);
        wm.read_wm(WatermarkContent::String(self.watermark_text.clone()));
        
        // Check capacity and provide helpful error message
        if let Err(e) = wm.validate_capacity() {
            return Err(anyhow::anyhow!("Capacity check failed: {}", e));
        }
        
        Ok(wm.embed())
    }

    pub fn extract_watermark(&self, img: &DynamicImage) -> String {
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        let wm_len = self.watermark_text.len() * 8;
        let extracted = wm.extract(img, (1, wm_len), ExtractMode::String);
        
        match extracted {
            ExtractedWatermark::String(s) => s.trim_end_matches('\0').to_string(),
            _ => String::new(),
        }
    }

    fn calculate_similarity(&self, original: &str, extracted: &str) -> f32 {
        let orig_bytes = original.as_bytes();
        let ext_bytes = extracted.as_bytes();
        
        let min_len = orig_bytes.len().min(ext_bytes.len());
        let max_len = orig_bytes.len().max(ext_bytes.len());
        
        if max_len == 0 {
            return 1.0;
        }
        
        let mut matches = 0;
        for i in 0..min_len {
            if orig_bytes[i] == ext_bytes[i] {
                matches += 1;
            }
        }
        
        matches as f32 / max_len as f32
    }

    fn calculate_coverage_ratio(&self, block_count: usize, block_size: f32) -> f32 {
        // Approximate total coverage (may overlap)
        let single_block_area = block_size * block_size;
        let total_coverage = (block_count as f32) * single_block_area;
        // Cap at 100% since blocks may overlap
        total_coverage.min(1.0)
    }

    pub fn test_single_occlusion(
        &self,
        embedded_img: &DynamicImage,
        block_count: usize,
        block_size: f32,
    ) -> OcclusionTestResult {
        // Apply occlusion/shelter attack
        let occluded = attacks::shelter_attack(embedded_img, block_size, block_count);
        
        // Calculate coverage ratio
        let coverage_ratio = self.calculate_coverage_ratio(block_count, block_size);
        
        // Extract watermark from occluded image
        let extracted = self.extract_watermark(&occluded);
        let success = extracted == self.watermark_text;
        let similarity = self.calculate_similarity(&self.watermark_text, &extracted);
        
        // Test with recovery if enabled
        let (success_with_recovery, similarity_with_recovery, extracted_with_recovery) = 
            if self.config.test_recovery {
                let recovered = recover::recover_occlusion(&occluded, block_count, block_size);
                let extracted_recovered = self.extract_watermark(&recovered);
                let success_recovered = extracted_recovered == self.watermark_text;
                let similarity_recovered = self.calculate_similarity(&self.watermark_text, &extracted_recovered);
                (success_recovered, similarity_recovered, extracted_recovered)
            } else {
                (false, 0.0, String::new())
            };

        OcclusionTestResult {
            block_count,
            block_size,
            coverage_ratio,
            success,
            success_with_recovery,
            similarity,
            similarity_with_recovery,
            extracted,
            extracted_with_recovery,
        }
    }

    pub fn run_comprehensive_occlusion_tests(&self) -> anyhow::Result<Vec<OcclusionTestResult>> {
        println!("Embedding watermark into original image...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        let total_tests = self.config.block_counts.len() * self.config.block_sizes.len();
        
        println!("Starting comprehensive occlusion tests ({} total tests)...\n", total_tests);
        
        let mut test_count = 0;
        for &block_count in &self.config.block_counts {
            for &block_size in &self.config.block_sizes {
                test_count += 1;
                print!("Test {}/{}: {} blocks, size {:.1}%... ", 
                       test_count, total_tests, block_count, block_size * 100.0);
                
                let result = self.test_single_occlusion(&embedded_img, block_count, block_size);
                
                let status = match (result.success, result.success_with_recovery) {
                    (true, _) => "✓ Direct",
                    (false, true) => "✓ Recovery",
                    (false, false) => "✗ Failed",
                };
                
                println!("{} (Coverage: {:.1}%, Sim: {:.1}%/{:.1}%)", 
                        status, 
                        result.coverage_ratio * 100.0,
                        result.similarity * 100.0,
                        result.similarity_with_recovery * 100.0);
                
                results.push(result);
            }
        }
        
        Ok(results)
    }

    pub fn run_block_count_focused_tests(&self) -> anyhow::Result<Vec<OcclusionTestResult>> {
        println!("Running block count focused tests (fixed block size: 5%)...");
        let embedded_img = self.embed_watermark()?;
        
        let fixed_block_size = 0.05; // 5% of image size
        let mut results = Vec::new();
        
        for &block_count in &self.config.block_counts {
            print!("Testing {} blocks... ", block_count);
            
            let result = self.test_single_occlusion(&embedded_img, block_count, fixed_block_size);
            
            let status = match (result.success, result.success_with_recovery) {
                (true, _) => "✓ Direct",
                (false, true) => "✓ Recovery",
                (false, false) => "✗ Failed",
            };
            
            println!("{} (Coverage: {:.1}%, Similarity: {:.1}%/{:.1}%)", 
                    status, 
                    result.coverage_ratio * 100.0,
                    result.similarity * 100.0,
                    result.similarity_with_recovery * 100.0);
            
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn run_block_size_focused_tests(&self) -> anyhow::Result<Vec<OcclusionTestResult>> {
        println!("Running block size focused tests (fixed block count: 5)...");
        let embedded_img = self.embed_watermark()?;
        
        let fixed_block_count = 5;
        let mut results = Vec::new();
        
        for &block_size in &self.config.block_sizes {
            print!("Testing block size {:.1}%... ", block_size * 100.0);
            
            let result = self.test_single_occlusion(&embedded_img, fixed_block_count, block_size);
            
            let status = match (result.success, result.success_with_recovery) {
                (true, _) => "✓ Direct",
                (false, true) => "✓ Recovery",
                (false, false) => "✗ Failed",
            };
            
            println!("{} (Coverage: {:.1}%, Similarity: {:.1}%/{:.1}%)", 
                    status, 
                    result.coverage_ratio * 100.0,
                    result.similarity * 100.0,
                    result.similarity_with_recovery * 100.0);
            
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn save_results_to_csv(&self, results: &[OcclusionTestResult], filename: &str) -> anyhow::Result<()> {
        let mut csv_content = String::from(
            "block_count,block_size,coverage_ratio,success,success_with_recovery,similarity,similarity_with_recovery,extracted,extracted_with_recovery\n"
        );

        for result in results {
            csv_content.push_str(&format!(
                "{},{:.3},{:.6},{},{},{:.6},{:.6},\"{}\",\"{}\"\n",
                result.block_count,
                result.block_size,
                result.coverage_ratio,
                result.success,
                result.success_with_recovery,
                result.similarity,
                result.similarity_with_recovery,
                result.extracted.replace("\"", "\"\""),
                result.extracted_with_recovery.replace("\"", "\"\""),
            ));
        }

        fs::write(filename, csv_content)?;
        println!("Results saved to {}", filename);
        Ok(())
    }

    pub fn generate_report(&self, results: &[OcclusionTestResult]) {
        println!("\n=== Occlusion Test Report ===");
        
        let total_tests = results.len();
        let direct_success = results.iter().filter(|r| r.success).count();
        let recovery_success = results.iter().filter(|r| r.success_with_recovery).count();
        let overall_success = results.iter().filter(|r| r.success || r.success_with_recovery).count();
        
        println!("Total tests: {}", total_tests);
        println!("Direct success: {} ({:.1}%)", direct_success, (direct_success as f32 / total_tests as f32) * 100.0);
        println!("Recovery success: {} ({:.1}%)", recovery_success, (recovery_success as f32 / total_tests as f32) * 100.0);
        println!("Overall success: {} ({:.1}%)", overall_success, (overall_success as f32 / total_tests as f32) * 100.0);
        
        // Analysis by coverage ratio ranges
        println!("\n--- Success Rate by Coverage Range ---");
        
        let coverage_ranges = vec![
            ("Low (0-10%)", 0.0, 0.1),
            ("Medium (10-25%)", 0.1, 0.25),
            ("High (25-50%)", 0.25, 0.5),
            ("Very High (50%+)", 0.5, 1.0),
        ];
        
        for (name, min_coverage, max_coverage) in coverage_ranges {
            let range_results: Vec<_> = results.iter()
                .filter(|r| r.coverage_ratio >= min_coverage && r.coverage_ratio < max_coverage)
                .collect();
            
            if !range_results.is_empty() {
                let direct = range_results.iter().filter(|r| r.success).count();
                let overall = range_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = range_results.len();
                
                println!("{}: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                        name, direct, total, (direct as f32 / total as f32) * 100.0,
                        overall, total, (overall as f32 / total as f32) * 100.0);
            }
        }
        
        // Analysis by block count
        println!("\n--- Success Rate by Block Count ---");
        for &count in &self.config.block_counts {
            let count_results: Vec<_> = results.iter().filter(|r| r.block_count == count).collect();
            if !count_results.is_empty() {
                let direct = count_results.iter().filter(|r| r.success).count();
                let overall = count_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = count_results.len();
                
                if total > 0 {
                    println!("{} blocks: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                            count, direct, total, (direct as f32 / total as f32) * 100.0,
                            overall, total, (overall as f32 / total as f32) * 100.0);
                }
            }
        }
        
        // Analysis by block size
        println!("\n--- Success Rate by Block Size ---");
        for &size in &self.config.block_sizes {
            let size_results: Vec<_> = results.iter().filter(|r| (r.block_size - size).abs() < 0.001).collect();
            if !size_results.is_empty() {
                let direct = size_results.iter().filter(|r| r.success).count();
                let overall = size_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = size_results.len();
                
                if total > 0 {
                    println!("{:.1}% size: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                            size * 100.0, direct, total, (direct as f32 / total as f32) * 100.0,
                            overall, total, (overall as f32 / total as f32) * 100.0);
                }
            }
        }
        
        // Find critical points
        println!("\n--- Critical Occlusion Points ---");
        let mut coverage_with_success: Vec<_> = results.iter()
            .map(|r| (r.coverage_ratio, r.success || r.success_with_recovery))
            .collect();
        
        coverage_with_success.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        
        // Find the maximum coverage where watermark still works
        if let Some(max_working_coverage) = coverage_with_success.iter()
            .filter(|(_, success)| *success)
            .map(|(coverage, _)| coverage)
            .max_by(|a, b| a.partial_cmp(b).unwrap()) {
            println!("Maximum working coverage: {:.1}%", max_working_coverage * 100.0);
        }
        
        // Find the minimum coverage where watermark fails
        if let Some(min_failing_coverage) = coverage_with_success.iter()
            .filter(|(_, success)| !*success)
            .map(|(coverage, _)| coverage)
            .min_by(|a, b| a.partial_cmp(b).unwrap()) {
            println!("Minimum failing coverage: {:.1}%", min_failing_coverage * 100.0);
        }
        
        // Average similarity analysis
        let avg_similarity = results.iter().map(|r| r.similarity).sum::<f32>() / total_tests as f32;
        let avg_similarity_recovery = results.iter().map(|r| r.similarity_with_recovery).sum::<f32>() / total_tests as f32;
        
        println!("\nAverage similarity: {:.1}% (direct), {:.1}% (with recovery)", 
                avg_similarity * 100.0, avg_similarity_recovery * 100.0);
    }
}