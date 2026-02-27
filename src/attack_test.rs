use crate::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use crate::attacks::{self, AttackType};
use crate::recover;
use image::{DynamicImage, GenericImageView};
use anyhow;

pub struct AttackTest {
    pub original_img: DynamicImage,
    pub watermark_text: String,
    pub password_wm: u64,
    pub password_img: u64,
}

impl AttackTest {
    pub fn new(img_path: &str, watermark: &str) -> anyhow::Result<Self> {
        let original_img = image::open(img_path)?;
        Ok(AttackTest {
            original_img,
            watermark_text: watermark.to_string(),
            password_wm: 1,
            password_img: 1,
        })
    }
    
    pub fn embed_watermark(&self) -> anyhow::Result<DynamicImage> {
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        wm.read_img(&self.original_img);
        wm.read_wm(WatermarkContent::String(self.watermark_text.clone()));
        Ok(wm.embed())
    }
    
    pub fn extract_watermark(&self, img: &DynamicImage) -> anyhow::Result<String> {
        let mut wm = WaterMark::new(self.password_wm, self.password_img, false);
        let wm_len = self.watermark_text.len() * 8;
        let extracted = wm.extract(img, (1, wm_len), ExtractMode::String);
        
        match extracted {
            ExtractedWatermark::String(s) => Ok(s),
            _ => Err(anyhow::anyhow!("Failed to extract string watermark")),
        }
    }
    
    pub fn test_attack(&self, attack_name: &str, attack_type: AttackType) -> TestResult {
        println!("\n=== Testing {} ===", attack_name);
        
        // Embed watermark
        let embedded = match self.embed_watermark() {
            Ok(img) => img,
            Err(e) => {
                println!("Failed to embed watermark: {}", e);
                return TestResult::new(attack_name, false, None, None);
            }
        };
        
        // Apply attack
        let attacked = match attack_type {
            AttackType::Crop { loc, scale } => attacks::crop_scale_attack(&embedded, loc, scale),
            AttackType::Resize { width, height } => attacks::resize_attack(&embedded, width, height),
            AttackType::Brightness { ratio } => attacks::brightness_attack(&embedded, ratio),
            AttackType::SaltPepper { ratio } => attacks::salt_pepper_attack(&embedded, ratio),
            AttackType::Rotation { angle } => attacks::rotation_attack(&embedded, angle),
            AttackType::Shelter { ratio, n } => attacks::shelter_attack(&embedded, ratio, n),
            AttackType::JpegCompression { quality } => attacks::jpeg_compression_attack(&embedded, quality),
            AttackType::GaussianBlur { sigma } => attacks::gaussian_blur_attack(&embedded, sigma),
            AttackType::MedianFilter { kernel_size } => attacks::median_filter_attack(&embedded, kernel_size),
        };
        
        // Try to extract watermark
        let extracted = self.extract_watermark(&attacked).unwrap_or_else(|e| {
            println!("Extraction failed: {}", e);
            String::new()
        });
        
        let success = extracted.trim_end_matches('\0') == self.watermark_text;
        let similarity = calculate_similarity(&self.watermark_text, &extracted);
        
        println!("Original: '{}'", self.watermark_text);
        println!("Extracted: '{}'", extracted);
        println!("Success: {}, Similarity: {:.2}%", success, similarity * 100.0);
        
        TestResult::new(attack_name, success, Some(extracted), Some(similarity))
    }
    
    pub fn test_attack_with_recovery(
        &self,
        attack_name: &str,
        attack_type: AttackType,
        recovery: RecoveryType,
    ) -> TestResult {
        println!("\n=== Testing {} with Recovery ===", attack_name);
        
        // Embed watermark
        let embedded = match self.embed_watermark() {
            Ok(img) => img,
            Err(e) => {
                println!("Failed to embed watermark: {}", e);
                return TestResult::new(attack_name, false, None, None);
            }
        };
        
        // Apply attack
        let attacked = match attack_type.clone() {
            AttackType::Crop { loc, scale } => attacks::crop_scale_attack(&embedded, loc, scale),
            AttackType::Resize { width, height } => attacks::resize_attack(&embedded, width, height),
            AttackType::Brightness { ratio } => attacks::brightness_attack(&embedded, ratio),
            AttackType::SaltPepper { ratio } => attacks::salt_pepper_attack(&embedded, ratio),
            AttackType::Rotation { angle } => attacks::rotation_attack(&embedded, angle),
            AttackType::Shelter { ratio, n } => attacks::shelter_attack(&embedded, ratio, n),
            AttackType::JpegCompression { quality } => attacks::jpeg_compression_attack(&embedded, quality),
            AttackType::GaussianBlur { sigma } => attacks::gaussian_blur_attack(&embedded, sigma),
            AttackType::MedianFilter { kernel_size } => attacks::median_filter_attack(&embedded, kernel_size),
        };
        
        // Apply recovery
        let recovered = match recovery {
            RecoveryType::Crop { loc, original_shape } => {
                recover::recover_crop(&attacked, loc, original_shape)
            },
            RecoveryType::Resize { original_shape } => {
                recover::recover_resize(&attacked, original_shape)
            },
            RecoveryType::Rotation { angle } => {
                recover::recover_rotation(&attacked, angle)
            },
            RecoveryType::Brightness { ratio } => {
                recover::recover_brightness(&attacked, ratio)
            },
            RecoveryType::AutoCrop => {
                match recover::auto_recover_crop(&embedded, &attacked) {
                    Ok(img) => img,
                    Err(e) => {
                        println!("Auto recovery failed: {}", e);
                        attacked
                    }
                }
            },
        };
        
        // Try to extract watermark from recovered image
        let extracted = self.extract_watermark(&recovered).unwrap_or_else(|e| {
            println!("Extraction failed: {}", e);
            String::new()
        });
        
        let success = extracted.trim_end_matches('\0') == self.watermark_text;
        let similarity = calculate_similarity(&self.watermark_text, &extracted);
        
        println!("Original: '{}'", self.watermark_text);
        println!("Extracted after recovery: '{}'", extracted);
        println!("Success: {}, Similarity: {:.2}%", success, similarity * 100.0);
        
        TestResult::new(attack_name, success, Some(extracted), Some(similarity))
    }
    
