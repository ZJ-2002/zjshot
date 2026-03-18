//! 性能基准测试
//!
//! 运行测试: cargo bench
//!
//! 需要安装 Criterion: cargo install cargo-criterion

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use image::RgbaImage;

/// 测试截图捕获性能
fn benchmark_screenshot_capture(c: &mut Criterion) {
    let mut group = c.benchmark_group("screenshot_capture");

    // 测试不同尺寸的图像处理
    for size in [(100, 100), (500, 500), (1000, 1000), (1920, 1080)].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}x{}", size.0, size.1)),
            size,
            |b, (w, h)| {
                b.iter(|| {
                    // 模拟截图捕获：创建图像
                    let img = RgbaImage::new(*w, *h);
                    black_box(img);
                });
            },
        );
    }

    group.finish();
}

/// 测试图像裁剪性能
fn benchmark_image_crop(c: &mut Criterion) {
    use zjshot::capture::ScreenshotCapture;

    let mut group = c.benchmark_group("image_crop");
    let capture = ScreenshotCapture::new();

    // 创建测试图像
    let large_image = RgbaImage::from_pixel(1920, 1080, image::Rgba([128, 128, 128, 255]));

    // 测试不同区域的裁剪
    let test_rects = [
        (
            "small",
            egui::Rect::from_min_max(egui::pos2(100.0, 100.0), egui::pos2(200.0, 200.0)),
        ),
        (
            "medium",
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(500.0, 500.0)),
        ),
        (
            "large",
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1920.0, 1080.0)),
        ),
    ];

    for (name, rect) in test_rects.iter() {
        group.bench_with_input(BenchmarkId::new("crop", name), rect, |b, rect| {
            b.iter(|| {
                let cropped = capture.crop_image(black_box(&large_image), *rect);
                black_box(cropped);
            });
        });
    }

    group.finish();
}

/// 测试 OCR 相关性能
fn benchmark_ocr_processing(c: &mut Criterion) {
    use zjshot::ocr::{simple_text_detect, OcrEngine};

    let mut group = c.benchmark_group("ocr_processing");

    // 测试不同尺寸的图像
    for (name, (w, h)) in [
        ("small", (200u32, 100u32)),
        ("medium", (800u32, 400u32)),
        ("large", (1920u32, 1080u32)),
    ]
    .iter()
    {
        let image = create_test_text_image(*w, *h);

        group.bench_with_input(
            BenchmarkId::new("simple_text_detect", name),
            &image,
            |b, img| {
                b.iter(|| {
                    let regions = simple_text_detect(black_box(img));
                    black_box(regions);
                });
            },
        );

        group.bench_with_input(BenchmarkId::new("binarize", name), &image, |b, img| {
            let gray = image::DynamicImage::ImageRgba8(img.clone()).to_luma8();
            b.iter(|| {
                let binary = OcrEngine::binarize(black_box(&gray), 128);
                black_box(binary);
            });
        });
    }

    group.finish();
}

/// 测试标注系统性能
fn benchmark_annotation_system(c: &mut Criterion) {
    use zjshot::annotation::{AnnotationSystem, AnnotationTool};

    let mut group = c.benchmark_group("annotation_system");

    // 测试添加多个标注
    group.bench_function("add_10_annotations", |b| {
        b.iter(|| {
            let mut system = AnnotationSystem::new();
            for i in 0..10 {
                let x = (i * 10) as f32;
                system.start_annotation(egui::pos2(x, x));
                system.update_annotation(egui::pos2(x + 50.0, x + 50.0));
                system.finish_annotation();
            }
            black_box(system.annotations.len());
        });
    });

    // 测试撤销/重做性能
    group.bench_function("undo_redo", |b| {
        let mut system = AnnotationSystem::new();
        for i in 0..20 {
            let x = (i * 5) as f32;
            system.start_annotation(egui::pos2(x, x));
            system.update_annotation(egui::pos2(x + 30.0, x + 30.0));
            system.finish_annotation();
        }

        b.iter(|| {
            // 撤销所有
            for _ in 0..20 {
                system.undo();
            }
            // 重做所有
            for _ in 0..20 {
                system.redo();
            }
            black_box(&system);
        });
    });

    group.finish();
}

/// 测试图像格式转换性能
fn benchmark_image_format_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_format_conversion");

    let image = RgbaImage::from_pixel(1920, 1080, image::Rgba([128, 128, 128, 255]));

    group.bench_function("rgba_to_rgb", |b| {
        b.iter(|| {
            let rgb = image::DynamicImage::ImageRgba8(black_box(image.clone())).to_rgb8();
            black_box(rgb);
        });
    });

    group.bench_function("rgba_to_luma", |b| {
        b.iter(|| {
            let gray = image::DynamicImage::ImageRgba8(black_box(image.clone())).to_luma8();
            black_box(gray);
        });
    });

    group.finish();
}

