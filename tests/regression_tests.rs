//! 回归测试 - 确保新代码不破坏旧功能
//!
//! 运行方式: cargo test --test regression_tests

use image::RgbaImage;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// ==================== 截图功能回归测试 ====================

/// 回归测试: 截图裁剪功能
/// 确保裁剪功能在各种边界条件下正常工作
#[test]
fn regression_test_screenshot_crop() {
    use zjshot::capture::ScreenshotCapture;

    let capture = ScreenshotCapture::new();

    // 测试不同尺寸的图像
    let test_cases = [
        (100u32, 100u32, "small"),
        (1920u32, 1080u32, "full_hd"),
        (3840u32, 2160u32, "4k"),
    ];

    for (w, h, name) in test_cases.iter() {
        let image = RgbaImage::from_pixel(*w, *h, image::Rgba([255, 0, 0, 255]));

        // 测试完整图像裁剪
        let full_rect =
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(*w as f32, *h as f32));
        let cropped = capture.crop_image(&image, full_rect);
        assert_eq!(cropped.width(), *w, "{}: 完整裁剪宽度应该匹配", name);
        assert_eq!(cropped.height(), *h, "{}: 完整裁剪高度应该匹配", name);

        // 测试部分裁剪
        let partial_rect = egui::Rect::from_min_max(egui::pos2(10.0, 10.0), egui::pos2(50.0, 50.0));
        let cropped = capture.crop_image(&image, partial_rect);
        assert_eq!(cropped.width(), 40, "{}: 部分裁剪宽度应该正确", name);
        assert_eq!(cropped.height(), 40, "{}: 部分裁剪高度应该正确", name);
    }
}

/// 回归测试: 截图保存功能
/// 确保图像可以正确保存和加载
#[test]
fn regression_test_screenshot_save() {
    use std::fs;

    let temp_dir = get_temp_dir();
    fs::create_dir_all(&temp_dir).unwrap();

    // 创建测试图像
    let image = RgbaImage::from_pixel(500, 400, image::Rgba([0, 255, 0, 255]));

    // 保存为不同格式
    let png_path = temp_dir.join("test.png");
    let jpg_path = temp_dir.join("test.jpg");

    // 保存 PNG
    image.save(&png_path).unwrap();
    assert!(png_path.exists(), "PNG 文件应该被保存");

    // 保存 JPEG
    let rgb = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
    rgb.save(&jpg_path).unwrap();
    assert!(jpg_path.exists(), "JPEG 文件应该被保存");

    // 验证可以重新加载
    let loaded_png = image::open(&png_path).unwrap();
    let loaded_jpg = image::open(&jpg_path).unwrap();

    assert_eq!(loaded_png.width(), 500, "PNG 宽度应该匹配");
    assert_eq!(loaded_jpg.width(), 500, "JPEG 宽度应该匹配");

    // 清理
    fs::remove_dir_all(&temp_dir).ok();
}

// ==================== 标注功能回归测试 ====================

/// 回归测试: 标注创建和编辑
/// 确保标注系统的基本功能正常
#[test]
fn regression_test_annotation_basic() {
    use zjshot::annotation::{AnnotationSystem, AnnotationTool};

    let mut system = AnnotationSystem::new();

    // 测试每种工具
    let tools = [
        AnnotationTool::Rect,
        AnnotationTool::Circle,
        AnnotationTool::Arrow,
        AnnotationTool::Line,
        AnnotationTool::Brush,
    ];

    for tool in tools.iter() {
        system.set_tool(*tool);
        system.start_annotation(egui::pos2(10.0, 10.0));
        system.update_annotation(egui::pos2(100.0, 100.0));
        system.finish_annotation();
    }

    assert_eq!(system.annotations.len(), tools.len(), "所有标注应该被创建");
}

/// 回归测试: 撤销和重做功能
/// 确保 undo/redo 行为正确
#[test]
fn regression_test_annotation_undo_redo() {
    use zjshot::annotation::AnnotationSystem;

    let mut system = AnnotationSystem::new();

    // 添加 5 个标注
    for i in 0..5 {
        system.start_annotation(egui::pos2(i as f32 * 10.0, i as f32 * 10.0));
        system.update_annotation(egui::pos2(i as f32 * 10.0 + 50.0, i as f32 * 10.0 + 50.0));
        system.finish_annotation();
    }

    assert_eq!(system.annotations.len(), 5, "应该有 5 个标注");

    // 撤销 3 个
    for _ in 0..3 {
        system.undo();
    }
    assert_eq!(system.annotations.len(), 2, "撤销后应该有 2 个标注");
    assert_eq!(system.redo_stack.len(), 3, "重做栈应该有 3 个");

    // 重做 2 个
    for _ in 0..2 {
        system.redo();
    }
    assert_eq!(system.annotations.len(), 4, "重做后应该有 4 个标注");
    assert_eq!(system.redo_stack.len(), 1, "重做栈应该有 1 个");

    // 添加新标注（应该清空重做栈）
    system.start_annotation(egui::pos2(100.0, 100.0));
    system.finish_annotation();
    assert!(system.redo_stack.is_empty(), "新操作后重做栈应该被清空");
}

