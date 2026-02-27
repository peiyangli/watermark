use clap::{Parser, Subcommand};
use image::{DynamicImage, GrayImage, GenericImageView};
use watermark::{WaterMark, watermark::{WatermarkContent, ExtractMode, ExtractedWatermark}};
use watermark::{attacks, attack_test, crop_test, resize_test, brightness_test, brightness_demo, occlusion_test};
use anyhow::Result;

#[derive(Parser)]
#[clap(name = "watermark")]
#[clap(about = "Blind watermark tool for embedding and extracting watermarks", long_about = None)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Embed a watermark into an image
    Embed {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Output image file
        #[clap(short, long)]
        output: String,
        
        /// Watermark content (image file, string, or bit array)
        #[clap(short, long)]
        watermark: String,
        
        /// Watermark type: img, str, or bit
        #[clap(short = 't', long, default_value = "str")]
        wm_type: String,
        
        /// Password for watermark encryption
        #[clap(long, default_value = "1")]
        password_wm: u64,
        
        /// Password for image processing
        #[clap(long, default_value = "1")]
        password_img: u64,
        
        /// Use fast mode (less robust but faster)
        #[clap(long)]
        fast: bool,
    },
    
    /// Extract a watermark from an image
    Extract {
        /// Input image file with watermark
        #[clap(short, long)]
        input: String,
        
        /// Output watermark file (for image watermarks)
        #[clap(short, long)]
        output: Option<String>,
        
        /// Watermark shape (e.g., "64,64" for image or total bits for string)
        #[clap(short, long)]
        shape: String,
        
        /// Extract mode: img, str, or bit
        #[clap(short = 't', long, default_value = "str")]
        extract_type: String,
        
        /// Password for watermark decryption
        #[clap(long, default_value = "1")]
        password_wm: u64,
        
        /// Password for image processing
        #[clap(long, default_value = "1")]
        password_img: u64,
        
        /// Use fast mode
        #[clap(long)]
        fast: bool,
    },
    
    /// Run example demonstrations
    Example {
        /// Example type: string, image, or bits
        #[clap(default_value = "string")]
        example_type: String,
    },
    
    /// Test watermark robustness against various attacks
    TestAttacks {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Watermark text to embed
        #[clap(short, long, default_value = "Test Watermark")]
        watermark: String,
        
        /// Save attack test images to directory
        #[clap(short, long)]
        output_dir: Option<String>,
    },
    
    /// Apply specific attack to an image
    Attack {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Output image file
        #[clap(short, long)]
        output: String,
        
        /// Attack type: crop, resize, brightness, salt-pepper, rotation, shelter, jpeg, blur, median
        #[clap(short, long)]
        attack_type: String,
        
        /// Attack parameters (format depends on attack type)
        #[clap(short, long)]
        params: Option<String>,
    },
    
    /// Test cropping attack parameters
    TestCrop {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Watermark text to embed
        #[clap(short, long, default_value = "Test Watermark")]
        watermark: String,
        
        /// Test type: comprehensive, ratios
        #[clap(short, long, default_value = "ratios")]
        test_type: String,
        
        /// Save results to CSV file
        #[clap(long)]
        save_csv: Option<String>,
    },
    
    /// Test resize/scaling attack parameters
    TestResize {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Watermark text to embed
        #[clap(short, long, default_value = "Test Watermark")]
        watermark: String,
        
        /// Test type: comprehensive, scales
        #[clap(short, long, default_value = "scales")]
        test_type: String,
        
        /// Save results to CSV file
        #[clap(long)]
        save_csv: Option<String>,
    },
    
    /// Test brightness/luminance robustness
    TestBrightness {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Watermark text to embed
        #[clap(short, long, default_value = "BlindWaterMark")]
        watermark: String,
        
        /// Watermark shape (height,width)
        #[clap(short, long, default_value = "4,16")]
        shape: String,
        
        /// Save results to CSV file
        #[clap(long)]
        save_csv: Option<String>,
    },
    
    /// Quick brightness demo (faster, fewer test points)
    BrightnessDemo,
    
    /// Test occlusion/shelter robustness
    TestOcclusion {
        /// Input image file
        #[clap(short, long)]
        input: String,
        
        /// Watermark text to embed
        #[clap(short, long, default_value = "BlindWaterMark")]
        watermark: String,
        
        /// Test type: comprehensive, count-focused, size-focused
        #[clap(short = 't', long, default_value = "comprehensive")]
        test_type: String,
        
        /// Save results to CSV file
        #[clap(long)]
        save_csv: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Embed { input, output, watermark, wm_type, password_wm, password_img, fast } => {
            embed_watermark(&input, &output, &watermark, &wm_type, password_wm, password_img, fast)?;
        },
        Commands::Extract { input, output, shape, extract_type, password_wm, password_img, fast } => {
            extract_watermark(&input, output.as_deref(), &shape, &extract_type, password_wm, password_img, fast)?;
        },
        Commands::Example { example_type } => {
            run_example(&example_type)?;
        },
        Commands::TestAttacks { input, watermark, output_dir } => {
            test_attacks(&input, &watermark, output_dir.as_deref())?;
        },
        Commands::Attack { input, output, attack_type, params } => {
            apply_attack(&input, &output, &attack_type, params.as_deref())?;
        },
        Commands::TestCrop { input, watermark, test_type, save_csv } => {
            test_crop_parameters(&input, &watermark, &test_type, save_csv.as_deref())?;
        },
        Commands::TestResize { input, watermark, test_type, save_csv } => {
            test_resize_parameters(&input, &watermark, &test_type, save_csv.as_deref())?;
        },
        Commands::TestBrightness { input, watermark, shape, save_csv } => {
            test_brightness_parameters(&input, &watermark, &shape, save_csv.as_deref())?;
        },
        Commands::BrightnessDemo => {
            brightness_demo::run_quick_brightness_demo()?;
        },
        Commands::TestOcclusion { input, watermark, test_type, save_csv } => {
            test_occlusion_parameters(&input, &watermark, &test_type, save_csv.as_deref())?;
        },
    }
    
    Ok(())
}

