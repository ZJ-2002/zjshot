//! 屏幕录制模块
//!
//! 支持 GIF 录制和视频录制功能。
//! 此模块需要启用 `recording` 特性才能使用。

use crate::gpu_encoder::{EncoderType, GpuEncoder};
use image::RgbaImage;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// 录制格式
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RecordFormat {
    /// GIF 动图
    Gif,
    /// MP4 视频（需要 FFmpeg）
    Mp4,
    /// WebM 视频（需要 FFmpeg）
    WebM,
}

impl RecordFormat {
    /// 获取文件扩展名
    pub fn extension(&self) -> &'static str {
        match self {
            RecordFormat::Gif => "gif",
            RecordFormat::Mp4 => "mp4",
            RecordFormat::WebM => "webm",
        }
    }
}

/// 录制状态
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RecordState {
    /// 空闲
    Idle,
    /// 录制中
    Recording,
    /// 暂停
    Paused,
    /// 编码中
    Encoding,
    /// 完成
    Finished,
    /// 错误
    Error,
}

/// 视频编码质量
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VideoQuality {
    /// 低质量（文件小）
    Low,
    /// 中等质量（默认）
    Medium,
    /// 高质量（文件大）
    High,
    /// 无损质量（文件极大）
    Lossless,
}

impl VideoQuality {
    /// 获取 CRF 值（用于 H.264/H.265）
    pub fn crf_value(&self) -> u8 {
        match self {
            VideoQuality::Low => 28,
            VideoQuality::Medium => 23,
            VideoQuality::High => 18,
            VideoQuality::Lossless => 0,
        }
    }

    /// 获取 VP9 质量参数 (0-63, 越低越好)
    pub fn vp9_quality(&self) -> u8 {
        match self {
            VideoQuality::Low => 40,
            VideoQuality::Medium => 30,
            VideoQuality::High => 20,
            VideoQuality::Lossless => 4,
        }
    }

    /// 获取预设（编码速度/压缩率平衡）
    pub fn preset(&self) -> &'static str {
        match self {
            VideoQuality::Low => "ultrafast",
            VideoQuality::Medium => "medium",
            VideoQuality::High => "slow",
            VideoQuality::Lossless => "veryslow",
        }
    }
}

impl Default for VideoQuality {
    fn default() -> Self {
        VideoQuality::Medium
    }
}

/// 录制配置
#[derive(Debug, Clone)]
pub struct RecordConfig {
    /// 输出格式
    pub format: RecordFormat,
    /// 帧率
    pub fps: u32,
    /// 输出路径
    pub output_path: String,
    /// 录制区域
    pub capture_rect: Option<egui::Rect>,
    /// 最大录制时长（秒，0 表示无限制）
    pub max_duration_secs: u64,
    /// 是否捕获光标
    pub capture_cursor: bool,
    /// 最大帧缓冲区大小（超过则丢帧）
    pub max_frame_buffer: usize,
    /// 启用动态丢帧（当处理跟不上时）
    pub enable_frame_dropping: bool,
    /// 视频编码质量（仅用于 MP4/WebM）
    pub video_quality: VideoQuality,
    /// 优先使用硬件编码（如果可用）
    pub prefer_hardware_encoder: bool,
    /// 指定编码器类型（None 表示自动选择）
    pub encoder_type: Option<EncoderType>,
}

impl Default for RecordConfig {
    fn default() -> Self {
        Self {
            format: RecordFormat::Gif,
            fps: 15,
            output_path: String::new(),
            capture_rect: None,
            max_duration_secs: 30,
            capture_cursor: false,
            max_frame_buffer: 100,
            enable_frame_dropping: true,
            video_quality: VideoQuality::Medium,
            prefer_hardware_encoder: true,
            encoder_type: None,
        }
    }
}

/// 录制会话
pub struct RecordingSession {
    pub config: RecordConfig,
    pub state: RecordState,
    pub start_time: Option<Instant>,
    pub frames: Vec<Frame>,
    pub frame_count: usize,
    pub error_message: Option<String>,
}

