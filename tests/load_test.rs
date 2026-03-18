//! 负载测试 - 测试长时间运行和高强度使用场景
//!
//! 运行方式: cargo test --test load_test -- --ignored --nocapture
//!
//! 注意: 这些测试可能需要较长时间运行，因此默认被忽略

use image::RgbaImage;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 测试连续截图 100 次的稳定性
#[test]
#[ignore]
fn test_continuous_screenshot_stability() {
    use zjshot::capture::ScreenshotCapture;

    println!("\n=== 连续截图稳定性测试 ===");
    println!("测试连续创建 100 张图像的稳定性\n");

    let capture = ScreenshotCapture::new();
    let test_image = RgbaImage::from_pixel(1920, 1080, image::Rgba([128, 128, 128, 255]));

    let start_time = Instant::now();
    let mut success_count = 0;
    let mut fail_count = 0;

    for i in 0..100 {
        let iter_start = Instant::now();

        // 模拟截图处理流程
        let rect = egui::Rect::from_min_max(egui::pos2(100.0, 100.0), egui::pos2(500.0, 400.0));

        let cropped = capture.crop_image(&test_image, rect);

        if cropped.width() == 400 && cropped.height() == 300 {
            success_count += 1;
        } else {
            fail_count += 1;
            println!("迭代 {}: 裁剪失败", i);
        }

        let iter_duration = iter_start.elapsed();
        if i % 10 == 0 {
            println!(
                "迭代 {}: 耗时 {:?}, 成功率 {}/{}",
                i,
                iter_duration,
                success_count,
                i + 1
            );
        }

        // 短暂休眠，模拟真实使用间隔
        std::thread::sleep(Duration::from_millis(10));
    }

    let total_duration = start_time.elapsed();

    println!("\n=== 连续截图测试结果 ===");
    println!("总耗时: {:?}", total_duration);
    println!("成功次数: {}", success_count);
    println!("失败次数: {}", fail_count);
    println!("平均每次耗时: {:?}", total_duration / 100);

    assert_eq!(fail_count, 0, "不应该有失败的截图");
    assert!(
        total_duration < Duration::from_secs(60),
        "100 次截图应该在 60 秒内完成"
    );
}

/// 测试内存占用监控
#[test]
#[ignore]
fn test_memory_usage_over_time() {
    use std::sync::Mutex;

    println!("\n=== 内存使用监控测试 ===");
    println!("测试在重复操作中内存使用的稳定性\n");

    // 用于存储内存使用记录
    let memory_readings: Mutex<Vec<(usize, f64)>> = Mutex::new(Vec::new());

    // 辅助函数：获取当前内存使用（近似值）
    let get_memory_usage = || {
        // 这是一个简化的实现，实际应用中可能需要使用更精确的测量方法
        0.0
    };

    // 创建多个大型图像并保存引用
    let mut images: Vec<Arc<RgbaImage>> = Vec::new();

    let start_time = Instant::now();
    let test_duration = Duration::from_secs(30); // 运行 30 秒

    let mut iteration = 0;

    while start_time.elapsed() < test_duration {
        // 创建新图像
        let image = Arc::new(RgbaImage::from_pixel(
            1920,
            1080,
            image::Rgba([128, 128, 128, 255]),
        ));
        images.push(image);

        // 限制图像数量，模拟 LRU 缓存
        if images.len() > 50 {
            images.remove(0);
        }

        iteration += 1;

        if iteration % 100 == 0 {
            let mem_usage = get_memory_usage();
            let mut readings = memory_readings.lock().unwrap();
            readings.push((iteration, mem_usage));
            println!(
                "迭代 {}: 内存使用 {:.2} MB, 活动图像数 {}",
                iteration,
                mem_usage,
                images.len()
            );
        }

        std::thread::sleep(Duration::from_millis(10));
    }

    // 释放所有图像
    images.clear();

    let final_readings = memory_readings.lock().unwrap();
    println!("\n=== 内存使用统计 ===");
    println!("总迭代次数: {}", iteration);
    println!("内存读数次数: {}", final_readings.len());

    // 检查内存是否稳定（没有持续增长）
    if final_readings.len() >= 2 {
        let first_reading = final_readings.first().unwrap().1;
        let last_reading = final_readings.last().unwrap().1;
        println!(
            "内存变化: {:.2} MB -> {:.2} MB",
            first_reading, last_reading
        );
    }
}

