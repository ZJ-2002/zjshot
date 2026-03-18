//! ZjShot - A lightweight, fast screenshot tool for Linux and Windows
//!
//! This library provides screenshot capture, annotation, OCR, and pin features.
//!
//! ## OCR 延迟加载
//!
//! OCR 引擎支持延迟加载和内存自动释放：
//!
//! ```rust,ignore
//! use zjshot::ocr::OcrEngine;
//!
//! // 获取引擎实例（模型未加载）
//! let engine = OcrEngine::get_instance();
//!
//! // 首次使用时自动加载模型
//! let text = engine.recognize(&image)?;
//!
//! // 查看内存使用情况
//! let stats = engine.get_stats();
//! println!("Memory: {}", stats.memory_formatted);
//! ```

pub mod annotation;
pub mod auto_save;
pub mod capture;
pub mod clipboard;
pub mod config;
pub mod db;
pub mod history;
pub mod input_simulator;
pub mod layout_restore;
pub mod ocr;
pub mod ocr_popup;
pub mod pin;
pub mod pipewire_capture;
pub mod scroll_capture;
pub mod smart_filename;

/// Image utilities module for pixel buffer manipulation and conversion.
///
/// This module provides helper functions for:
/// - Converting raw pixel buffers to RGBA format
/// - Cropping pixel buffers with proper stride handling
/// - Calculating aligned strides for GPU compatibility
/// - Creating compact buffers without padding
pub mod image_utils;

// Recording module is only available with the "recording" feature
#[cfg(feature = "recording")]
pub mod recording;

// GPU encoder module for hardware accelerated video encoding
#[cfg(feature = "recording")]
pub mod gpu_encoder;

// Portal module for Wayland support (Linux only)
#[cfg(target_os = "linux")]
pub mod portal;

// Tray module is only available with the "tray" feature
#[cfg(feature = "tray")]
pub mod tray;

// Window detection module
pub mod window_detect;

// UI 模块在 main.rs 中定义，因为它需要引用 main.rs 中的类型

// Re-export commonly used types
pub use annotation::AnnotationSystem;
pub use auto_save::{AutoSaveManager, ImageFormat, SaveConfig, SaveResult};
pub use capture::ScreenshotCapture;
pub use config::{AppConfig, OcrConfig};
pub use db::{create_thumbnail, load_thumbnails_async, Database, HistoryItem};
pub use history::HistoryManager;
pub use input_simulator::{InputBackend, InputSimulator, ScrollInputHandler};
pub use ocr::OcrEngine;
pub use pin::PinManager;
pub use scroll_capture::{ScrollCaptureController, ScrollCaptureState, ScrollMode, ScrollProgress};

// Re-export image_utils types
pub use image_utils::{
    calculate_aligned_stride,
    create_compact_buffer,
    crop_pixel_buffer,
    stride_buffer_to_rgba,
};

// Re-export ocr_popup types
pub use ocr_popup::{
    OcrResultWindow,
    OcrWindowResponse,
};

// Re-export GPU encoder types (when recording feature is enabled)
#[cfg(feature = "recording")]
pub use gpu_encoder::{EncoderType, GpuEncoder, GpuEncoderInfo};
