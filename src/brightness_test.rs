use crate::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use crate::attacks;
use crate::recover;
use image::DynamicImage;
use anyhow;
use std::fs;

pub struct BrightnessTestConfig {
    pub brightness_factors: Vec<f32>,  // Different brightness multipliers
    pub test_recovery: bool,           // Whether to test recovery
}

impl Default for BrightnessTestConfig {
    fn default() -> Self {
        BrightnessTestConfig {
            brightness_factors: vec![
                0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0,  // Darkening
                1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0,  // Brightening
                2.2, 2.4, 2.6, 2.8, 3.0                              // Very bright
            ],
            test_recovery: true,
        }
    }
}

pub struct BrightnessTest {
    pub original_img: DynamicImage,
    pub watermark_text: String,
    pub password_wm: u64,
    pub password_img: u64,
    pub config: BrightnessTestConfig,
}

#[derive(Debug, Clone)]
pub struct BrightnessTestResult {
    pub brightness_factor: f32,
    pub success: bool,
    pub success_with_recovery: bool,
    pub similarity: f32,
    pub similarity_with_recovery: f32,
    pub extracted: String,
    pub extracted_with_recovery: String,
}

impl BrightnessTest {
    pub fn new(img_path: &str, watermark: &str) -> anyhow::Result<Self> {
        let original_img = image::open(img_path)?;
        let brightness_test = BrightnessTest {
            original_img,
            watermark_text: watermark.to_string(),
            password_wm: 1,
            password_img: 1,
            config: BrightnessTestConfig::default(),
        };
        
        // Quick capacity check
        brightness_test.check_capacity_hint()?;
        Ok(brightness_test)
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

    pub fn with_config(mut self, config: BrightnessTestConfig) -> Self {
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

    pub fn test_single_brightness(
        &self,
        embedded_img: &DynamicImage,
        brightness_factor: f32,
    ) -> BrightnessTestResult {
        // Apply brightness attack
        let brightened = attacks::brightness_attack(embedded_img, brightness_factor);
        
        // Extract watermark from brightened image
        let extracted = self.extract_watermark(&brightened);
        let success = extracted == self.watermark_text;
        let similarity = self.calculate_similarity(&self.watermark_text, &extracted);
        
        // Test with recovery if enabled
        let (success_with_recovery, similarity_with_recovery, extracted_with_recovery) = 
            if self.config.test_recovery {
                let recovered = recover::recover_brightness(&brightened, brightness_factor);
                let extracted_recovered = self.extract_watermark(&recovered);
                let success_recovered = extracted_recovered == self.watermark_text;
                let similarity_recovered = self.calculate_similarity(&self.watermark_text, &extracted_recovered);
                (success_recovered, similarity_recovered, extracted_recovered)
            } else {
                (false, 0.0, String::new())
            };

        BrightnessTestResult {
            brightness_factor,
            success,
            success_with_recovery,
            similarity,
            similarity_with_recovery,
            extracted,
            extracted_with_recovery,
        }
    }

    pub fn run_comprehensive_brightness_tests(&self) -> anyhow::Result<Vec<BrightnessTestResult>> {
        println!("Embedding watermark into original image...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        let total_tests = self.config.brightness_factors.len();
        
        println!("Starting comprehensive brightness tests ({} total tests)...\n", total_tests);
        
        let mut test_count = 0;
        for &factor in &self.config.brightness_factors {
            test_count += 1;
            print!("Test {}/{}: Brightness factor {:.2}x... ", 
                   test_count, total_tests, factor);
            
            let result = self.test_single_brightness(&embedded_img, factor);
            
            let status = match (result.success, result.success_with_recovery) {
                (true, _) => "✓ Direct",
                (false, true) => "✓ Recovery",
                (false, false) => "✗ Failed",
            };
            
            println!("{} (Sim: {:.1}%/{:.1}%)", 
                    status, 
                    result.similarity * 100.0,
                    result.similarity_with_recovery * 100.0);
            
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn run_factor_focused_tests(&self) -> anyhow::Result<Vec<BrightnessTestResult>> {
        println!("Running factor-focused brightness tests...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        
        for &factor in &self.config.brightness_factors {
            print!("Testing brightness factor {:.2}x... ", factor);
            
            let result = self.test_single_brightness(&embedded_img, factor);
            
            let status = match (result.success, result.success_with_recovery) {
                (true, _) => "✓ Direct",
                (false, true) => "✓ Recovery",
                (false, false) => "✗ Failed",
            };
            
            println!("{} (Similarity: {:.1}%/{:.1}%)", 
                    status, 
                    result.similarity * 100.0,
                    result.similarity_with_recovery * 100.0);
            
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn save_results_to_csv(&self, results: &[BrightnessTestResult], filename: &str) -> anyhow::Result<()> {
        let mut csv_content = String::from(
            "brightness_factor,success,success_with_recovery,similarity,similarity_with_recovery,extracted,extracted_with_recovery\n"
        );

        for result in results {
            csv_content.push_str(&format!(
                "{:.3},{},{},{:.6},{:.6},\"{}\",\"{}\"\n",
                result.brightness_factor,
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

    pub fn generate_report(&self, results: &[BrightnessTestResult]) {
        println!("\n=== Brightness Test Report ===");
        
        let total_tests = results.len();
        let direct_success = results.iter().filter(|r| r.success).count();
        let recovery_success = results.iter().filter(|r| r.success_with_recovery).count();
        let overall_success = results.iter().filter(|r| r.success || r.success_with_recovery).count();
        
        println!("Total tests: {}", total_tests);
        println!("Direct success: {} ({:.1}%)", direct_success, (direct_success as f32 / total_tests as f32) * 100.0);
        println!("Recovery success: {} ({:.1}%)", recovery_success, (recovery_success as f32 / total_tests as f32) * 100.0);
        println!("Overall success: {} ({:.1}%)", overall_success, (overall_success as f32 / total_tests as f32) * 100.0);
        
        // Analysis by brightness ranges
        println!("\n--- Success Rate by Brightness Range ---");
        
        // Define brightness ranges
        let dark_range = (0.0, 0.5);
        let normal_range = (0.5, 1.5);  
        let bright_range = (1.5, f32::INFINITY);
        
        let ranges = vec![
            ("Dark (0.0-0.5x)", dark_range),
            ("Normal (0.5-1.5x)", normal_range),
            ("Bright (1.5x+)", bright_range),
        ];
        
        for (name, (min, max)) in ranges {
            let range_results: Vec<_> = results.iter()
                .filter(|r| r.brightness_factor >= min && r.brightness_factor < max)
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
        
        // Find critical brightness factors (where success rate drops significantly)
        println!("\n--- Critical Brightness Factors ---");
        let mut factors_with_success: Vec<_> = self.config.brightness_factors.iter()
            .map(|&factor| {
                let factor_results: Vec<_> = results.iter().filter(|r| r.brightness_factor == factor).collect();
                let success_rate = if !factor_results.is_empty() {
                    factor_results.iter().filter(|r| r.success || r.success_with_recovery).count() as f32 / factor_results.len() as f32
                } else {
                    0.0
                };
                (factor, success_rate)
            })
            .collect();
        
        factors_with_success.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        
        for (factor, success_rate) in factors_with_success {
            if success_rate < 0.5 {
                println!("Critical point: {:.2}x brightness factor has {:.1}% success rate", factor, success_rate * 100.0);
            }
        }
        
        // Find robust brightness range
        let robust_factors: Vec<_> = results.iter()
            .filter(|r| r.success || r.success_with_recovery)
            .map(|r| r.brightness_factor)
            .collect();
        
        if !robust_factors.is_empty() {
            let min_robust = robust_factors.iter().fold(f32::INFINITY, |a, &b| a.min(b));
            let max_robust = robust_factors.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
            println!("\nRobust brightness range: {:.2}x - {:.2}x", min_robust, max_robust);
        }
        
        // Average similarity analysis
        let avg_similarity = results.iter().map(|r| r.similarity).sum::<f32>() / total_tests as f32;
        let avg_similarity_recovery = results.iter().map(|r| r.similarity_with_recovery).sum::<f32>() / total_tests as f32;
        
        println!("\nAverage similarity: {:.1}% (direct), {:.1}% (with recovery)", 
                avg_similarity * 100.0, avg_similarity_recovery * 100.0);
    }
}