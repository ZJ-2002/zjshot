//! 自动保存模块
//!
//! 提供录制结束后的自动保存功能，包括智能文件名生成、
//! 异步保存和系统通知。
//!
//! # 使用示例
//!
//! ```rust,ignore
//! use zjshot::auto_save::{AutoSaveManager, SaveConfig};
//!
//! let config = SaveConfig {
//!     save_dir: "/home/user/Pictures/zjshot".to_string(),
//!     use_smart_filename: true,
//!     copy_to_clipboard: true,
//!     show_notification: true,
//! };
//!
//! let manager = AutoSaveManager::new(config);
//! 
//! // 从 OCR 获取智能文件名
//! let ocr_text = "项目计划书 - 2024年总结报告";
//! manager.save_with_smart_name(image, ocr_text, "png").await?;
//! ```

use crate::smart_filename::SmartFilenameGenerator;
use anyhow::{Context, Result};
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 保存配置
#[derive(Debug, Clone)]
pub struct SaveConfig {
    /// 保存目录
    pub save_dir: String,
    /// 使用智能文件名（基于 OCR）
    pub use_smart_filename: bool,
    /// 自动复制到剪贴板
    pub copy_to_clipboard: bool,
    /// 显示保存通知
    pub show_notification: bool,
    /// 文件名前缀
    pub filename_prefix: String,
    /// 图片格式
    pub image_format: ImageFormat,
    /// 图片质量 (1-100，仅对 JPEG/WebP 有效)
    pub image_quality: u8,
    /// 保存成功后打开文件夹
    pub open_folder_after_save: bool,
}

/// 图片格式
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
}

impl ImageFormat {
    /// 获取文件扩展名
    pub fn extension(&self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Webp => "webp",
        }
    }

    /// 获取 MIME 类型
    pub fn mime_type(&self) -> &'static str {
        match self {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::Webp => "image/webp",
        }
    }
}

impl Default for SaveConfig {
    fn default() -> Self {
        Self {
            save_dir: dirs::picture_dir()
                .map(|p| p.join("zjshot").to_string_lossy().to_string())
                .unwrap_or_else(|| "./zjshot".to_string()),
            use_smart_filename: true,
            copy_to_clipboard: true,
            show_notification: true,
            filename_prefix: "zjshot".to_string(),
            image_format: ImageFormat::Png,
            image_quality: 90,
            open_folder_after_save: false,
        }
    }
}

/// 保存结果
#[derive(Debug, Clone)]
pub struct SaveResult {
    /// 保存的文件路径
    pub file_path: PathBuf,
    /// 文件大小（字节）
    pub file_size: u64,
    /// 保存耗时
    pub duration: Duration,
    /// 是否已复制到剪贴板
    pub copied_to_clipboard: bool,
    /// 生成的文件名（不含扩展名）
    pub filename: String,
}

impl SaveResult {
    /// 获取文件大小的格式化字符串
    pub fn file_size_formatted(&self) -> String {
        format_file_size(self.file_size)
    }
}

/// 自动保存管理器
pub struct AutoSaveManager {
    config: SaveConfig,
    generator: SmartFilenameGenerator,
    last_save_path: Option<PathBuf>,
}

impl AutoSaveManager {
    /// 创建新的自动保存管理器
    pub fn new(config: SaveConfig) -> Self {
        // 确保保存目录存在
        let _ = std::fs::create_dir_all(&config.save_dir);

        Self {
            config,
            generator: SmartFilenameGenerator::new(),
            last_save_path: None,
        }
    }

