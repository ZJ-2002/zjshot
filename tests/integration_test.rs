//! 集成测试 - 测试完整的截图工作流程
//!
//! 运行测试: cargo test --test integration_test

use image::{GenericImageView, RgbaImage};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// 测试图像处理的基本功能
#[test]
fn test_image_processing() {
    // 创建一个测试图像
    let width = 800;
    let height = 600;
    let mut image = RgbaImage::new(width, height);
    
    // 填充渐变色
    for y in 0..height {
        for x in 0..width {
            let r = ((x as f32 / width as f32) * 255.0) as u8;
            let g = ((y as f32 / height as f32) * 255.0) as u8;
            let b = 128u8;
            image.put_pixel(x, y, image::Rgba([r, g, b, 255]));
        }
    }
    
    // 验证图像尺寸
    assert_eq!(image.width(), width);
    assert_eq!(image.height(), height);
    
    // 验证像素值
    let top_left = image.get_pixel(0, 0);
    assert_eq!(top_left[0], 0);  // R
    assert_eq!(top_left[1], 0);  // G
    assert_eq!(top_left[2], 128); // B
    
    // 注意：由于浮点数精度问题，右下角可能不是精确的 255
    let bottom_right = image.get_pixel(width - 1, height - 1);
    assert!(bottom_right[0] >= 254);  // R 应该接近 255
    assert!(bottom_right[1] >= 254);  // G 应该接近 255
}

/// 测试图像裁剪功能
#[test]
fn test_image_crop() {
    let width = 400;
    let height = 300;
    let image = RgbaImage::from_pixel(width, height, image::Rgba([100, 150, 200, 255]));
    
    // 手动裁剪
    let crop_x = 50;
    let crop_y = 50;
    let crop_w = 100;
    let crop_h = 100;
    
    let mut cropped = RgbaImage::new(crop_w, crop_h);
    for y in 0..crop_h {
        for x in 0..crop_w {
            let pixel = image.get_pixel(crop_x + x, crop_y + y);
            cropped.put_pixel(x, y, *pixel);
        }
    }
    
    assert_eq!(cropped.width(), crop_w);
    assert_eq!(cropped.height(), crop_h);
    
    // 验证颜色保持一致
    for y in 0..crop_h {
        for x in 0..crop_w {
            let pixel = cropped.get_pixel(x, y);
            assert_eq!(pixel[0], 100);
            assert_eq!(pixel[1], 150);
            assert_eq!(pixel[2], 200);
            assert_eq!(pixel[3], 255);
        }
    }
}

/// 测试图像格式转换
#[test]
fn test_image_format_conversion() {
    // 创建 RGBA 图像
    let rgba_image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 128, 64, 255]));
    
    // 转换为 RGB
    let rgb_image = image::DynamicImage::ImageRgba8(rgba_image.clone()).to_rgb8();
    
    assert_eq!(rgb_image.width(), 100);
    assert_eq!(rgb_image.height(), 100);
    
    // 验证颜色转换
    let pixel = rgb_image.get_pixel(50, 50);
    assert_eq!(pixel[0], 255);
    assert_eq!(pixel[1], 128);
    assert_eq!(pixel[2], 64);
}

/// 测试配置文件序列化
#[test]
fn test_config_serialization() {
    // 创建一个模拟的配置结构
    let config = serde_json::json!({
        "save_path": "/home/user/Pictures/zjshot",
        "auto_save": true,
        "save_format": "Png",
        "copy_to_clipboard": true,
        "show_notification": true,
        "ocr_enabled": false,
        "hotkeys": {
            "capture_standard": "Ctrl+Up",
            "capture_pin": "Ctrl+Down",
            "capture_ocr": "Ctrl+Right",
            "capture_history": "Ctrl+Left"
        },
        "annotation": {
            "default_color": [255, 0, 0, 255],
            "default_stroke_width": 2.0,
            "show_ruler": false
        }
    });
    
    let json_str = serde_json::to_string_pretty(&config).unwrap();
    assert!(json_str.contains("save_path"));
    assert!(json_str.contains("hotkeys"));
    
    // 验证可以反序列化
    let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(parsed["auto_save"], true);
    assert_eq!(parsed["save_format"], "Png");
}

/// 测试时间戳生成
#[test]
fn test_timestamp_generation() {
    let timestamp1 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    std::thread::sleep(std::time::Duration::from_millis(10));
    
    let timestamp2 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    // 时间戳应该是递增的（或相等，如果在同一秒内）
    assert!(timestamp2 >= timestamp1);
}

