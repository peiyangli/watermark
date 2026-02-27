use image::{DynamicImage, GenericImageView, Rgb, RgbImage, imageops};
use rand::Rng;
use ndarray::Array3;
use crate::utils::{image_to_array, array_to_image};

/// Crop and scale attack
pub fn crop_scale_attack(
    img: &DynamicImage,
    loc: (u32, u32, u32, u32),  // (x1, y1, x2, y2)
    scale: Option<f32>,
) -> DynamicImage {
    let (x1, y1, x2, y2) = loc;
    
    // Crop the image
    let cropped = img.crop_imm(x1, y1, x2 - x1, y2 - y1);
    
    // Scale if requested
    if let Some(scale_factor) = scale {
        if scale_factor != 1.0 {
            let (w, h) = cropped.dimensions();
            let new_w = (w as f32 * scale_factor) as u32;
            let new_h = (h as f32 * scale_factor) as u32;
            cropped.resize(new_w, new_h, imageops::FilterType::Lanczos3)
        } else {
            cropped
        }
    } else {
        cropped
    }
}

/// Resize attack
pub fn resize_attack(img: &DynamicImage, new_width: u32, new_height: u32) -> DynamicImage {
    img.resize_exact(new_width, new_height, imageops::FilterType::Lanczos3)
}

/// Brightness attack (adjust brightness)
pub fn brightness_attack(img: &DynamicImage, ratio: f32) -> DynamicImage {
    let (img_array, alpha) = image_to_array(img);
    let shape = img_array.shape();
    let mut adjusted = Array3::zeros((shape[0], shape[1], shape[2]));
    
    for i in 0..shape[0] {
        for j in 0..shape[1] {
            for k in 0..shape[2] {
                let val = img_array[[i, j, k]] * ratio;
                adjusted[[i, j, k]] = val.min(255.0).max(0.0);
            }
        }
    }
    
    array_to_image(&adjusted, alpha.as_ref())
}

/// Salt and pepper noise attack
pub fn salt_pepper_attack(img: &DynamicImage, ratio: f32) -> DynamicImage {
    let mut rng = rand::thread_rng();
    let rgb_img = img.to_rgb8();
    let (width, height) = rgb_img.dimensions();
    let mut output = rgb_img.clone();
    
    for y in 0..height {
        for x in 0..width {
            if rng.gen::<f32>() < ratio {
                // Salt (white) or pepper (black) randomly
                let val = if rng.gen::<f32>() < 0.5 { 255 } else { 0 };
                output.put_pixel(x, y, Rgb([val, val, val]));
            }
        }
    }
    
    DynamicImage::ImageRgb8(output)
}

/// Rotation attack
pub fn rotation_attack(img: &DynamicImage, angle: f32) -> DynamicImage {
    // Convert angle to radians
    let radians = angle * std::f32::consts::PI / 180.0;
    let (width, height) = img.dimensions();
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    
    let rgb_img = img.to_rgb8();
    let mut output = RgbImage::new(width, height);
    
    // Fill with white background
    for pixel in output.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }
    
    // Rotation matrix
    let cos_a = radians.cos();
    let sin_a = radians.sin();
    
    for y in 0..height {
        for x in 0..width {
            // Translate to center
            let tx = x as f32 - cx;
            let ty = y as f32 - cy;
            
            // Apply inverse rotation to find source pixel
            let src_x = (tx * cos_a + ty * sin_a + cx) as i32;
            let src_y = (-tx * sin_a + ty * cos_a + cy) as i32;
            
            // Check bounds and copy pixel
            if src_x >= 0 && src_x < width as i32 && src_y >= 0 && src_y < height as i32 {
                let pixel = rgb_img.get_pixel(src_x as u32, src_y as u32);
                output.put_pixel(x, y, *pixel);
            }
        }
    }
    
    DynamicImage::ImageRgb8(output)
}