    /// 使用智能文件名保存图片
    ///
    /// # 参数
    /// * `image` - 要保存的图片
    /// * `ocr_text` - OCR 识别的文本，用于生成智能文件名
    /// * `extension` - 文件扩展名（可选，默认使用配置中的格式）
    ///
    /// # 返回
    /// 保存结果，包含文件路径和元信息
    pub fn save_with_smart_name(
        &mut self,
        image: &RgbaImage,
        ocr_text: Option<&str>,
        extension: Option<&str>,
    ) -> Result<SaveResult> {
        let start = Instant::now();

        // 生成文件名
        let filename = if self.config.use_smart_filename {
            if let Some(text) = ocr_text {
                if !text.trim().is_empty() {
                    self.generator.generate(text, &self.config.save_dir)
                } else {
                    self.generate_default_filename()
                }
            } else {
                self.generate_default_filename()
            }
        } else {
            self.generate_default_filename()
        };

        // 确定文件扩展名
        let ext = extension
            .map(|e| e.trim_start_matches('.').to_string())
            .unwrap_or_else(|| self.config.image_format.extension().to_string());

        // 构建完整路径
        let file_path = Path::new(&self.config.save_dir).join(format!("{}. {}", filename, ext));

        // 保存图片
        self.save_image_internal(image, &file_path, &ext)?;

        // 获取文件大小
        let file_size = std::fs::metadata(&file_path)?.len();

        // 复制到剪贴板（如果启用）
        let copied_to_clipboard = if self.config.copy_to_clipboard {
            self.copy_image_to_clipboard(&file_path)
        } else {
            false
        };

        // 发送通知（如果启用）
        if self.config.show_notification {
            self.send_save_notification(&file_path, file_size);
        }

        // 打开文件夹（如果启用）
        if self.config.open_folder_after_save {
            self.open_folder(&file_path);
        }

        let duration = start.elapsed();

        // 记录最后保存路径
        self.last_save_path = Some(file_path.clone());

        Ok(SaveResult {
            file_path,
            file_size,
            duration,
            copied_to_clipboard,
            filename,
        })
    }

    /// 使用默认文件名保存图片
    pub fn save_with_default_name(&mut self, image: &RgbaImage) -> Result<SaveResult> {
        self.save_with_smart_name(image, None, None)
    }

    /// 保存到指定路径
    pub fn save_to_path(&self, image: &RgbaImage, path: &Path) -> Result<SaveResult> {
        let start = Instant::now();

        // 确保目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // 确定格式
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_else(|| "png".to_string());

        // 保存图片
        self.save_image_internal(image, path, &ext)?;

        // 获取文件大小
        let file_size = std::fs::metadata(path)?.len();

        let duration = start.elapsed();

        let filename = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        Ok(SaveResult {
            file_path: path.to_path_buf(),
            file_size,
            duration,
            copied_to_clipboard: false,
            filename,
        })
    }

    /// 内部图片保存实现
    fn save_image_internal(&self, image: &RgbaImage, path: &Path, format: &str) -> Result<()> {
        match format.to_lowercase().as_str() {
            "png" => {
                image.save_with_format(path, image::ImageFormat::Png)?;
            }
            "jpeg" | "jpg" => {
                // 转换为 RGB 再保存（JPEG 不支持 Alpha）
                let rgb_image = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
                let _dynamic_rgb = image::DynamicImage::ImageRgb8(rgb_image);
                
                // 使用 image 库的 JPEG 编码器
                let file = std::fs::File::create(path)
                    .with_context(|| format!("创建文件失败: {:?}", path))?;
                let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                    file, 
                    self.config.image_quality
                );
                let rgb = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
                encoder.encode(&rgb, image.width(), image.height(), image::ColorType::Rgb8.into())
                    .with_context(|| "JPEG 编码失败")?;
            }
            "webp" => {
                image.save_with_format(path, image::ImageFormat::WebP)?;
            }
            _ => {
                // 默认使用 PNG
                image.save_with_format(path, image::ImageFormat::Png)?;
            }
        }

