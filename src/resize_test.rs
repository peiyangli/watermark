use crate::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use crate::attacks;
use crate::recover;
use image::{DynamicImage, GenericImageView};
use anyhow;
use std::fs;

pub struct ResizeTestConfig {
    pub scale_factors: Vec<f32>,      // Different scale factors (0.5 = 50%, 2.0 = 200%)
    pub resize_modes: Vec<ResizeMode>, // Different resize modes
    pub test_recovery: bool,          // Whether to test recovery
    pub test_both_directions: bool,   // Test both up-scaling and down-scaling
}

impl Default for ResizeTestConfig {
    fn default() -> Self {
        ResizeTestConfig {
            scale_factors: vec![
                // Down-scaling (compression)
                0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.25, 0.2, 0.15, 0.1,
                // Up-scaling (expansion)  
                1.1, 1.2, 1.3, 1.5, 1.8, 2.0, 2.5, 3.0
            ],
            resize_modes: vec![
                ResizeMode::Proportional,
                ResizeMode::Width(0.7),     // Keep width ratio, adjust height
                ResizeMode::Height(0.7),    // Keep height ratio, adjust width
                ResizeMode::NonUniform(0.8, 0.6), // Different ratios for width/height
            ],
            test_recovery: true,
            test_both_directions: false, // Set to true for comprehensive testing
        }
    }
}

#[derive(Clone, Debug)]
pub enum ResizeMode {
    Proportional,                    // Uniform scaling
    Width(f32),                     // Scale width, keep aspect ratio
    Height(f32),                    // Scale height, keep aspect ratio  
    NonUniform(f32, f32),          // Different scale for width and height
}

pub struct ResizeTest {
    pub original_img: DynamicImage,
    pub watermark_text: String,
    pub password_wm: u64,
    pub password_img: u64,
    pub config: ResizeTestConfig,
}

#[derive(Debug, Clone)]
pub struct ResizeTestResult {
    pub scale_factor: f32,
    pub resize_mode: ResizeMode,
    pub original_size: (u32, u32),
    pub resized_size: (u32, u32),
    pub success: bool,
    pub success_with_recovery: bool,
    pub similarity: f32,
    pub similarity_with_recovery: f32,
    pub extracted: String,
    pub extracted_with_recovery: String,
    pub scale_direction: ScaleDirection,
}

#[derive(Debug, Clone)]
pub enum ScaleDirection {
    Down,    // Downscaling (compression)
    Up,      // Upscaling (expansion)
    Same,    // No scaling (1.0)
}

impl ResizeTest {
    pub fn new(img_path: &str, watermark: &str) -> anyhow::Result<Self> {
        let original_img = image::open(img_path)?;
        let resize_test = ResizeTest {
            original_img,
            watermark_text: watermark.to_string(),
            password_wm: 1,
            password_img: 1,
            config: ResizeTestConfig::default(),
        };
        
        // Quick capacity check
        resize_test.check_capacity_hint()?;
        Ok(resize_test)
    }

    pub fn with_config(mut self, config: ResizeTestConfig) -> Self {
        self.config = config;
        self
    }

