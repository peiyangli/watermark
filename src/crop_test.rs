use crate::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use crate::attacks;
use crate::recover;
use image::{DynamicImage, GenericImageView};
use anyhow;
use std::fs;

pub struct CropTestConfig {
    pub crop_ratios: Vec<f32>,        // Crop to different ratios (0.3 = crop to 30% of original size)
    pub crop_positions: Vec<CropPosition>, // Different crop positions
    pub crop_shapes: Vec<CropShape>,  // Different crop shapes (square, landscape, portrait)
    pub test_recovery: bool,          // Whether to test recovery
}

impl Default for CropTestConfig {
    fn default() -> Self {
        CropTestConfig {
            crop_ratios: vec![0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2],
            crop_positions: vec![
                CropPosition::Center,
                CropPosition::TopLeft,
                CropPosition::TopRight,
                CropPosition::BottomLeft,
                CropPosition::BottomRight,
                CropPosition::Top,
                CropPosition::Bottom,
                CropPosition::Left,
                CropPosition::Right,
            ],
            crop_shapes: vec![
                CropShape::Square,
                CropShape::Landscape(16.0/9.0), // 16:9 aspect ratio
                CropShape::Portrait(9.0/16.0),  // 9:16 aspect ratio
                CropShape::Landscape(4.0/3.0),  // 4:3 aspect ratio
                CropShape::Portrait(3.0/4.0),   // 3:4 aspect ratio
            ],
            test_recovery: true,
        }
    }
}