/// 录制帧
#[derive(Debug, Clone)]
pub struct Frame {
    pub image: RgbaImage,
    pub timestamp: Duration,
}

impl RecordingSession {
    /// 创建新的录制会话
    pub fn new(config: RecordConfig) -> Self {
        Self {
            config,
            state: RecordState::Idle,
            start_time: None,
            frames: Vec::new(),
            frame_count: 0,
            error_message: None,
        }
    }

    /// 开始录制
    pub fn start(&mut self) {
        self.state = RecordState::Recording;
        self.start_time = Some(Instant::now());
        self.frames.clear();
        self.frame_count = 0;
        log::info!(
            "Started recording: format={:?}, fps={}, path={}",
            self.config.format,
            self.config.fps,
            self.config.output_path
        );
    }

    /// 停止录制
    pub fn stop(&mut self) {
        if self.state == RecordState::Recording {
            self.state = RecordState::Encoding;
            log::info!("Stopped recording, captured {} frames", self.frame_count);
        }
    }

    /// 暂停录制
    pub fn pause(&mut self) {
        if self.state == RecordState::Recording {
            self.state = RecordState::Paused;
            log::info!("Paused recording");
        }
    }

    /// 恢复录制
    pub fn resume(&mut self) {
        if self.state == RecordState::Paused {
            self.state = RecordState::Recording;
            log::info!("Resumed recording");
        }
    }

    /// 添加帧
    pub fn add_frame(&mut self, image: RgbaImage) {
        if self.state != RecordState::Recording {
            return;
        }

        if let Some(start) = self.start_time {
            let elapsed = start.elapsed();
            if self.config.max_duration_secs > 0
                && elapsed.as_secs() >= self.config.max_duration_secs
            {
                log::info!("Reached max duration, stopping recording");
                self.stop();
                return;
            }

            if self.config.enable_frame_dropping
                && self.frames.len() >= self.config.max_frame_buffer
            {
                log::warn!("Frame buffer full ({}), dropping oldest frame", self.frames.len());
                if self.frames.len() > 1 {
                    self.frames.remove(1);
                }
            }

            self.frames.push(Frame {
                image,
                timestamp: elapsed,
            });
            self.frame_count += 1;
        }
    }

    /// 尝试添加帧（非阻塞）
    pub fn try_add_frame(&mut self, image: RgbaImage) -> bool {
        if self.state != RecordState::Recording {
            return false;
        }

        if self.config.enable_frame_dropping
            && self.frames.len() >= self.config.max_frame_buffer
        {
            log::debug!("Frame dropped due to buffer full");
            return false;
        }

        self.add_frame(image);
        true
    }

    /// 检查是否应该捕获帧
    pub fn should_capture_frame(&self) -> bool {
        if self.state != RecordState::Recording {
            return false;
        }

        let frame_interval = Duration::from_secs_f32(1.0 / self.config.fps as f32);

        if let Some(last_frame) = self.frames.last() {
            let elapsed = last_frame.timestamp;
            if let Some(start) = self.start_time {
                let current = start.elapsed();
                current >= elapsed + frame_interval
            } else {
                false
            }
        } else {
            true
        }
    }

    /// 获取录制时长
    pub fn duration(&self) -> Duration {
        if let Some(start) = self.start_time {
            start.elapsed()
        } else {
            Duration::ZERO
        }
    }

    /// 编码并保存
    #[cfg(feature = "recording")]
    pub fn encode_and_save(&mut self) -> anyhow::Result<()> {
        if self.frames.is_empty() {
            anyhow::bail!("No frames to encode");
        }

        match self.config.format {
            RecordFormat::Gif => self.encode_gif(),
            RecordFormat::Mp4 => self.encode_mp4(),
            RecordFormat::WebM => self.encode_webm(),
        }
    }

    #[cfg(not(feature = "recording"))]
    pub fn encode_and_save(&mut self) -> anyhow::Result<()> {
        anyhow::bail!("Recording feature not enabled. Build with --features recording")
    }