        log::info!("图片已保存: {:?}", path);
        Ok(())
    }

    /// 生成默认文件名
    fn generate_default_filename(&self) -> String {
        let now = chrono::Local::now();
        format!("{}_{}", self.config.filename_prefix, now.format("%Y%m%d_%H%M%S"))
    }

    /// 复制图片到剪贴板
    fn copy_image_to_clipboard(&self, path: &Path) -> bool {
        match arboard::Clipboard::new() {
            Ok(mut clipboard) => {
                // 尝试加载图片
                match image::open(path) {
                    Ok(img) => {
                        let rgba = img.to_rgba8();
                        let (width, height) = rgba.dimensions();
                        
                        // 创建图片数据
                        let image_data = arboard::ImageData {
                            width: width as usize,
                            height: height as usize,
                            bytes: rgba.into_raw().into(),
                        };

                        match clipboard.set_image(image_data) {
                            Ok(_) => {
                                log::info!("图片已复制到剪贴板: {:?}", path);
                                true
                            }
                            Err(e) => {
                                log::warn!("复制图片到剪贴板失败: {}", e);
                                false
                            }
                        }
                    }
                    Err(e) => {
                        log::warn!("加载图片失败: {}", e);
                        false
                    }
                }
            }
            Err(e) => {
                log::warn!("创建剪贴板失败: {}", e);
                false
            }
        }
    }

    /// 发送保存通知
    fn send_save_notification(&self, path: &Path, size: u64) {
        let filename = path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let size_str = format_file_size(size);
        
        log::info!("已保存: {} ({})", filename, size_str);
        
        // TODO: 集成系统通知（Linux: notify-send, Windows: winrt-notification）
        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            let _ = Command::new("notify-send")
                .args([
                    "ZjShot",
                    &format!("截图已保存\n{} ({})", filename, size_str),
                    "-i",
                    "camera-photo",
                    "-t",
                    "3000",
                ])
                .output();
        }

        #[cfg(target_os = "windows")]
        {
            // Windows 通知可以使用 winrt-notification crate
            // 这里仅记录日志
            log::info!("Windows notification: Screenshot saved - {} ({})", filename, size_str);
        }
    }

    /// 打开文件夹
    fn open_folder(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            #[cfg(target_os = "linux")]
            {
                use std::process::Command;
                let _ = Command::new("xdg-open").arg(parent).output();
            }

            #[cfg(target_os = "windows")]
            {
                use std::process::Command;
                let _ = Command::new("explorer").arg(parent).output();
            }

            #[cfg(target_os = "macos")]
            {
                use std::process::Command;
                let _ = Command::new("open").arg(parent).output();
            }
        }
    }

    /// 获取最后保存的路径
    pub fn last_save_path(&self) -> Option<&Path> {
        self.last_save_path.as_deref()
    }

    /// 更新配置
    pub fn update_config(&mut self, config: SaveConfig) {
        // 确保新配置的目录存在
        let _ = std::fs::create_dir_all(&config.save_dir);
        self.config = config;
    }

    /// 获取当前配置
    pub fn config(&self) -> &SaveConfig {
        &self.config
    }
}

impl Default for AutoSaveManager {
    fn default() -> Self {
        Self::new(SaveConfig::default())
    }
}

/// 格式化文件大小
fn format_file_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = size as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.1} {}", size, UNITS[unit_index])
}

/// 便捷函数：快速保存图片
///
/// # 示例
/// ```
/// use zjshot::auto_save::quick_save_image;
/// use image::RgbaImage;
///
/// // let image = RgbaImage::new(100, 100);
/// // let path = quick_save_image(&image, None, None).unwrap();
/// ```
pub fn quick_save_image(
    image: &RgbaImage,
    ocr_text: Option<&str>,
    save_dir: Option<&str>,
) -> Result<PathBuf> {
    let mut config = SaveConfig::default();
    if let Some(dir) = save_dir {
        config.save_dir = dir.to_string();
    }

    let mut manager = AutoSaveManager::new(config);
    let result = manager.save_with_smart_name(image, ocr_text, None)?;
    Ok(result.file_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_config_default() {
        let config = SaveConfig::default();
        assert!(config.use_smart_filename);
        assert!(config.copy_to_clipboard);
        assert!(config.show_notification);
        assert_eq!(config.image_format, ImageFormat::Png);
        assert_eq!(config.image_quality, 90);
    }

    #[test]
    fn test_image_format_extension() {
        assert_eq!(ImageFormat::Png.extension(), "png");
        assert_eq!(ImageFormat::Jpeg.extension(), "jpeg");
        assert_eq!(ImageFormat::Webp.extension(), "webp");
    }

    #[test]
    fn test_format_file_size() {
        assert_eq!(format_file_size(0), "0.0 B");
        assert_eq!(format_file_size(512), "512.0 B");
        assert_eq!(format_file_size(1024), "1.0 KB");
        assert_eq!(format_file_size(1024 * 1024), "1.0 MB");
        assert_eq!(format_file_size(1024 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn test_save_result_file_size_formatted() {
        let result = SaveResult {
            file_path: PathBuf::from("/tmp/test.png"),
            file_size: 1024 * 1024,
            duration: Duration::from_millis(100),
            copied_to_clipboard: false,
            filename: "test".to_string(),
        };

        assert_eq!(result.file_size_formatted(), "1.0 MB");
    }

    #[test]
    fn test_auto_save_manager_creation() {
        let config = SaveConfig::default();
        let manager = AutoSaveManager::new(config);
        assert!(manager.last_save_path().is_none());
    }

    #[test]
    fn test_generate_default_filename() {
        let config = SaveConfig::default();
        let manager = AutoSaveManager::new(config);
        let filename = manager.generate_default_filename();
        
        assert!(filename.starts_with("zjshot_"));
        assert!(filename.len() > 10);
    }
}
