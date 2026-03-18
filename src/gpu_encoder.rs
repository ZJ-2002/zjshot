//! GPU 硬件编码模块
//!
//! 支持多种硬件编码器的自动检测和选择：
//! - NVIDIA NVENC (Linux/Windows)
//! - Intel/AMD VA-API (Linux)
//! - VideoToolbox (macOS)
//!
//! 编码器优先级：NVENC > VA-API > 软件编码

use std::process::Command;
use std::sync::OnceLock;

/// 编码器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderType {
    /// NVIDIA NVENC
    NVENC,
    /// Intel/AMD VA-API
    VAAPI,
    /// macOS VideoToolbox
    VideoToolbox,
    /// 软件编码 (FFmpeg libx264/libx265)
    Software,
}

impl EncoderType {
    /// 获取编码器名称
    pub fn name(&self) -> &'static str {
        match self {
            EncoderType::NVENC => "NVIDIA NVENC",
            EncoderType::VAAPI => "VA-API",
            EncoderType::VideoToolbox => "VideoToolbox",
            EncoderType::Software => "Software (libx264)",
        }
    }

    /// 获取 FFmpeg 编码器名称
    pub fn ffmpeg_codec(&self) -> &'static str {
        match self {
            EncoderType::NVENC => "h264_nvenc",
            EncoderType::VAAPI => "h264_vaapi",
            EncoderType::VideoToolbox => "h264_videotoolbox",
            EncoderType::Software => "libx264",
        }
    }

    /// 获取硬件加速设备类型
    pub fn hwaccel(&self) -> Option<&'static str> {
        match self {
            EncoderType::NVENC => Some("cuda"),
            EncoderType::VAAPI => Some("vaapi"),
            EncoderType::VideoToolbox => Some("videotoolbox"),
            EncoderType::Software => None,
        }
    }

    /// 是否为硬件编码器
    pub fn is_hardware(&self) -> bool {
        matches!(
            self,
            EncoderType::NVENC | EncoderType::VAAPI | EncoderType::VideoToolbox
        )
    }
}

impl std::fmt::Display for EncoderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// GPU 编码器信息
#[derive(Debug, Clone)]
pub struct GpuEncoderInfo {
    /// 编码器类型
    pub encoder_type: EncoderType,
    /// 设备名称
    pub device_name: String,
    /// 设备路径（Linux DRI 设备）
    pub device_path: Option<String>,
    /// 支持的编码格式
    pub supported_formats: Vec<String>,
    /// 最大分辨率
    pub max_resolution: Option<(u32, u32)>,
    /// 驱动版本
    pub driver_version: Option<String>,
}

impl GpuEncoderInfo {
    /// 创建新的编码器信息
    pub fn new(encoder_type: EncoderType, device_name: impl Into<String>) -> Self {
        Self {
            encoder_type,
            device_name: device_name.into(),
            device_path: None,
            supported_formats: Vec::new(),
            max_resolution: None,
            driver_version: None,
        }
    }

    /// 设置设备路径
    pub fn with_device_path(mut self, path: impl Into<String>) -> Self {
        self.device_path = Some(path.into());
        self
    }

    /// 设置支持格式
    pub fn with_formats(mut self, formats: Vec<String>) -> Self {
        self.supported_formats = formats;
        self
    }

    /// 设置最大分辨率
    pub fn with_max_resolution(mut self, width: u32, height: u32) -> Self {
        self.max_resolution = Some((width, height));
        self
    }

    /// 设置驱动版本
    pub fn with_driver_version(mut self, version: impl Into<String>) -> Self {
        self.driver_version = Some(version.into());
        self
    }
}

/// GPU 编码器管理器
pub struct GpuEncoder {
    /// 当前使用的编码器类型
    encoder_type: EncoderType,
    /// 编码器信息
    info: Option<GpuEncoderInfo>,
    /// 是否可用
    available: bool,
}

impl GpuEncoder {
    /// 创建新的 GPU 编码器管理器
    ///
    /// 自动检测最佳可用编码器
    pub fn new() -> Self {
        let (encoder_type, info) = Self::detect_best_encoder_with_info();
        let available = encoder_type.is_hardware();

        log::info!("GPU Encoder initialized: {} (available: {})", encoder_type, available);

        Self {
            encoder_type,
            info,
            available,
        }
    }

