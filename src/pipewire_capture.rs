//! PipeWire 视频流捕获模块
//!
//! 本模块提供基于 PipeWire 的屏幕视频流捕获功能，主要用于：
//! - Wayland 环境下的高性能视频录制
//! - DMA-BUF 零拷贝视频捕获
//! - 配合 xdg-desktop-portal 实现安全授权
//!
//! # 注意事项
//!
//! 需要以下条件才能正常工作：
//! 1. Linux 系统（Wayland 或 X11）
//! 2. PipeWire 服务运行
//! 3. xdg-desktop-portal 和对应的后端
//! 4. 用户授权访问屏幕录制
//!
//! # 架构设计
//!
//! ```
//! App -> Portal (ScreenCast) -> PipeWire -> Buffer -> Encoder -> File
//! ```

use anyhow::{Context, Result};
use image::RgbaImage;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// PipeWire 录制配置
#[derive(Debug, Clone)]
pub struct RecorderConfig {
    /// 目标帧率
    pub fps: u32,
    /// 目标宽度（0 表示使用屏幕原生宽度）
    pub width: u32,
    /// 目标高度（0 表示使用屏幕原生高度）
    pub height: u32,
    /// 是否使用 DMA-BUF（零拷贝）
    pub use_dma_buf: bool,
    /// 是否捕获光标
    pub capture_cursor: bool,
    /// 最大录制时长（秒，0 表示无限制）
    pub max_duration_secs: u64,
    /// 录制区域（None 表示全屏）
    pub capture_rect: Option<egui::Rect>,
    /// 输出格式
    pub output_format: OutputFormat,
}

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// MP4 (H.264)
    Mp4,
    /// WebM (VP9)
    WebM,
    /// GIF
    Gif,
    /// 原始帧序列（用于调试）
    RawFrames,
}

impl Default for RecorderConfig {
    fn default() -> Self {
        Self {
            fps: 30,
            width: 0,
            height: 0,
            use_dma_buf: true,
            capture_cursor: true,
            max_duration_secs: 0,
            capture_rect: None,
            output_format: OutputFormat::Mp4,
        }
    }
}

/// 录制状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecorderState {
    /// 空闲
    Idle,
    /// 等待用户授权
    AwaitingPermission,
    /// 正在建立 PipeWire 连接
    Connecting,
    /// 录制中
    Recording,
    /// 暂停
    Paused,
    /// 停止中
    Stopping,
    /// 已完成
    Finished,
    /// 错误
    Error,
}

impl std::fmt::Display for RecorderState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecorderState::Idle => write!(f, "空闲"),
            RecorderState::AwaitingPermission => write!(f, "等待授权"),
            RecorderState::Connecting => write!(f, "连接中"),
            RecorderState::Recording => write!(f, "录制中"),
            RecorderState::Paused => write!(f, "已暂停"),
            RecorderState::Stopping => write!(f, "停止中"),
            RecorderState::Finished => write!(f, "已完成"),
            RecorderState::Error => write!(f, "错误"),
        }
    }
}

/// 视频帧数据
#[derive(Debug, Clone)]
pub struct VideoFrame {
    /// 帧序号
    pub sequence: u64,
    /// 时间戳（微秒）
    pub timestamp_us: u64,
    /// 宽度
    pub width: u32,
    /// 高度
    pub height: u32,
    /// 步长（每行字节数）
    pub stride: u32,
    /// 帧数据
    pub data: FrameData,
}

/// 帧数据类型
#[derive(Debug, Clone)]
pub enum FrameData {
    /// RGBA 像素数据（CPU 内存）
    Rgba(Vec<u8>),
    /// BGRA 像素数据（需要转换）
    Bgra(Vec<u8>),
    /// RGB 像素数据
    Rgb(Vec<u8>),
    /// YUV 420 数据 (Y, U, V 平面)
    Yuv420 {
        y: Vec<u8>,
        u: Vec<u8>,
        v: Vec<u8>,
        y_stride: usize,
        uv_stride: usize,
    },
    /// YUV 422 数据
    Yuv422 {
        y: Vec<u8>,
        u: Vec<u8>,
        v: Vec<u8>,
        y_stride: usize,
        uv_stride: usize,
    },
}