fn embed_watermark(
    input_file: &str,
    output_file: &str,
    watermark_content: &str,
    wm_type: &str,
    password_wm: u64,
    password_img: u64,
    fast_mode: bool,
) -> Result<()> {
    println!("Embedding watermark...");
    println!("Input image: {}", input_file);
    println!("Output image: {}", output_file);
    
    let mut wm = WaterMark::new(password_wm, password_img, fast_mode);
    
    // Read input image
    wm.read_img_from_file(input_file)?;
    
    // Read watermark
    let wm_content = match wm_type {
        "img" => {
            let wm_img = image::open(watermark_content)?;
            let gray_img = wm_img.to_luma8();
            WatermarkContent::Image(gray_img)
        },
        "str" => {
            WatermarkContent::String(watermark_content.to_string())
        },
        "bit" => {
            let bits: Vec<bool> = watermark_content
                .chars()
                .filter(|c| *c == '0' || *c == '1')
                .map(|c| c == '1')
                .collect();
            WatermarkContent::Bits(bits)
        },
        _ => {
            return Err(anyhow::anyhow!("Invalid watermark type. Use 'img', 'str', or 'bit'"));
        }
    };
    
    wm.read_wm(wm_content);
    
    // Check capacity before embedding
    let capacity = wm.get_capacity();
    let max_chars = capacity / 8;
    println!("Image capacity: {} bits (~{} characters)", capacity, max_chars);
    
    if !wm.can_embed_watermark() {
        println!("Warning: Watermark size {} exceeds image capacity {}!", wm.wm_size, capacity);
        println!("Consider using a larger image or shorter watermark.");
        // The embed method will handle truncation automatically with warnings
    }
    
    // Embed and save
    wm.embed_to_file(output_file)?;
    
    println!("Watermark embedded successfully!");
    println!("Watermark size: {} bits", wm.wm_size);
    
    Ok(())
}

