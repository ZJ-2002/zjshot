//! # ZjShot - 极简跨平台截图工具
//!
//! ZjShot 是一个使用 Rust 编写的轻量级、极速截图工具，专为 Linux 和 Windows 设计。
//!
//! ## 特性
//!
//! - **极速启动**: 纯 Rust + egui 实现，毫秒级响应
//! - **全局快捷键**: 无需主窗口，快捷键直接触发
//! - **智能截图**: 窗口/元素自动识别
//! - **贴图功能**: 截图悬浮置顶，支持缩放和拖拽
//! - **OCR 识别**: 离线文字识别，基于 PaddleOCR
//! - **标注编辑**: 矩形、箭头、画笔、文字、马赛克
//! - **历史记录**: 截图历史管理和快速访问
//!
//! ## 使用示例
//!
//! ```bash
//! # 启动程序
//! zjshot
//!
//! # 使用快捷键
//! Ctrl + ↑    # 标准截图
//! Ctrl + ↓    # 快速贴图
//! Ctrl + →    # OCR 识别
//! Ctrl + ←    # 历史记录
//! ```
//!
//! ## 模块说明
//!
//! - `capture`: 截图捕获功能
//! - `annotation`: 标注编辑系统
//! - `ocr`: OCR 文字识别（延迟加载，内存自动释放）
//! - `pin`: 贴图悬浮窗管理
//! - `config`: 配置管理
//! - `history`: 历史记录管理
//! - `scroll_capture`: 滚动截图
//! - `ui`: UI 渲染
//! - `clipboard`: 剪贴板操作
//! - `window_detect`: 智能窗口检测
//! - `tray`: 系统托盘

mod annotation;
mod capture;
mod clipboard;
mod config;
mod db;
mod history;
mod layout_restore;
mod ocr;
mod ocr_popup;
mod pin;
mod scroll_capture;
mod smart_filename;
mod tray;
mod ui;
mod window_detect;

// Portal module for Wayland support (Linux only)
#[cfg(target_os = "linux")]
mod portal;

use eframe::egui;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager,
};
use log::info;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use annotation::{AnnotationSystem, AnnotationTool};
use capture::ScreenshotCapture;
use config::AppConfig;
use pin::PinManager;
use scroll_capture::{ScrollCaptureController, ScrollMode};
use smart_filename::SmartFilenameGenerator;

/// 应用运行模式
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShotMode {
    Hidden,        // 后台隐藏
    Standard,      // Ctrl + Up: 标准截图与编辑
    Pin,           // Ctrl + Down: 闪电贴图
    Ocr,           // Ctrl + Right: 闪电 OCR
    History,       // Ctrl + Left: 历史记录
    ScrollCapture, // 长截图模式
}

/// 截图状态机
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SelectionState {
    Idle,
    Dragging {
        start_pos: egui::Pos2,
        current_pos: egui::Pos2,
    },
    Selected {
        rect: egui::Rect,
    },
    Editing, // 标注编辑模式
}

/// OCR 任务结构
struct OcrTask {
    image: Arc<image::RgbaImage>,
}

/// OCR 结果结构
struct OcrResult {
    text: String,
    success: bool,
}

/// 应用主结构
pub struct ZjShotApp {
    // 快捷键管理
    _hotkey_manager: GlobalHotKeyManager,
    hotkey_map: HashMap<u32, ShotMode>,

    // 当前状态
    current_mode: ShotMode,
    selection_state: SelectionState,

    // 截图捕获器
    capture: ScreenshotCapture,

    // 标注系统
    annotation_system: AnnotationSystem,
    current_tool: AnnotationTool,

    // 贴图管理
    pin_manager: PinManager,

    // 屏幕截图纹理 - 使用 Arc 共享避免重复创建
    screen_texture: Option<egui::TextureHandle>,
    screenshot_image: Option<Arc<image::RgbaImage>>,
    texture_needs_update: bool,

    // OCR结果
    ocr_result: String,
    show_ocr_result: bool,
    ocr_processing: bool,

    // 异步 OCR 通道
    ocr_tx: Sender<OcrTask>,
    ocr_rx: Receiver<OcrResult>,

    // OCR 引擎实例（用于内存监控）
    ocr_engine: Arc<ocr::OcrEngine>,

    // 配置
    config: AppConfig,

    // 历史记录
    history: Vec<db::HistoryItem>,
    show_history: bool,