impl VideoFrame {
    /// 获取指定区域的裁剪帧
    ///
    /// 从全屏帧中裁剪出指定区域的像素数据
    pub fn crop(&self, rect: &egui::Rect) -> Option<VideoFrame> {
        let rect_x = rect.min.x.max(0.0) as u32;
        let rect_y = rect.min.y.max(0.0) as u32;
        let rect_w = (rect.max.x - rect.min.x).min(self.width as f32) as u32;
        let rect_h = (rect.max.y - rect.min.y).min(self.height as f32) as u32;

        match &self.data {
            FrameData::Rgba(data) => {
                // 处理 Stride 对齐 - 源数据可能有额外的填充字节
                let mut cropped = Vec::with_capacity((rect_w * rect_h * 4) as usize);
                
                for y in rect_y..(rect_y + rect_h) {
                    if y >= self.height {
                        break;
                    }
                    // 计算源行起始位置（考虑 Stride）
                    let src_row_start = (y * self.stride + rect_x * 4) as usize;
                    let row_bytes = (rect_w * 4) as usize;
                    
                    if src_row_start + row_bytes <= data.len() {
                        cropped.extend_from_slice(&data[src_row_start..src_row_start + row_bytes]);
                    }
                }

                Some(VideoFrame {
                    sequence: self.sequence,
                    timestamp_us: self.timestamp_us,
                    width: rect_w,
                    height: rect_h,
                    stride: rect_w * 4,
                    data: FrameData::Rgba(cropped),
                })
            }
            FrameData::Bgra(data) => {
                // 类似处理，但保持 BGRA 格式
                let mut cropped = Vec::with_capacity((rect_w * rect_h * 4) as usize);
                
                for y in rect_y..(rect_y + rect_h) {
                    if y >= self.height {
                        break;
                    }
                    let src_row_start = (y * self.stride + rect_x * 4) as usize;
                    let row_bytes = (rect_w * 4) as usize;
                    
                    if src_row_start + row_bytes <= data.len() {
                        cropped.extend_from_slice(&data[src_row_start..src_row_start + row_bytes]);
                    }
                }

                Some(VideoFrame {
                    sequence: self.sequence,
                    timestamp_us: self.timestamp_us,
                    width: rect_w,
                    height: rect_h,
                    stride: rect_w * 4,
                    data: FrameData::Bgra(cropped),
                })
            }
            FrameData::Rgb(data) => {
                let mut cropped = Vec::with_capacity((rect_w * rect_h * 3) as usize);
                let src_stride = self.stride.max(rect_x * 3);
                
                for y in rect_y..(rect_y + rect_h) {
                    if y >= self.height {
                        break;
                    }
                    let src_row_start = (y * src_stride + rect_x * 3) as usize;
                    let row_bytes = (rect_w * 3) as usize;
                    
                    if src_row_start + row_bytes <= data.len() {
                        cropped.extend_from_slice(&data[src_row_start..src_row_start + row_bytes]);
                    }
                }

                Some(VideoFrame {
                    sequence: self.sequence,
                    timestamp_us: self.timestamp_us,
                    width: rect_w,
                    height: rect_h,
                    stride: rect_w * 3,
                    data: FrameData::Rgb(cropped),
                })
            }
            FrameData::Yuv420 { y, u, v, y_stride, uv_stride } => {
                // YUV 420 裁剪 - UV 是半分辨率
                let y_start_x = rect_x as usize;
                let y_start_y = rect_y as usize;
                let y_width = rect_w as usize;
                let y_height = rect_h as usize;
                let uv_start_x = y_start_x / 2;
                let uv_start_y = y_start_y / 2;
                let uv_width = (y_width + 1) / 2;
                let uv_height = (y_height + 1) / 2;

                let mut cropped_y = Vec::with_capacity(y_width * y_height);
                let mut cropped_u = Vec::with_capacity(uv_width * uv_height);
                let mut cropped_v = Vec::with_capacity(uv_width * uv_height);

                // 裁剪 Y 平面
                for row in y_start_y..(y_start_y + y_height) {
                    let start = row * y_stride + y_start_x;
                    let end = start + y_width;
                    if end <= y.len() {
                        cropped_y.extend_from_slice(&y[start..end]);
                    }
                }

                // 裁剪 U 平面
                for row in uv_start_y..(uv_start_y + uv_height) {
                    let start = row * uv_stride + uv_start_x;
                    let end = start + uv_width;
                    if end <= u.len() {
                        cropped_u.extend_from_slice(&u[start..end]);
                    }
                }

                // 裁剪 V 平面
                for row in uv_start_y..(uv_start_y + uv_height) {
                    let start = row * uv_stride + uv_start_x;
                    let end = start + uv_width;
                    if end <= v.len() {
                        cropped_v.extend_from_slice(&v[start..end]);
                    }
                }

                Some(VideoFrame {
                    sequence: self.sequence,
                    timestamp_us: self.timestamp_us,
                    width: rect_w,
                    height: rect_h,
                    stride: y_width as u32,
                    data: FrameData::Yuv420 {
                        y: cropped_y,
                        u: cropped_u,
                        v: cropped_v,
                        y_stride: y_width,
                        uv_stride: *uv_stride,
                    },
                })
            }
            FrameData::Yuv422 { y, u, v, y_stride, uv_stride } => {
                // YUV 422 裁剪 - UV 水平方向半分辨率
                let y_start_x = rect_x as usize;
                let y_start_y = rect_y as usize;
                let y_width = rect_w as usize;
                let y_height = rect_h as usize;
                let uv_start_x = y_start_x / 2;
                let uv_start_y = y_start_y;
                let uv_width = (y_width + 1) / 2;
                let uv_height = y_height;

                let mut cropped_y = Vec::with_capacity(y_width * y_height);
                let mut cropped_u = Vec::with_capacity(uv_width * uv_height);
                let mut cropped_v = Vec::with_capacity(uv_width * uv_height);

                // 裁剪 Y 平面
                for row in y_start_y..(y_start_y + y_height) {
                    let start = row * y_stride + y_start_x;
                    let end = start + y_width;
                    if end <= y.len() {
                        cropped_y.extend_from_slice(&y[start..end]);
                    }
                }

                // 裁剪 U 平面
                for row in uv_start_y..(uv_start_y + uv_height) {
                    let start = row * uv_stride + uv_start_x;
                    let end = start + uv_width;
                    if end <= u.len() {
                        cropped_u.extend_from_slice(&u[start..end]);
                    }
                }

                // 裁剪 V 平面
                for row in uv_start_y..(uv_start_y + uv_height) {
                    let start = row * uv_stride + uv_start_x;
                    let end = start + uv_width;
                    if end <= v.len() {
                        cropped_v.extend_from_slice(&v[start..end]);
                    }
                }

                Some(VideoFrame {
                    sequence: self.sequence,
                    timestamp_us: self.timestamp_us,
                    width: rect_w,
                    height: rect_h,
                    stride: y_width as u32,
                    data: FrameData::Yuv422 {
                        y: cropped_y,
                        u: cropped_u,
                        v: cropped_v,
                        y_stride: y_width,
                        uv_stride: *uv_stride,
                    },
                })
            }
        }
    }