    /// 编码为 GIF
    #[cfg(feature = "recording")]
    fn encode_gif(&mut self) -> anyhow::Result<()> {
        use gif::{Encoder, Frame as GifFrame, Repeat};
        use std::fs::File;

        let first_frame = &self.frames[0].image;
        let width = first_frame.width() as u16;
        let height = first_frame.height() as u16;

        let file = File::create(&self.config.output_path)?;
        let mut encoder = Encoder::new(file, width, height, &[])?;
        encoder.set_repeat(Repeat::Infinite)?;

        for frame in &self.frames {
            let mut pixels = Vec::with_capacity(frame.image.width() as usize * frame.image.height() as usize);

            for pixel in frame.image.pixels() {
                pixels.push(pixel[0]);
                pixels.push(pixel[1]);
                pixels.push(pixel[2]);
            }

            let gif_frame = GifFrame::from_rgb_speed(width, height, &pixels, 10);
            encoder.write_frame(&gif_frame)?;
        }

        self.state = RecordState::Finished;
        log::info!("GIF saved to: {}", self.config.output_path);
        Ok(())
    }

    /// 编码为 MP4（H.264）
    #[cfg(feature = "recording")]
    fn encode_mp4(&mut self) -> anyhow::Result<()> {
        self.encode_with_ffmpeg("libx264", "mp4")
    }

    /// 编码为 WebM（VP9）
    #[cfg(feature = "recording")]
    fn encode_webm(&mut self) -> anyhow::Result<()> {
        self.encode_with_ffmpeg("libvpx-vp9", "webm")
    }

    /// 使用 FFmpeg 进行视频编码
    #[cfg(feature = "recording")]
    fn encode_with_ffmpeg(&mut self, codec: &str, format: &str) -> anyhow::Result<()> {
        use std::io::Write;
        use std::process::{Command, Stdio};

        if !Self::check_ffmpeg_available() {
            anyhow::bail!(
                "FFmpeg not found in PATH. Please install FFmpeg to use video recording features."
            );
        }

        let first_frame = &self.frames[0].image;
        let width = first_frame.width();
        let height = first_frame.height();
        let fps = self.config.fps;
        let quality = self.config.video_quality;

        log::info!(
            "Encoding {} video: {}x{} @ {}fps, codec={}, quality={:?}",
            format, width, height, fps, codec, quality
        );

        let mut cmd = Command::new("ffmpeg");

        cmd.arg("-y")
            .arg("-f").arg("rawvideo")
            .arg("-vcodec").arg("rawvideo")
            .arg("-pix_fmt").arg("rgba")
            .arg("-s").arg(format!("{}x{}", width, height))
            .arg("-r").arg(fps.to_string())
            .arg("-i").arg("-");

        if codec == "libx264" {
            cmd.arg("-c:v").arg("libx264")
                .arg("-pix_fmt").arg("yuv420p")
                .arg("-preset").arg(quality.preset())
                .arg("-crf").arg(quality.crf_value().to_string())
                .arg("-movflags").arg("+faststart");
        } else if codec == "libvpx-vp9" {
            cmd.arg("-c:v").arg("libvpx-vp9")
                .arg("-pix_fmt").arg("yuv420p")
                .arg("-deadline").arg("good")
                .arg("-cpu-used").arg("2")
                .arg("-crf").arg(quality.vp9_quality().to_string())
                .arg("-b:v").arg("0");
        }

        cmd.arg(&self.config.output_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        log::debug!("FFmpeg command: {:?}", cmd);

        let mut child = cmd.spawn().map_err(|e| {
            anyhow::anyhow!("Failed to start FFmpeg: {}. Make sure FFmpeg is installed.", e)
        })?;

        let mut stdin = child.stdin.take()
            .ok_or_else(|| anyhow::anyhow!("Failed to open FFmpeg stdin"))?;

        let frames = std::mem::take(&mut self.frames);
        let frame_count = frames.len();

        let write_result = std::thread::spawn(move || {
            for (i, frame) in frames.iter().enumerate() {
                let raw_data: Vec<u8> = frame.image.as_raw().to_vec();
                if let Err(e) = stdin.write_all(&raw_data) {
                    log::error!("Failed to write frame {} to FFmpeg: {}", i, e);
                    return Err(e);
                }

                if (i + 1) % 10 == 0 || i == frame_count - 1 {
                    log::debug!("Written {} / {} frames to FFmpeg", i + 1, frame_count);
                }
            }
            drop(stdin);
            Ok::<_, std::io::Error>(())
        }).join();

        let output = child.wait_with_output().map_err(|e| {
            anyhow::anyhow!("Failed to wait for FFmpeg: {}", e)
        })?;

        if let Err(e) = write_result {
            anyhow::bail!("Failed to write frames to FFmpeg: {:?}", e);
        }

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            log::error!("FFmpeg encoding failed: {}", stderr);
            anyhow::bail!("FFmpeg encoding failed: {}", stderr);
        }

        if !std::path::Path::new(&self.config.output_path).exists() {
            anyhow::bail!("Output file was not created");
        }

        let file_size = std::fs::metadata(&self.config.output_path)?.len();
        log::info!(
            "{} video saved to: {} (size: {} bytes)",
            format.to_uppercase(),
            self.config.output_path,
            file_size
        );

        self.state = RecordState::Finished;
        Ok(())
    }