#[derive(Clone, Debug)]
pub enum CropPosition {
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub enum CropShape {
    Square,
    Landscape(f32), // aspect ratio (width/height)
    Portrait(f32),  // aspect ratio (width/height)
}

pub struct CropTest {
    pub original_img: DynamicImage,
    pub watermark_text: String,
    pub password_wm: u64,
    pub password_img: u64,
    pub config: CropTestConfig,
}

#[derive(Debug, Clone)]
pub struct CropTestResult {
    pub crop_ratio: f32,
    pub crop_position: CropPosition,
    pub crop_shape: CropShape,
    pub success: bool,
    pub success_with_recovery: bool,
    pub similarity: f32,
    pub similarity_with_recovery: f32,
    pub extracted: String,
    pub extracted_with_recovery: String,
    pub crop_coordinates: (u32, u32, u32, u32),
}

impl CropTest {
    pub fn new(img_path: &str, watermark: &str) -> anyhow::Result<Self> {
        let original_img = image::open(img_path)?;
        let crop_test = CropTest {
            original_img,
            watermark_text: watermark.to_string(),
            password_wm: 1,
            password_img: 1,
            config: CropTestConfig::default(),
        };
        
        // Quick capacity check
        crop_test.check_capacity_hint()?;
        Ok(crop_test)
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

    pub fn with_config(mut self, config: CropTestConfig) -> Self {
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

    fn calculate_crop_coordinates(
        &self,
        width: u32,
        height: u32,
        ratio: f32,
        position: &CropPosition,
        shape: &CropShape,
    ) -> (u32, u32, u32, u32) {
        let (crop_width, crop_height) = match shape {
            CropShape::Square => {
                let size = ((width.min(height) as f32) * ratio) as u32;
                (size, size)
            },
            CropShape::Landscape(aspect) => {
                let crop_width = (width as f32 * ratio) as u32;
                let crop_height = (crop_width as f32 / aspect) as u32;
                if crop_height > height {
                    let crop_height = (height as f32 * ratio) as u32;
                    let crop_width = (crop_height as f32 * aspect) as u32;
                    (crop_width, crop_height)
                } else {
                    (crop_width, crop_height)
                }
            },
            CropShape::Portrait(aspect) => {
                let crop_height = (height as f32 * ratio) as u32;
                let crop_width = (crop_height as f32 * aspect) as u32;
                if crop_width > width {
                    let crop_width = (width as f32 * ratio) as u32;
                    let crop_height = (crop_width as f32 / aspect) as u32;
                    (crop_width, crop_height)
                } else {
                    (crop_width, crop_height)
                }
            },
        };

        let (x1, y1) = match position {
            CropPosition::Center => {
                ((width - crop_width) / 2, (height - crop_height) / 2)
            },
            CropPosition::TopLeft => (0, 0),
            CropPosition::TopRight => (width - crop_width, 0),
            CropPosition::BottomLeft => (0, height - crop_height),
            CropPosition::BottomRight => (width - crop_width, height - crop_height),
            CropPosition::Top => ((width - crop_width) / 2, 0),
            CropPosition::Bottom => ((width - crop_width) / 2, height - crop_height),
            CropPosition::Left => (0, (height - crop_height) / 2),
            CropPosition::Right => (width - crop_width, (height - crop_height) / 2),
        };

        (x1, y1, x1 + crop_width, y1 + crop_height)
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

    pub fn test_single_crop(
        &self,
        embedded_img: &DynamicImage,
        crop_ratio: f32,
        crop_position: &CropPosition,
        crop_shape: &CropShape,
    ) -> CropTestResult {
        let (width, height) = self.original_img.dimensions();
        let crop_coords = self.calculate_crop_coordinates(width, height, crop_ratio, crop_position, crop_shape);
        
        // Apply crop attack
        let cropped = attacks::crop_scale_attack(embedded_img, crop_coords, None);
        
        // Extract watermark from cropped image
        let extracted = self.extract_watermark(&cropped);
        let success = extracted == self.watermark_text;
        let similarity = self.calculate_similarity(&self.watermark_text, &extracted);
        
        // Test with recovery if enabled
        let (success_with_recovery, similarity_with_recovery, extracted_with_recovery) = 
            if self.config.test_recovery {
                let recovered = recover::recover_crop(&cropped, crop_coords, (width, height));
                let extracted_recovered = self.extract_watermark(&recovered);
                let success_recovered = extracted_recovered == self.watermark_text;
                let similarity_recovered = self.calculate_similarity(&self.watermark_text, &extracted_recovered);
                (success_recovered, similarity_recovered, extracted_recovered)
            } else {
                (false, 0.0, String::new())
            };

        CropTestResult {
            crop_ratio,
            crop_position: crop_position.clone(),
            crop_shape: crop_shape.clone(),
            success,
            success_with_recovery,
            similarity,
            similarity_with_recovery,
            extracted,
            extracted_with_recovery,
            crop_coordinates: crop_coords,
        }
    }

    pub fn run_comprehensive_crop_tests(&self) -> anyhow::Result<Vec<CropTestResult>> {
        println!("Embedding watermark into original image...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        let total_tests = self.config.crop_ratios.len() * 
                         self.config.crop_positions.len() * 
                         self.config.crop_shapes.len();
        
        println!("Starting comprehensive crop tests ({} total tests)...\n", total_tests);
        
        let mut test_count = 0;
        for &ratio in &self.config.crop_ratios {
            for position in &self.config.crop_positions {
                for shape in &self.config.crop_shapes {
                    test_count += 1;
                    print!("Test {}/{}: Crop ratio {:.1}%, {:?} position, {:?} shape... ", 
                           test_count, total_tests, ratio * 100.0, position, shape);
                    
                    let result = self.test_single_crop(&embedded_img, ratio, position, shape);
                    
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
            }
        }
        
        Ok(results)
    }

    pub fn run_ratio_focused_tests(&self) -> anyhow::Result<Vec<CropTestResult>> {
        println!("Running ratio-focused crop tests (center position, square shape)...");
        let embedded_img = self.embed_watermark()?;
        
        let mut results = Vec::new();
        
        for &ratio in &self.config.crop_ratios {
            print!("Testing crop ratio {:.1}%... ", ratio * 100.0);
            
            let result = self.test_single_crop(
                &embedded_img,
                ratio,
                &CropPosition::Center,
                &CropShape::Square,
            );
            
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

    pub fn save_results_to_csv(&self, results: &[CropTestResult], filename: &str) -> anyhow::Result<()> {
        let mut csv_content = String::from(
            "crop_ratio,crop_position,crop_shape,success,success_with_recovery,similarity,similarity_with_recovery,x1,y1,x2,y2\n"
        );

        for result in results {
            csv_content.push_str(&format!(
                "{:.3},{:?},{:?},{},{},{:.6},{:.6},{},{},{},{}\n",
                result.crop_ratio,
                result.crop_position,
                result.crop_shape,
                result.success,
                result.success_with_recovery,
                result.similarity,
                result.similarity_with_recovery,
                result.crop_coordinates.0,
                result.crop_coordinates.1,
                result.crop_coordinates.2,
                result.crop_coordinates.3,
            ));
        }

        fs::write(filename, csv_content)?;
        println!("Results saved to {}", filename);
        Ok(())
    }

    pub fn generate_report(&self, results: &[CropTestResult]) {
        println!("\n=== Crop Test Report ===");
        
        let total_tests = results.len();
        let direct_success = results.iter().filter(|r| r.success).count();
        let recovery_success = results.iter().filter(|r| r.success_with_recovery).count();
        let overall_success = results.iter().filter(|r| r.success || r.success_with_recovery).count();
        
        println!("Total tests: {}", total_tests);
        println!("Direct success: {} ({:.1}%)", direct_success, (direct_success as f32 / total_tests as f32) * 100.0);
        println!("Recovery success: {} ({:.1}%)", recovery_success, (recovery_success as f32 / total_tests as f32) * 100.0);
        println!("Overall success: {} ({:.1}%)", overall_success, (overall_success as f32 / total_tests as f32) * 100.0);
        
        // Analysis by crop ratio
        println!("\n--- Success Rate by Crop Ratio ---");
        for &ratio in &self.config.crop_ratios {
            let ratio_results: Vec<_> = results.iter().filter(|r| r.crop_ratio == ratio).collect();
            if !ratio_results.is_empty() {
                let direct = ratio_results.iter().filter(|r| r.success).count();
                let overall = ratio_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = ratio_results.len();
                
                println!("{:.1}%: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                        ratio * 100.0, direct, total, (direct as f32 / total as f32) * 100.0,
                        overall, total, (overall as f32 / total as f32) * 100.0);
            }
        }
        
        // Analysis by crop position
        println!("\n--- Success Rate by Crop Position ---");
        for position in &self.config.crop_positions {
            let pos_results: Vec<_> = results.iter().filter(|r| 
                std::mem::discriminant(&r.crop_position) == std::mem::discriminant(position)
            ).collect();
            if !pos_results.is_empty() {
                let direct = pos_results.iter().filter(|r| r.success).count();
                let overall = pos_results.iter().filter(|r| r.success || r.success_with_recovery).count();
                let total = pos_results.len();
                
                println!("{:?}: Direct {}/{} ({:.1}%), Overall {}/{} ({:.1}%)",
                        position, direct, total, (direct as f32 / total as f32) * 100.0,
                        overall, total, (overall as f32 / total as f32) * 100.0);
            }
        }
        
        // Find critical crop ratio (where success rate drops significantly)
        println!("\n--- Critical Crop Ratios ---");
        let mut ratios_with_success: Vec<_> = self.config.crop_ratios.iter()
            .map(|&ratio| {
                let ratio_results: Vec<_> = results.iter().filter(|r| r.crop_ratio == ratio).collect();
                let success_rate = if !ratio_results.is_empty() {
                    ratio_results.iter().filter(|r| r.success || r.success_with_recovery).count() as f32 / ratio_results.len() as f32
                } else {
                    0.0
                };
                (ratio, success_rate)
            })
            .collect();
        
        ratios_with_success.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        
        for (ratio, success_rate) in ratios_with_success {
            if success_rate < 0.5 {
                println!("Critical point: {:.1}% crop ratio has {:.1}% success rate", ratio * 100.0, success_rate * 100.0);
                break;
            }
        }
    }
}