    /// 转换为 RGBA 图像
    pub fn to_rgba_image(&self) -> Option<RgbaImage> {
        match &self.data {
            FrameData::Rgba(data) => {
                RgbaImage::from_raw(self.width, self.height, data.clone())
            }
            FrameData::Bgra(data) => {
                // BGRA -> RGBA 转换
                let mut rgba = Vec::with_capacity(data.len());
                for chunk in data.chunks_exact(4) {
                    rgba.push(chunk[2]); // R
                    rgba.push(chunk[1]); // G
                    rgba.push(chunk[0]); // B
                    rgba.push(chunk[3]); // A
                }
                RgbaImage::from_raw(self.width, self.height, rgba)
            }
            FrameData::Rgb(data) => {
                // RGB -> RGBA 转换
                let mut rgba = Vec::with_capacity((self.width * self.height * 4) as usize);
                for chunk in data.chunks_exact(3) {
                    rgba.push(chunk[0]);
                    rgba.push(chunk[1]);
                    rgba.push(chunk[2]);
                    rgba.push(255); // Alpha
                }
                RgbaImage::from_raw(self.width, self.height, rgba)
            }
            FrameData::Yuv420 { y, u, v, y_stride, uv_stride } => {
                // YUV 420 -> RGBA
                let rgba = yuv420_to_rgba(y, u, v, self.width, self.height, *y_stride, *uv_stride);
                RgbaImage::from_raw(self.width, self.height, rgba)
            }
            FrameData::Yuv422 { y, u, v, y_stride, uv_stride } => {
                // YUV 422 -> RGBA
                let rgba = yuv422_to_rgba(y, u, v, self.width, self.height, *y_stride, *uv_stride);
                RgbaImage::from_raw(self.width, self.height, rgba)
            }
        }
    }

    /// 转换为 RGBA 数据（原始字节）
    pub fn to_rgba_data(&self) -> Vec<u8> {
        match &self.data {
            FrameData::Rgba(data) => data.clone(),
            FrameData::Bgra(data) => {
                let mut rgba = Vec::with_capacity(data.len());
                for chunk in data.chunks_exact(4) {
                    rgba.push(chunk[2]); // R
                    rgba.push(chunk[1]); // G
                    rgba.push(chunk[0]); // B
                    rgba.push(chunk[3]); // A
                }
                rgba
            }
            FrameData::Rgb(data) => {
                let mut rgba = Vec::with_capacity((self.width * self.height * 4) as usize);
                for chunk in data.chunks_exact(3) {
                    rgba.push(chunk[0]);
                    rgba.push(chunk[1]);
                    rgba.push(chunk[2]);
                    rgba.push(255); // Alpha
                }
                rgba
            }
            FrameData::Yuv420 { y, u, v, y_stride, uv_stride } => {
                yuv420_to_rgba(y, u, v, self.width, self.height, *y_stride, *uv_stride)
            }
            FrameData::Yuv422 { y, u, v, y_stride, uv_stride } => {
                yuv422_to_rgba(y, u, v, self.width, self.height, *y_stride, *uv_stride)
            }
        }
    }
}

/// 录制统计信息
#[derive(Debug, Clone)]
pub struct RecorderStats {
    /// 录制的帧数
    pub frame_count: u64,
    /// 录制时长
    pub duration: Duration,
    /// 平均 FPS
    pub avg_fps: f32,
    /// 丢帧数
    pub dropped_frames: u64,
    /// 当前文件大小
    pub file_size_bytes: u64,
}

/// PipeWire 录制器
pub struct PipeWireRecorder {
    config: RecorderConfig,
    state: Arc<Mutex<RecorderState>>,
    output_path: Option<String>,
    start_time: Option<Instant>,
    frame_count: Arc<std::sync::atomic::AtomicU64>,
    stats: Arc<Mutex<RecorderStats>>,
    stop_signal: Arc<AtomicBool>,
}

impl PipeWireRecorder {
    /// 创建新的 PipeWire 录制器
    pub async fn new(config: RecorderConfig) -> Result<Self> {
        if !Self::check_pipewire_available() {
            anyhow::bail!("PipeWire is not available on this system");
        }

        log::info!(
            "PipeWire recorder initialized: target {}x{} @ {}fps",
            if config.width == 0 { "native".to_string() } else { config.width.to_string() },
            if config.height == 0 { "native".to_string() } else { config.height.to_string() },
            config.fps
        );

        Ok(Self {
            config,
            state: Arc::new(Mutex::new(RecorderState::Idle)),
            output_path: None,
            start_time: None,
            frame_count: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            stats: Arc::new(Mutex::new(RecorderStats {
                frame_count: 0,
                duration: Duration::ZERO,
                avg_fps: 0.0,
                dropped_frames: 0,
                file_size_bytes: 0,
            })),
            stop_signal: Arc::new(AtomicBool::new(false)),
        })
    }

    /// 开始录制
    ///
    /// 完整的录制流程：
    /// 1. 通过 Portal 请求屏幕录制授权
    /// 2. 获取 PipeWire 节点 ID
    /// 3. 建立 PipeWire 流连接
    /// 4. 启动编码器线程
    /// 5. 开始接收帧数据
    pub async fn start(&mut self, output_path: &str) -> Result<()> {
        {
            let state = self.state.lock().unwrap();
            if *state != RecorderState::Idle {
                anyhow::bail!("Recorder is not in idle state: {:?}", *state);
            }
        }

        log::info!("Starting PipeWire recording to: {}", output_path);
        
        *self.state.lock().unwrap() = RecorderState::AwaitingPermission;
        self.output_path = Some(output_path.to_string());

        // 检查是否支持 PipeWire 完整功能
        #[cfg(all(target_os = "linux", feature = "pipewire"))]
        {
            self.start_with_pipewire(output_path).await?;
        }

        #[cfg(not(all(target_os = "linux", feature = "pipewire")))]
        {
            // 降级到 FFmpeg + x11grab/wlroots 方案
            self.start_with_ffmpeg_fallback(output_path).await?;
        }

        Ok(())
    }

