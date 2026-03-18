use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// OCR 配置
///
/// 定义 OCR 引擎的延迟加载、内存管理和超时释放行为。
///
/// # 示例
///
/// ```
/// use zjshot::config::OcrConfig;
///
/// let config = OcrConfig::default();
/// println!("Lazy load enabled: {}", config.lazy_load);
/// println!("Timeout: {} seconds", config.timeout_seconds);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrConfig {
    /// 是否启用延迟加载
    ///
    /// 启用后，OCR 模型将在首次使用时加载，而不是程序启动时
    pub lazy_load: bool,
    /// 超时时间（秒）
    ///
    /// 超过此时间未使用 OCR 引擎时，将自动释放内存
    /// 默认 600 秒（10分钟）
    pub timeout_seconds: u64,
    /// 是否启用自动释放
    ///
    /// 启用后，系统会定期检查并释放长时间未使用的 OCR 引擎内存
    pub auto_release: bool,
    /// 启动时预加载模型
    ///
    /// 即使启用了延迟加载，如果此选项为 true，程序启动时也会预加载模型
    pub preload_on_startup: bool,
    /// 后台检查间隔（秒）
    ///
    /// 系统检查 OCR 引擎超时状态的间隔
    pub check_interval_seconds: u64,
}

impl Default for OcrConfig {
    fn default() -> Self {
        Self {
            lazy_load: true,
            timeout_seconds: 600, // 10分钟
            auto_release: true,
            preload_on_startup: false,
            check_interval_seconds: 60, // 每分钟检查一次
        }
    }
}

/// 窗口检测配置
///
/// 定义智能窗口识别的参数和开关。
///
/// # 示例
///
/// ```
/// use zjshot::config::WindowDetectConfig;
///
/// let config = WindowDetectConfig::default();
/// println!("Smart detect enabled: {}", config.enable_smart_detect);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowDetectConfig {
    /// 是否启用智能窗口检测
    pub enable_smart_detect: bool,
    /// 检测置信度阈值 (0.0 - 1.0)
    pub detect_confidence_threshold: f32,
    /// 边缘检测阈值 (5-100)
    pub edge_threshold: u8,
    /// 最小检测面积（像素）
    pub min_area: u32,
    /// 是否使用系统 API
    pub use_system_api: bool,
}

impl Default for WindowDetectConfig {
    fn default() -> Self {
        Self {
            enable_smart_detect: true,
            detect_confidence_threshold: 0.5,
            edge_threshold: 30,
            min_area: 1000,
            use_system_api: true,
        }
    }
}

/// 应用配置
///
/// 存储 zjshot 的所有配置选项，包括保存路径、快捷键、OCR 设置等。
///
/// # 示例
///
/// ```
/// use zjshot::config::AppConfig;
///
/// let config = AppConfig::default();
/// println!("Save path: {}", config.save_path);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub save_path: String,
    pub auto_save: bool,
    pub save_format: ImageFormat,
    pub copy_to_clipboard: bool,
    pub show_notification: bool,
    pub ocr_enabled: bool,
    pub ocr: OcrConfig,
    pub hotkeys: HotkeyConfig,
    pub annotation: AnnotationConfig,
    pub window_detect: WindowDetectConfig,
}

/// 图片保存格式
///
/// # 示例
///
/// ```
/// use zjshot::config::ImageFormat;
///
/// let format = ImageFormat::default();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ImageFormat {
    #[default]
    Png,
    Jpeg,
    Webp,
}

/// 快捷键配置
///
/// 定义所有截图功能的快捷键组合。
///
/// # 示例
///
/// ```
/// use zjshot::config::HotkeyConfig;
///
/// let hotkeys = HotkeyConfig::default();
/// println!("Standard capture: {}", hotkeys.capture_standard);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub capture_standard: String, // Ctrl + Up
    pub capture_pin: String,      // Ctrl + Down
    pub capture_ocr: String,      // Ctrl + Right
    pub capture_history: String,  // Ctrl + Left
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            capture_standard: "Ctrl+Up".to_string(),
            capture_pin: "Ctrl+Down".to_string(),
            capture_ocr: "Ctrl+Right".to_string(),
            capture_history: "Ctrl+Left".to_string(),
        }
    }
}