fn extract_watermark(
    input_file: &str,
    output_file: Option<&str>,
    shape_str: &str,
    extract_type: &str,
    password_wm: u64,
    password_img: u64,
    fast_mode: bool,
) -> Result<()> {
    println!("Extracting watermark...");
    println!("Input image: {}", input_file);
    
    let mut wm = WaterMark::new(password_wm, password_img, fast_mode);
    
    // Parse shape
    let shape = if shape_str.contains(',') {
        let parts: Vec<&str> = shape_str.split(',').collect();
        if parts.len() != 2 {
            return Err(anyhow::anyhow!("Invalid shape format. Use 'height,width' or total_bits"));
        }
        let height: usize = parts[0].parse()?;
        let width: usize = parts[1].parse()?;
        (height, width)
    } else {
        let total_bits: usize = shape_str.parse()?;
        // For string/bit extraction, shape doesn't matter as long as product equals total bits
        (1, total_bits)
    };
    
    let mode = match extract_type {
        "img" => ExtractMode::Image,
        "str" => ExtractMode::String,
        "bit" => ExtractMode::Bits,
        _ => return Err(anyhow::anyhow!("Invalid extract type. Use 'img', 'str', or 'bit'")),
    };
    
    let extracted = wm.extract_from_file(input_file, shape, mode)?;
    
    match extracted {
        ExtractedWatermark::Image(img) => {
            if let Some(out_file) = output_file {
                img.save(out_file)?;
                println!("Watermark image saved to: {}", out_file);
            } else {
                println!("Extracted image watermark (no output file specified)");
            }
        },
        ExtractedWatermark::String(s) => {
            println!("Extracted string watermark: {}", s);
            if let Some(out_file) = output_file {
                std::fs::write(out_file, &s)?;
                println!("String saved to: {}", out_file);
            }
        },
        ExtractedWatermark::Bits(bits) => {
            let bit_string: String = bits.iter().map(|&b| if b { '1' } else { '0' }).collect();
            println!("Extracted bits: {}", bit_string);
            if let Some(out_file) = output_file {
                std::fs::write(out_file, &bit_string)?;
                println!("Bits saved to: {}", out_file);
            }
        },
    }
    
    Ok(())
}

fn run_example(example_type: &str) -> Result<()> {
    println!("Running {} watermark example...", example_type);
    
    // Create a simple test image
    let test_img = create_test_image();
    test_img.save("test_input.png")?;
    println!("Created test input image: test_input.png");
    
    let mut wm = WaterMark::new(1, 1, false);
    wm.read_img(&test_img);
    
    match example_type {
        "string" => {
            println!("\n=== String Watermark Example ===");
            let watermark_text = "Hello, Rust!";
            println!("Embedding string: '{}'", watermark_text);
            
            wm.read_wm(WatermarkContent::String(watermark_text.to_string()));
            wm.embed_to_file("test_embedded_string.png")?;
            println!("Saved watermarked image: test_embedded_string.png");
            
            // Extract
            let mut wm_extract = WaterMark::new(1, 1, false);
            let extracted = wm_extract.extract_from_file(
                "test_embedded_string.png",
                (1, watermark_text.len() * 8),
                ExtractMode::String
            )?;
            
            if let ExtractedWatermark::String(s) = extracted {
                println!("Extracted string: '{}'", s);
                if s.trim_end_matches('\0') == watermark_text {
                    println!("✓ String watermark successfully embedded and extracted!");
                } else {
                    println!("✗ Extracted string doesn't match original");
                }
            }
        },
        "image" => {
            println!("\n=== Image Watermark Example ===");
            
            // Create a small watermark image
            let wm_img = create_watermark_image();
            wm_img.save("test_watermark.png")?;
            println!("Created watermark image: test_watermark.png");
            
            let gray_wm = wm_img.to_luma8();
            wm.read_wm(WatermarkContent::Image(gray_wm));
            wm.embed_to_file("test_embedded_image.png")?;
            println!("Saved watermarked image: test_embedded_image.png");
            
            // Extract
            let mut wm_extract = WaterMark::new(1, 1, false);
            let extracted = wm_extract.extract_from_file(
                "test_embedded_image.png",
                (32, 32),
                ExtractMode::Image
            )?;
            
            if let ExtractedWatermark::Image(img) = extracted {
                img.save("test_extracted_watermark.png")?;
                println!("Extracted watermark saved to: test_extracted_watermark.png");
                println!("✓ Image watermark successfully embedded and extracted!");
            }
        },
        "bits" => {
            println!("\n=== Bit Array Watermark Example ===");
            let bits = vec![true, false, true, true, false, true, false, false]; // 10110100
            let bit_string: String = bits.iter().map(|&b| if b { '1' } else { '0' }).collect();
            println!("Embedding bits: {}", bit_string);
            
            wm.read_wm(WatermarkContent::Bits(bits.clone()));
            wm.embed_to_file("test_embedded_bits.png")?;
            println!("Saved watermarked image: test_embedded_bits.png");
            
            // Extract
            let mut wm_extract = WaterMark::new(1, 1, false);
            let extracted = wm_extract.extract_from_file(
                "test_embedded_bits.png",
                (1, 8),
                ExtractMode::Bits
            )?;
            
            if let ExtractedWatermark::Bits(extracted_bits) = extracted {
                let extracted_string: String = extracted_bits.iter()
                    .map(|&b| if b { '1' } else { '0' })
                    .collect();
                println!("Extracted bits: {}", extracted_string);
                if extracted_bits == bits {
                    println!("✓ Bit watermark successfully embedded and extracted!");
                } else {
                    println!("✗ Extracted bits don't match original");
                }
            }
        },
        _ => {
            return Err(anyhow::anyhow!("Invalid example type. Use 'string', 'image', or 'bits'"));
        }
    }
    
    println!("\nExample completed!");
    Ok(())
}