    /// 使用 FFmpeg 作为降级方案
    #[cfg(target_os = "linux")]
    async fn start_with_ffmpeg_fallback(&mut self, output_path: &str) -> Result<()> {
        log::info!("Using FFmpeg fallback for screen recording");
        
        *self.state.lock().unwrap() = RecorderState::Connecting;

        let fps = self.config.fps;
        let capture_rect = self.config.capture_rect;
        let max_duration = self.config.max_duration_secs;
        let output_path = output_path.to_string();
        let stop_signal = self.stop_signal.clone();
        let state = self.state.clone();
        let frame_count = self.frame_count.clone();
        let stats = self.stats.clone();

        // 在后台线程中启动 FFmpeg
        std::thread::spawn(move || {
            let result = Self::run_ffmpeg_recording(
                &output_path,
                fps,
                capture_rect,
                max_duration,
                stop_signal,
                state.clone(),
                frame_count,
                stats,
            );

            if let Err(e) = result {
                log::error!("FFmpeg recording failed: {}", e);
                *state.lock().unwrap() = RecorderState::Error;
            }
        });

        self.start_time = Some(Instant::now());
        Ok(())
    }

    /// 运行 FFmpeg 录制
    #[cfg(target_os = "linux")]
    fn run_ffmpeg_recording(
        output_path: &str,
        fps: u32,
        capture_rect: Option<egui::Rect>,
        max_duration_secs: u64,
        stop_signal: Arc<AtomicBool>,
        state: Arc<Mutex<RecorderState>>,
        frame_count: Arc<std::sync::atomic::AtomicU64>,
        stats: Arc<Mutex<RecorderStats>>,
    ) -> Result<()> {
        use std::process::{Command, Stdio};

        // 检测显示服务器类型
        let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok()
            || std::env::var("XDG_SESSION_TYPE").ok() == Some("wayland".to_string());

        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-y"); // 覆盖输出文件

        if is_wayland {
            // Wayland: 使用 wlroots 的 dmabuf 捕获或降级到 xdg-desktop-portal
            // 这里我们使用 x11grab 作为兼容方案（XWayland）
            log::warn!("Wayland detected, attempting to use X11 capture through XWayland");
            cmd.arg("-f").arg("x11grab")
                .arg("-i").arg(format!("{}+0,0", std::env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string())));
        } else {
            // X11: 使用 x11grab
            let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
            
            if let Some(rect) = capture_rect {
                let x = rect.min.x as i32;
                let y = rect.min.y as i32;
                let w = (rect.max.x - rect.min.x) as i32;
                let h = (rect.max.y - rect.min.y) as i32;
                cmd.arg("-f").arg("x11grab")
                    .arg("-video_size").arg(format!("{}x{}", w, h))
                    .arg("-i").arg(format!("{}+{},{}", display, x, y));
            } else {
                // 全屏录制 - 需要获取屏幕尺寸
                cmd.arg("-f").arg("x11grab")
                    .arg("-i").arg(display);
            }
        }

        // 设置帧率
        cmd.arg("-r").arg(fps.to_string());

        // 编码参数
        cmd.arg("-c:v").arg("libx264")
            .arg("-preset").arg("ultrafast")
            .arg("-crf").arg("23")
            .arg("-pix_fmt").arg("yuv420p");

        // 最大录制时长
        if max_duration_secs > 0 {
            cmd.arg("-t").arg(max_duration_secs.to_string());
        }

        cmd.arg(output_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        log::info!("FFmpeg command: {:?}", cmd);
        *state.lock().unwrap() = RecorderState::Recording;

        let mut child = cmd.spawn().context("Failed to start FFmpeg")?;

        // 等待停止信号或 FFmpeg 完成
        loop {
            if stop_signal.load(Ordering::Relaxed) {
                log::info!("Stop signal received, terminating FFmpeg");
                let _ = child.kill();
                break;
            }

            match child.try_wait() {
                Ok(Some(status)) => {
                    log::info!("FFmpeg exited with status: {}", status);
                    break;
                }
                Ok(None) => {
                    // 仍在运行
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => {
                    log::error!("Error checking FFmpeg status: {}", e);
                    break;
                }
            }
        }

        // 等待 FFmpeg 完成
        let output = child.wait_with_output().context("Failed to wait for FFmpeg")?;
        
        if !output.status.success() && !stop_signal.load(Ordering::Relaxed) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("FFmpeg failed: {}", stderr);
        }

        *state.lock().unwrap() = RecorderState::Finished;
        
        // 更新统计信息
        if let Ok(mut s) = stats.lock() {
            s.frame_count = frame_count.load(Ordering::Relaxed);
        }

        Ok(())
    }

    /// 完整的 PipeWire 实现（需要 pipewire feature）
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    async fn start_with_pipewire(&mut self, output_path: &str) -> Result<()> {
        // 1. 请求 ScreenCast portal 获取 PipeWire 节点 ID
        let (pw_node_id, _streams_info) = self.request_screencast_portal().await?;
        log::info!("Obtained PipeWire node ID: {}", pw_node_id);
        
        *self.state.lock().unwrap() = RecorderState::Connecting;

        // 2. 使用 FFmpeg 捕获 PipeWire 流
        // 这是更稳定和可靠的方式：使用 ScreenCast portal 获取授权和节点 ID
        // 然后使用 FFmpeg 的 pipewire 捕获设备
        let fps = self.config.fps;
        let capture_rect = self.config.capture_rect;
        let stop_signal = self.stop_signal.clone();
        let state = self.state.clone();
        let frame_count = self.frame_count.clone();
        let stats = self.stats.clone();
        let output_path = output_path.to_string();

        std::thread::spawn(move || {
            let result = Self::run_pipewire_ffmpeg_recording(
                pw_node_id,
                &output_path,
                fps,
                capture_rect,
                stop_signal,
                state.clone(),
                frame_count,
                stats,
            );

            if let Err(e) = result {
                log::error!("PipeWire FFmpeg recording failed: {}", e);
                *state.lock().unwrap() = RecorderState::Error;
            }
        });

        self.start_time = Some(Instant::now());
        Ok(())
    }

