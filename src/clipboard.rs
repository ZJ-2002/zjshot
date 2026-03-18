use arboard::{Clipboard, ImageData};
use std::borrow::Cow;

/// 复制文本到剪贴板
pub fn copy_text_to_clipboard(text: &str) {
    match Clipboard::new() {
        Ok(mut clipboard) => {
            if let Err(e) = clipboard.set_text(text) {
                log::error!("复制文本失败: {}", e);
            } else {
                log::info!("文本已复制到剪贴板");
            }
        }
        Err(e) => log::error!("初始化剪贴板失败: {}", e),
    }
}

/// 复制图片到剪贴板
pub fn copy_image_to_clipboard(image: &image::RgbaImage) {
    match Clipboard::new() {
        Ok(mut clipboard) => {
            let width = image.width() as usize;
            let height = image.height() as usize;
            let bytes = image.as_raw();

            // 转换RGBA到ARGB (Windows剪贴板格式)
            let mut argb_data = Vec::with_capacity(bytes.len());
            for chunk in bytes.chunks(4) {
                argb_data.push(chunk[3]); // A
                argb_data.push(chunk[0]); // R
                argb_data.push(chunk[1]); // G
                argb_data.push(chunk[2]); // B
            }

            let img_data = ImageData {
                width,
                height,
                bytes: Cow::Owned(argb_data),
            };

            if let Err(e) = clipboard.set_image(img_data) {
                log::error!("复制图像失败: {}", e);
            } else {
                log::info!("图像已复制到剪贴板");
            }
        }
        Err(e) => log::error!("初始化剪贴板失败: {}", e),
    }
}
