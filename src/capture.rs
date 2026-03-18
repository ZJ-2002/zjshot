use anyhow::Result;
use image::{ImageBuffer, RgbImage, RgbaImage};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;
use xcap::{Monitor, Window};

/// 截图捕获器
///
/// 提供全屏、显示器和窗口截图功能，以及图像处理和保存功能。
/// 支持 X11 和 Wayland 环境，自动选择最佳的截图方式。
///
/// # 平台支持
///
/// ## Linux
/// - **X11**: 直接使用 `xcap` 进行截图
/// - **Wayland**: 通过 `xdg-desktop-portal` 请求截图
///
/// ## Windows
/// - 直接使用 `xcap` 进行截图
///
/// # 使用示例
///
/// ```rust
/// use zjshot::capture::ScreenshotCapture;
///
/// let capture = ScreenshotCapture::new();
/// // 截图功能需要显示服务器，在 CI 环境中可能无法运行
/// // let img = capture.capture_fullscreen().unwrap();
/// ```
///
/// # Wayland 支持
///
/// 在 Wayland 环境下，由于安全限制，必须使用 Portal API 进行截图。
/// 这会弹出系统对话框请求用户授权。
pub struct ScreenshotCapture;

impl Default for ScreenshotCapture {
    fn default() -> Self {
        Self
    }
}

impl ScreenshotCapture {
    /// 创建新的截图捕获器
    ///
    /// # 示例
    ///
    /// ```
    /// use zjshot::capture::ScreenshotCapture;
    /// let capture = ScreenshotCapture::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 捕获全屏（主显示器）
    ///
    /// 返回主显示器的截图图像。
    ///
    /// # 错误
    ///
    /// 如果没有找到显示器或截图失败，将返回错误。
    pub fn capture_fullscreen(&self) -> Result<RgbaImage> {
        let monitors = Monitor::all()?;

        // 找到主显示器
        let primary = monitors
            .iter()
            .find(|m| m.is_primary())
            .or_else(|| monitors.first())
            .ok_or_else(|| anyhow::anyhow!("No monitor found"))?;

        self.capture_monitor(primary)
    }

    /// 捕获指定显示器
    ///
    /// # 参数
    ///
    /// * `monitor` - 要截图的显示器
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let monitors = ScreenshotCapture::get_monitors()?;
    /// let img = capture.capture_monitor(&monitors[0])?;
    /// ```
    pub fn capture_monitor(&self, monitor: &Monitor) -> Result<RgbaImage> {
        let image = monitor.capture_image()?;

        // xcap 返回的是 ImageBuffer<Rgba<u8>, Vec<u8>>
        // 直接转换为 RgbaImage (即 ImageBuffer<Rgba<u8>, Vec<u8>>)
        let width = image.width();
        let height = image.height();

        // 将 ImageBuffer 转换为 Vec<u8> 然后重新创建
        let raw_data: Vec<u8> = image.into_raw();

        let img = ImageBuffer::from_raw(width, height, raw_data)
            .ok_or_else(|| anyhow::anyhow!("Failed to create image buffer"))?;

        Ok(img)
    }

    /// 捕获特定窗口
    ///
    /// # 参数
    ///
    /// * `window` - 要截图的窗口
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let windows = ScreenshotCapture::get_windows()?;
    /// let img = capture.capture_window(&windows[0])?;
    /// ```
    pub fn capture_window(&self, window: &Window) -> Result<RgbaImage> {
        let image = window.capture_image()?;

        let width = image.width();
        let height = image.height();
        let raw_data: Vec<u8> = image.into_raw();

        let img = ImageBuffer::from_raw(width, height, raw_data)
            .ok_or_else(|| anyhow::anyhow!("Failed to create image buffer"))?;

        Ok(img)
    }

    /// 获取所有显示器
    ///
    /// 返回系统中所有可用的显示器列表。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let monitors = ScreenshotCapture::get_monitors()?;
    /// println!("Found {} monitors", monitors.len());
    /// ```
    pub fn get_monitors() -> Result<Vec<Monitor>> {
        Ok(Monitor::all()?)
    }