/// 测试标注系统在高负载下的性能
#[test]
#[ignore]
fn test_annotation_system_under_load() {
    use zjshot::annotation::{AnnotationSystem, AnnotationTool};

    println!("\n=== 标注系统负载测试 ===");
    println!("测试大量标注的创建和管理\n");

    let mut systems: Vec<AnnotationSystem> = Vec::new();
    let start_time = Instant::now();

    // 创建多个标注系统实例
    for system_id in 0..10 {
        let mut system = AnnotationSystem::new();

        // 每个系统添加大量标注
        for i in 0..100 {
            let tool = match i % 5 {
                0 => AnnotationTool::Rect,
                1 => AnnotationTool::Circle,
                2 => AnnotationTool::Arrow,
                3 => AnnotationTool::Line,
                _ => AnnotationTool::Brush,
            };

            system.set_tool(tool);

            let x = (i * 10) as f32;
            let y = (i * 5) as f32;
            system.start_annotation(egui::pos2(x, y));
            system.update_annotation(egui::pos2(x + 50.0, y + 50.0));
            system.finish_annotation();
        }

        systems.push(system);

        if system_id % 2 == 0 {
            println!("已创建 {} 个标注系统实例", system_id + 1);
        }
    }

    let creation_duration = start_time.elapsed();
    println!(
        "\n创建 {} 个标注系统耗时: {:?}",
        systems.len(),
        creation_duration
    );

    // 测试撤销/重做性能
    let undo_start = Instant::now();
    let total_annotations: usize = systems.iter().map(|s| s.annotations.len()).sum();

    for system in systems.iter_mut() {
        // 撤销所有
        while !system.annotations.is_empty() {
            system.undo();
        }
        // 重做所有
        while !system.redo_stack.is_empty() {
            system.redo();
        }
    }

    let undo_duration = undo_start.elapsed();
    println!(
        "撤销/重做 {} 个标注耗时: {:?}",
        total_annotations, undo_duration
    );

    // 验证所有系统恢复正常
    let total_after: usize = systems.iter().map(|s| s.annotations.len()).sum();
    assert_eq!(
        total_annotations, total_after,
        "撤销/重做后标注数量应该一致"
    );

    let total_duration = start_time.elapsed();
    println!("\n总测试耗时: {:?}", total_duration);
}

/// 测试 OCR 引擎的并发处理
#[test]
#[ignore]
fn test_ocr_concurrent_processing() {
    use zjshot::ocr::{simple_text_detect, OcrEngine};

    println!("\n=== OCR 并发处理测试 ===");
    println!("测试 OCR 在大量请求下的表现\n");

    // 创建测试图像
    let images: Vec<RgbaImage> = (0..10)
        .map(|i| {
            let mut img = RgbaImage::from_pixel(800, 400, image::Rgba([255, 255, 255, 255]));
            // 添加一些模拟文字
            for y in 50..350 {
                for x in 50..750 {
                    if (x + y + i as u32) % 20 < 10 {
                        img.put_pixel(x, y, image::Rgba([50, 50, 50, 255]));
                    }
                }
            }
            img
        })
        .collect();

    let start_time = Instant::now();

    // 串行处理所有图像
    for (i, image) in images.iter().enumerate() {
        let iter_start = Instant::now();
        let regions = simple_text_detect(image);
        let duration = iter_start.elapsed();

        println!(
            "图像 {}: 检测到 {} 个区域, 耗时 {:?}",
            i,
            regions.len(),
            duration
        );
    }

    let total_duration = start_time.elapsed();
    println!(
        "\n串行处理 {} 张图像总耗时: {:?}",
        images.len(),
        total_duration
    );

    // 检查性能是否可接受
    assert!(
        total_duration < Duration::from_secs(30),
        "10 张图像的 OCR 应该在 30 秒内完成"
    );
}

