//! 测试数据生成器
//!
//! 运行: cargo test test_generate_test_images -- --ignored

use image::{ImageBuffer, Rgba, RgbaImage};
use std::path::PathBuf;

/// 生成测试图像（需要手动运行）
#[test]
#[ignore]
fn test_generate_test_images() {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data");

    std::fs::create_dir_all(&data_dir).unwrap();

    // 1. 生成 100x100 红色图像
    let img_100x100 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
    img_100x100
        .save(data_dir.join("test_screenshot_100x100.png"))
        .unwrap();
    println!("Generated: test_screenshot_100x100.png");

    // 2. 生成 800x600 渐变色图像
    let width = 800;
    let height = 600;
    let mut img_gradient = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let r = ((x as f32 / width as f32) * 255.0) as u8;
            let g = ((y as f32 / height as f32) * 255.0) as u8;
            let b = 128u8;
            img_gradient.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    img_gradient
        .save(data_dir.join("test_screenshot_800x600.png"))
        .unwrap();
    println!("Generated: test_screenshot_800x600.png");

    // 3. 生成 OCR 测试图像 - 模拟文字行
    let mut img_text = RgbaImage::from_pixel(400, 200, Rgba([255, 255, 255, 255]));
    // 绘制几条深色带模拟文字
    for row in 0..3 {
        let y_start = 40 + row * 50;
        for y in y_start..y_start + 20 {
            for x in 0..400 {
                // 绘制像素化的"文字"
                if (x / 10) % 2 == 0 {
                    img_text.put_pixel(x, y, Rgba([50, 50, 50, 255]));
                }
            }
        }
    }
    img_text.save(data_dir.join("test_text.png")).unwrap();
    println!("Generated: test_text.png");

    // 4. 生成裁剪测试图像
    let mut img_crop = RgbaImage::from_pixel(300, 200, Rgba([200, 200, 200, 255]));
    // 在中心绘制一个彩色方块
    for y in 50..150 {
        for x in 100..200 {
            img_crop.put_pixel(x, y, Rgba([0, 150, 255, 255]));
        }
    }
    img_crop.save(data_dir.join("test_crop.png")).unwrap();
    println!("Generated: test_crop.png");

    // 5. 生成透明测试图像
    let mut img_transparent: RgbaImage = ImageBuffer::new(200, 200);
    for y in 0..200 {
        for x in 0..200 {
            let alpha = if (x / 20 + y / 20) % 2 == 0 { 255 } else { 128 };
            img_transparent.put_pixel(x, y, Rgba([100, 100, 100, alpha]));
        }
    }
    img_transparent
        .save(data_dir.join("test_transparent.png"))
        .unwrap();
    println!("Generated: test_transparent.png");

    println!("\nAll test images generated successfully!");
}

/// 验证测试数据存在
#[test]
fn test_test_data_exists() {
    let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data");

    // 即使文件不存在，测试也不应该失败
    // 这只是检查环境
    if data_dir.exists() {
        let entries: Vec<_> = std::fs::read_dir(&data_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "png" || ext == "jpg" || ext == "webp")
                    .unwrap_or(false)
            })
            .collect();

        println!("Found {} test images", entries.len());
        for entry in entries {
            println!("  - {}", entry.file_name().to_string_lossy());
        }
    }
}