/// 测试路径处理
#[test]
fn test_path_handling() {
    // 测试路径拼接
    let base_path = PathBuf::from("/home/user");
    let full_path = base_path.join("Pictures").join("zjshot");
    
    assert_eq!(full_path.to_str().unwrap(), "/home/user/Pictures/zjshot");
    
    // 测试文件名生成
    let timestamp = 1234567890u64;
    let filename = format!("zjshot_{}.png", timestamp);
    assert_eq!(filename, "zjshot_1234567890.png");
}

/// 测试 OCR 相关的简单图像分析
#[test]
fn test_simple_image_analysis() {
    // 创建一个包含模拟文字区域的图像
    let width = 200;
    let height = 100;
    let mut image = RgbaImage::from_pixel(width, height, image::Rgba([255, 255, 255, 255]));
    
    // 在图像中间绘制一个深色条带（模拟文字行）
    for y in 40..60 {
        for x in 0..width {
            image.put_pixel(x, y, image::Rgba([50, 50, 50, 255]));
        }
    }
    
    // 简单的亮度检测
    let mut dark_pixel_count = 0;
    for y in 0..height {
        for x in 0..width {
            let pixel = image.get_pixel(x, y);
            let brightness = (pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32) / 3;
            if brightness < 128 {
                dark_pixel_count += 1;
            }
        }
    }
    
    // 应该有大约 20 * 200 = 4000 个暗像素
    assert!(dark_pixel_count > 3000);
    assert!(dark_pixel_count < 5000);
}

/// 测试标注数据结构的序列化
#[test]
fn test_annotation_data_structure() {
    // 测试标注类型的序列化
    let annotations = vec![
        serde_json::json!({
            "type": "Rect",
            "rect": {"min": {"x": 10.0, "y": 10.0}, "max": {"x": 100.0, "y": 100.0}}
        }),
        serde_json::json!({
            "type": "Text",
            "pos": {"x": 50.0, "y": 50.0},
            "text": "Test annotation"
        }),
        serde_json::json!({
            "type": "Arrow",
            "start": {"x": 0.0, "y": 0.0},
            "end": {"x": 100.0, "y": 100.0}
        }),
    ];
    
    for annotation in annotations {
        let json = serde_json::to_string(&annotation).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed.get("type").is_some());
    }
}

/// 测试颜色处理
#[test]
fn test_color_handling() {
    // 测试 RGBA 颜色
    let red = image::Rgba([255, 0, 0, 255]);
    let green = image::Rgba([0, 255, 0, 255]);
    let blue = image::Rgba([0, 0, 255, 255]);
    let transparent = image::Rgba([0, 0, 0, 0]);
    
    assert_eq!(red[0], 255);
    assert_eq!(green[1], 255);
    assert_eq!(blue[2], 255);
    assert_eq!(transparent[3], 0);
}

/// 模拟截图保存流程测试
#[test]
fn test_screenshot_save_workflow() {
    use std::fs;
    
    // 创建临时目录
    let temp_dir = std::env::temp_dir()
        .join(format!("zjshot_test_{}", std::process::id()));
    fs::create_dir_all(&temp_dir).unwrap();
    
    // 创建测试图像
    let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    
    // 生成文件名
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let filename = format!("zjshot_{}.png", timestamp);
    let save_path = temp_dir.join(&filename);
    
    // 保存图像
    image.save(&save_path).unwrap();
    
    // 验证文件存在
    assert!(save_path.exists());
    
    // 验证文件大小
    let metadata = fs::metadata(&save_path).unwrap();
    assert!(metadata.len() > 0);
    
    // 验证可以重新加载
    let loaded = image::open(&save_path).unwrap();
    assert_eq!(loaded.width(), 100);
    assert_eq!(loaded.height(), 100);
    
    // 清理
    fs::remove_dir_all(&temp_dir).ok();
}

/// 测试批量图像处理
#[test]
fn test_batch_image_processing() {
    let sizes = vec![(100, 100), (200, 150), (300, 200)];
    
    for (w, h) in sizes {
        let image = RgbaImage::from_pixel(w, h, image::Rgba([128, 128, 128, 255]));
        assert_eq!(image.width(), w);
        assert_eq!(image.height(), h);
    }
}