/// 测试配置序列化性能
fn benchmark_config_serialization(c: &mut Criterion) {
    use zjshot::config::AppConfig;

    let mut group = c.benchmark_group("config_serialization");

    let config = AppConfig::default();

    group.bench_function("serialize", |b| {
        b.iter(|| {
            let json = serde_json::to_string_pretty(black_box(&config));
            black_box(json);
        });
    });

    let json = serde_json::to_string_pretty(&config).unwrap();

    group.bench_function("deserialize", |b| {
        b.iter(|| {
            let parsed: Result<AppConfig, _> = serde_json::from_str(black_box(&json));
            black_box(parsed);
        });
    });

    group.finish();
}

/// 测试历史记录操作性能
fn benchmark_history_operations(c: &mut Criterion) {
    use zjshot::history::{HistoryItem, HistoryManager};

    let mut group = c.benchmark_group("history_operations");

    // 测试创建历史记录项
    group.bench_function("create_item", |b| {
        let image = RgbaImage::from_pixel(1920, 1080, image::Rgba([255, 0, 0, 255]));
        let path = std::path::PathBuf::from("/tmp/test.png");

        b.iter(|| {
            let item = HistoryItem::new(black_box(&image), black_box(path.clone()));
            black_box(item);
        });
    });

    // 测试时间格式化
    group.bench_function("format_time", |b| {
        let image = RgbaImage::from_pixel(100, 100, image::Rgba([0, 255, 0, 255]));
        let item = HistoryItem::new(&image, std::path::PathBuf::from("/tmp/test.png"));

        b.iter(|| {
            let formatted = item.formatted_time();
            black_box(formatted);
        });
    });

    group.finish();
}

/// 测试像素处理性能
fn benchmark_pixel_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("pixel_processing");

    // 测试大图像的像素遍历
    for (name, (w, h)) in [("1080p", (1920u32, 1080u32)), ("4k", (3840u32, 2160u32))].iter() {
        let image = RgbaImage::from_pixel(*w, *h, image::Rgba([128, 128, 128, 255]));

        group.bench_with_input(BenchmarkId::new("pixel_iter", name), &image, |b, img| {
            b.iter(|| {
                let mut sum: u64 = 0;
                for y in 0..img.height() {
                    for x in 0..img.width() {
                        let pixel = img.get_pixel(x, y);
                        sum += pixel[0] as u64;
                    }
                }
                black_box(sum);
            });
        });

        group.bench_with_input(BenchmarkId::new("raw_iter", name), &image, |b, img| {
            b.iter(|| {
                let mut sum: u64 = 0;
                for byte in img.as_raw().chunks(4) {
                    sum += byte[0] as u64;
                }
                black_box(sum);
            });
        });
    }

    group.finish();
}

/// 测试内存分配性能
fn benchmark_memory_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_allocation");

    for (name, size) in [
        ("small", 100usize * 100),
        ("medium", 1000 * 1000),
        ("large", 1920 * 1080),
    ]
    .iter()
    {
        group.bench_with_input(BenchmarkId::new("image_creation", name), size, |b, size| {
            let w = (*size as f64).sqrt() as u32;
            let h = w;
            b.iter(|| {
                let img = RgbaImage::new(w, h);
                black_box(img);
            });
        });
    }

    group.finish();
}

// ==================== 辅助函数 ====================

/// 创建模拟文字图像用于 OCR 测试
fn create_test_text_image(width: u32, height: u32) -> RgbaImage {
    let mut image = RgbaImage::from_pixel(width, height, image::Rgba([255, 255, 255, 255]));

    // 绘制几条模拟文字行
    let line_height = height / 10;
    for row in 0..5 {
        let y_start = 20 + row * (line_height as u32 + 10);
        for y in y_start..y_start + line_height {
            for x in 10..width - 10 {
                // 模拟文字的像素化模式
                if (x / 5) % 2 == (y % 2) {
                    image.put_pixel(x, y, image::Rgba([30, 30, 30, 255]));
                }
            }
        }
    }

    image
}

criterion_group!(
    benches,
    benchmark_screenshot_capture,
    benchmark_image_crop,
    benchmark_ocr_processing,
    benchmark_annotation_system,
    benchmark_image_format_conversion,
    benchmark_config_serialization,
    benchmark_history_operations,
    benchmark_pixel_processing,
    benchmark_memory_allocation
);
criterion_main!(benches);
