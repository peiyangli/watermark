use image::{DynamicImage, GrayImage};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use anyhow::Result;

use crate::bwm_core::WaterMarkCore;
use crate::utils::{image_to_array, array_to_image, string_to_bits, bits_to_string};

pub struct WaterMark {
    pub bwm_core: WaterMarkCore,
    pub password_wm: u64,
    pub wm_bit: Vec<bool>,
    pub wm_size: usize,
}

impl WaterMark {
    pub fn new(password_wm: u64, password_img: u64, fast_mode: bool) -> Self {
        let bwm_core = WaterMarkCore::new(password_img, fast_mode);
        
        WaterMark {
            bwm_core,
            password_wm,
            wm_bit: Vec::new(),
            wm_size: 0,
        }
    }
    
    pub fn read_img_from_file(&mut self, filename: &str) -> Result<DynamicImage> {
        let img = image::open(filename)?;
        self.read_img(&img);
        Ok(img)
    }
    
    pub fn read_img(&mut self, img: &DynamicImage) {
        let (img_array, alpha) = image_to_array(img);
        self.bwm_core.read_img_arr(img_array, alpha);
    }
    
    pub fn read_wm(&mut self, wm_content: WatermarkContent) {
        match wm_content {
            WatermarkContent::Image(img) => {
                // Convert grayscale image to bits
                let mut bits = Vec::new();
                for pixel in img.pixels() {
                    bits.push(pixel[0] > 128);
                }
                self.wm_bit = bits;
            },
            WatermarkContent::String(s) => {
                self.wm_bit = string_to_bits(&s);
            },
            WatermarkContent::Bits(bits) => {
                self.wm_bit = bits;
            }
        }
        
        self.wm_size = self.wm_bit.len();
        
        // Shuffle watermark bits
        let mut rng = ChaCha8Rng::seed_from_u64(self.password_wm);
        let mut indices: Vec<usize> = (0..self.wm_size).collect();
        for i in (1..self.wm_size).rev() {
            let j = rng.gen_range(0..=i);
            indices.swap(i, j);
        }
        
        let mut shuffled_bits = vec![false; self.wm_size];
        for i in 0..self.wm_size {
            shuffled_bits[i] = self.wm_bit[indices[i]];
        }
        
        self.bwm_core.read_wm(shuffled_bits);
    }
    
    pub fn get_capacity(&self) -> usize {
        self.bwm_core.get_capacity()
    }
    
    pub fn can_embed_watermark(&self) -> bool {
        self.bwm_core.can_embed()
    }
    
    pub fn validate_capacity(&self) -> Result<()> {
        if !self.can_embed_watermark() {
            let capacity = self.get_capacity();
            let max_chars = capacity / 8;
            let suggested_size = Self::suggest_minimum_image_size(self.wm_size);
            
            return Err(anyhow::anyhow!(
                "Watermark size {} exceeds image capacity {}. \
                 Current image: {}x{} (capacity: {} bits, ~{} chars). \
                 Solutions: 1) Use image ≥{}x{}, 2) Shorten watermark to ≤{} chars, 3) Compress content",
                self.wm_size, capacity,
                self.bwm_core.img_shape.0, self.bwm_core.img_shape.1,
                capacity, max_chars,
                suggested_size.0, suggested_size.1, max_chars
            ));
        }
        Ok(())
    }
    
    pub fn auto_truncate_watermark(&mut self, _max_length: Option<usize>) -> String {
        let capacity = self.get_capacity();
        
        if self.wm_size > capacity {
            // Find the original string before bit conversion
            // This is a simplified approach - in practice you'd want to track original content
            let truncated_bits = self.wm_bit[..capacity.min(self.wm_bit.len())].to_vec();
            self.wm_bit = truncated_bits;
            self.wm_size = self.wm_bit.len();
            self.bwm_core.read_wm(self.wm_bit.clone());
            
            format!("Watermark truncated to {} bits (capacity: {})", self.wm_size, capacity)
        } else {
            "No truncation needed".to_string()
        }
    }
    