/// 标注配置
///
/// 定义标注工具的默认样式和行为。
///
/// # 示例
///
/// ```
/// use zjshot::config::AnnotationConfig;
///
/// let config = AnnotationConfig::default();
/// println!("Default stroke width: {}", config.default_stroke_width);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnotationConfig {
    pub default_color: [u8; 4],
    pub default_stroke_width: f32,
    pub show_ruler: bool,
}

impl Default for AnnotationConfig {
    fn default() -> Self {
        Self {
            default_color: [255, 0, 0, 255],
            default_stroke_width: 2.0,
            show_ruler: false,
        }
    }
}

impl Default for AppConfig {
    /// 创建默认配置
    ///
    /// 默认配置包括：
    /// - 保存路径：用户图片目录下的 zjshot 文件夹
    /// - 格式：PNG
    /// - 自动复制到剪贴板：开启
    /// - 显示通知：开启
    /// - OCR：开启（延迟加载）
    /// - 智能窗口检测：开启
    fn default() -> Self {
        let save_path = Self::default_save_path();

        Self {
            save_path: save_path.to_string_lossy().to_string(),
            auto_save: false,
            save_format: ImageFormat::Png,
            copy_to_clipboard: true,
            show_notification: true,
            ocr_enabled: true,
            ocr: OcrConfig::default(),
            hotkeys: HotkeyConfig::default(),
            annotation: AnnotationConfig::default(),
            window_detect: WindowDetectConfig::default(),
        }
    }
}

impl AppConfig {
    /// 从配置文件加载配置
    ///
    /// 如果配置文件不存在或读取失败，返回默认配置并保存到文件。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let config = AppConfig::load();
    /// ```
    pub fn load() -> Self {
        let config_path = Self::config_path();

        if config_path.exists() {
            match std::fs::read_to_string(&config_path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(config) => return config,
                    Err(e) => {
                        log::error!("Failed to parse config: {}", e);
                    }
                },
                Err(e) => {
                    log::error!("Failed to read config: {}", e);
                }
            }
        }