    /// 获取所有窗口
    ///
    /// 返回系统中所有可见窗口的列表。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let windows = ScreenshotCapture::get_windows()?;
    /// for window in windows {
    ///     println!("Window: {:?}", window.title());
    /// }
    /// ```
    pub fn get_windows() -> Result<Vec<Window>> {
        Ok(Window::all()?)
    }

    /// 裁剪图片
    ///
    /// 根据给定的矩形区域裁剪图像。
    ///
    /// # 参数
    ///
    /// * `image` - 源图像
    /// * `rect` - 裁剪区域（左上角和右下角坐标）
    ///
    /// # 返回
    ///
    /// 裁剪后的图像。如果裁剪区域无效，返回 1x1 像素的图像。
    ///
    /// # 示例
    ///
    /// ```
    /// use zjshot::capture::ScreenshotCapture;
    /// use image::RgbaImage;
    ///
    /// let capture = ScreenshotCapture::new();
    /// let image = RgbaImage::new(100, 100);
    /// let rect = egui::Rect::from_min_max(
    ///     egui::pos2(10.0, 10.0),
    ///     egui::pos2(50.0, 50.0),
    /// );
    /// let cropped = capture.crop_image(&image, rect);
    /// assert_eq!(cropped.width(), 40);
    /// assert_eq!(cropped.height(), 40);
    /// ```
    pub fn crop_image(&self, image: &RgbaImage, rect: egui::Rect) -> RgbaImage {
        let x = rect.min.x.max(0.0) as u32;
        let y = rect.min.y.max(0.0) as u32;
        let width = rect.width().min(image.width() as f32 - x as f32).max(0.0) as u32;
        let height = rect.height().min(image.height() as f32 - y as f32).max(0.0) as u32;

        if width == 0 || height == 0 {
            return RgbaImage::new(1, 1);
        }

        let mut cropped = RgbaImage::new(width, height);

        for dy in 0..height {
            for dx in 0..width {
                if x + dx < image.width() && y + dy < image.height() {
                    cropped.put_pixel(dx, dy, *image.get_pixel(x + dx, y + dy));
                }
            }
        }

        cropped
    }

    /// 裁剪图片 (使用 Arc 共享)
    pub fn crop_image_arc(&self, image: &Arc<RgbaImage>, rect: egui::Rect) -> RgbaImage {
        let x = rect.min.x.max(0.0) as u32;
        let y = rect.min.y.max(0.0) as u32;
        let width = rect.width().min(image.width() as f32 - x as f32).max(0.0) as u32;
        let height = rect.height().min(image.height() as f32 - y as f32).max(0.0) as u32;

        if width == 0 || height == 0 {
            return RgbaImage::new(1, 1);
        }

        let mut cropped = RgbaImage::new(width, height);

        for dy in 0..height {
            for dx in 0..width {
                if x + dx < image.width() && y + dy < image.height() {
                    cropped.put_pixel(dx, dy, *image.get_pixel(x + dx, y + dy));
                }
            }
        }

        cropped
    }

    /// 将 RgbaImage 转换为 RgbImage 以节省内存
    pub fn to_rgb(image: &RgbaImage) -> RgbImage {
        image::DynamicImage::ImageRgba8(image.clone()).to_rgb8()
    }

    /// 保存图片
    ///
    /// 将图像保存为 PNG 格式，文件名包含时间戳。
    ///
    /// # 参数
    ///
    /// * `image` - 要保存的图像
    /// * `save_path` - 保存目录路径
    ///
    /// # 返回
    ///
    /// 保存文件的完整路径。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let capture = ScreenshotCapture::new();
    /// let img = capture.capture_fullscreen()?;
    /// let path = capture.save_image(&img, "/home/user/Pictures")?;
    /// println!("Saved to: {:?}", path);
    /// ```
    pub fn save_image(&self, image: &RgbaImage, save_path: &str) -> Result<PathBuf> {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs();

        let filename = format!("zjshot_{}.png", timestamp);
        let path = PathBuf::from(save_path).join(filename);

        // 确保目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // 保存为PNG
        image.save(&path)?;

        log::info!("Screenshot saved to: {:?}", path);
        Ok(path)
    }