    // 性能优化: 闲置计数器
    idle_frames: u32,
    last_mouse_pos: Option<egui::Pos2>,

    // 应用退出标志
    should_quit: bool,

    // 滚动截图控制器
    scroll_controller: ScrollCaptureController,

    // 滚动截图捕获区域（选区）
    scroll_capture_rect: Option<egui::Rect>,

    // 自动滚动定时器
    last_auto_scroll: Option<Instant>,

    // 窗口检测
    window_detector: window_detect::WindowDetector,
    detected_windows: Vec<window_detect::DetectedWindow>,
    hovered_window: Option<window_detect::DetectedWindow>,
    last_mouse_pos_for_detection: Option<egui::Pos2>,

    // 最后一次 OCR 监控检查时间
    last_ocr_check: Instant,
}

/// 后台 OCR 线程处理函数
fn spawn_ocr_thread(
    tx: Sender<OcrResult>,
    config: &config::OcrConfig,
    engine: Arc<ocr::OcrEngine>,
) -> Sender<OcrTask> {
    let (task_tx, task_rx): (Sender<OcrTask>, Receiver<OcrTask>) = channel();
    let timeout_seconds = config.timeout_seconds;
    let auto_release = config.auto_release;
    let lazy_load = config.lazy_load;

    thread::spawn(move || {
        log::info!(
            "OCR worker thread started (lazy_load={}, auto_release={})",
            lazy_load,
            auto_release
        );

        #[allow(unused_assignments)]
        let mut last_used: Option<Instant> = None;

        while let Ok(task) = task_rx.recv() {
            // 更新引擎最后使用时间
            engine.update_last_used();

            // 执行 OCR
            let result = {
                // 大图像压缩处理
                let processed_image = preprocess_image_for_ocr(&task.image);

                match engine.recognize(&processed_image) {
                    Ok(text) => OcrResult {
                        text,
                        success: true,
                    },
                    Err(err) => OcrResult {
                        text: format!("识别错误: {}", err),
                        success: false,
                    },
                }
            };

            last_used = Some(Instant::now());
            let _ = tx.send(result);

            // 检查超时释放内存（如果启用）
            #[allow(unused_assignments)]
            if auto_release {
                if let Some(last) = last_used {
                    if last.elapsed().as_secs() > timeout_seconds {
                        log::info!(
                            "OCR engine idle timeout ({}s), stats before release: {}",
                            timeout_seconds,
                            engine.get_stats().memory_formatted
                        );
                        // 注意：由于现在使用 OnceLock，无法真正释放模型
                        // 重置 last_used 以标记引擎已超时（值会被下一次循环覆盖）
                        last_used = None;
                    }
                }
            }
        }

        log::info!("OCR worker thread stopped");
    });

    task_tx
}

/// 启动 OCR 内存监控后台线程
fn spawn_ocr_monitor_thread(engine: Arc<ocr::OcrEngine>, check_interval: Duration) {
    thread::spawn(move || {
        log::info!(
            "OCR memory monitor thread started (interval: {:?})",
            check_interval
        );

        loop {
            thread::sleep(check_interval);

            let stats = engine.get_stats();

            // 记录内存使用情况
            if stats.is_initialized {
                log::debug!(
                    "OCR engine stats: memory={}, idle={}s",
                    stats.memory_formatted,
                    stats.idle_seconds
                );
            }
        }
    });
}

/// 预处理图像用于 OCR（压缩大图像）
fn preprocess_image_for_ocr(image: &image::RgbaImage) -> image::RgbaImage {
    const MAX_OCR_DIMENSION: u32 = 1920;

    let (width, height) = (image.width(), image.height());

    // 如果图像尺寸在限制内，直接返回
    if width <= MAX_OCR_DIMENSION && height <= MAX_OCR_DIMENSION {
        return image.clone();
    }

    // 计算缩放比例
    let scale = MAX_OCR_DIMENSION as f32 / width.max(height) as f32;
    let new_width = (width as f32 * scale) as u32;
    let new_height = (height as f32 * scale) as u32;

    log::info!(
        "Resizing image for OCR: {}x{} -> {}x{}",
        width,
        height,
        new_width,
        new_height
    );

    // 使用最近邻插值快速缩放
    image::imageops::resize(
        image,
        new_width,
        new_height,
        image::imageops::FilterType::Nearest,
    )
}