    /// 创建指定类型的编码器
    pub fn with_encoder(encoder_type: EncoderType) -> Self {
        let info = match encoder_type {
            EncoderType::NVENC if nvenc_available() => detect_nvenc_info(),
            EncoderType::VAAPI if vaapi_available() => detect_vaapi_info(),
            #[cfg(target_os = "macos")]
            EncoderType::VideoToolbox if videotoolbox_available() => detect_videotoolbox_info(),
            _ => None,
        };

        let available = info.is_some();

        Self {
            encoder_type,
            info,
            available,
        }
    }

    /// 检测最佳编码器
    pub fn detect_best_encoder() -> EncoderType {
        detect_best_encoder_static()
    }

    /// 检测最佳编码器并返回详细信息
    fn detect_best_encoder_with_info() -> (EncoderType, Option<GpuEncoderInfo>) {
        // 优先级 1: NVIDIA NVENC
        if nvenc_available() {
            if let Some(info) = detect_nvenc_info() {
                log::info!("NVENC detected: {}", info.device_name);
                return (EncoderType::NVENC, Some(info));
            }
            return (
                EncoderType::NVENC,
                Some(GpuEncoderInfo::new(EncoderType::NVENC, "NVIDIA GPU")),
            );
        }

        // 优先级 2: VA-API (Linux)
        #[cfg(target_os = "linux")]
        if vaapi_available() {
            if let Some(info) = detect_vaapi_info() {
                log::info!("VA-API detected: {}", info.device_name);
                return (EncoderType::VAAPI, Some(info));
            }
            return (
                EncoderType::VAAPI,
                Some(GpuEncoderInfo::new(EncoderType::VAAPI, "VA-API Device")),
            );
        }

        // 优先级 3: VideoToolbox (macOS)
        #[cfg(target_os = "macos")]
        if videotoolbox_available() {
            if let Some(info) = detect_videotoolbox_info() {
                log::info!("VideoToolbox detected");
                return (EncoderType::VideoToolbox, Some(info));
            }
            return (
                EncoderType::VideoToolbox,
                Some(GpuEncoderInfo::new(EncoderType::VideoToolbox, "Apple GPU")),
            );
        }

        // 回退到软件编码
        log::info!("No hardware encoder available, falling back to software encoding");
        (EncoderType::Software, None)
    }

    /// 获取当前编码器类型
    pub fn encoder_type(&self) -> EncoderType {
        self.encoder_type
    }

    /// 获取编码器信息
    pub fn info(&self) -> Option<&GpuEncoderInfo> {
        self.info.as_ref()
    }

    /// 检查是否可用
    pub fn is_available(&self) -> bool {
        self.available
    }

    /// 是否为硬件编码器
    pub fn is_hardware(&self) -> bool {
        self.encoder_type.is_hardware()
    }

    /// 获取 FFmpeg 编码参数
    ///
    /// 返回 (编码器名称, 额外选项列表)
    pub fn ffmpeg_params(&self) -> (&'static str, Vec<String>) {
        let codec = self.encoder_type.ffmpeg_codec();
        let mut options = Vec::new();

        match self.encoder_type {
            EncoderType::NVENC => {
                // NVENC 优化参数
                options.push("-preset".to_string());
                options.push("p4".to_string()); // 平衡质量和速度
                options.push("-rc".to_string());
                options.push("vbr".to_string()); // 可变比特率
                options.push("-cq".to_string());
                options.push("23".to_string()); // 质量级别
            }
            EncoderType::VAAPI => {
                // VA-API 参数
                if let Some(ref info) = self.info {
                    if let Some(ref device) = info.device_path {
                        options.push("-vaapi_device".to_string());
                        options.push(device.clone());
                    }
                }
                options.push("-qp".to_string());
                options.push("23".to_string());
            }
            EncoderType::VideoToolbox => {
                // VideoToolbox 参数
                options.push("-allow_sw".to_string());
                options.push("0".to_string()); // 优先硬件
                options.push("-realtime".to_string());
                options.push("1".to_string()); // 实时编码
            }
            EncoderType::Software => {
                // 软件编码参数
                options.push("-preset".to_string());
                options.push("medium".to_string());
                options.push("-crf".to_string());
                options.push("23".to_string());
            }
        }

        (codec, options)
    }

