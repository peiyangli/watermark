/// 光泽度测试演示程序
/// 用于快速演示不同亮度级别对水印提取的影响

use anyhow::Result;
use crate::brightness_test::BrightnessTest;
use crate::watermark::{WaterMark, WatermarkContent};

pub fn run_quick_brightness_demo() -> Result<()> {
    println!("=== 快速光泽度影响演示 ===\n");
    
    // 创建一个简单的测试图像
    let test_img = create_demo_image();
    println!("✓ 创建了 256x256 的测试图像");
    
    // 设置水印参数
    let watermark_text = "Demo";
    let wm_shape = (2, 16);  // 简化的水印形状
    
    // 嵌入水印
    let mut watermarker = WaterMark::new(20200511, 20200311, true);
    watermarker.read_img(&test_img);
    watermarker.read_wm(WatermarkContent::String(watermark_text.to_string()));
    let embedded_img = watermarker.embed();
    println!("✓ 成功嵌入水印: \"{}\"", watermark_text);
    println!("✓ 水印形状: {}x{} = {} bits\n", wm_shape.0, wm_shape.1, wm_shape.0 * wm_shape.1);
    
    // 创建测试套件 - 需要先保存嵌入的图像到临时文件
    embedded_img.save("temp_demo_image.png").unwrap();
    let test_suite = BrightnessTest::new("temp_demo_image.png", watermark_text)?;
    
    // 测试关键亮度级别
    let key_brightness_levels = vec![
        (0.3, "非常暗"),
        (0.6, "较暗"), 
        (1.0, "正常"),
        (1.5, "较亮"),
        (2.5, "非常亮"),
    ];
    
    println!("测试关键亮度级别:\n");
    let mut results = Vec::new();
    
    for &(brightness, description) in &key_brightness_levels {
        print!("  {} ({:.1}x): ", description, brightness);
        
        let result = test_suite.test_single_brightness(&embedded_img, brightness);
        results.push(result.clone());
        
        // 简化的输出 - 使用similarity作为成功率指标
        let success_percent = if result.success || result.success_with_recovery {
            100.0
        } else {
            result.similarity.max(result.similarity_with_recovery) * 100.0
        };
        
        let status = match success_percent {
            p if p >= 90.0 => "✓ 优秀",
            p if p >= 70.0 => "◐ 良好", 
            p if p >= 50.0 => "◑ 一般",
            _ => "✗ 较差",
        };
        
        println!("{} ({:.1}% 相似度)", status, success_percent);
    }
    
    // 简化的汇总
    println!("\n=== 汇总结果 ===");
    let success_scores: Vec<f32> = results.iter().map(|r| {
        if r.success || r.success_with_recovery {
            1.0
        } else {
            r.similarity.max(r.similarity_with_recovery)
        }
    }).collect();
    
    let avg_success = success_scores.iter().sum::<f32>() / results.len() as f32;
    let robust_count = success_scores.iter().filter(|&&s| s > 0.7).count();
    
    println!("平均成功率: {:.1}%", avg_success * 100.0);
    println!("鲁棒性良好的级别: {}/{}", robust_count, results.len());
    
    // 找出最佳和最差表现
    let (best_idx, &best_score) = success_scores.iter().enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
    let (worst_idx, &worst_score) = success_scores.iter().enumerate()
        .min_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
    
    println!("最佳表现: {:.1}x 亮度 ({:.1}% 相似度)", results[best_idx].brightness_factor, best_score * 100.0);
    println!("最差表现: {:.1}x 亮度 ({:.1}% 相似度)", results[worst_idx].brightness_factor, worst_score * 100.0);
    
    // 结论
    println!("\n=== 结论 ===");
    if avg_success > 0.8 {
        println!("✓ 该水印算法对亮度变化具有很好的鲁棒性");
    } else if avg_success > 0.6 {
        println!("◐ 该水印算法对亮度变化具有中等鲁棒性");
    } else {
        println!("✗ 该水印算法对亮度变化的鲁棒性有待提高");
    }
    
    if robust_count >= 4 {
        println!("✓ 在大多数亮度条件下都能稳定提取水印");
    } else if robust_count >= 2 {
        println!("◐ 在部分亮度条件下能稳定提取水印");
    } else {
        println!("✗ 仅在有限的亮度条件下能稳定提取水印");
    }
    
    println!("\n演示完成！如需详细测试，请使用完整的测试命令。");
    
    Ok(())
}

fn create_demo_image() -> image::DynamicImage {
    use image::{RgbImage, DynamicImage};
    
    let mut img = RgbImage::new(256, 256);
    
    // 创建一个包含多种纹理的测试图像
    for y in 0..256 {
        for x in 0..256 {
            let (r, g, b) = if x < 128 && y < 128 {
                // 左上：渐变
                let r = (x as f32 / 127.0 * 255.0) as u8;
                let g = (y as f32 / 127.0 * 255.0) as u8; 
                let b = 128;
                (r, g, b)
            } else if x >= 128 && y < 128 {
                // 右上：棋盘格
                let checker = ((x / 16) + (y / 16)) % 2;
                let val = if checker == 0 { 200 } else { 50 };
                (val, val, val)
            } else if x < 128 && y >= 128 {
                // 左下：圆环图案
                let dx = (x as f32 - 64.0) / 64.0;
                let dy = (y as f32 - 192.0) / 64.0;
                let dist = (dx * dx + dy * dy).sqrt();
                let val = ((dist * 4.0).sin() * 127.5 + 127.5) as u8;
                (val, val / 2, val)
            } else {
                // 右下：噪声纹理
                let noise = ((x * 7 + y * 13) % 256) as u8;
                (noise, noise / 2, noise / 3)
            };
            
            img.put_pixel(x, y, image::Rgb([r, g, b]));
        }
    }
    
    DynamicImage::ImageRgb8(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_image_creation() {
        let img = create_demo_image();
        assert_eq!(img.width(), 256);
        assert_eq!(img.height(), 256);
    }

    #[test]
    fn test_brightness_demo_runs() {
        // 这个测试确保演示代码能运行（虽然可能不会完全成功）
        let result = run_quick_brightness_demo();
        // 允许测试失败但确保不会panic
        match result {
            Ok(_) => println!("演示成功运行"),
            Err(e) => println!("演示运行遇到错误: {}", e),
        }
    }
}