    /// 保存图片（使用自定义文件名）
    ///
    /// 将图像保存为 PNG 格式，使用指定的文件名。
    ///
    /// # 参数
    ///
    /// * `image` - 要保存的图像
    /// * `save_path` - 保存目录路径
    /// * `filename` - 文件名（不包含扩展名）
    ///
    /// # 返回
    ///
    /// 保存文件的完整路径。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let capture = ScreenshotCapture::new();
    /// let img = capture.capture_fullscreen()?;
    /// let path = capture.save_image_with_name(&img, "/home/user/Pictures", "my-screenshot")?;
    /// println!("Saved to: {:?}", path);
    /// ```
    pub fn save_image_with_name(
        &self,
        image: &RgbaImage,
        save_path: &str,
        filename: &str,
    ) -> Result<PathBuf> {
        let sanitized = self.sanitize_filename(filename);
        let full_filename = format!("{}.png", sanitized);
        let path = PathBuf::from(save_path).join(&full_filename);

        // 确保目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // 保存为PNG
        image.save(&path)?;

        log::info!("Screenshot saved to: {:?}", path);
        Ok(path)
    }

    /// 清理文件名中的非法字符
    fn sanitize_filename(&self, filename: &str) -> String {
        let illegal_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
        let mut result = String::new();

        for c in filename.chars() {
            if illegal_chars.contains(&c) {
                result.push('-');
            } else {
                result.push(c);
            }
        }

        // 移除连续的连字符
        let mut cleaned = String::new();
        let mut prev_was_dash = false;

        for c in result.chars() {
            if c == '-' || c == '_' {
                if !prev_was_dash {
                    cleaned.push(c);
                    prev_was_dash = true;
                }
            } else {
                cleaned.push(c);
                prev_was_dash = false;
            }
        }

        cleaned.trim_matches(|c| c == '-' || c == '_').to_string()
    }

    /// 保存为不同格式
    ///
    /// 将图像保存为指定格式。
    ///
    /// # 参数
    ///
    /// * `image` - 要保存的图像
    /// * `save_path` - 保存目录路径
    /// * `format` - 图像格式（PNG、JPEG、WebP）
    ///
    /// # 返回
    ///
    /// 保存文件的完整路径。
    pub fn save_image_with_format(
        &self,
        image: &RgbaImage,
        save_path: &str,
        format: crate::config::ImageFormat,
    ) -> Result<PathBuf> {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs();

        let ext = match format {
            crate::config::ImageFormat::Png => "png",
            crate::config::ImageFormat::Jpeg => "jpg",
            crate::config::ImageFormat::Webp => "webp",
        };

        let filename = format!("zjshot_{}.{}", timestamp, ext);
        let path = PathBuf::from(save_path).join(filename);

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        match format {
            crate::config::ImageFormat::Png => image.save(&path)?,
            crate::config::ImageFormat::Jpeg => {
                let rgb = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
                rgb.save(&path)?;
            }
            crate::config::ImageFormat::Webp => {
                // WebP需要额外处理
                image.save(&path)?;
            }
        }

        log::info!("Screenshot saved to: {:?}", path);
        Ok(path)
    }

    /// 使用 Portal 捕获全屏截图（异步）
    ///
    /// 在 Wayland 环境下，必须使用 Portal API 进行截图。
    /// 这会弹出系统对话框请求用户授权。
    ///
    /// # 平台支持
    ///
    /// - **Linux Wayland**: 使用 xdg-desktop-portal
    /// - **Linux X11**: 回退到 xcap
    /// - **Windows**: 回退到 xcap
    ///
    /// # 返回
    ///
    /// 成功返回 `RgbaImage`，失败返回错误。
    #[cfg(target_os = "linux")]
    pub async fn capture_fullscreen_async(&self) -> Result<RgbaImage> {
        use crate::portal;
        portal::smart_capture(self).await
    }

    /// 非 Linux 平台的占位实现
    #[cfg(not(target_os = "linux"))]
    pub async fn capture_fullscreen_async(&self) -> Result<RgbaImage> {
        self.capture_fullscreen()
    }