    /// 获取硬件加速初始化命令
    pub fn hwaccel_params(&self) -> Vec<String> {
        let mut params = Vec::new();

        if let Some(hwaccel) = self.encoder_type.hwaccel() {
            params.push("-hwaccel".to_string());
            params.push(hwaccel.to_string());

            // 特定硬件的额外参数
            match self.encoder_type {
                EncoderType::NVENC => {
                    params.push("-hwaccel_output_format".to_string());
                    params.push("cuda".to_string());
                }
                EncoderType::VAAPI => {
                    params.push("-hwaccel_output_format".to_string());
                    params.push("vaapi".to_string());
                }
                _ => {}
            }
        }

        params
    }

    /// 获取所有可用的编码器列表
    pub fn list_available_encoders() -> Vec<EncoderType> {
        let mut encoders = Vec::new();

        if nvenc_available() {
            encoders.push(EncoderType::NVENC);
        }

        #[cfg(target_os = "linux")]
        if vaapi_available() {
            encoders.push(EncoderType::VAAPI);
        }

        #[cfg(target_os = "macos")]
        if videotoolbox_available() {
            encoders.push(EncoderType::VideoToolbox);
        }

        encoders.push(EncoderType::Software);

        encoders
    }

    /// 获取系统 GPU 信息摘要
    pub fn system_gpu_summary() -> String {
        let mut summary = String::new();
        summary.push_str("GPU Encoding Support:\n");

        // NVENC
        summary.push_str(&format!("  NVENC: {}\n", 
            if nvenc_available() { "✓ Available" } else { "✗ Not available" }));

        // VA-API
        #[cfg(target_os = "linux")]
        summary.push_str(&format!("  VA-API: {}\n",
            if vaapi_available() { "✓ Available" } else { "✗ Not available" }));

        // VideoToolbox
        #[cfg(target_os = "macos")]
        summary.push_str(&format!("  VideoToolbox: {}\n",
            if videotoolbox_available() { "✓ Available" } else { "✗ Not available" }));

        summary.push_str("  Software: ✓ Always available\n");

        summary
    }
}

impl Default for GpuEncoder {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局最佳编码器缓存
static BEST_ENCODER: OnceLock<EncoderType> = OnceLock::new();

/// 检测最佳编码器（带缓存）
pub fn detect_best_encoder_static() -> EncoderType {
    *BEST_ENCODER.get_or_init(|| {
        if nvenc_available() {
            EncoderType::NVENC
        } else if vaapi_available() {
            EncoderType::VAAPI
        } else if videotoolbox_available() {
            EncoderType::VideoToolbox
        } else {
            EncoderType::Software
        }
    })
}

/// 检查 NVENC 是否可用
pub fn nvenc_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        // 方法1: 检查 nvidia-smi 命令
        if Command::new("nvidia-smi").arg("-L").output().map(|o| o.status.success()).unwrap_or(false) {
            // 方法2: 检查 FFmpeg 是否支持 nvenc
            return check_ffmpeg_codec("h264_nvenc");
        }
    }

    #[cfg(target_os = "windows")]
    {
        // Windows: 检查 nvidia-smi.exe 或相关 DLL
        if Command::new("nvidia-smi.exe").arg("-L").output().map(|o| o.status.success()).unwrap_or(false) {
            return check_ffmpeg_codec("h264_nvenc");
        }
        
        // 检查 NVIDIA 驱动文件
        let nvidia_dlls = [
            "C:\\Windows\\System32\\nvEncodeAPI64.dll",
            "C:\\Windows\\SysWOW64\\nvEncodeAPI.dll",
        ];
        
        for dll in &nvidia_dlls {
            if std::path::Path::new(dll).exists() {
                return check_ffmpeg_codec("h264_nvenc");
            }
        }
    }

    false
}

