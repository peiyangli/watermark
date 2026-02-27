use image::{DynamicImage, GenericImageView, RgbImage, Rgb, imageops};
use std::cmp;

/// Recover from crop attack by padding the image back to original size
pub fn recover_crop(
    cropped_img: &DynamicImage,
    loc: (u32, u32, u32, u32),  // (x1, y1, x2, y2) - original crop location
    original_shape: (u32, u32),  // (width, height) of original image
) -> DynamicImage {
    let (x1, y1, x2, y2) = loc;
    let (orig_width, orig_height) = original_shape;
    
    // Create a white canvas of original size
    let mut recovered = RgbImage::new(orig_width, orig_height);
    for pixel in recovered.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }
    
    // Get the cropped image
    let cropped_rgb = cropped_img.to_rgb8();
    let (crop_width, crop_height) = cropped_rgb.dimensions();
    
    // Calculate the actual size that should be placed
    let place_width = cmp::min(crop_width, x2 - x1);
    let place_height = cmp::min(crop_height, y2 - y1);
    
    // Place the cropped image at the correct position
    for y in 0..place_height {
        for x in 0..place_width {
            if x1 + x < orig_width && y1 + y < orig_height {
                let pixel = cropped_rgb.get_pixel(x, y);
                recovered.put_pixel(x1 + x, y1 + y, *pixel);
            }
        }
    }
    
    DynamicImage::ImageRgb8(recovered)
}

/// Estimate crop parameters by template matching
pub fn estimate_crop_parameters(
    original_img: &DynamicImage,
    cropped_img: &DynamicImage,
    scale_range: (f32, f32),
    search_step: u32,
) -> Result<(u32, u32, u32, u32, f32), String> {
    let (orig_width, orig_height) = original_img.dimensions();
    let (crop_width, crop_height) = cropped_img.dimensions();
    
    let mut best_score = f32::INFINITY;
    let mut best_params = (0, 0, 0, 0, 1.0);
    
    // Try different scales
    let scale_min = scale_range.0;
    let scale_max = scale_range.1;
    let scale_steps = 10;
    
    for scale_idx in 0..=scale_steps {
        let scale = scale_min + (scale_max - scale_min) * (scale_idx as f32 / scale_steps as f32);
        
        // Resize cropped image according to scale
        let test_width = (crop_width as f32 / scale) as u32;
        let test_height = (crop_height as f32 / scale) as u32;
        
        if test_width > orig_width || test_height > orig_height {
            continue;
        }
        
        let test_img = if scale != 1.0 {
            cropped_img.resize_exact(test_width, test_height, imageops::FilterType::Lanczos3)
        } else {
            cropped_img.clone()
        };
        
        // Try different positions
        let step = search_step.max(1);
        for y in (0..=orig_height.saturating_sub(test_height)).step_by(step as usize) {
            for x in (0..=orig_width.saturating_sub(test_width)).step_by(step as usize) {
                let score = calculate_match_score(original_img, &test_img, x, y);
                
                if score < best_score {
                    best_score = score;
                    best_params = (x, y, x + test_width, y + test_height, scale);
                }
            }
        }
    }
    
    if best_score == f32::INFINITY {
        Err("Could not find matching position".to_string())
    } else {
        Ok(best_params)
    }
}

/// Calculate match score between original and template at given position
fn calculate_match_score(
    original: &DynamicImage,
    template: &DynamicImage,
    x_offset: u32,
    y_offset: u32,
) -> f32 {
    let orig_rgb = original.to_rgb8();
    let template_rgb = template.to_rgb8();
    let (template_width, template_height) = template_rgb.dimensions();
    
    let mut sum_squared_diff = 0.0f32;
    let mut count = 0;
    
    for y in 0..template_height {
        for x in 0..template_width {
            if x_offset + x < orig_rgb.width() && y_offset + y < orig_rgb.height() {
                let orig_pixel = orig_rgb.get_pixel(x_offset + x, y_offset + y);
                let template_pixel = template_rgb.get_pixel(x, y);
                
                for c in 0..3 {
                    let diff = orig_pixel[c] as f32 - template_pixel[c] as f32;
                    sum_squared_diff += diff * diff;
                }
                count += 1;
            }
        }
    }
    
    if count > 0 {
        sum_squared_diff / (count as f32)
    } else {
        f32::INFINITY
    }
}