/// 回归测试: 标注清空功能
#[test]
fn regression_test_annotation_clear() {
    use zjshot::annotation::AnnotationSystem;

    let mut system = AnnotationSystem::new();

    // 添加标注
    for _ in 0..10 {
        system.start_annotation(egui::pos2(10.0, 10.0));
        system.finish_annotation();
    }

    assert_eq!(system.annotations.len(), 10);

    // 清空
    system.clear();

    assert!(system.annotations.is_empty(), "标注应该被清空");
    assert!(system.redo_stack.is_empty(), "重做栈应该被清空");
}

// ==================== OCR 功能回归测试 ====================

/// 回归测试: OCR 引擎初始化
/// 确保 OCR 引擎可以正确初始化
#[test]
fn regression_test_ocr_initialization() {
    use zjshot::ocr::OcrEngine;

    let engine = OcrEngine::init();
    assert!(engine.is_ok(), "OCR 引擎应该能初始化");

    let engine = engine.unwrap();

    // 获取模型信息
    let info = OcrEngine::get_model_info();
    assert!(!info.is_empty(), "模型信息应该不为空");

    // 检查初始化状态（可能是 true 或 false，取决于模型是否存在）
    let _initialized = engine.is_initialized();
}

/// 回归测试: OCR 字典解析
/// 确保字典可以正确解析（通过模型信息间接验证）
#[test]
fn regression_test_ocr_dictionary() {
    use zjshot::ocr::OcrEngine;

    // 获取模型信息来验证字典已加载
    let info = OcrEngine::get_model_info();
    assert!(!info.is_empty(), "模型信息应该不为空");
    assert!(info.contains("字典"), "模型信息应该包含字典信息");
}

/// 回归测试: 简单文字检测
/// 确保 simple_text_detect 函数工作正常
#[test]
fn regression_test_simple_text_detect() {
    use zjshot::ocr::simple_text_detect;

    // 创建测试图像
    let mut image = RgbaImage::from_pixel(400, 200, image::Rgba([255, 255, 255, 255]));

    // 绘制模拟文字行
    for y in 40..60 {
        for x in 0..400 {
            image.put_pixel(x, y, image::Rgba([50, 50, 50, 255]));
        }
    }

    // 检测应该能正常运行（不 panic）
    let regions = simple_text_detect(&image);

    // 函数应该返回结果（即使结果可能为空，取决于算法）
    println!("检测到 {} 个文字区域", regions.len());
}

// ==================== 配置功能回归测试 ====================

/// 回归测试: 默认配置
/// 确保默认配置正确
#[test]
fn regression_test_default_config() {
    use zjshot::config::{AppConfig, HotkeyConfig, ImageFormat};

    let config = AppConfig::default();

    // 验证默认值
    assert_eq!(config.save_format, ImageFormat::Png, "默认格式应该是 PNG");
    assert!(config.copy_to_clipboard, "默认应该复制到剪贴板");
    assert!(config.show_notification, "默认应该显示通知");
    assert!(config.ocr_enabled, "默认应该启用 OCR");

    // 验证快捷键
    let hotkeys = HotkeyConfig::default();
    assert_eq!(hotkeys.capture_standard, "Ctrl+Up", "标准截图快捷键");
    assert_eq!(hotkeys.capture_pin, "Ctrl+Down", "贴图快捷键");
    assert_eq!(hotkeys.capture_ocr, "Ctrl+Right", "OCR 快捷键");
    assert_eq!(hotkeys.capture_history, "Ctrl+Left", "历史快捷键");
}

/// 回归测试: 配置序列化
/// 确保配置可以正确序列化和反序列化
#[test]
fn regression_test_config_serialization() {
    use zjshot::config::AppConfig;

    let config = AppConfig::default();

    // 序列化
    let json = serde_json::to_string_pretty(&config);
    assert!(json.is_ok(), "配置应该能序列化");

    let json_str = json.unwrap();

    // 反序列化
    let parsed: Result<AppConfig, _> = serde_json::from_str(&json_str);
    assert!(parsed.is_ok(), "配置应该能反序列化");

    let parsed_config = parsed.unwrap();

    // 验证反序列化后的值
    assert_eq!(
        parsed_config.save_format, config.save_format,
        "保存格式应该匹配"
    );
    assert_eq!(
        parsed_config.copy_to_clipboard, config.copy_to_clipboard,
        "剪贴板设置应该匹配"
    );
}

// ==================== 历史记录回归测试 ====================

/// 回归测试: 历史记录项创建
/// 确保历史记录项可以正确创建
#[test]
fn regression_test_history_item() {
    use zjshot::HistoryItem;

    let image = RgbaImage::from_pixel(1920, 1080, image::Rgba([255, 0, 0, 255]));
    let path = PathBuf::from("/test/screenshot.png");

    let item = HistoryItem::new(&image, path.clone());

    assert_eq!(item.width, 1920, "宽度应该匹配");
    assert_eq!(item.height, 1080, "高度应该匹配");
    assert_eq!(item.path, path, "路径应该匹配");
    assert!(item.thumbnail_path.is_none(), "缩略图路径应该为空");
}