/// 测试图像旋转和翻转
#[test]
fn test_image_transformations() {
    use image::imageops;
    
    // 创建测试图像
    let mut image = RgbaImage::new(100, 100);
    for y in 0..100 {
        for x in 0..100 {
            let r = (x * 255 / 100) as u8;
            let g = (y * 255 / 100) as u8;
            image.put_pixel(x, y, image::Rgba([r, g, 128, 255]));
        }
    }
    
    // 水平翻转
    let flipped_h = imageops::flip_horizontal(&image);
    assert_eq!(flipped_h.width(), 100);
    assert_eq!(flipped_h.height(), 100);
    // 验证翻转：原图左上角应该变成翻转后的右上角
    assert_eq!(image.get_pixel(0, 0), flipped_h.get_pixel(99, 0));
    
    // 垂直翻转
    let flipped_v = imageops::flip_vertical(&image);
    assert_eq!(flipped_v.width(), 100);
    assert_eq!(flipped_v.height(), 100);
    // 验证翻转：原图左上角应该变成翻转后的左下角
    assert_eq!(image.get_pixel(0, 0), flipped_v.get_pixel(0, 99));
    
    // 旋转90度
    let rotated = imageops::rotate90(&image);
    assert_eq!(rotated.width(), 100);
    assert_eq!(rotated.height(), 100);
}

/// 测试图像调整大小
#[test]
fn test_image_resize() {
    use image::imageops;
    
    let image = RgbaImage::from_pixel(200, 200, image::Rgba([255, 0, 0, 255]));
    
    // 缩小
    let resized_small = imageops::resize(&image, 50, 50, imageops::FilterType::Lanczos3);
    assert_eq!(resized_small.width(), 50);
    assert_eq!(resized_small.height(), 50);
    
    // 放大
    let resized_large = imageops::resize(&image, 400, 400, imageops::FilterType::Triangle);
    assert_eq!(resized_large.width(), 400);
    assert_eq!(resized_large.height(), 400);
    
    // 非等比例调整
    let resized_non_uniform = imageops::resize(&image, 100, 50, imageops::FilterType::Nearest);
    assert_eq!(resized_non_uniform.width(), 100);
    assert_eq!(resized_non_uniform.height(), 50);
}

/// 测试图像模糊和锐化
#[test]
fn test_image_filters() {
    use image::imageops;
    
    let image = RgbaImage::from_pixel(100, 100, image::Rgba([128, 128, 128, 255]));
    
    // 模糊
    let blurred = imageops::blur(&image, 2.0);
    assert_eq!(blurred.width(), 100);
    assert_eq!(blurred.height(), 100);
    
    // 调整对比度
    let contrasted = imageops::contrast(&image, 1.5);
    assert_eq!(contrasted.width(), 100);
    assert_eq!(contrasted.height(), 100);
    
    // 调整亮度
    let brightened = imageops::brighten(&image, 20);
    assert_eq!(brightened.width(), 100);
    assert_eq!(brightened.height(), 100);
}

/// 测试图像混合
#[test]
fn test_image_blending() {
    use image::imageops;
    
    let bottom = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255])); // 红色
    let top = RgbaImage::from_pixel(100, 100, image::Rgba([0, 0, 255, 128]));    // 半透明蓝色
    
    // 使用 overlay 进行混合
    let mut blended = bottom.clone();
    imageops::overlay(&mut blended, &top, 0, 0);
    
    assert_eq!(blended.width(), 100);
    assert_eq!(blended.height(), 100);
    
    // 混合后的颜色应该不是纯红或纯蓝
    let pixel = blended.get_pixel(50, 50);
    assert!(pixel[0] < 255 || pixel[2] > 0); // R < 255 或 B > 0
}

/// 测试颜色空间转换
#[test]
fn test_color_space_conversion() {
    // RGBA 转 RGB
    let rgba = RgbaImage::from_pixel(100, 100, image::Rgba([255, 128, 64, 200]));
    let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
    
    assert_eq!(rgb.width(), 100);
    assert_eq!(rgb.height(), 100);
    
    // RGB 转灰度
    let gray = image::DynamicImage::ImageRgb8(rgb).to_luma8();
    assert_eq!(gray.width(), 100);
    assert_eq!(gray.height(), 100);
    
    // 验证灰度值在合理范围内（使用标准亮度公式的大致范围）
    let pixel = gray.get_pixel(50, 50);
    // L = 0.299*R + 0.587*G + 0.114*B 大约 = 150-160
    assert!(pixel[0] > 140 && pixel[0] < 170, "Luma value {} out of expected range", pixel[0]);
}