/// Recover from resize attack by resizing back to original dimensions
pub fn recover_resize(
    resized_img: &DynamicImage,
    original_shape: (u32, u32),
) -> DynamicImage {
    let (orig_width, orig_height) = original_shape;
    resized_img.resize_exact(orig_width, orig_height, imageops::FilterType::Lanczos3)
}

/// Recover from rotation attack by counter-rotating
pub fn recover_rotation(
    rotated_img: &DynamicImage,
    angle: f32,
) -> DynamicImage {
    // Counter-rotate by negative angle
    crate::attacks::rotation_attack(rotated_img, -angle)
}

/// Recover from brightness attack by normalizing brightness
pub fn recover_brightness(
    brightness_img: &DynamicImage,
    brightness_factor: f32,
) -> DynamicImage {
    // Counter-adjust brightness by inverse factor
    let recovery_factor = if brightness_factor != 0.0 { 1.0 / brightness_factor } else { 1.0 };
    crate::attacks::brightness_attack(brightness_img, recovery_factor)
}

/// Recover from occlusion attack using inpainting-like technique
pub fn recover_occlusion(
    occluded_img: &DynamicImage,
    _block_count: usize,
    _block_size: f32,
) -> DynamicImage {
    // Simple recovery: detect white blocks and fill with neighboring pixels
    // This is a simplified approach - in practice, more sophisticated inpainting would be used
    
    let mut recovered = occluded_img.to_rgb8();
    let (width, height) = recovered.dimensions();
    
    // Detect and fill white blocks (simple heuristic)
    for y in 1..(height-1) {
        for x in 1..(width-1) {
            let pixel = recovered.get_pixel(x, y);
            
            // If pixel is pure white (likely occlusion)
            if pixel[0] == 255 && pixel[1] == 255 && pixel[2] == 255 {
                // Check if surrounded by non-white pixels
                let mut non_white_neighbors = Vec::new();
                
                for dy in -1i32..=1i32 {
                    for dx in -1i32..=1i32 {
                        if dx == 0 && dy == 0 { continue; }
                        
                        let nx = (x as i32 + dx) as u32;
                        let ny = (y as i32 + dy) as u32;
                        
                        if nx < width && ny < height {
                            let neighbor = recovered.get_pixel(nx, ny);
                            // If neighbor is not pure white
                            if !(neighbor[0] == 255 && neighbor[1] == 255 && neighbor[2] == 255) {
                                non_white_neighbors.push(*neighbor);
                            }
                        }
                    }
                }
                
                // If we have non-white neighbors, replace with average
                if !non_white_neighbors.is_empty() {
                    let avg_r = non_white_neighbors.iter().map(|p| p[0] as u32).sum::<u32>() / non_white_neighbors.len() as u32;
                    let avg_g = non_white_neighbors.iter().map(|p| p[1] as u32).sum::<u32>() / non_white_neighbors.len() as u32;
                    let avg_b = non_white_neighbors.iter().map(|p| p[2] as u32).sum::<u32>() / non_white_neighbors.len() as u32;
                    
                    recovered.put_pixel(x, y, Rgb([avg_r as u8, avg_g as u8, avg_b as u8]));
                }
            }
        }
    }
    
    DynamicImage::ImageRgb8(recovered)
}

/// Auto-detect and recover from crop attack
pub fn auto_recover_crop(
    original_img: &DynamicImage,
    attacked_img: &DynamicImage,
) -> Result<DynamicImage, String> {
    // Estimate crop parameters
    let (x1, y1, x2, y2, _scale) = estimate_crop_parameters(
        original_img,
        attacked_img,
        (0.5, 2.0),
        10,
    )?;
    
    // Recover from crop
    let original_shape = original_img.dimensions();
    let recovered = recover_crop(attacked_img, (x1, y1, x2, y2), original_shape);
    
    Ok(recovered)
}