/// 回归测试: 历史记录时间格式化
/// 确保时间格式化正确
#[test]
fn regression_test_history_time_format() {
    use zjshot::HistoryItem;

    let image = RgbaImage::new(100, 100);
    let item = HistoryItem::new(&image, PathBuf::from("/test.png"));

    let formatted = item.formatted_time();

    // 格式应该是: YYYY-MM-DD HH:MM:SS
    assert_eq!(formatted.len(), 19, "时间格式长度应该为 19");
    assert!(formatted.contains('-'), "应该包含日期分隔符");
    assert!(formatted.contains(':'), "应该包含时间分隔符");
    assert!(formatted.contains(' '), "应该包含空格");
}

// ==================== 贴图功能回归测试 ====================

/// 回归测试: 贴图管理器基本功能
/// 确保贴图管理器可以正确创建
#[test]
fn regression_test_pin_manager() {
    use zjshot::pin::PinManager;

    let mut manager = PinManager::new();

    assert_eq!(manager.pin_count(), 0, "初始贴图数应该为 0");

    // 测试关闭所有贴图（即使没有贴图也不应该 panic）
    manager.close_all_pins();
    assert_eq!(manager.pin_count(), 0, "关闭后贴图数应该仍为 0");
}

// ==================== 工具函数回归测试 ====================

/// 回归测试: 图像格式转换
/// 确保 RGBA 到 RGB 的转换正常工作
#[test]
fn regression_test_image_format_conversion() {
    let rgba = RgbaImage::from_pixel(100, 100, image::Rgba([255, 128, 64, 255]));

    // 转换为 RGB
    let rgb = image::DynamicImage::ImageRgba8(rgba.clone()).to_rgb8();

    assert_eq!(rgb.width(), 100, "宽度应该匹配");
    assert_eq!(rgb.height(), 100, "高度应该匹配");

    // 验证颜色
    let pixel = rgb.get_pixel(50, 50);
    assert_eq!(pixel[0], 255, "R 应该匹配");
    assert_eq!(pixel[1], 128, "G 应该匹配");
    assert_eq!(pixel[2], 64, "B 应该匹配");
}

/// 回归测试: 路径处理
/// 确保路径拼接正确
#[test]
fn regression_test_path_handling() {
    let base = PathBuf::from("/home/user");
    let full = base.join("Pictures").join("zjshot");

    assert_eq!(
        full.to_str().unwrap(),
        "/home/user/Pictures/zjshot",
        "路径拼接应该正确"
    );
}

/// 回归测试: 时间戳生成
/// 确保时间戳正确生成
#[test]
fn regression_test_timestamp_generation() {
    let timestamp1 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    std::thread::sleep(std::time::Duration::from_millis(10));

    let timestamp2 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    assert!(timestamp2 >= timestamp1, "时间戳应该递增或相等");
}

// ==================== 边界条件回归测试 ====================

/// 回归测试: 极小图像处理
/// 确保 1x1 像素的图像可以正常处理
#[test]
fn regression_test_tiny_image() {
    use zjshot::capture::ScreenshotCapture;

    let capture = ScreenshotCapture::new();
    let tiny = RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]));

    let rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

    let cropped = capture.crop_image(&tiny, rect);
    assert_eq!(cropped.width(), 1, "1x1 裁剪宽度应该为 1");
    assert_eq!(cropped.height(), 1, "1x1 裁剪高度应该为 1");
}

/// 回归测试: 空标注操作
/// 确保对空标注系统的操作不会 panic
#[test]
fn regression_test_empty_annotation_operations() {
    use zjshot::annotation::AnnotationSystem;

    let mut system = AnnotationSystem::new();

    // 对空系统的操作
    system.undo(); // 不应该 panic
    system.redo(); // 不应该 panic
    system.delete_selected(); // 不应该 panic
    system.clear(); // 不应该 panic

    assert!(system.annotations.is_empty());
    assert!(system.redo_stack.is_empty());
}

/// 回归测试: 负坐标处理
/// 确保负坐标被正确处理
#[test]
fn regression_test_negative_coordinates() {
    use zjshot::capture::ScreenshotCapture;

    let capture = ScreenshotCapture::new();
    let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));

    let rect = egui::Rect::from_min_max(egui::pos2(-50.0, -50.0), egui::pos2(50.0, 50.0));

    let cropped = capture.crop_image(&image, rect);

    // 负坐标应该被截断到 0
    assert!(cropped.width() > 0, "宽度应该大于 0");
    assert!(cropped.height() > 0, "高度应该大于 0");
}

// ==================== 辅助函数 ====================

fn get_temp_dir() -> PathBuf {
    std::env::temp_dir().join(format!("zjshot_regression_{}", std::process::id()))
}