        // 返回默认配置并保存
        let config = Self::default();
        config.save();
        config
    }

    /// 保存配置到文件
    ///
    /// 配置将保存到系统配置目录下的 `zjshot/config.json`。
    pub fn save(&self) {
        let config_path = Self::config_path();

        // 确保配置目录存在
        if let Some(parent) = config_path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                log::error!("Failed to create config directory: {}", e);
                return;
            }
        }

        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(e) = std::fs::write(&config_path, json) {
                    log::error!("Failed to write config: {}", e);
                } else {
                    log::info!("Config saved to: {:?}", config_path);
                }
            }
            Err(e) => {
                log::error!("Failed to serialize config: {}", e);
            }
        }
    }

    /// 获取配置路径
    fn config_path() -> PathBuf {
        let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        config_dir.join("zjshot").join("config.json")
    }

    /// 获取默认保存路径
    fn default_save_path() -> PathBuf {
        let pictures_dir = dirs::picture_dir().unwrap_or_else(|| PathBuf::from("."));
        pictures_dir.join("zjshot")
    }

    /// 获取历史记录目录
    ///
    /// 返回 `~/.local/share/zjshot/history/` 或系统对应路径。
    pub fn history_dir() -> PathBuf {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        data_dir.join("zjshot").join("history")
    }

    /// 获取模型目录
    ///
    /// 返回 `~/.local/share/zjshot/models/` 或系统对应路径。
    /// OCR 模型应该放在此目录下。
    pub fn models_dir() -> PathBuf {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        data_dir.join("zjshot").join("models")
    }

    /// 获取 OCR 配置
    ///
    /// 返回 OCR 相关的配置选项。
    pub fn ocr_config(&self) -> &OcrConfig {
        &self.ocr
    }

    /// 是否应该预加载 OCR 模型
    ///
    /// 根据配置判断程序启动时是否应该预加载 OCR 模型。
    pub fn should_preload_ocr(&self) -> bool {
        self.ocr_enabled && self.ocr.preload_on_startup
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();

        assert_eq!(config.auto_save, false);
        assert_eq!(config.save_format, ImageFormat::Png);
        assert_eq!(config.copy_to_clipboard, true);
        assert_eq!(config.show_notification, true);
        assert_eq!(config.ocr_enabled, true);
        assert_eq!(config.window_detect.enable_smart_detect, true);
        assert_eq!(config.window_detect.detect_confidence_threshold, 0.5);
    }

    #[test]
    fn test_default_hotkeys() {
        let hotkeys = HotkeyConfig::default();

        assert_eq!(hotkeys.capture_standard, "Ctrl+Up");
        assert_eq!(hotkeys.capture_pin, "Ctrl+Down");
        assert_eq!(hotkeys.capture_ocr, "Ctrl+Right");
        assert_eq!(hotkeys.capture_history, "Ctrl+Left");
    }

    #[test]
    fn test_default_annotation_config() {
        let annotation = AnnotationConfig::default();

        assert_eq!(annotation.default_color, [255, 0, 0, 255]);
        assert_eq!(annotation.default_stroke_width, 2.0);
        assert_eq!(annotation.show_ruler, false);
    }

    #[test]
    fn test_default_ocr_config() {
        let ocr = OcrConfig::default();

        assert_eq!(ocr.lazy_load, true);
        assert_eq!(ocr.timeout_seconds, 600);
        assert_eq!(ocr.auto_release, true);
        assert_eq!(ocr.preload_on_startup, false);
        assert_eq!(ocr.check_interval_seconds, 60);
    }

    #[test]
    fn test_image_format_default() {
        let format = ImageFormat::default();
        assert_eq!(format, ImageFormat::Png);
    }

    #[test]
    fn test_config_serialization() {
        let config = AppConfig::default();

        // 序列化配置
        let json = serde_json::to_string_pretty(&config);
        assert!(json.is_ok());

        let json_str = json.unwrap();
        assert!(json_str.contains("save_path"));
        assert!(json_str.contains("auto_save"));
        assert!(json_str.contains("save_format"));
        assert!(json_str.contains("ocr"));
        assert!(json_str.contains("lazy_load"));
        assert!(json_str.contains("timeout_seconds"));
    }

    #[test]
    fn test_config_deserialization() {
        let json = r#"{
            "save_path": "/test/path",
            "auto_save": true,
            "save_format": "Jpeg",
            "copy_to_clipboard": false,
            "show_notification": false,
            "ocr_enabled": false,
            "ocr": {
                "lazy_load": false,
                "timeout_seconds": 300,
                "auto_release": false,
                "preload_on_startup": true,
                "check_interval_seconds": 30
            },
            "hotkeys": {
                "capture_standard": "Ctrl+Shift+1",
                "capture_pin": "Ctrl+Shift+2",
                "capture_ocr": "Ctrl+Shift+3",
                "capture_history": "Ctrl+Shift+4"
            },
            "annotation": {
                "default_color": [0, 255, 0, 255],
                "default_stroke_width": 5.0,
                "show_ruler": true
            },
            "window_detect": {
                "enable_smart_detect": true,
                "detect_confidence_threshold": 0.6,
                "edge_threshold": 25,
                "min_area": 2000,
                "use_system_api": true
            }
        }"#;

        let config: Result<AppConfig, _> = serde_json::from_str(json);
        assert!(config.is_ok());

        let config = config.unwrap();
        assert_eq!(config.save_path, "/test/path");
        assert_eq!(config.auto_save, true);
        assert_eq!(config.copy_to_clipboard, false);
        assert_eq!(config.annotation.default_stroke_width, 5.0);
        assert_eq!(config.annotation.show_ruler, true);
        assert_eq!(config.window_detect.detect_confidence_threshold, 0.6);
        assert_eq!(config.window_detect.edge_threshold, 25);

        // OCR 配置验证
        assert_eq!(config.ocr.lazy_load, false);
        assert_eq!(config.ocr.timeout_seconds, 300);
        assert_eq!(config.ocr.auto_release, false);
        assert_eq!(config.ocr.preload_on_startup, true);
        assert_eq!(config.ocr.check_interval_seconds, 30);
    }

    #[test]
    fn test_window_detect_config_default() {
        let config = WindowDetectConfig::default();

        assert_eq!(config.enable_smart_detect, true);
        assert_eq!(config.detect_confidence_threshold, 0.5);
        assert_eq!(config.edge_threshold, 30);
        assert_eq!(config.min_area, 1000);
        assert_eq!(config.use_system_api, true);
    }

    #[test]
    fn test_window_detect_config_serialization() {
        let config = WindowDetectConfig::default();

        let json = serde_json::to_string_pretty(&config);
        assert!(json.is_ok());

        let json_str = json.unwrap();
        assert!(json_str.contains("enable_smart_detect"));
        assert!(json_str.contains("detect_confidence_threshold"));
    }

    #[test]
    fn test_ocr_config_serialization() {
        let config = OcrConfig::default();

        let json = serde_json::to_string_pretty(&config);
        assert!(json.is_ok());

        let json_str = json.unwrap();
        assert!(json_str.contains("lazy_load"));
        assert!(json_str.contains("timeout_seconds"));
        assert!(json_str.contains("auto_release"));
        assert!(json_str.contains("preload_on_startup"));
    }

    #[test]
    fn test_config_load_save() {
        // 使用临时目录进行测试
        let temp_dir = std::env::temp_dir().join(format!("zjshot_test_{}", std::process::id()));
        std::fs::create_dir_all(&temp_dir).ok();

        // 创建测试配置文件
        let config_path = temp_dir.join("config.json");
        let test_config = r#"{"save_path":"/test","auto_save":true,"save_format":"Png","copy_to_clipboard":true,"show_notification":true,"ocr_enabled":true,"ocr":{"lazy_load":true,"timeout_seconds":600,"auto_release":true,"preload_on_startup":false,"check_interval_seconds":60},"hotkeys":{"capture_standard":"Ctrl+Up","capture_pin":"Ctrl+Down","capture_ocr":"Ctrl+Right","capture_history":"Ctrl+Left"},"annotation":{"default_color":[255,0,0,255],"default_stroke_width":2.0,"show_ruler":false},"window_detect":{"enable_smart_detect":true,"detect_confidence_threshold":0.5,"edge_threshold":30,"min_area":1000,"use_system_api":true}}"#;

        let mut file = std::fs::File::create(&config_path).unwrap();
        file.write_all(test_config.as_bytes()).unwrap();
        drop(file);

        // 验证文件可以被读取
        let content = std::fs::read_to_string(&config_path).unwrap();
        assert!(!content.is_empty());

        // 清理
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_history_dir() {
        let dir = AppConfig::history_dir();
        assert!(dir.to_string_lossy().contains("zjshot"));
        assert!(dir.to_string_lossy().contains("history"));
    }

    #[test]
    fn test_models_dir() {
        let dir = AppConfig::models_dir();
        assert!(dir.to_string_lossy().contains("zjshot"));
        assert!(dir.to_string_lossy().contains("models"));
    }

    #[test]
    fn test_should_preload_ocr() {
        let mut config = AppConfig::default();

        // 默认情况下不预加载
        assert!(!config.should_preload_ocr());

        // 启用预加载
        config.ocr.preload_on_startup = true;
        assert!(config.should_preload_ocr());

        // 禁用 OCR 时不预加载
        config.ocr_enabled = false;
        assert!(!config.should_preload_ocr());
    }

    #[test]
    fn test_ocr_config_accessor() {
        let config = AppConfig::default();
        let ocr_config = config.ocr_config();

        assert_eq!(ocr_config.lazy_load, true);
        assert_eq!(ocr_config.timeout_seconds, 600);
    }
}