    /// 请求 ScreenCast Portal
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    async fn request_screencast_portal(&self) -> Result<(u32, Vec<StreamInfo>)> {
        use ashpd::desktop::screencast::{CursorMode, Screencast, SourceType};
        use ashpd::desktop::PersistMode;

        log::info!("Requesting ScreenCast portal authorization...");

        let proxy = Screencast::new().await
            .context("Failed to create Screencast proxy")?;

        // 创建会话
        let session = proxy.create_session().await
            .context("Failed to create screencast session")?;

        // 配置源类型和光标模式
        let cursor_mode = if self.config.capture_cursor {
            CursorMode::Embedded
        } else {
            CursorMode::Hidden
        };

        // 选择源
        let _response = proxy.select_sources(
            &session,
            cursor_mode,
            SourceType::Monitor | SourceType::Window,
            false,
            None,
            PersistMode::DoNot,
        ).await.context("Failed to select sources")?;

        // 开始录制
        let start_response = proxy.start(
            &session,
            None,  // WindowIdentifier
        ).await.context("Failed to start screencast")?;

        // 解析响应获取 PipeWire 节点 ID
        let response = start_response.response()
            .context("Failed to get screencast response")?;
        let streams = response.streams();
        
        if streams.is_empty() {
            anyhow::bail!("No streams returned from portal");
        }

        let mut stream_infos = Vec::new();
        for stream in streams {
            let node_id = stream.pipe_wire_node_id();
            // 注意：在 ashpd 0.11 中 Stream 结构没有 size() 方法，需要通过其他方式获取
            stream_infos.push(StreamInfo {
                node_id,
                width: 1920,  // 默认分辨率，将在连接后确定
                height: 1080,
            });
            log::info!("Stream: node_id={}", node_id);
        }

        let first_node_id = stream_infos.first().map(|s| s.node_id).unwrap_or(0);
        Ok((first_node_id, stream_infos))
    }

    /// 使用 FFmpeg 捕获 PipeWire 流
    #[cfg(all(target_os = "linux", feature = "pipewire"))]
    fn run_pipewire_ffmpeg_recording(
        node_id: u32,
        output_path: &str,
        fps: u32,
        capture_rect: Option<egui::Rect>,
        stop_signal: Arc<AtomicBool>,
        state: Arc<Mutex<RecorderState>>,
        frame_count: Arc<std::sync::atomic::AtomicU64>,
        stats: Arc<Mutex<RecorderStats>>,
    ) -> Result<()> {
        use std::process::{Command, Stdio};

        // 检查 FFmpeg 是否支持 pipewire 捕获
        let ffmpeg_check = Command::new("ffmpeg")
            .args(["-hide_banner", "-f", "pipewire", "-list_devices", "true", "-i", "-"])
            .output();
        
        let has_pipewire_support = match ffmpeg_check {
            Ok(output) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                stderr.contains("pipewire") || output.status.success()
            }
            Err(_) => false,
        };

        if !has_pipewire_support {
            log::warn!("FFmpeg does not support pipewire capture, falling back to fallback method");
            // 降级到标准 FFmpeg 录制
            return Self::run_ffmpeg_recording(
                output_path,
                fps,
                capture_rect,
                0,  // 无限制时长
                stop_signal,
                state,
                frame_count,
                stats,
            );
        }

        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-y")
            .arg("-hide_banner")
            .arg("-loglevel").arg("warning")
            .arg("-f").arg("pipewire")
            .arg("-i").arg(node_id.to_string())
            .arg("-r").arg(fps.to_string());

        // 如果有裁剪区域，应用裁剪滤镜
        if let Some(rect) = capture_rect {
            let x = rect.min.x as i32;
            let y = rect.min.y as i32;
            let w = (rect.max.x - rect.min.x) as i32;
            let h = (rect.max.y - rect.min.y) as i32;
            cmd.arg("-vf").arg(format!("crop={}:{}:{}:{}", w, h, x, y));
        }

        // 编码参数
        cmd.arg("-c:v").arg("libx264")
            .arg("-preset").arg("ultrafast")
            .arg("-crf").arg("23")
            .arg("-pix_fmt").arg("yuv420p");

        cmd.arg(output_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        log::info!("Starting PipeWire capture with FFmpeg: node_id={}", node_id);
        *state.lock().unwrap() = RecorderState::Recording;

        let mut child = cmd.spawn().context("Failed to start FFmpeg with PipeWire")?;

        // 等待停止信号
        loop {
            if stop_signal.load(Ordering::Relaxed) {
                log::info!("Stop signal received, terminating FFmpeg");
                let _ = child.kill();
                break;
            }

            match child.try_wait() {
                Ok(Some(status)) => {
                    log::info!("FFmpeg exited with status: {}", status);
                    break;
                }
                Ok(None) => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => {
                    log::error!("Error checking FFmpeg status: {}", e);
                    break;
                }
            }
        }

        let output = child.wait_with_output().context("Failed to wait for FFmpeg")?;
        
        if !output.status.success() && !stop_signal.load(Ordering::Relaxed) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("FFmpeg PipeWire capture failed: {}", stderr);
        }

        *state.lock().unwrap() = RecorderState::Finished;
        
        if let Ok(mut s) = stats.lock() {
            s.frame_count = frame_count.load(Ordering::Relaxed);
        }