/// 测试图像编码和解码
#[test]
fn test_image_encoding_decoding() {
    use std::io::Cursor;
    
    let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    
    // 编码为 PNG
    let mut png_data = Vec::new();
    image.write_to(&mut Cursor::new(&mut png_data), image::ImageFormat::Png).unwrap();
    assert!(!png_data.is_empty());
    
    // 解码 PNG
    let decoded = image::load_from_memory(&png_data).unwrap();
    assert_eq!(decoded.width(), 100);
    assert_eq!(decoded.height(), 100);
    
    // 编码为 JPEG
    let rgb_image = image::DynamicImage::ImageRgba8(image).to_rgb8();
    let mut jpeg_data = Vec::new();
    rgb_image.write_to(&mut Cursor::new(&mut jpeg_data), image::ImageFormat::Jpeg).unwrap();
    assert!(!jpeg_data.is_empty());
    
    // 解码 JPEG
    let decoded = image::load_from_memory(&jpeg_data).unwrap();
    assert_eq!(decoded.width(), 100);
    assert_eq!(decoded.height(), 100);
}

/// 测试内存中的图像操作
#[test]
fn test_in_memory_image_operations() {
    use std::io::Cursor;
    
    // 创建图像
    let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    
    // 保存到内存
    let mut buffer = Vec::new();
    image.write_to(&mut Cursor::new(&mut buffer), image::ImageFormat::Png).unwrap();
    
    // 从内存加载
    let loaded = image::load_from_memory(&buffer).unwrap().to_rgba8();
    
    // 验证
    assert_eq!(loaded.width(), 100);
    assert_eq!(loaded.height(), 100);
    assert_eq!(loaded.get_pixel(50, 50), image.get_pixel(50, 50));
}

/// 测试图像元数据
#[test]
fn test_image_metadata() {
    let image = RgbaImage::new(1920, 1080);
    
    // 验证尺寸
    assert_eq!(image.width(), 1920);
    assert_eq!(image.height(), 1080);
    
    // 计算像素总数
    let pixel_count = image.width() * image.height();
    assert_eq!(pixel_count, 1920 * 1080);
    
    // 验证每个像素有4个通道
    let raw_len = image.as_raw().len();
    assert_eq!(raw_len, (1920 * 1080 * 4) as usize);
}

/// 测试图像区域操作
#[test]
fn test_image_region_operations() {
    use image::imageops;
    
    // 创建渐变图像
    let mut image = RgbaImage::new(200, 200);
    for y in 0..200 {
        for x in 0..200 {
            image.put_pixel(x, y, image::Rgba([x as u8, y as u8, 128, 255]));
        }
    }
    
    // 裁剪区域
    let cropped = imageops::crop_imm(&image, 50, 50, 100, 100);
    assert_eq!(cropped.width(), 100);
    assert_eq!(cropped.height(), 100);
    
    // 验证裁剪区域的左上角对应原图的 (50, 50)
    let cropped_pixel = cropped.get_pixel(0, 0);
    let original_pixel = image.get_pixel(50, 50);
    assert_eq!(cropped_pixel[0], original_pixel[0]);
    assert_eq!(cropped_pixel[1], original_pixel[1]);
    assert_eq!(cropped_pixel[2], original_pixel[2]);
    assert_eq!(cropped_pixel[3], original_pixel[3]);
}

/// 测试透明度和Alpha通道
#[test]
fn test_alpha_channel() {
    // 创建不同透明度的图像
    let opaque = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    let transparent = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 128]));
    let fully_transparent = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 0]));
    
    // 验证Alpha值
    assert_eq!(opaque.get_pixel(0, 0)[3], 255);
    assert_eq!(transparent.get_pixel(0, 0)[3], 128);
    assert_eq!(fully_transparent.get_pixel(0, 0)[3], 0);
}

/// 测试大图像处理
#[test]
fn test_large_image_handling() {
    // 创建一个相对较大的图像（但仍适合内存）
    let width = 1000;
    let height = 1000;
    let image = RgbaImage::from_pixel(width, height, image::Rgba([128, 128, 128, 255]));
    
    assert_eq!(image.width(), width);
    assert_eq!(image.height(), height);
    
    // 验证内存使用（约4MB）
    let memory_usage = image.as_raw().len();
    assert_eq!(memory_usage, (width * height * 4) as usize);
}

/// 测试图像比较
#[test]
fn test_image_comparison() {
    let img1 = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    let img2 = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
    let img3 = RgbaImage::from_pixel(100, 100, image::Rgba([0, 255, 0, 255]));
    
    // 相同图像
    assert_eq!(img1.get_pixel(50, 50), img2.get_pixel(50, 50));
    
    // 不同图像
    assert_ne!(img1.get_pixel(50, 50), img3.get_pixel(50, 50));
    
    // 逐像素比较
    let mut diff_count = 0;
    for (p1, p3) in img1.pixels().zip(img3.pixels()) {
        if p1 != p3 {
            diff_count += 1;
        }
    }
    assert_eq!(diff_count, 100 * 100); // 所有像素都不同
}