fn create_test_image() -> DynamicImage {
    let mut img = image::RgbImage::new(256, 256);
    
    // Create a gradient pattern
    for y in 0..256 {
        for x in 0..256 {
            let r = (x as f32 / 255.0 * 255.0) as u8;
            let g = (y as f32 / 255.0 * 255.0) as u8;
            let b = ((x + y) as f32 / 510.0 * 255.0) as u8;
            img.put_pixel(x, y, image::Rgb([r, g, b]));
        }
    }
    
    DynamicImage::ImageRgb8(img)
}

fn create_watermark_image() -> DynamicImage {
    let mut img = GrayImage::new(32, 32);
    
    // Create a simple pattern
    for y in 0..32 {
        for x in 0..32 {
            let val = if (x / 4 + y / 4) % 2 == 0 { 255 } else { 0 };
            img.put_pixel(x, y, image::Luma([val]));
        }
    }
    
    DynamicImage::ImageLuma8(img)
}

fn test_attacks(input_file: &str, watermark: &str, output_dir: Option<&str>) -> Result<()> {
    println!("Starting attack robustness tests...");
    println!("Input image: {}", input_file);
    println!("Watermark: '{}'", watermark);
    
    // Create output directory if specified
    if let Some(dir) = output_dir {
        std::fs::create_dir_all(dir)?;
    }
    
    // Initialize attack tester
    let tester = attack_test::AttackTest::new(input_file, watermark)?;
    
    // Run all tests
    let results = tester.run_all_tests();
    
    // Save test images if output directory is specified
    if let Some(dir) = output_dir {
        println!("\nSaving test images to {}/", dir);
        
        // Save embedded image
        let embedded = tester.embed_watermark()?;
        embedded.save(format!("{}/embedded.png", dir))?;
        
        // Save attacked images
        let (width, height) = tester.original_img.dimensions();
        
        // Crop attack
        let cropped = attacks::crop_scale_attack(
            &embedded,
            (width / 4, height / 4, 3 * width / 4, 3 * height / 4),
            None,
        );
        cropped.save(format!("{}/crop_attack.png", dir))?;
        
        // Resize attack
        let resized = attacks::resize_attack(&embedded, width / 2, height / 2);
        resized.save(format!("{}/resize_attack.png", dir))?;
        
        // Brightness attack
        let bright = attacks::brightness_attack(&embedded, 0.8);
        bright.save(format!("{}/brightness_attack.png", dir))?;
        
        // Salt & pepper noise
        let noisy = attacks::salt_pepper_attack(&embedded, 0.05);
        noisy.save(format!("{}/salt_pepper_attack.png", dir))?;
        
        // Rotation attack
        let rotated = attacks::rotation_attack(&embedded, 45.0);
        rotated.save(format!("{}/rotation_attack.png", dir))?;
        
        // Shelter attack
        let sheltered = attacks::shelter_attack(&embedded, 0.1, 5);
        sheltered.save(format!("{}/shelter_attack.png", dir))?;
        
        // JPEG compression
        let compressed = attacks::jpeg_compression_attack(&embedded, 50);
        compressed.save(format!("{}/jpeg_compression.png", dir))?;
        
        // Gaussian blur
        let blurred = attacks::gaussian_blur_attack(&embedded, 2.0);
        blurred.save(format!("{}/gaussian_blur.png", dir))?;
        
        println!("Test images saved successfully!");
    }
    
    Ok(())
}