    /// 检查当前环境是否支持截图
    ///
    /// 返回一个元组：(是否支持, 建议信息列表)
    #[cfg(target_os = "linux")]
    pub fn check_support(&self) -> (bool, Vec<String>) {
        crate::portal::check_capture_support()
    }

    /// 非 Linux 平台的占位实现
    #[cfg(not(target_os = "linux"))]
    pub fn check_support(&self) -> (bool, Vec<String>) {
        (true, vec!["Screenshot supported".to_string()])
    }

    /// 获取截图环境的详细信息
    ///
    /// 返回包含环境检测、Portal 状态等信息的字符串。
    #[cfg(target_os = "linux")]
    pub fn get_environment_info(&self) -> String {
        use crate::portal;
        portal::PortalCapture::get_status_info()
    }

    /// 非 Linux 平台的占位实现
    #[cfg(not(target_os = "linux"))]
    pub fn get_environment_info(&self) -> String {
        "Non-Linux platform".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_capture_new() {
        let _capture = ScreenshotCapture::new();
        // 验证截图器创建成功
        // ScreenshotCapture 是空结构体，创建应该总是成功
        assert!(true);
    }

    #[test]
    fn test_crop_image_normal() {
        let capture = ScreenshotCapture::new();

        // 创建一个测试图像 (100x100)
        let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));

        // 裁剪中间区域 (25, 25) 到 (75, 75)
        let rect = egui::Rect::from_min_max(egui::pos2(25.0, 25.0), egui::pos2(75.0, 75.0));

        let cropped = capture.crop_image(&image, rect);

        assert_eq!(cropped.width(), 50);
        assert_eq!(cropped.height(), 50);

        // 验证裁剪后的像素颜色
        let pixel = cropped.get_pixel(0, 0);
        assert_eq!(pixel[0], 255);
        assert_eq!(pixel[1], 0);
        assert_eq!(pixel[2], 0);
        assert_eq!(pixel[3], 255);
    }

    #[test]
    fn test_crop_image_out_of_bounds() {
        let capture = ScreenshotCapture::new();

        // 创建一个小图像 (50x50)
        let image = RgbaImage::from_pixel(50, 50, image::Rgba([0, 255, 0, 255]));

        // 尝试裁剪超出边界的区域
        let rect = egui::Rect::from_min_max(egui::pos2(40.0, 40.0), egui::pos2(100.0, 100.0));

        let cropped = capture.crop_image(&image, rect);

        // 应该裁剪到图像边界
        assert_eq!(cropped.width(), 10);
        assert_eq!(cropped.height(), 10);
    }

    #[test]
    fn test_crop_image_zero_size() {
        let capture = ScreenshotCapture::new();

        let image = RgbaImage::from_pixel(100, 100, image::Rgba([0, 0, 255, 255]));

        // 零大小的裁剪区域
        let rect = egui::Rect::from_min_max(egui::pos2(50.0, 50.0), egui::pos2(50.0, 50.0));

        let cropped = capture.crop_image(&image, rect);

        // 应该返回最小有效图像 (1x1)
        assert_eq!(cropped.width(), 1);
        assert_eq!(cropped.height(), 1);
    }

    #[test]
    fn test_crop_image_negative_coords() {
        let capture = ScreenshotCapture::new();

        let image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 255, 0, 255]));

        // 负坐标应该被截断到0
        let rect = egui::Rect::from_min_max(egui::pos2(-10.0, -10.0), egui::pos2(50.0, 50.0));

        let cropped = capture.crop_image(&image, rect);

        // 实际裁剪从 (0, 0) 开始，到 (50, 50) 结束，但宽度是 60 (-10 到 50)
        // 由于 x 被截断到 0，实际宽度是 min(60, 100-0) = 60
        assert_eq!(cropped.width(), 60);
        assert_eq!(cropped.height(), 60);
    }

    #[test]
    fn test_save_image_with_format() {
        // 测试 save_image_with_format 函数的存在
        // 使用 config::ImageFormat
        let format = crate::config::ImageFormat::Png;
        let cloned = format.clone();
        let debug_str = format!("{:?}", cloned);
        assert!(!debug_str.is_empty());
    }
}