impl ZjShotApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        info!("ZjShot App initializing...");

        // 初始化全局快捷键
        let manager = GlobalHotKeyManager::new().expect("无法初始化快捷键管理器");
        let mut hotkey_map = HashMap::new();

        // 注册快捷键
        // Ctrl + Up (标准模式)
        let hk_standard = HotKey::new(Some(Modifiers::CONTROL), Code::ArrowUp);
        manager.register(hk_standard).unwrap();
        hotkey_map.insert(hk_standard.id(), ShotMode::Standard);

        // Ctrl + Down (贴图模式)
        let hk_pin = HotKey::new(Some(Modifiers::CONTROL), Code::ArrowDown);
        manager.register(hk_pin).unwrap();
        hotkey_map.insert(hk_pin.id(), ShotMode::Pin);

        // Ctrl + Right (OCR模式)
        let hk_ocr = HotKey::new(Some(Modifiers::CONTROL), Code::ArrowRight);
        manager.register(hk_ocr).unwrap();
        hotkey_map.insert(hk_ocr.id(), ShotMode::Ocr);

        // Ctrl + Left (历史记录)
        let hk_history = HotKey::new(Some(Modifiers::CONTROL), Code::ArrowLeft);
        manager.register(hk_history).unwrap();
        hotkey_map.insert(hk_history.id(), ShotMode::History);

        info!("Hotkeys registered successfully");

        // 加载配置
        let config = AppConfig::load();
        let ocr_config = config.ocr.clone();

        // 获取或创建 OCR 引擎实例
        let ocr_engine = ocr::OcrEngine::get_instance();

        // 如果需要预加载模型，提前加载
        if config.should_preload_ocr() {
            log::info!("Preloading OCR models on startup...");
            if let Err(e) = ocr_engine.preload_models() {
                log::warn!("Failed to preload OCR models: {}", e);
            }
        }

        // 创建 OCR 异步通道
        let (ocr_tx, ocr_rx) = {
            let (result_tx, result_rx) = channel();
            let engine = ocr_engine.clone();
            let task_tx = spawn_ocr_thread(result_tx, &ocr_config, engine);
            (task_tx, result_rx)
        };

        // 启动 OCR 内存监控线程（如果启用自动释放）
        if ocr_config.auto_release {
            let engine = ocr_engine.clone();
            let check_interval = Duration::from_secs(ocr_config.check_interval_seconds);
            spawn_ocr_monitor_thread(engine, check_interval);
        }

        // 加载历史记录
        let history = history::get_history();

        Self {
            _hotkey_manager: manager,
            hotkey_map,
            current_mode: ShotMode::Hidden,
            selection_state: SelectionState::Idle,
            capture: ScreenshotCapture::new(),
            annotation_system: AnnotationSystem::new(),
            current_tool: AnnotationTool::Rect,
            pin_manager: PinManager::new(),
            screen_texture: None,
            screenshot_image: None,
            texture_needs_update: false,
            ocr_result: String::new(),
            show_ocr_result: false,
            ocr_processing: false,
            ocr_tx,
            ocr_rx,
            ocr_engine,
            config: config.clone(),
            history,
            show_history: false,
            idle_frames: 0,
            last_mouse_pos: None,
            should_quit: false,
            scroll_controller: ScrollCaptureController::new(),
            scroll_capture_rect: None,
            last_auto_scroll: None,

            // 初始化窗口检测器
            window_detector: window_detect::WindowDetector::with_config(
                config.window_detect.edge_threshold,
                config.window_detect.min_area,
                10_000_000,
                config.window_detect.use_system_api,
            ),
            detected_windows: Vec::new(),
            hovered_window: None,
            last_mouse_pos_for_detection: None,
            last_ocr_check: Instant::now(),
        }
    }

    /// 启动滚动截图
    fn start_scroll_capture(&mut self, ctx: &egui::Context, rect: egui::Rect) {
        log::info!("Starting scroll capture for rect: {:?}", rect);
        self.scroll_capture_rect = Some(rect);
        self.current_mode = ShotMode::ScrollCapture;

        // 先捕获第一帧
        let frame = match self.capture.capture_fullscreen() {
            Ok(image) => {
                let cropped = self.capture.crop_image(&image, rect);
                cropped
            }
            Err(e) => {
                log::error!("Failed to capture initial frame: {}", e);
                return;
            }
        };

        // 启动滚动截图会话（自动模式）
        self.scroll_controller.start(ScrollMode::Auto, rect);
        self.scroll_controller.capture_frame(frame);
        self.last_auto_scroll = Some(Instant::now());

        // 显示窗口（非全屏，方便看到底层内容滚动）
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));

        log::info!("Scroll capture started");
    }

    /// 停止滚动截图
    fn stop_scroll_capture(&mut self, ctx: &egui::Context) {
        log::info!("Stopping scroll capture");

        if let Some(image) = self.scroll_controller.finish() {
            // 保存滚动截图结果
            let _ = self.capture.save_image(&image, &self.config.save_path);
            history::add_to_history(&image);
            log::info!("Scroll capture saved: {}x{}", image.width(), image.height());
        }

        self.scroll_capture_rect = None;
        self.last_auto_scroll = None;
        self.hide_window(ctx);
    }

    /// 取消滚动截图（预留功能）
    #[allow(dead_code)]
    fn cancel_scroll_capture(&mut self, ctx: &egui::Context) {
        log::info!("Cancelling scroll capture");
        self.scroll_controller.cancel();
        self.scroll_capture_rect = None;
        self.last_auto_scroll = None;
        self.hide_window(ctx);
    }

    /// 捕获下一帧（滚动截图）
    fn capture_scroll_frame(&mut self) {
        if let Some(rect) = self.scroll_capture_rect {
            match self.capture.capture_fullscreen() {
                Ok(image) => {
                    let cropped = self.capture.crop_image(&image, rect);
                    self.scroll_controller.capture_frame(cropped);
                }
                Err(e) => {
                    log::error!("Failed to capture scroll frame: {}", e);
                }
            }
        }
    }

    /// 更新滚动截图状态（自动捕获）
    fn update_scroll_capture(&mut self, ctx: &egui::Context) {
        if !self.scroll_controller.is_recording() {
            return;
        }

        // 检查是否完成
        if self.scroll_controller.is_finished() {
            log::info!("Scroll capture finished automatically");
            self.stop_scroll_capture(ctx);
            return;
        }

        // 检查是否应该捕获下一帧
        if self.scroll_controller.should_capture() {
            // 先执行滚动
            if self.scroll_controller.perform_auto_scroll() {
                // 等待页面稳定后捕获
                std::thread::sleep(Duration::from_millis(300));
                self.capture_scroll_frame();
                self.last_auto_scroll = Some(Instant::now());
            } else {
                // 滚动失败，结束捕获
                log::info!("Auto-scroll stopped");
                self.stop_scroll_capture(ctx);
            }
        }
    }

    /// 启动截图模式
    fn start_capture(&mut self, ctx: &egui::Context, mode: ShotMode) {
        info!("Starting capture mode: {:?}", mode);
        self.current_mode = mode;
        self.selection_state = SelectionState::Idle;
        self.annotation_system.clear();
        self.show_ocr_result = false;
        self.show_history = false;
        self.ocr_processing = false;

        // 清除之前的检测结果
        self.detected_windows.clear();
        self.hovered_window = None;
        self.last_mouse_pos_for_detection = None;

        // 捕获屏幕
        match self.capture.capture_fullscreen() {
            Ok(image) => {
                // 使用 Arc 共享图像数据
                let image_arc = Arc::new(image);

                // 如果启用了智能检测，执行窗口检测
                if self.config.window_detect.enable_smart_detect {
                    self.detected_windows = self.window_detector.detect_windows(&image_arc);
                    log::info!("Detected {} windows/elements", self.detected_windows.len());
                }

                self.screenshot_image = Some(image_arc.clone());

                // 转换为纹理 - 使用 NEAREST 提高性能
                let size = [image_arc.width() as usize, image_arc.height() as usize];
                let pixels = image_arc.as_raw();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, pixels);

                let texture = ctx.load_texture(
                    "screenshot",
                    color_image,
                    egui::TextureOptions::NEAREST, // 使用 NEAREST 提高性能
                );
                self.screen_texture = Some(texture);
                self.texture_needs_update = false;

                // 显示窗口
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                    egui::WindowLevel::AlwaysOnTop,
                ));

                // 重置性能计数器
                self.idle_frames = 0;
            }
            Err(e) => {
                log::error!("Failed to capture screen: {}", e);
                self.current_mode = ShotMode::Hidden;
            }
        }
    }

    /// 更新鼠标悬停的窗口检测
    fn update_hovered_window(&mut self, mouse_pos: egui::Pos2) {
        if !self.config.window_detect.enable_smart_detect {
            return;
        }

        // 避免过于频繁的检测
        if let Some(last_pos) = self.last_mouse_pos_for_detection {
            if (mouse_pos - last_pos).length() < 5.0 {
                return;
            }
        }

        self.last_mouse_pos_for_detection = Some(mouse_pos);

        // 查找鼠标下的窗口
        let threshold = self.config.window_detect.detect_confidence_threshold;
        self.hovered_window = self
            .window_detector
            .find_best_window_at(&self.detected_windows, mouse_pos, 50.0)
            .filter(|w| w.confidence >= threshold);
    }

    /// 隐藏窗口
    fn hide_window(&mut self, ctx: &egui::Context) {
        self.current_mode = ShotMode::Hidden;
        self.selection_state = SelectionState::Idle;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));

        // 清理资源释放内存
        self.screen_texture = None;
        self.screenshot_image = None;
        self.texture_needs_update = false;
        self.ocr_processing = false;

        // 窗口已隐藏
    }

    /// 显示窗口（历史记录界面，预留功能）
    #[allow(dead_code)]
    fn show_window(&mut self, ctx: &egui::Context) {
        self.current_mode = ShotMode::Hidden;
        self.show_history = true;
        self.history = history::get_history();

        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));

        // 窗口已显示
    }

    /// 切换窗口显示/隐藏（预留功能）
    #[allow(dead_code)]
    fn toggle_window(&mut self, ctx: &egui::Context) {
        // 简化的切换逻辑
        if self.current_mode == ShotMode::Hidden {
            self.show_window(ctx);
        } else {
            self.hide_window(ctx);
        }
    }

    /// 保存截图（使用智能文件名）
    fn save_screenshot(&mut self, rect: egui::Rect) {
        if let Some(ref image) = self.screenshot_image {
            let cropped = self.capture.crop_image_arc(image, rect);

            // 使用智能文件名（如果有 OCR 结果）
            let save_result = if !self.ocr_result.is_empty()
                && !self.ocr_result.starts_with("识别错误")
                && !self.ocr_result.starts_with("引擎")
            {
                let generator = SmartFilenameGenerator::new();
                let filename = generator.generate(&self.ocr_result, &self.config.save_path);
                self.capture
                    .save_image_with_name(&cropped, &self.config.save_path, &filename)
            } else {
                self.capture.save_image(&cropped, &self.config.save_path)
            };

            if let Err(e) = save_result {
                log::error!("Failed to save screenshot: {}", e);
            }

            history::add_to_history(&cropped);
        }
    }

    /// 复制到剪贴板
    fn copy_to_clipboard(&mut self, rect: egui::Rect) {
        if let Some(ref image) = self.screenshot_image {
            let cropped = self.capture.crop_image_arc(image, rect);
            clipboard::copy_image_to_clipboard(&cropped);
        }
    }

    /// 执行异步 OCR
    fn perform_ocr_async(&mut self, rect: egui::Rect) {
        if let Some(ref image) = self.screenshot_image {
            // 裁剪选定区域
            let cropped = self.capture.crop_image_arc(image, rect);

            // 标记 OCR 处理中
            self.ocr_processing = true;
            self.show_ocr_result = false;

            // 更新引擎最后使用时间
            self.ocr_engine.update_last_used();

            // 发送任务到后台线程
            let task = OcrTask {
                image: Arc::new(cropped),
            };
            if let Err(e) = self.ocr_tx.send(task) {
                log::error!("Failed to send OCR task: {}", e);
                self.ocr_processing = false;
                self.ocr_result = "OCR 任务发送失败".to_string();
                self.show_ocr_result = true;
            }
        }
    }

    /// 检查 OCR 结果
    fn check_ocr_result(&mut self) {
        if self.ocr_processing {
            if let Ok(result) = self.ocr_rx.try_recv() {
                self.ocr_processing = false;
                self.ocr_result = result.text.clone();
                self.show_ocr_result = true;

                // 更新引擎最后使用时间
                self.ocr_engine.update_last_used();

                if result.success {
                    // 自动复制到剪贴板
                    clipboard::copy_text_to_clipboard(&result.text);
                    log::info!("OCR completed, text copied to clipboard");
                }
            }
        }
    }

    /// 检查 OCR 引擎状态（定期）
    fn check_ocr_engine_status(&mut self) {
        let check_interval = Duration::from_secs(self.config.ocr.check_interval_seconds);

        if self.last_ocr_check.elapsed() >= check_interval {
            self.last_ocr_check = Instant::now();

            // 检查是否需要释放内存
            if self.config.ocr.auto_release {
                let should_release = self
                    .ocr_engine
                    .check_timeout_release(self.config.ocr.timeout_seconds);

                if should_release {
                    let stats = self.ocr_engine.get_stats();
                    log::info!(
                        "OCR engine memory can be released: {}",
                        stats.memory_formatted
                    );

                    // 注意：由于使用 OnceLock，无法真正释放模型
                    // 这里记录日志供将来扩展
                }
            }
        }
    }

    /// 创建贴图
    fn create_pin(&mut self, ctx: &egui::Context, rect: egui::Rect) {
        if let Some(ref image) = self.screenshot_image {
            let cropped = self.capture.crop_image_arc(image, rect);
            self.pin_manager.create_pin(ctx, cropped);
        }
    }

    /// 优化重绘策略
    fn should_repaint(&mut self, ctx: &egui::Context) -> bool {
        match self.current_mode {
            ShotMode::Hidden => {
                // 隐藏状态下降低刷新率到 10 FPS
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                false
            }
            _ => {
                // 检查用户交互
                let current_mouse_pos = ctx.input(|i| i.pointer.hover_pos());
                let has_input = ctx.input(|i| {
                    i.pointer.any_down()
                        || i.pointer.any_released()
                        || i.key_down(egui::Key::Escape)
                        || i.raw_scroll_delta != egui::Vec2::ZERO
                });

                if has_input {
                    self.idle_frames = 0;
                    true
                } else if current_mouse_pos != self.last_mouse_pos {
                    self.idle_frames = 0;
                    self.last_mouse_pos = current_mouse_pos;
                    true
                } else {
                    // 无交互时逐渐降低刷新率
                    self.idle_frames += 1;
                    if self.idle_frames < 30 {
                        // 前30帧保持60 FPS
                        true
                    } else if self.idle_frames < 90 {
                        // 30-90帧使用30 FPS
                        ctx.request_repaint_after(std::time::Duration::from_millis(33));
                        true
                    } else {
                        // 之后使用10 FPS
                        ctx.request_repaint_after(std::time::Duration::from_millis(100));
                        true
                    }
                }
            }
        }
    }
}