fn apply_attack(input_file: &str, output_file: &str, attack_type: &str, params: Option<&str>) -> Result<()> {
    println!("Applying {} attack...", attack_type);
    
    let img = image::open(input_file)?;
    
    let attacked = match attack_type {
        "crop" => {
            let params = params.unwrap_or("0.25,0.25,0.75,0.75");
            let parts: Vec<f32> = params.split(',')
                .map(|s| s.parse().unwrap_or(0.5))
                .collect();
            
            if parts.len() >= 4 {
                let (w, h) = img.dimensions();
                attacks::crop_scale_attack(
                    &img,
                    (
                        (w as f32 * parts[0]) as u32,
                        (h as f32 * parts[1]) as u32,
                        (w as f32 * parts[2]) as u32,
                        (h as f32 * parts[3]) as u32,
                    ),
                    None,
                )
            } else {
                return Err(anyhow::anyhow!("Crop requires 4 parameters: x1,y1,x2,y2 (as ratios)"));
            }
        },
        "resize" => {
            let params = params.unwrap_or("0.5,0.5");
            let parts: Vec<f32> = params.split(',')
                .map(|s| s.parse().unwrap_or(0.5))
                .collect();
            
            if parts.len() >= 2 {
                let (w, h) = img.dimensions();
                attacks::resize_attack(&img, (w as f32 * parts[0]) as u32, (h as f32 * parts[1]) as u32)
            } else {
                return Err(anyhow::anyhow!("Resize requires 2 parameters: width_ratio,height_ratio"));
            }
        },
        "brightness" => {
            let ratio: f32 = params.unwrap_or("0.8").parse()?;
            attacks::brightness_attack(&img, ratio)
        },
        "salt-pepper" => {
            let ratio: f32 = params.unwrap_or("0.05").parse()?;
            attacks::salt_pepper_attack(&img, ratio)
        },
        "rotation" => {
            let angle: f32 = params.unwrap_or("45").parse()?;
            attacks::rotation_attack(&img, angle)
        },
        "shelter" => {
            let params = params.unwrap_or("0.1,5");
            let parts: Vec<&str> = params.split(',').collect();
            let ratio: f32 = parts[0].parse()?;
            let n: usize = if parts.len() > 1 { parts[1].parse()? } else { 5 };
            attacks::shelter_attack(&img, ratio, n)
        },
        "jpeg" => {
            let quality: u8 = params.unwrap_or("50").parse()?;
            attacks::jpeg_compression_attack(&img, quality)
        },
        "blur" => {
            let sigma: f32 = params.unwrap_or("2.0").parse()?;
            attacks::gaussian_blur_attack(&img, sigma)
        },
        "median" => {
            let kernel: u32 = params.unwrap_or("3").parse()?;
            attacks::median_filter_attack(&img, kernel)
        },
        _ => {
            return Err(anyhow::anyhow!("Unknown attack type: {}", attack_type));
        }
    };
    
    attacked.save(output_file)?;
    println!("Attack applied and saved to: {}", output_file);
    
    Ok(())
}

fn test_crop_parameters(
    input_file: &str,
    watermark: &str,
    test_type: &str,
    save_csv: Option<&str>,
) -> Result<()> {
    println!("Starting crop parameter testing...");
    println!("Input: {}", input_file);
    println!("Watermark: '{}'", watermark);
    
    let crop_tester = crop_test::CropTest::new(input_file, watermark)?;
    
    let results = match test_type {
        "comprehensive" => {
            println!("Running comprehensive crop tests (all positions, shapes, and ratios)...");
            crop_tester.run_comprehensive_crop_tests()?
        },
        "ratios" => {
            println!("Running ratio-focused crop tests...");
            crop_tester.run_ratio_focused_tests()?
        },
        _ => {
            return Err(anyhow::anyhow!("Unknown test type: {}. Use 'comprehensive' or 'ratios'", test_type));
        }
    };
    
    // Generate report
    crop_tester.generate_report(&results);
    
    // Save CSV if requested
    if let Some(csv_file) = save_csv {
        crop_tester.save_results_to_csv(&results, csv_file)?;
    }
    
    Ok(())
}