    pub fn check_capacity_hint(&self) -> anyhow::Result<()> {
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

    pub fn embed_watermark(&self) -> anyhow::Result<DynamicImage> {
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        wm.read_img(&self.original_img);
        wm.read_wm(WatermarkContent::String(self.watermark_text.clone()));
        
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

    fn calculate_resize_dimensions(&self, scale_factor: f32, mode: &ResizeMode) -> (u32, u32) {
        let (orig_w, orig_h) = self.original_img.dimensions();
        
        match mode {
            ResizeMode::Proportional => {
                ((orig_w as f32 * scale_factor) as u32, (orig_h as f32 * scale_factor) as u32)
            },
            ResizeMode::Width(width_scale) => {
                let new_w = (orig_w as f32 * width_scale) as u32;
                let new_h = (orig_h as f32 * width_scale) as u32; // Keep aspect ratio
                (new_w, new_h)
            },
            ResizeMode::Height(height_scale) => {
                let new_w = (orig_w as f32 * height_scale) as u32; // Keep aspect ratio
                let new_h = (orig_h as f32 * height_scale) as u32;
                (new_w, new_h)
            },
            ResizeMode::NonUniform(w_scale, h_scale) => {
                ((orig_w as f32 * w_scale) as u32, (orig_h as f32 * h_scale) as u32)
            },
        }
    }

    fn get_scale_direction(&self, scale_factor: f32) -> ScaleDirection {
        if scale_factor < 1.0 {
            ScaleDirection::Down
        } else if scale_factor > 1.0 {
            ScaleDirection::Up
        } else {
            ScaleDirection::Same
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

    pub fn test_single_resize(
        &self,
        embedded_img: &DynamicImage,
        scale_factor: f32,
        resize_mode: &ResizeMode,
    ) -> ResizeTestResult {
        let original_size = self.original_img.dimensions();
        let resized_dimensions = self.calculate_resize_dimensions(scale_factor, resize_mode);
        
        // Apply resize attack
        let resized = attacks::resize_attack(embedded_img, resized_dimensions.0, resized_dimensions.1);
        
        // Extract watermark from resized image
        let extracted = self.extract_watermark(&resized);
        let success = extracted == self.watermark_text;
        let similarity = self.calculate_similarity(&self.watermark_text, &extracted);
        
        // Test with recovery if enabled
        let (success_with_recovery, similarity_with_recovery, extracted_with_recovery) = 
            if self.config.test_recovery {
                let recovered = recover::recover_resize(&resized, original_size);
                let extracted_recovered = self.extract_watermark(&recovered);
                let success_recovered = extracted_recovered == self.watermark_text;
                let similarity_recovered = self.calculate_similarity(&self.watermark_text, &extracted_recovered);
                (success_recovered, similarity_recovered, extracted_recovered)
            } else {
                (false, 0.0, String::new())
            };

        ResizeTestResult {
            scale_factor,
            resize_mode: resize_mode.clone(),
            original_size,
            resized_size: resized_dimensions,
            success,
            success_with_recovery,
            similarity,
            similarity_with_recovery,
            extracted,
            extracted_with_recovery,
            scale_direction: self.get_scale_direction(scale_factor),
        }
    }

    pub fn run_comprehensive_resize_tests(&self) -> anyhow::Result<Vec<ResizeTestResult>> {
        println!("Embedding watermark into original image...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        let total_tests = self.config.scale_factors.len() * self.config.resize_modes.len();
        
        println!("Starting comprehensive resize tests ({} total tests)...\n", total_tests);
        
        let mut test_count = 0;
        for &scale_factor in &self.config.scale_factors {
            for resize_mode in &self.config.resize_modes {
                test_count += 1;
                print!("Test {}/{}: Scale {:.2}x, {:?} mode... ", 
                       test_count, total_tests, scale_factor, resize_mode);
                
                let result = self.test_single_resize(&embedded_img, scale_factor, resize_mode);
                
                let status = match (result.success, result.success_with_recovery) {
                    (true, _) => "✓ Direct",
                    (false, true) => "✓ Recovery", 
                    (false, false) => "✗ Failed",
                };
                
                println!("{} ({}x{} -> {}x{}, Sim: {:.1}%/{:.1}%)", 
                        status,
                        result.original_size.0, result.original_size.1,
                        result.resized_size.0, result.resized_size.1,
                        result.similarity * 100.0,
                        result.similarity_with_recovery * 100.0);
                
                results.push(result);
            }
        }
        
        Ok(results)
    }

    pub fn run_scale_focused_tests(&self) -> anyhow::Result<Vec<ResizeTestResult>> {
        println!("Running scale-focused resize tests (proportional scaling only)...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        
        for &scale_factor in &self.config.scale_factors {
            print!("Testing scale factor {:.2}x... ", scale_factor);
            
            let result = self.test_single_resize(
                &embedded_img,
                scale_factor,
                &ResizeMode::Proportional,
            );
            
            let status = match (result.success, result.success_with_recovery) {
                (true, _) => "✓ Direct",
                (false, true) => "✓ Recovery",
                (false, false) => "✗ Failed",
            };
            
            let direction = match result.scale_direction {
                ScaleDirection::Down => "↓",
                ScaleDirection::Up => "↑", 
                ScaleDirection::Same => "=",
            };
            
            println!("{} {} ({}x{} -> {}x{}, Sim: {:.1}%/{:.1}%)", 
                    status, direction,
                    result.original_size.0, result.original_size.1,
                    result.resized_size.0, result.resized_size.1,
                    result.similarity * 100.0,
                    result.similarity_with_recovery * 100.0);
            
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn save_results_to_csv(&self, results: &[ResizeTestResult], filename: &str) -> anyhow::Result<()> {
        let mut csv_content = String::from(
            "scale_factor,resize_mode,original_width,original_height,resized_width,resized_height,success,success_with_recovery,similarity,similarity_with_recovery,scale_direction\n"
        );

        for result in results {
            csv_content.push_str(&format!(
                "{:.3},{:?},{},{},{},{},{},{},{:.6},{:.6},{:?}\n",
                result.scale_factor,
                result.resize_mode,
                result.original_size.0,
                result.original_size.1,
                result.resized_size.0,
                result.resized_size.1,
                result.success,
                result.success_with_recovery,
                result.similarity,
                result.similarity_with_recovery,
                result.scale_direction,
            ));
        }

        fs::write(filename, csv_content)?;
        println!("Results saved to {}", filename);
        Ok(())
    }

    pub fn generate_report(&self, results: &[ResizeTestResult]) {
        println!("\n=== Resize Test Report ===");
        
        let total_tests = results.len();
        let direct_success = results.iter().filter(|r| r.success).count();
        let recovery_success = results.iter().filter(|r| r.success_with_recovery).count();
        let overall_success = results.iter().filter(|r| r.success || r.success_with_recovery).count();
        
        println!("Total tests: {}", total_tests);
        println!("Direct success: {} ({:.1}%)", direct_success, (direct_success as f32 / total_tests as f32) * 100.0);
        println!("Recovery success: {} ({:.1}%)", recovery_success, (recovery_success as f32 / total_tests as f32) * 100.0);
        println!("Overall success: {} ({:.1}%)", overall_success, (overall_success as f32 / total_tests as f32) * 100.0);
        
        // Analysis by scale direction
        println!("\n--- Success Rate by Scale Direction ---");
        for direction in [ScaleDirection::Down, ScaleDirection::Up, ScaleDirection::Same].iter() {
            let dir_results: Vec<_> = results.iter().filter(|r| 
                std::mem::discriminant(&r.scale_direction) == std::mem::discriminant(direction)
            ).collect();
            
            if !dir_results.is_empty() {
                let direct = dir_results.iter().filter(|r| r.success).count();
                let overall = dir_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = dir_results.len();
                
                println!("{:?}-scaling: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                        direction, direct, total, (direct as f32 / total as f32) * 100.0,
                        overall, total, (overall as f32 / total as f32) * 100.0);
            }
        }
        
        // Analysis by scale factor ranges
        println!("\n--- Success Rate by Scale Factor Ranges ---");
        let ranges = [
            ("Extreme Down (≤0.2)", 0.0, 0.2),
            ("Heavy Down (0.2-0.5)", 0.2, 0.5),
            ("Light Down (0.5-0.9)", 0.5, 0.9),
            ("No Scale (0.9-1.1)", 0.9, 1.1),
            ("Light Up (1.1-2.0)", 1.1, 2.0),
            ("Heavy Up (2.0-3.0)", 2.0, 3.0),
            ("Extreme Up (≥3.0)", 3.0, f32::INFINITY),
        ];
        
        for (label, min, max) in ranges.iter() {
            let range_results: Vec<_> = results.iter().filter(|r| 
                r.scale_factor >= *min && r.scale_factor < *max
            ).collect();
            
            if !range_results.is_empty() {
                let direct = range_results.iter().filter(|r| r.success).count();
                let overall = range_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = range_results.len();
                
                println!("{}: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                        label, direct, total, (direct as f32 / total as f32) * 100.0,
                        overall, total, (overall as f32 / total as f32) * 100.0);
            }
        }
        
        // Find critical scale factors
        println!("\n--- Critical Scale Factors ---");
        let mut scale_with_success: Vec<_> = self.config.scale_factors.iter()
            .map(|&scale| {
                let scale_results: Vec<_> = results.iter().filter(|r| r.scale_factor == scale).collect();
                let success_rate = if !scale_results.is_empty() {
                    scale_results.iter().filter(|r| r.success || r.success_with_recovery).count() as f32 / scale_results.len() as f32
                } else {
                    0.0
                };
                (scale, success_rate)
            })
            .collect();
        
        scale_with_success.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        
        println!("Scale factors with <50% success rate:");
        for (scale, success_rate) in scale_with_success {
            if success_rate < 0.5 {
                let direction = if scale < 1.0 { "down" } else { "up" };
                println!("  {:.2}x ({}-scaling): {:.1}% success rate", scale, direction, success_rate * 100.0);
            }
        }
        
        // Best and worst performing scales
        let best_scales: Vec<_> = results.iter().filter(|r| r.success).map(|r| r.scale_factor).collect();
        let worst_scales: Vec<_> = results.iter().filter(|r| !r.success && !r.success_with_recovery).map(|r| r.scale_factor).collect();
        
        if !best_scales.is_empty() {
            let min_best = best_scales.iter().fold(f32::INFINITY, |a, &b| a.min(b));
            let max_best = best_scales.iter().fold(0.0f32, |a, &b| a.max(b));
            println!("\nRobust scale range: {:.2}x to {:.2}x", min_best, max_best);
        }
        
        if !worst_scales.is_empty() {
            println!("Most vulnerable scales: {:?}", worst_scales);
        }
    }
}