    pub fn suggest_minimum_image_size(watermark_bits: usize) -> (u32, u32) {
        // Calculate minimum image size needed for given watermark
        // Each block is 4x4, after DWT we have ca_shape = (height/2, width/2)
        // Number of blocks = (ca_height/4) * (ca_width/4) = (height/8) * (width/8)
        // So we need: (height/8) * (width/8) >= watermark_bits
        // For square image: (size/8)^2 >= watermark_bits
        // size >= 8 * sqrt(watermark_bits)
        
        let min_size_f = 8.0 * (watermark_bits as f64).sqrt();
        let min_size = (min_size_f.ceil() as u32).max(64); // Minimum 64x64
        
        // Round up to multiple of 8 for better performance
        let rounded_size = ((min_size + 7) / 8) * 8;
        
        (rounded_size, rounded_size)
    }
    
    pub fn embed(&mut self) -> DynamicImage {
        // Validate capacity before embedding
        if let Err(e) = self.validate_capacity() {
            eprintln!("Warning: {}", e);
            eprintln!("Attempting automatic watermark truncation...");
            let truncation_result = self.auto_truncate_watermark(None);
            eprintln!("{}", truncation_result);
        }
        
        let embed_img_array = self.bwm_core.embed();
        array_to_image(&embed_img_array, self.bwm_core.alpha.as_ref())
    }
    
    pub fn embed_to_file(&mut self, filename: &str) -> Result<()> {
        let img = self.embed();
        img.save(filename)?;
        Ok(())
    }
    
    fn extract_decrypt(&self, wm_avg: Vec<f32>) -> Vec<f32> {
        let mut wm_decrypted = vec![0.0; self.wm_size];
        
        // Generate the same shuffle indices
        let mut rng = ChaCha8Rng::seed_from_u64(self.password_wm);
        let mut indices: Vec<usize> = (0..self.wm_size).collect();
        for i in (1..self.wm_size).rev() {
            let j = rng.gen_range(0..=i);
            indices.swap(i, j);
        }
        
        // Unshuffle
        for i in 0..self.wm_size {
            wm_decrypted[indices[i]] = wm_avg[i];
        }
        
        wm_decrypted
    }
    
    fn extract_decrypt_bits(&self, wm_bits: Vec<bool>) -> Vec<bool> {
        let mut wm_decrypted = vec![false; self.wm_size];
        
        // Generate the same shuffle indices
        let mut rng = ChaCha8Rng::seed_from_u64(self.password_wm);
        let mut indices: Vec<usize> = (0..self.wm_size).collect();
        for i in (1..self.wm_size).rev() {
            let j = rng.gen_range(0..=i);
            indices.swap(i, j);
        }
        
        // Unshuffle
        for i in 0..self.wm_size {
            wm_decrypted[indices[i]] = wm_bits[i];
        }
        
        wm_decrypted
    }
    
    pub fn extract_from_file(&mut self, filename: &str, wm_shape: (usize, usize), mode: ExtractMode) -> Result<ExtractedWatermark> {
        let img = image::open(filename)?;
        Ok(self.extract(&img, wm_shape, mode))
    }
    
    pub fn extract(&mut self, img: &DynamicImage, wm_shape: (usize, usize), mode: ExtractMode) -> ExtractedWatermark {
        let (img_array, alpha) = image_to_array(img);
        self.wm_size = wm_shape.0 * wm_shape.1;
        
        match mode {
            ExtractMode::Image => {
                let wm_avg = self.bwm_core.extract(img_array, alpha, wm_shape);
                let wm = self.extract_decrypt(wm_avg);
                
                // Convert to grayscale image
                let mut img = GrayImage::new(wm_shape.1 as u32, wm_shape.0 as u32);
                for (idx, pixel) in img.pixels_mut().enumerate() {
                    let val = (wm[idx] * 255.0).max(0.0).min(255.0) as u8;
                    *pixel = image::Luma([val]);
                }
                
                ExtractedWatermark::Image(DynamicImage::ImageLuma8(img))
            },
            ExtractMode::String | ExtractMode::Bits => {
                let wm_bits = self.bwm_core.extract_with_kmeans(img_array, alpha, wm_shape);
                let wm = self.extract_decrypt_bits(wm_bits);
                
                if matches!(mode, ExtractMode::String) {
                    ExtractedWatermark::String(bits_to_string(&wm))
                } else {
                    ExtractedWatermark::Bits(wm)
                }
            }
        }
    }
}

pub enum WatermarkContent {
    Image(GrayImage),
    String(String),
    Bits(Vec<bool>),
}

pub enum ExtractMode {
    Image,
    String,
    Bits,
}

pub enum ExtractedWatermark {
    Image(DynamicImage),
    String(String),
    Bits(Vec<bool>),
}