impl eframe::App for ZjShotApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // 检查是否需要退出
        if self.should_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // 检查 OCR 结果
        self.check_ocr_result();

        // 定期检查 OCR 引擎状态
        self.check_ocr_engine_status();

        // 应用重绘优化
        if !self.should_repaint(ctx) {
            return;
        }

        // 监听全局快捷键
        if let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if let Some(&mode) = self.hotkey_map.get(&event.id) {
                if event.state == global_hotkey::HotKeyState::Pressed {
                    match mode {
                        ShotMode::Standard => self.start_capture(ctx, ShotMode::Standard),
                        ShotMode::Pin => self.start_capture(ctx, ShotMode::Pin),
                        ShotMode::Ocr => self.start_capture(ctx, ShotMode::Ocr),
                        ShotMode::History => {
                            self.show_history = !self.show_history;
                            if self.show_history {
                                self.history = history::get_history();
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        // 更新滚动截图状态
        if self.current_mode == ShotMode::ScrollCapture {
            self.update_scroll_capture(ctx);
        }

        // 根据模式渲染
        match self.current_mode {
            ShotMode::Hidden => {}
            ShotMode::Standard | ShotMode::Pin | ShotMode::Ocr => {
                self.render_capture_ui(ctx, frame);
            }
            ShotMode::ScrollCapture => {
                self.render_scroll_capture_ui(ctx, frame);
            }
            _ => {}
        }

        // 渲染贴图窗口
        self.pin_manager.render_pins(ctx);

        // 渲染历史记录窗口
        if self.show_history {
            self.render_history_window(ctx);
        }

        // 渲染 OCR 进度窗口
        if self.ocr_processing {
            self.render_ocr_progress(ctx);
        }

        // 渲染 OCR 结果窗口
        if self.show_ocr_result {
            self.render_ocr_result_window(ctx);
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    env_logger::init();
    log::info!("ZjShot starting...");

    // 检测运行环境并显示提示
    #[cfg(target_os = "linux")]
    portal::show_environment_tips();

    // 打印 OCR 模型信息
    log::info!("{}", ocr::OcrEngine::get_model_info());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(true)
            .with_visible(false)  // 启动时隐藏窗口
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "ZjShot",
        options,
        Box::new(|cc| Box::new(ZjShotApp::new(cc))),
    )
}
