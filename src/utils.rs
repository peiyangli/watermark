use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};
use ndarray::{Array2, Array3};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

pub fn rgb_to_yuv(rgb: &Array3<f32>) -> Array3<f32> {
    let shape = rgb.shape();
    let mut yuv = Array3::zeros((shape[0], shape[1], shape[2]));
    
    for i in 0..shape[0] {
        for j in 0..shape[1] {
            let r = rgb[[i, j, 2]];
            let g = rgb[[i, j, 1]];
            let b = rgb[[i, j, 0]];
            
            yuv[[i, j, 0]] = 0.299 * r + 0.587 * g + 0.114 * b;
            yuv[[i, j, 1]] = -0.14713 * r - 0.28886 * g + 0.436 * b + 128.0;
            yuv[[i, j, 2]] = 0.615 * r - 0.51499 * g - 0.10001 * b + 128.0;
        }
    }
    
    yuv
}

pub fn yuv_to_rgb(yuv: &Array3<f32>) -> Array3<f32> {
    let shape = yuv.shape();
    let mut rgb = Array3::zeros((shape[0], shape[1], shape[2]));
    
    for i in 0..shape[0] {
        for j in 0..shape[1] {
            let y = yuv[[i, j, 0]];
            let u = yuv[[i, j, 1]] - 128.0;
            let v = yuv[[i, j, 2]] - 128.0;
            
            let r = y + 1.13983 * v;
            let g = y - 0.39465 * u - 0.58060 * v;
            let b = y + 2.03211 * u;
            
            rgb[[i, j, 2]] = r.max(0.0).min(255.0);
            rgb[[i, j, 1]] = g.max(0.0).min(255.0);
            rgb[[i, j, 0]] = b.max(0.0).min(255.0);
        }
    }
    
    rgb
}

pub fn image_to_array(img: &DynamicImage) -> (Array3<f32>, Option<Array2<u8>>) {
    match img {
        DynamicImage::ImageRgb8(rgb_img) => {
            let (width, height) = rgb_img.dimensions();
            let mut arr = Array3::zeros((height as usize, width as usize, 3));
            
            for y in 0..height {
                for x in 0..width {
                    let pixel = rgb_img.get_pixel(x, y);
                    arr[[y as usize, x as usize, 0]] = pixel[2] as f32; // B
                    arr[[y as usize, x as usize, 1]] = pixel[1] as f32; // G
                    arr[[y as usize, x as usize, 2]] = pixel[0] as f32; // R
                }
            }
            (arr, None)
        },
        DynamicImage::ImageRgba8(rgba_img) => {
            let (width, height) = rgba_img.dimensions();
            let mut arr = Array3::zeros((height as usize, width as usize, 3));
            let mut alpha = Array2::zeros((height as usize, width as usize));
            
            for y in 0..height {
                for x in 0..width {
                    let pixel = rgba_img.get_pixel(x, y);
                    arr[[y as usize, x as usize, 0]] = pixel[2] as f32; // B
                    arr[[y as usize, x as usize, 1]] = pixel[1] as f32; // G
                    arr[[y as usize, x as usize, 2]] = pixel[0] as f32; // R
                    alpha[[y as usize, x as usize]] = pixel[3];
                }
            }
            
            if alpha.iter().any(|&a| a < 255) {
                (arr, Some(alpha))
            } else {
                (arr, None)
            }
        },
        _ => {
            let rgb_img = img.to_rgb8();
            let (width, height) = rgb_img.dimensions();
            let mut arr = Array3::zeros((height as usize, width as usize, 3));
            
            for y in 0..height {
                for x in 0..width {
                    let pixel = rgb_img.get_pixel(x, y);
                    arr[[y as usize, x as usize, 0]] = pixel[2] as f32; // B
                    arr[[y as usize, x as usize, 1]] = pixel[1] as f32; // G
                    arr[[y as usize, x as usize, 2]] = pixel[0] as f32; // R
                }
            }
            (arr, None)
        }
    }
}