/// 检查 VA-API 是否可用
pub fn vaapi_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        // 方法1: 检查 DRI 设备
        let dri_devices = ["/dev/dri/renderD128", "/dev/dri/renderD129", "/dev/dri/card0"];
        let has_dri = dri_devices.iter().any(|p| std::path::Path::new(p).exists());

        if has_dri {
            // 方法2: 检查 FFmpeg 是否支持 vaapi
            if check_ffmpeg_codec("h264_vaapi") {
                // 方法3: 尝试运行 vainfo
                if let Ok(output) = Command::new("vainfo").output() {
                    if output.status.success() {
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        // 检查是否支持 H.264 编码
                        return stdout.contains("H264") || stdout.contains("h264");
                    }
                }
                // 即使没有 vainfo，只要 FFmpeg 支持就认为可用
                return true;
            }
        }
    }

    false
}

/// 检查 VideoToolbox 是否可用 (macOS)
pub fn videotoolbox_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        // 检查 FFmpeg 是否支持 videotoolbox
        return check_ffmpeg_codec("h264_videotoolbox");
    }

    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// 检查 FFmpeg 是否支持指定编码器
fn check_ffmpeg_codec(codec: &str) -> bool {
    Command::new("ffmpeg")
        .args(["-encoders"])
        .output()
        .map(|o| {
            if o.status.success() {
                let stdout = String::from_utf8_lossy(&o.stdout);
                stdout.contains(codec)
            } else {
                false
            }
        })
        .unwrap_or(false)
}

/// 检测 NVENC 详细信息
fn detect_nvenc_info() -> Option<GpuEncoderInfo> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = Command::new("nvidia-smi")
            .args(["--query-gpu=name,driver_version,memory.total", "--format=csv,noheader"])
            .output() 
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let parts: Vec<&str> = stdout.trim().split(',').map(|s| s.trim()).collect();
                if parts.len() >= 3 {
                    return Some(
                        GpuEncoderInfo::new(EncoderType::NVENC, parts[0])
                            .with_driver_version(parts[1])
                            .with_formats(vec!["H.264".to_string(), "H.265".to_string()])
                    );
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = Command::new("nvidia-smi.exe")
            .args(["--query-gpu=name,driver_version,memory.total", "--format=csv,noheader"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let parts: Vec<&str> = stdout.trim().split(',').map(|s| s.trim()).collect();
                if parts.len() >= 3 {
                    return Some(
                        GpuEncoderInfo::new(EncoderType::NVENC, parts[0])
                            .with_driver_version(parts[1])
                            .with_formats(vec!["H.264".to_string(), "H.265".to_string()])
                    );
                }
            }
        }
    }

    None
}

/// 检测 VA-API 详细信息
#[cfg(target_os = "linux")]
fn detect_vaapi_info() -> Option<GpuEncoderInfo> {
    // 尝试获取设备信息
    let device_path = if std::path::Path::new("/dev/dri/renderD128").exists() {
        Some("/dev/dri/renderD128".to_string())
    } else if std::path::Path::new("/dev/dri/card0").exists() {
        Some("/dev/dri/card0".to_string())
    } else {
        None
    };

    // 尝试通过 vainfo 获取信息
    if let Ok(output) = Command::new("vainfo").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            
            // 解析显卡名称
            let vendor = if stdout.contains("Intel") {
                "Intel GPU"
            } else if stdout.contains("AMD") || stdout.contains("Radeon") {
                "AMD GPU"
            } else {
                "VA-API Device"
            };

            // 解析支持的格式
            let mut formats = vec!["H.264".to_string()];
            if stdout.contains("HEVC") || stdout.contains("h265") {
                formats.push("H.265".to_string());
            }
            if stdout.contains("VP8") {
                formats.push("VP8".to_string());
            }
            if stdout.contains("VP9") {
                formats.push("VP9".to_string());
            }

            let mut info = GpuEncoderInfo::new(EncoderType::VAAPI, vendor)
                .with_formats(formats);

            if let Some(path) = device_path {
                info = info.with_device_path(path);
            }

            return Some(info);
        }
    }

    // 基础信息
    let mut info = GpuEncoderInfo::new(EncoderType::VAAPI, "VA-API Device")
        .with_formats(vec!["H.264".to_string()]);

    if let Some(path) = device_path {
        info = info.with_device_path(path);
    }

    Some(info)
}