/// Shelter/occlusion attack (add white blocks)
pub fn shelter_attack(img: &DynamicImage, ratio: f32, n: usize) -> DynamicImage {
    let mut rng = rand::thread_rng();
    let mut output = img.to_rgb8();
    let (width, height) = output.dimensions();
    
    for _ in 0..n {
        // Random position (ensuring block doesn't overflow)
        let start_x = rng.gen::<f32>() * (1.0 - ratio) * width as f32;
        let start_y = rng.gen::<f32>() * (1.0 - ratio) * height as f32;
        let end_x = start_x + ratio * width as f32;
        let end_y = start_y + ratio * height as f32;
        
        // Draw white rectangle
        for y in start_y as u32..end_y.min(height as f32) as u32 {
            for x in start_x as u32..end_x.min(width as f32) as u32 {
                output.put_pixel(x, y, Rgb([255, 255, 255]));
            }
        }
    }
    
    DynamicImage::ImageRgb8(output)
}

/// JPEG compression attack
pub fn jpeg_compression_attack(img: &DynamicImage, quality: u8) -> DynamicImage {
    use std::io::Cursor;
    
    // Encode as JPEG with specified quality
    let mut buffer = Vec::new();
    let mut cursor = Cursor::new(&mut buffer);
    
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, quality);
    img.write_with_encoder(encoder).unwrap();
    
    // Decode back
    image::load_from_memory(&buffer).unwrap()
}

/// Gaussian blur attack
pub fn gaussian_blur_attack(img: &DynamicImage, sigma: f32) -> DynamicImage {
    img.blur(sigma)
}

/// Median filter attack
pub fn median_filter_attack(img: &DynamicImage, kernel_size: u32) -> DynamicImage {
    let rgb_img = img.to_rgb8();
    let (width, height) = rgb_img.dimensions();
    let mut output = RgbImage::new(width, height);
    let half_kernel = kernel_size / 2;
    
    for y in 0..height {
        for x in 0..width {
            let mut r_values = Vec::new();
            let mut g_values = Vec::new();
            let mut b_values = Vec::new();
            
            // Collect neighboring pixels
            for dy in 0..kernel_size {
                for dx in 0..kernel_size {
                    let nx = (x as i32 + dx as i32 - half_kernel as i32).max(0).min(width as i32 - 1) as u32;
                    let ny = (y as i32 + dy as i32 - half_kernel as i32).max(0).min(height as i32 - 1) as u32;
                    
                    let pixel = rgb_img.get_pixel(nx, ny);
                    r_values.push(pixel[0]);
                    g_values.push(pixel[1]);
                    b_values.push(pixel[2]);
                }
            }
            
            // Sort and take median
            r_values.sort();
            g_values.sort();
            b_values.sort();
            let mid = r_values.len() / 2;
            
            output.put_pixel(x, y, Rgb([r_values[mid], g_values[mid], b_values[mid]]));
        }
    }
    
    DynamicImage::ImageRgb8(output)
}

/// Combined attack: Apply multiple attacks sequentially
pub fn combined_attack(
    img: &DynamicImage,
    attacks: Vec<AttackType>,
) -> DynamicImage {
    let mut result = img.clone();
    
    for attack in attacks {
        result = match attack {
            AttackType::Crop { loc, scale } => crop_scale_attack(&result, loc, scale),
            AttackType::Resize { width, height } => resize_attack(&result, width, height),
            AttackType::Brightness { ratio } => brightness_attack(&result, ratio),
            AttackType::SaltPepper { ratio } => salt_pepper_attack(&result, ratio),
            AttackType::Rotation { angle } => rotation_attack(&result, angle),
            AttackType::Shelter { ratio, n } => shelter_attack(&result, ratio, n),
            AttackType::JpegCompression { quality } => jpeg_compression_attack(&result, quality),
            AttackType::GaussianBlur { sigma } => gaussian_blur_attack(&result, sigma),
            AttackType::MedianFilter { kernel_size } => median_filter_attack(&result, kernel_size),
        };
    }
    
    result
}

#[derive(Clone)]
pub enum AttackType {
    Crop { loc: (u32, u32, u32, u32), scale: Option<f32> },
    Resize { width: u32, height: u32 },
    Brightness { ratio: f32 },
    SaltPepper { ratio: f32 },
    Rotation { angle: f32 },
    Shelter { ratio: f32, n: usize },
    JpegCompression { quality: u8 },
    GaussianBlur { sigma: f32 },
    MedianFilter { kernel_size: u32 },
}