        log::info!("PipeWire recording saved to: {}", output_path);
        Ok(())
    }

    /// 暂停录制
    pub fn pause(&mut self) {
        let mut state = self.state.lock().unwrap();
        if *state == RecorderState::Recording {
            *state = RecorderState::Paused;
            log::info!("Recording paused");
        }
    }

    /// 恢复录制
    pub fn resume(&mut self) {
        let mut state = self.state.lock().unwrap();
        if *state == RecorderState::Paused {
            *state = RecorderState::Recording;
            log::info!("Recording resumed");
        }
    }

    /// 停止录制
    pub async fn stop(&mut self) -> Result<()> {
        {
            let state = self.state.lock().unwrap();
            if *state != RecorderState::Recording && *state != RecorderState::Paused {
                anyhow::bail!("Cannot stop: not recording");
            }
        }

        *self.state.lock().unwrap() = RecorderState::Stopping;
        self.stop_signal.store(true, Ordering::Relaxed);

        // 等待一小段时间让录制线程完成
        tokio::time::sleep(Duration::from_millis(500)).await;

        *self.state.lock().unwrap() = RecorderState::Finished;
        
        // 更新统计
        if let Ok(mut stats) = self.stats.lock() {
            if let Some(start) = self.start_time {
                stats.duration = start.elapsed();
                stats.frame_count = self.frame_count.load(Ordering::Relaxed);
                if stats.duration.as_secs() > 0 {
                    stats.avg_fps = stats.frame_count as f32 / stats.duration.as_secs_f32();
                }
            }
        }

        log::info!("Recording stopped");
        Ok(())
    }

    /// 获取当前状态
    pub fn state(&self) -> RecorderState {
        *self.state.lock().unwrap()
    }

    /// 检查是否正在录制
    pub fn is_recording(&self) -> bool {
        self.state() == RecorderState::Recording
    }

    /// 获取输出路径
    pub fn output_path(&self) -> Option<&str> {
        self.output_path.as_deref()
    }

    /// 获取录制统计
    pub fn get_stats(&self) -> RecorderStats {
        self.stats.lock().unwrap().clone()
    }

    /// 检查 PipeWire 是否可用
    pub fn check_pipewire_available() -> bool {
        #[cfg(target_os = "linux")]
        {
            // 检查 pipewire 服务是否运行
            let output = std::process::Command::new("pgrep")
                .arg("pipewire")
                .output();

            if let Ok(result) = output {
                if result.status.success() {
                    return true;
                }
            }

            // 检查是否有 FFmpeg 作为降级方案
            return Self::check_ffmpeg_available();
        }

        #[cfg(not(target_os = "linux"))]
        false
    }

    /// 检查 FFmpeg 是否可用
    fn check_ffmpeg_available() -> bool {
        std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// 获取状态信息
    pub fn get_status_info() -> String {
        let mut info = String::new();
        
        info.push_str("=== PipeWire/FFmpeg 录制状态 ===\n");
        
        #[cfg(target_os = "linux")]
        {
            // 检查 pipewire 进程
            let pipewire_running = std::process::Command::new("pgrep")
                .arg("pipewire")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            
            info.push_str(&format!("PipeWire 服务: {}\n", 
                if pipewire_running { "运行中 ✓" } else { "未运行 ✗" }));

            // 检查 portal
            let portal_available = crate::portal::PortalCapture::is_available();
            info.push_str(&format!("Portal 可用: {}\n",
                if portal_available { "是 ✓" } else { "否 ✗" }));

            // 检查 FFmpeg
            let ffmpeg_available = Self::check_ffmpeg_available();
            info.push_str(&format!("FFmpeg 可用: {}\n",
                if ffmpeg_available { "是 ✓" } else { "否 ✗" }));

            info.push_str("\n录制方案:\n");
            if pipewire_running && portal_available {
                info.push_str("- PipeWire (推荐)\n");
            }
            if ffmpeg_available {
                info.push_str("- FFmpeg 降级方案\n");
            }
        }

        #[cfg(not(target_os = "linux"))]
        {
            info.push_str("屏幕录制仅在 Linux 上完全支持\n");
        }

        info
    }
}

impl Drop for PipeWireRecorder {
    fn drop(&mut self) {
        if self.is_recording() {
            log::warn!("PipeWire recorder dropped while recording, signaling stop...");
            self.stop_signal.store(true, Ordering::Relaxed);
        }
    }
}

/// 流信息
#[cfg(all(target_os = "linux", feature = "pipewire"))]
#[derive(Debug, Clone)]
struct StreamInfo {
    node_id: u32,
    width: u32,
    height: u32,
}

/// 帧处理器 trait
pub trait FrameHandler: Send + Sync {
    /// 处理一帧视频
    fn handle_frame(&mut self, frame: &VideoFrame) -> Result<()>;
    
    /// 处理完成
    fn finish(&mut self) -> Result<()>;
}

/// 简单的帧保存处理器（用于测试）
pub struct SaveFrameHandler {
    output_dir: std::path::PathBuf,
    frame_count: u64,
}

impl SaveFrameHandler {
    pub fn new(output_dir: &str) -> Result<Self> {
        std::fs::create_dir_all(output_dir)?;
        Ok(Self {
            output_dir: output_dir.into(),
            frame_count: 0,
        })
    }
}

impl FrameHandler for SaveFrameHandler {
    fn handle_frame(&mut self, frame: &VideoFrame) -> Result<()> {
        if let Some(image) = frame.to_rgba_image() {
            let path = self.output_dir.join(format!("frame_{:06}.png", frame.sequence));
            image.save(&path)?;
            
            self.frame_count += 1;
            if self.frame_count % 30 == 0 {
                log::info!("Saved {} frames", self.frame_count);
            }
        }
        
        Ok(())
    }
    
    fn finish(&mut self) -> Result<()> {
        log::info!("Total frames saved: {}", self.frame_count);
        Ok(())
    }
}

/// 获取 PipeWire 信息
pub fn get_pipewire_info() -> String {
    PipeWireRecorder::get_status_info()
}