pub fn array_to_image(arr: &Array3<f32>, alpha: Option<&Array2<u8>>) -> DynamicImage {
    let shape = arr.shape();
    let height = shape[0] as u32;
    let width = shape[1] as u32;
    
    if let Some(alpha_channel) = alpha {
        let mut img = RgbaImage::new(width, height);
        
        for y in 0..height {
            for x in 0..width {
                let b = arr[[y as usize, x as usize, 0]].max(0.0).min(255.0) as u8;
                let g = arr[[y as usize, x as usize, 1]].max(0.0).min(255.0) as u8;
                let r = arr[[y as usize, x as usize, 2]].max(0.0).min(255.0) as u8;
                let a = alpha_channel[[y as usize, x as usize]];
                img.put_pixel(x, y, Rgba([r, g, b, a]));
            }
        }
        DynamicImage::ImageRgba8(img)
    } else {
        let mut img = RgbImage::new(width, height);
        
        for y in 0..height {
            for x in 0..width {
                let b = arr[[y as usize, x as usize, 0]].max(0.0).min(255.0) as u8;
                let g = arr[[y as usize, x as usize, 1]].max(0.0).min(255.0) as u8;
                let r = arr[[y as usize, x as usize, 2]].max(0.0).min(255.0) as u8;
                img.put_pixel(x, y, Rgb([r, g, b]));
            }
        }
        DynamicImage::ImageRgb8(img)
    }
}

pub fn random_shuffle_strategy(seed: u64, size: usize, block_size: usize) -> Vec<Vec<usize>> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut result = Vec::with_capacity(size);
    
    for _ in 0..size {
        let mut indices: Vec<usize> = (0..block_size).collect();
        for i in (1..block_size).rev() {
            let j = rng.gen_range(0..=i);
            indices.swap(i, j);
        }
        result.push(indices);
    }
    
    result
}

pub fn add_border_if_needed(arr: &Array3<f32>) -> Array3<f32> {
    let shape = arr.shape();
    let height = shape[0];
    let width = shape[1];
    
    let new_height = if height % 2 == 0 { height } else { height + 1 };
    let new_width = if width % 2 == 0 { width } else { width + 1 };
    
    if new_height == height && new_width == width {
        return arr.clone();
    }
    
    let mut new_arr = Array3::zeros((new_height, new_width, 3));
    
    for i in 0..height {
        for j in 0..width {
            for k in 0..3 {
                new_arr[[i, j, k]] = arr[[i, j, k]];
            }
        }
    }
    
    new_arr
}

pub fn string_to_bits(s: &str) -> Vec<bool> {
    let bytes = s.as_bytes();
    let mut bits = Vec::new();
    
    for byte in bytes {
        for i in (0..8).rev() {
            bits.push((byte >> i) & 1 == 1);
        }
    }
    
    bits
}

pub fn bits_to_string(bits: &[bool]) -> String {
    let mut bytes = Vec::new();
    
    for chunk in bits.chunks(8) {
        if chunk.len() == 8 {
            let mut byte = 0u8;
            for (i, &bit) in chunk.iter().enumerate() {
                if bit {
                    byte |= 1 << (7 - i);
                }
            }
            bytes.push(byte);
        }
    }
    
    String::from_utf8_lossy(&bytes).to_string()
}

pub fn one_dim_kmeans(inputs: &[f32]) -> Vec<bool> {
    let mut threshold = 0.0;
    let e_tol = 1e-6;
    let mut center = [inputs.iter().cloned().fold(f32::INFINITY, f32::min),
                     inputs.iter().cloned().fold(f32::NEG_INFINITY, f32::max)];
    
    for _ in 0..300 {
        threshold = (center[0] + center[1]) / 2.0;
        let mut class0 = Vec::new();
        let mut class1 = Vec::new();
        
        for &val in inputs {
            if val > threshold {
                class1.push(val);
            } else {
                class0.push(val);
            }
        }
        
        let new_center0 = if class0.is_empty() {
            center[0]
        } else {
            class0.iter().sum::<f32>() / class0.len() as f32
        };
        
        let new_center1 = if class1.is_empty() {
            center[1]
        } else {
            class1.iter().sum::<f32>() / class1.len() as f32
        };
        
        if ((new_center0 + new_center1) / 2.0 - threshold).abs() < e_tol {
            break;
        }
        
        center[0] = new_center0;
        center[1] = new_center1;
    }
    
    inputs.iter().map(|&val| val > threshold).collect()
}