#[cfg(not(target_os = "linux"))]
fn detect_vaapi_info() -> Option<GpuEncoderInfo> {
    None
}

/// 检测 VideoToolbox 详细信息
#[cfg(target_os = "macos")]
fn detect_videotoolbox_info() -> Option<GpuEncoderInfo> {
    // VideoToolbox 是 macOS 原生 API，通常都支持 H.264/H.265
    let formats = vec!["H.264".to_string(), "H.265".to_string()];
    
    Some(GpuEncoderInfo::new(EncoderType::VideoToolbox, "Apple VideoToolbox")
        .with_formats(formats)
        .with_max_resolution(3840, 2160)) // 支持 4K
}

#[cfg(not(target_os = "macos"))]
fn detect_videotoolbox_info() -> Option<GpuEncoderInfo> {
    None
}

/// 检测系统上所有可用的 GPU 编码器
pub fn detect_all_gpu_encoders() -> Vec<GpuEncoderInfo> {
    let mut encoders = Vec::new();

    if nvenc_available() {
        if let Some(info) = detect_nvenc_info() {
            encoders.push(info);
        } else {
            encoders.push(GpuEncoderInfo::new(EncoderType::NVENC, "NVIDIA GPU"));
        }
    }

    #[cfg(target_os = "linux")]
    if vaapi_available() {
        if let Some(info) = detect_vaapi_info() {
            encoders.push(info);
        } else {
            encoders.push(GpuEncoderInfo::new(EncoderType::VAAPI, "VA-API Device"));
        }
    }

    #[cfg(target_os = "macos")]
    if videotoolbox_available() {
        if let Some(info) = detect_videotoolbox_info() {
            encoders.push(info);
        } else {
            encoders.push(GpuEncoderInfo::new(EncoderType::VideoToolbox, "Apple GPU"));
        }
    }

    encoders
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoder_type_name() {
        assert_eq!(EncoderType::NVENC.name(), "NVIDIA NVENC");
        assert_eq!(EncoderType::VAAPI.name(), "VA-API");
        assert_eq!(EncoderType::Software.name(), "Software (libx264)");
    }

    #[test]
    fn test_encoder_type_ffmpeg_codec() {
        assert_eq!(EncoderType::NVENC.ffmpeg_codec(), "h264_nvenc");
        assert_eq!(EncoderType::VAAPI.ffmpeg_codec(), "h264_vaapi");
        assert_eq!(EncoderType::Software.ffmpeg_codec(), "libx264");
    }

    #[test]
    fn test_encoder_type_is_hardware() {
        assert!(EncoderType::NVENC.is_hardware());
        assert!(EncoderType::VAAPI.is_hardware());
        assert!(!EncoderType::Software.is_hardware());
    }

    #[test]
    fn test_gpu_encoder_info() {
        let info = GpuEncoderInfo::new(EncoderType::NVENC, "RTX 4090")
            .with_driver_version("545.23")
            .with_max_resolution(3840, 2160);

        assert_eq!(info.device_name, "RTX 4090");
        assert_eq!(info.driver_version, Some("545.23".to_string()));
        assert_eq!(info.max_resolution, Some((3840, 2160)));
    }

    #[test]
    fn test_detect_best_encoder() {
        let encoder = detect_best_encoder_static();
        // 至少应该返回一个有效的编码器类型
        assert!([
            EncoderType::NVENC,
            EncoderType::VAAPI,
            EncoderType::VideoToolbox,
            EncoderType::Software
        ].contains(&encoder));
    }

    #[test]
    fn test_gpu_encoder_params() {
        let encoder = GpuEncoder::with_encoder(EncoderType::Software);
        let (codec, options) = encoder.ffmpeg_params();
        
        assert_eq!(codec, "libx264");
        assert!(options.contains(&"-preset".to_string()));
    }

    #[test]
    fn test_system_gpu_summary() {
        let summary = GpuEncoder::system_gpu_summary();
        assert!(summary.contains("GPU Encoding Support"));
        assert!(summary.contains("Software"));
    }
}