    pub fn run_all_tests(&self) -> Vec<TestResult> {
        let mut results = Vec::new();
        
        // Get image dimensions
        let (width, height) = self.original_img.dimensions();
        
        // Test crop with recovery
        results.push(self.test_attack_with_recovery(
            "Crop Attack with Recovery",
            AttackType::Crop {
                loc: (width / 4, height / 4, 3 * width / 4, 3 * height / 4),
                scale: None,
            },
            RecoveryType::Crop {
                loc: (width / 4, height / 4, 3 * width / 4, 3 * height / 4),
                original_shape: (width, height),
            },
        ));
        
        // Test resize attack
        results.push(self.test_attack_with_recovery(
            "Resize Attack (50%)",
            AttackType::Resize {
                width: width / 2,
                height: height / 2,
            },
            RecoveryType::Resize {
                original_shape: (width, height),
            },
        ));
        
        // Test brightness attack
        results.push(self.test_attack_with_recovery(
            "Brightness Attack (0.8)",
            AttackType::Brightness { ratio: 0.8 },
            RecoveryType::Brightness { ratio: 0.8 }
        ));
        
        // Test salt and pepper noise
        results.push(self.test_attack(
            "Salt & Pepper Noise (1%)",
            AttackType::SaltPepper { ratio: 0.01 },
        ));
        
        results.push(self.test_attack(
            "Salt & Pepper Noise (5%)",
            AttackType::SaltPepper { ratio: 0.05 },
        ));

        results.push(self.test_attack(
            "Salt & Pepper Noise (10%)",
            AttackType::SaltPepper { ratio: 0.10 },
        ));
        
        // Test rotation attack
        // results.push(self.test_attack(
        //     "Rotation Attack (15°)",
        //     AttackType::Rotation { angle: 15.0 },
        // ));
        
        // Test rotation with recovery
        results.push(self.test_attack_with_recovery(
            "Rotation Attack (45°) with Recovery",
            AttackType::Rotation { angle: 45.0 },
            RecoveryType::Rotation { angle: 45.0 },
        ));
        
        // Test shelter attack
        results.push(self.test_attack(
            "Shelter Attack (10%, 5 blocks)",
            AttackType::Shelter { ratio: 0.1, n: 5 },
        ));
        
        // Test JPEG compression
        results.push(self.test_attack(
            "JPEG Compression (Quality 50)",
            AttackType::JpegCompression { quality: 50 },
        ));

        results.push(self.test_attack(
            "JPEG Compression (Quality 60)",
            AttackType::JpegCompression { quality: 60 },
        ));
        results.push(self.test_attack(
            "JPEG Compression (Quality 70)",
            AttackType::JpegCompression { quality: 70 },
        ));
        
        results.push(self.test_attack(
            "JPEG Compression (Quality 80)",
            AttackType::JpegCompression { quality: 80 },
        ));
        
        // Test Gaussian blur
        results.push(self.test_attack(
            "Gaussian Blur (σ=1.0)",
            AttackType::GaussianBlur { sigma: 1.0 },
        ));
        
        // Test median filter
        results.push(self.test_attack(
            "Median Filter (3x3)",
            AttackType::MedianFilter { kernel_size: 3 },
        ));
        
        // Print summary
        println!("\n=== Test Summary ===");
        let total = results.len();
        let passed = results.iter().filter(|r| r.success).count();
        println!("Total tests: {}", total);
        println!("Passed: {}", passed);
        println!("Failed: {}", total - passed);
        println!("Success rate: {:.1}%", (passed as f32 / total as f32) * 100.0);
        
        println!("\nDetailed Results:");
        for result in &results {
            println!("  {} - {} (Similarity: {:.1}%)",
                if result.success { "✓" } else { "✗" },
                result.attack_name,
                result.similarity.unwrap_or(0.0) * 100.0
            );
        }
        
        results
    }
}

#[derive(Clone)]
pub enum RecoveryType {
    Crop { loc: (u32, u32, u32, u32), original_shape: (u32, u32) },
    Resize { original_shape: (u32, u32) },
    Rotation { angle: f32 },
    Brightness { ratio: f32 },
    AutoCrop,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub attack_name: String,
    pub success: bool,
    pub extracted: Option<String>,
    pub similarity: Option<f32>,
}

impl TestResult {
    pub fn new(attack_name: &str, success: bool, extracted: Option<String>, similarity: Option<f32>) -> Self {
        TestResult {
            attack_name: attack_name.to_string(),
            success,
            extracted,
            similarity,
        }
    }
}

fn calculate_similarity(original: &str, extracted: &str) -> f32 {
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