/// 处理 Stride 对齐的像素裁剪
///
/// 从带 Stride 的全屏像素流中提取选区像素
/// 
/// # 参数
/// - `src_buffer`: 原始全屏像素数据
/// - `full_width`: 全屏宽度
/// - `src_stride`: 原始数据的步长（可能大于 width * bytes_per_pixel）
/// - `selection`: 要裁剪的区域
/// - `bytes_per_pixel`: 每个像素的字节数（通常为 4）
pub fn crop_pixel_buffer(
    src_buffer: &[u8],
    full_width: u32,
    src_stride: usize,
    selection: egui::Rect,
    bytes_per_pixel: usize,
) -> Vec<u8> {
    let rect_x = selection.min.x.max(0.0) as usize;
    let rect_y = selection.min.y.max(0.0) as usize;
    let rect_w = ((selection.max.x - selection.min.x).max(0.0) as usize)
        .min(full_width as usize - rect_x);
    let rect_h = (selection.max.y - selection.min.y).max(0.0) as usize;

    if rect_w == 0 || rect_h == 0 {
        return Vec::new();
    }

    let mut dst_buffer = vec![0u8; rect_w * rect_h * bytes_per_pixel];
    let row_bytes = rect_w * bytes_per_pixel;

    for row in 0..rect_h {
        let src_start = (rect_y + row) * src_stride + (rect_x * bytes_per_pixel);
        let src_end = src_start + row_bytes;
        let dst_start = row * row_bytes;
        let dst_end = dst_start + row_bytes;

        if src_end <= src_buffer.len() && dst_end <= dst_buffer.len() {
            dst_buffer[dst_start..dst_end].copy_from_slice(&src_buffer[src_start..src_end]);
        }
    }

    dst_buffer
}

/// 将 YUV 420 数据转换为 RGBA
fn yuv420_to_rgba(
    y: &[u8],
    u: &[u8],
    v: &[u8],
    width: u32,
    height: u32,
    y_stride: usize,
    uv_stride: usize,
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let mut rgba = Vec::with_capacity(width * height * 4);
    
    for row in 0..height {
        for col in 0..width {
            let y_idx = row * y_stride + col;
            // UV 是半分辨率
            let uv_row = row / 2;
            let uv_col = col / 2;
            let uv_idx = uv_row * uv_stride + uv_col;

            let y_val = y.get(y_idx).copied().unwrap_or(16) as f32;
            let u_val = u.get(uv_idx).copied().unwrap_or(128) as f32 - 128.0;
            let v_val = v.get(uv_idx).copied().unwrap_or(128) as f32 - 128.0;

            // YUV 到 RGB 转换 (BT.601)
            let r = (y_val + 1.402 * v_val).clamp(0.0, 255.0) as u8;
            let g = (y_val - 0.344136 * u_val - 0.714136 * v_val).clamp(0.0, 255.0) as u8;
            let b = (y_val + 1.772 * u_val).clamp(0.0, 255.0) as u8;

            rgba.push(r);
            rgba.push(g);
            rgba.push(b);
            rgba.push(255); // Alpha
        }
    }

    rgba
}

/// 将 YUV 422 数据转换为 RGBA
fn yuv422_to_rgba(
    y: &[u8],
    u: &[u8],
    v: &[u8],
    width: u32,
    height: u32,
    y_stride: usize,
    uv_stride: usize,
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let mut rgba = Vec::with_capacity(width * height * 4);
    
    for row in 0..height {
        for col in 0..width {
            let y_idx = row * y_stride + col;
            // UV 水平方向半分辨率
            let uv_col = col / 2;
            let uv_idx = row * uv_stride + uv_col;

            let y_val = y.get(y_idx).copied().unwrap_or(16) as f32;
            let u_val = u.get(uv_idx).copied().unwrap_or(128) as f32 - 128.0;
            let v_val = v.get(uv_idx).copied().unwrap_or(128) as f32 - 128.0;

            // YUV 到 RGB 转换 (BT.601)
            let r = (y_val + 1.402 * v_val).clamp(0.0, 255.0) as u8;
            let g = (y_val - 0.344136 * u_val - 0.714136 * v_val).clamp(0.0, 255.0) as u8;
            let b = (y_val + 1.772 * u_val).clamp(0.0, 255.0) as u8;

            rgba.push(r);
            rgba.push(g);
            rgba.push(b);
            rgba.push(255); // Alpha
        }
    }

    rgba
}