    /// 检查 FFmpeg 是否可用
    #[cfg(feature = "recording")]
    fn check_ffmpeg_available() -> bool {
        use std::process::Command;

        Command::new("ffmpeg")
            .arg("-version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
}

/// 录制控制器
pub struct RecordingController {
    pub session: Option<RecordingSession>,
}

impl RecordingController {
    pub fn new() -> Self {
        Self { session: None }
    }

    /// 开始录制
    pub fn start(&mut self, config: RecordConfig) {
        let mut session = RecordingSession::new(config);
        session.start();
        self.session = Some(session);
    }

    /// 停止录制并保存
    pub fn stop(&mut self) -> anyhow::Result<()> {
        if let Some(session) = self.session.as_mut() {
            session.stop();
            session.encode_and_save()?;
        }
        self.session = None;
        Ok(())
    }

    /// 取消录制
    pub fn cancel(&mut self) {
        self.session = None;
        log::info!("Recording cancelled");
    }

    /// 添加帧
    pub fn add_frame(&mut self, image: RgbaImage) {
        if let Some(session) = self.session.as_mut() {
            session.add_frame(image);
        }
    }

    /// 尝试添加帧（非阻塞，可能丢帧）
    pub fn try_add_frame(&mut self, image: RgbaImage) -> bool {
        if let Some(session) = self.session.as_mut() {
            session.try_add_frame(image)
        } else {
            false
        }
    }

    /// 检查是否应该捕获帧
    pub fn should_capture(&self) -> bool {
        self.session
            .as_ref()
            .map(|s| s.should_capture_frame())
            .unwrap_or(false)
    }

    /// 获取当前状态
    pub fn state(&self) -> RecordState {
        self.session
            .as_ref()
            .map(|s| s.state)
            .unwrap_or(RecordState::Idle)
    }

    /// 是否正在录制
    pub fn is_recording(&self) -> bool {
        self.state() == RecordState::Recording
    }
}

impl Default for RecordingController {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取 GPU 编码支持信息
///
/// 返回一个包含所有检测到的 GPU 编码器的摘要字符串
///
/// # Example
///
/// ```rust,no_run
/// use zjshot::recording::get_gpu_encoding_info;
///
/// println!("{}", get_gpu_encoding_info());
/// ```
pub fn get_gpu_encoding_info() -> String {
    GpuEncoder::system_gpu_summary()
}

/// 检测最佳可用编码器
///
/// 返回检测到的最佳编码器类型
///
/// # Example
///
/// ```rust,no_run
/// use zjshot::recording::detect_best_encoder;
///
/// let encoder = detect_best_encoder();
/// println!("Best encoder: {}", encoder.name());
/// ```
pub fn detect_best_encoder() -> EncoderType {
    GpuEncoder::new().encoder_type()
}

/// 列出所有可用编码器
///
/// 返回系统中所有可用的编码器类型列表
pub fn list_available_encoders() -> Vec<EncoderType> {
    GpuEncoder::list_available_encoders()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu_encoder::{EncoderType, GpuEncoder};

    #[test]
    fn test_record_format_extension() {
        assert_eq!(RecordFormat::Gif.extension(), "gif");
        assert_eq!(RecordFormat::Mp4.extension(), "mp4");
        assert_eq!(RecordFormat::WebM.extension(), "webm");
    }

    #[test]
    fn test_video_quality() {
        assert_eq!(VideoQuality::Low.crf_value(), 28);
        assert_eq!(VideoQuality::Medium.crf_value(), 23);
        assert_eq!(VideoQuality::High.crf_value(), 18);
        assert_eq!(VideoQuality::Lossless.crf_value(), 0);

        assert_eq!(VideoQuality::Low.vp9_quality(), 40);
        assert_eq!(VideoQuality::Medium.vp9_quality(), 30);
        assert_eq!(VideoQuality::High.vp9_quality(), 20);
        assert_eq!(VideoQuality::Lossless.vp9_quality(), 4);
    }

    #[test]
    fn test_record_config_default() {
        let config = RecordConfig::default();
        assert_eq!(config.format, RecordFormat::Gif);
        assert_eq!(config.fps, 15);
        assert_eq!(config.max_duration_secs, 30);
        assert!(!config.capture_cursor);
        assert_eq!(config.video_quality, VideoQuality::Medium);
    }

    #[test]
    fn test_recording_session_lifecycle() {
        let mut session = RecordingSession::new(RecordConfig::default());

        assert_eq!(session.state, RecordState::Idle);

        session.start();
        assert_eq!(session.state, RecordState::Recording);
        assert!(session.start_time.is_some());

        session.pause();
        assert_eq!(session.state, RecordState::Paused);

        session.resume();
        assert_eq!(session.state, RecordState::Recording);

        session.stop();
        assert_eq!(session.state, RecordState::Encoding);
    }

    #[test]
    fn test_recording_controller() {
        let mut controller = RecordingController::new();

        assert!(!controller.is_recording());
        assert_eq!(controller.state(), RecordState::Idle);

        controller.start(RecordConfig::default());
        assert!(controller.is_recording());

        controller.cancel();
        assert!(!controller.is_recording());
    }

    #[test]
    fn test_ffmpeg_available_check() {
        let available = RecordingSession::check_ffmpeg_available();
        log::debug!("FFmpeg available: {}", available);
    }

    #[test]
    fn test_gpu_encoder_integration() {
        // 测试 GPU 编码器信息查询
        let info = get_gpu_encoding_info();
        assert!(!info.is_empty());
        assert!(info.contains("GPU Encoding Support"));

        // 测试最佳编码器检测
        let best = detect_best_encoder();
        // 至少应该返回软件编码器
        assert!([
            EncoderType::NVENC,
            EncoderType::VAAPI,
            EncoderType::VideoToolbox,
            EncoderType::Software
        ].contains(&best));

        // 测试列出所有可用编码器
        let encoders = list_available_encoders();
        assert!(!encoders.is_empty());
        // 软件编码器应该总是可用
        assert!(encoders.contains(&EncoderType::Software));
    }

    #[test]
    fn test_record_config_with_gpu_options() {
        let mut config = RecordConfig::default();
        
        // 测试默认配置
        assert!(config.prefer_hardware_encoder);
        assert!(config.encoder_type.is_none());

        // 测试自定义配置
        config.prefer_hardware_encoder = false;
        config.encoder_type = Some(EncoderType::Software);
        
        assert!(!config.prefer_hardware_encoder);
        assert_eq!(config.encoder_type, Some(EncoderType::Software));
    }
}