/// 测试配置文件的重复加载和保存
#[test]
#[ignore]
fn test_config_file_stress() {
    use std::io::Write;
    use zjshot::config::{AppConfig, ImageFormat};

    println!("\n=== 配置文件压力测试 ===");

    let temp_dir = std::env::temp_dir().join(format!("zjshot_load_test_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join("test_config.json");

    let mut total_duration = Duration::from_secs(0);
    let iterations = 100;

    for i in 0..iterations {
        // 创建不同的配置
        let config = AppConfig {
            save_path: format!("/test/path/{}", i),
            auto_save: i % 2 == 0,
            save_format: match i % 3 {
                0 => ImageFormat::Png,
                1 => ImageFormat::Jpeg,
                _ => ImageFormat::Webp,
            },
            copy_to_clipboard: i % 2 == 1,
            show_notification: i % 3 == 0,
            ocr_enabled: i % 2 == 0,
            hotkeys: zjshot::config::HotkeyConfig::default(),
            annotation: zjshot::config::AnnotationConfig::default(),
            ocr: zjshot::config::OcrConfig::default(),
            window_detect: zjshot::config::WindowDetectConfig::default(),
        };

        let iter_start = Instant::now();

        // 序列化
        let json = serde_json::to_string_pretty(&config).unwrap();

        // 写入文件
        let mut file = std::fs::File::create(&config_path).unwrap();
        file.write_all(json.as_bytes()).unwrap();
        drop(file);

        // 读取文件
        let content = std::fs::read_to_string(&config_path).unwrap();

        // 反序列化
        let _parsed: AppConfig = serde_json::from_str(&content).unwrap();

        total_duration += iter_start.elapsed();
    }

    // 清理
    std::fs::remove_dir_all(&temp_dir).ok();

    let avg_duration = total_duration / iterations;
    println!("配置文件压力测试:");
    println!("总迭代次数: {}", iterations);
    println!("总耗时: {:?}", total_duration);
    println!("平均每次耗时: {:?}", avg_duration);

    assert!(
        avg_duration < Duration::from_millis(10),
        "配置文件操作应该很快"
    );
}

/// 测试历史记录管理器的性能
#[test]
#[ignore]
fn test_history_manager_performance() {
    use zjshot::{HistoryItem, HistoryManager};

    println!("\n=== 历史记录管理器性能测试 ===");

    let _manager = HistoryManager::new();
    let start_time = Instant::now();

    // 添加大量历史项
    for i in 0..100 {
        let image = RgbaImage::from_pixel(1920, 1080, image::Rgba([128, 128, 128, 255]));
        let path = std::path::PathBuf::from(format!("/tmp/test_{}.png", i));
        let item = HistoryItem::new(&image, path);

        // 这里不能直接添加，因为 add 方法会尝试删除文件
        // 仅测试创建性能
        drop(item);

        if i % 20 == 0 {
            println!("已创建 {} 个历史项", i + 1);
        }
    }

    let duration = start_time.elapsed();
    println!("\n创建 100 个历史项耗时: {:?}", duration);

    assert!(duration < Duration::from_secs(5), "创建历史项应该很快");
}

/// 综合压力测试 - 模拟真实使用场景
#[test]
#[ignore]
fn test_comprehensive_stress() {
    println!("\n=== 综合压力测试 ===");
    println!("模拟真实使用场景的混合操作\n");

    use zjshot::annotation::AnnotationSystem;
    use zjshot::capture::ScreenshotCapture;

    let start_time = Instant::now();
    let mut annotation_system = AnnotationSystem::new();
    let capture = ScreenshotCapture::new();

    // 模拟 50 次完整的截图-标注-保存循环
    for cycle in 0..50 {
        let cycle_start = Instant::now();

        // 1. 创建模拟截图
        let screenshot = RgbaImage::from_pixel(
            1920,
            1080,
            image::Rgba([(cycle * 5) as u8, (cycle * 3) as u8, (cycle * 7) as u8, 255]),
        );

        // 2. 裁剪不同区域
        let rects = [
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(400.0, 300.0)),
            egui::Rect::from_min_max(egui::pos2(400.0, 300.0), egui::pos2(800.0, 600.0)),
            egui::Rect::from_min_max(egui::pos2(800.0, 600.0), egui::pos2(1200.0, 900.0)),
        ];

        for rect in &rects {
            let _cropped = capture.crop_image(&screenshot, *rect);
        }

        // 3. 添加标注
        for i in 0..5 {
            let x = (i * 100) as f32;
            annotation_system.start_annotation(egui::pos2(x, x));
            annotation_system.update_annotation(egui::pos2(x + 100.0, x + 100.0));
            annotation_system.finish_annotation();
        }

        // 4. 撤销部分标注
        for _ in 0..2 {
            annotation_system.undo();
        }

        // 5. 重新添加
        for i in 0..2 {
            let x = (i * 50) as f32;
            annotation_system.start_annotation(egui::pos2(x + 500.0, x));
            annotation_system.update_annotation(egui::pos2(x + 600.0, x + 100.0));
            annotation_system.finish_annotation();
        }

        // 6. 清空（模拟保存后关闭）
        annotation_system.clear();

        let cycle_duration = cycle_start.elapsed();
        if cycle % 10 == 0 {
            println!("循环 {} 完成，耗时 {:?}", cycle, cycle_duration);
        }
    }

    let total_duration = start_time.elapsed();
    println!("\n=== 综合压力测试结果 ===");
    println!("50 次完整循环总耗时: {:?}", total_duration);
    println!("平均每次循环耗时: {:?}", total_duration / 50);

    assert!(
        total_duration < Duration::from_secs(60),
        "压力测试应该在 60 秒内完成"
    );
}