/// 将 YUV 数据转换为 RGBA（简化接口）
///
/// 使用标准 YUV 到 RGB 转换公式
pub fn yuv_to_rgba(y: &[u8], u: &[u8], v: &[u8], width: u32, height: u32) -> Vec<u8> {
    // 假设 YUV 420 格式，stride 等于宽度
    let uv_stride = (width / 2) as usize;
    yuv420_to_rgba(y, u, v, width, height, width as usize, uv_stride)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recorder_config_default() {
        let config = RecorderConfig::default();
        assert_eq!(config.fps, 30);
        assert_eq!(config.width, 0);
        assert_eq!(config.height, 0);
        assert!(config.use_dma_buf);
        assert!(config.capture_cursor);
    }

    #[test]
    fn test_recorder_state_display() {
        assert_eq!(format!("{}", RecorderState::Recording), "录制中");
        assert_eq!(format!("{}", RecorderState::Idle), "空闲");
    }

    #[test]
    fn test_check_pipewire_available() {
        let _available = PipeWireRecorder::check_pipewire_available();
    }

    #[test]
    fn test_get_pipewire_info() {
        let info = get_pipewire_info();
        assert!(!info.is_empty());
        assert!(info.contains("PipeWire") || info.contains("FFmpeg"));
    }

    #[test]
    fn test_video_frame_creation() {
        let frame = VideoFrame {
            sequence: 1,
            timestamp_us: 1000000,
            width: 1920,
            height: 1080,
            stride: 1920 * 4,
            data: FrameData::Rgba(vec![0u8; 1920 * 1080 * 4]),
        };
        
        assert_eq!(frame.sequence, 1);
        assert_eq!(frame.timestamp_us, 1000000);
        assert_eq!(frame.width, 1920);
        assert_eq!(frame.height, 1080);
    }

    #[test]
    fn test_crop_pixel_buffer() {
        // 创建一个 100x100 的 RGBA 图像，Stride 为 100*4 = 400
        let width = 100u32;
        let height = 100u32;
        let stride = (width * 4) as usize;
        let data: Vec<u8> = (0..(stride * height as usize))
            .map(|i| (i % 256) as u8)
            .collect();

        // 裁剪中心 50x50 区域
        let selection = egui::Rect::from_min_size(
            egui::pos2(25.0, 25.0),
            egui::vec2(50.0, 50.0),
        );

        let cropped = crop_pixel_buffer(&data, width, stride, selection, 4);
        
        assert_eq!(cropped.len(), 50 * 50 * 4);
    }

    #[test]
    fn test_yuv_to_rgba() {
        let width = 4u32;
        let height = 4u32;
        let y = vec![128u8; (width * height) as usize];
        let u = vec![128u8; ((width / 2) * (height / 2)) as usize];
        let v = vec![128u8; ((width / 2) * (height / 2)) as usize];

        let rgba = yuv_to_rgba(&y, &u, &v, width, height);
        
        assert_eq!(rgba.len(), (width * height * 4) as usize);
        // Y=128, U=128, V=128 应该接近灰色
        assert!(rgba[0] > 120 && rgba[0] < 140); // R
        assert!(rgba[1] > 120 && rgba[1] < 140); // G
        assert!(rgba[2] > 120 && rgba[2] < 140); // B
        assert_eq!(rgba[3], 255); // Alpha
    }

    #[test]
    fn test_video_frame_crop() {
        let frame = VideoFrame {
            sequence: 1,
            timestamp_us: 1000,
            width: 100,
            height: 100,
            stride: 100 * 4,
            data: FrameData::Rgba(vec![255u8; 100 * 100 * 4]),
        };

        let crop_rect = egui::Rect::from_min_size(
            egui::pos2(10.0, 10.0),
            egui::vec2(50.0, 50.0),
        );

        let cropped = frame.crop(&crop_rect).unwrap();
        
        assert_eq!(cropped.width, 50);
        assert_eq!(cropped.height, 50);
        assert_eq!(cropped.stride, 50 * 4);
    }

    #[test]
    fn test_video_frame_crop_yuv420() {
        let width = 100u32;
        let height = 100u32;
        
        let y = vec![128u8; (width * height) as usize];
        let u = vec![128u8; ((width / 2) * (height / 2)) as usize];
        let v = vec![128u8; ((width / 2) * (height / 2)) as usize];

        let frame = VideoFrame {
            sequence: 1,
            timestamp_us: 1000,
            width,
            height,
            stride: width,
            data: FrameData::Yuv420 {
                y,
                u,
                v,
                y_stride: width as usize,
                uv_stride: (width / 2) as usize,
            },
        };

        let crop_rect = egui::Rect::from_min_size(
            egui::pos2(10.0, 10.0),
            egui::vec2(50.0, 50.0),
        );

        let cropped = frame.crop(&crop_rect).unwrap();
        
        assert_eq!(cropped.width, 50);
        assert_eq!(cropped.height, 50);
        
        // 检查裁剪后的 YUV 数据大小
        if let FrameData::Yuv420 { y, u, v, y_stride, uv_stride } = cropped.data {
            assert_eq!(y.len(), 50 * 50);
            assert_eq!(u.len(), 25 * 25);
            assert_eq!(v.len(), 25 * 25);
            assert_eq!(y_stride, 50);
        } else {
            panic!("Expected Yuv420 data");
        }
    }

    #[test]
    fn test_yuv420_to_rgba() {
        let width = 4u32;
        let height = 4u32;
        let y_stride = width as usize;
        let uv_stride = (width / 2) as usize;
        
        let y = vec![128u8; (width * height) as usize];
        let u = vec![128u8; uv_stride * (height as usize / 2)];
        let v = vec![128u8; uv_stride * (height as usize / 2)];

        let rgba = yuv420_to_rgba(&y, &u, &v, width, height, y_stride, uv_stride);
        
        assert_eq!(rgba.len(), (width * height * 4) as usize);
        // Y=128, U=128, V=128 应该接近灰色 (BT.601: Y=128 对应 RGB=128)
        assert!(rgba[0] > 120 && rgba[0] < 140);
        assert!(rgba[1] > 120 && rgba[1] < 140);
        assert!(rgba[2] > 120 && rgba[2] < 140);
        assert_eq!(rgba[3], 255);
    }

    #[test]
    fn test_frame_to_rgba_data() {
        let frame = VideoFrame {
            sequence: 1,
            timestamp_us: 1000,
            width: 2,
            height: 2,
            stride: 2 * 4,
            data: FrameData::Rgba(vec![
                255, 0, 0, 255,   // 红色
                0, 255, 0, 255,   // 绿色
                0, 0, 255, 255,   // 蓝色
                255, 255, 255, 255 // 白色
            ]),
        };

        let rgba = frame.to_rgba_data();
        assert_eq!(rgba.len(), 2 * 2 * 4);
        assert_eq!(rgba[0..4], [255, 0, 0, 255]);
    }

    #[test]
    fn test_bgra_to_rgba_conversion() {
        let frame = VideoFrame {
            sequence: 1,
            timestamp_us: 1000,
            width: 2,
            height: 1,
            stride: 2 * 4,
            data: FrameData::Bgra(vec![
                0, 0, 255, 255,   // BGRA: 蓝 -> RGBA: 红
                0, 255, 0, 255,   // BGRA: 绿 -> RGBA: 绿
            ]),
        };

        let rgba = frame.to_rgba_data();
        assert_eq!(rgba[0..4], [255, 0, 0, 255]); // BGRA 蓝 -> RGBA 红
        assert_eq!(rgba[4..8], [0, 255, 0, 255]); // BGRA 绿 -> RGBA 绿
    }
}