fn test_resize_parameters(
    input_file: &str,
    watermark: &str,
    test_type: &str,
    save_csv: Option<&str>,
) -> Result<()> {
    println!("Starting resize parameter testing...");
    println!("Input: {}", input_file);
    println!("Watermark: '{}'", watermark);
    
    let resize_tester = resize_test::ResizeTest::new(input_file, watermark)?;
    
    let results = match test_type {
        "comprehensive" => {
            println!("Running comprehensive resize tests (all scale factors and modes)...");
            resize_tester.run_comprehensive_resize_tests()?
        },
        "scales" => {
            println!("Running scale-focused resize tests...");
            resize_tester.run_scale_focused_tests()?
        },
        _ => {
            return Err(anyhow::anyhow!("Unknown test type: {}. Use 'comprehensive' or 'scales'", test_type));
        }
    };
    
    // Generate report
    resize_tester.generate_report(&results);
    
    // Save CSV if requested
    if let Some(csv_file) = save_csv {
        resize_tester.save_results_to_csv(&results, csv_file)?;
    }
    
    Ok(())
}

fn test_brightness_parameters(
    input_file: &str,
    watermark: &str,
    shape_str: &str,
    save_csv: Option<&str>,
) -> Result<()> {
    println!("Starting brightness parameter testing...");
    println!("Input: {}", input_file);
    println!("Watermark: '{}'", watermark);
    
    // Parse shape
    let _shape = if shape_str.contains(',') {
        let parts: Vec<&str> = shape_str.split(',').collect();
        if parts.len() != 2 {
            return Err(anyhow::anyhow!("Invalid shape format. Use 'height,width'"));
        }
        let height: usize = parts[0].parse()?;
        let width: usize = parts[1].parse()?;
        (height, width)
    } else {
        return Err(anyhow::anyhow!("Shape must be in format 'height,width'"));
    };
    
    // Initialize watermark system and embed
    let mut watermarker = WaterMark::new(20200511, 20200311, true);
    let _img = watermarker.read_img_from_file(input_file)?;
    watermarker.read_wm(WatermarkContent::String(watermark.to_string()));
    let _embedded_img = watermarker.embed();
    
    // Create test suite
    let test_suite = brightness_test::BrightnessTest::new(input_file, watermark)?;
    
    // Run tests
    let results = test_suite.run_comprehensive_brightness_tests()?;
    
    // Generate detailed analysis
    test_suite.generate_report(&results);
    
    // Save CSV if requested
    if let Some(csv_file) = save_csv {
        test_suite.save_results_to_csv(&results, csv_file)?;
    }
    
    Ok(())
}

fn test_occlusion_parameters(
    input_file: &str,
    watermark: &str,
    test_type: &str,
    save_csv: Option<&str>,
) -> Result<()> {
    println!("Starting occlusion parameter testing...");
    println!("Input: {}", input_file);
    println!("Watermark: '{}'", watermark);
    println!("Test type: {}", test_type);
    
    // Create test suite
    let test_suite = occlusion_test::OcclusionTest::new(input_file, watermark)?;
    
    // Run tests based on type
    let results = match test_type {
        "comprehensive" => test_suite.run_comprehensive_occlusion_tests()?,
        "count-focused" | "count" => test_suite.run_block_count_focused_tests()?,
        "size-focused" | "size" => test_suite.run_block_size_focused_tests()?,
        _ => {
            return Err(anyhow::anyhow!("Invalid test type. Use: comprehensive, count-focused, size-focused"));
        }
    };
    
    // Generate detailed analysis
    test_suite.generate_report(&results);
    
    // Save CSV if requested
    if let Some(csv_file) = save_csv {
        test_suite.save_results_to_csv(&results, csv_file)?;
    }
    
    Ok(())
}
