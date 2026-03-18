//! 图像处理工具模块
//!
//! 提供 Stride 对齐处理、像素裁剪、区域提取等功能。
//! 主要用于视频录制和屏幕捕获中的内存对齐处理。

use image::{RgbaImage, Rgba};

/// 从带 Stride 的全屏像素流中提取选区像素
///
/// 显示驱动为了内存对齐优化（通常是 16、32 或 64 字节对齐），
/// 会在每一行像素的末尾添加一些"无效字节"。如果不正确处理 Stride，
/// 图像就会产生斜向扭曲或花屏。
///
/// # 参数说明
/// - `src_buffer`: 原始全屏像素数据 (通常是 RGBA)
/// - `full_width`: 全屏的宽度 (用于安全校验)
/// - `src_stride`: 原始数据的步长 (由 PipeWire 或 xcap 提供)
/// - `selection`: 用户框选的区域 (egui::Rect)
/// - `bytes_per_pixel`: 通常为 4 (RGBA)
///
/// # 返回
/// 紧凑排布的像素数据（无 Stride padding）
///
/// # 示例
/// ```rust,no_run
/// use zjshot::image_utils::crop_pixel_buffer;
/// use eframe::egui;
///
/// let src_buffer = vec![0u8; 1920 * 1080 * 4]; // 全屏像素
/// let selection = egui::Rect::from_min_size(
///     egui::pos2(100.0, 100.0),
///     egui::vec2(640.0, 480.0)
/// );
///
/// let cropped = crop_pixel_buffer(&src_buffer, 1920, 7680, selection, 4);
/// // 7680 = 1920 * 4，表示无额外 padding 的情况
/// ```
pub fn crop_pixel_buffer(
    src_buffer: &[u8],
    _full_width: u32,
    src_stride: usize,
    selection: egui::Rect,
    bytes_per_pixel: usize,
) -> Vec<u8> {
    // 1. 计算选区的整数坐标和尺寸
    let rect_x = selection.min.x as usize;
    let rect_y = selection.min.y as usize;
    let rect_w = selection.width() as usize;
    let rect_h = selection.height() as usize;

    // 2. 预分配目标 Buffer (紧凑排布，不保留 Stride)
    let mut dst_buffer = vec![0u8; rect_w * rect_h * bytes_per_pixel];

    // 3. 计算每一行需要拷贝的有效字节数
    let row_bytes = rect_w * bytes_per_pixel;

    // 4. 逐行拷贝逻辑
    for row in 0..rect_h {
        // 计算源数据中当前行的起始偏移量:
        // (起始行 + 当前行) * 步长 + (起始列 * 像素字节)
        let src_start = (rect_y + row) * src_stride + (rect_x * bytes_per_pixel);
        let src_end = src_start + row_bytes;

        // 计算目标数据中当前行的起始偏移量:
        let dst_start = row * row_bytes;
        let dst_end = dst_start + row_bytes;

        // 执行内存拷贝 (利用 slice 优化)
        if src_end <= src_buffer.len() {
            dst_buffer[dst_start..dst_end].copy_from_slice(&src_buffer[src_start..src_end]);
        } else {
            log::warn!(
                "Source buffer overflow: src_end={}, buffer_len={}",
                src_end,
                src_buffer.len()
            );
            break;
        }
    }

    dst_buffer
}

/// 将带 Stride 的像素数据转换为 RgbaImage
///
/// # 参数
/// - `buffer`: 带 Stride 的像素数据
/// - `width`: 图像宽度
/// - `height`: 图像高度
/// - `stride`: 步长（每行字节数，可能大于 width * 4）
///
/// # 返回
/// 转换后的 RgbaImage
pub fn stride_buffer_to_rgba(
    buffer: &[u8],
    width: u32,
    height: u32,
    stride: usize,
) -> Option<RgbaImage> {
    if stride < width as usize * 4 {
        log::error!("Stride {} is less than required {}", stride, width as usize * 4);
        return None;
    }

    let mut image = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let src_offset = y as usize * stride + x as usize * 4;
            if src_offset + 3 < buffer.len() {
                image.put_pixel(
                    x,
                    y,
                    Rgba([
                        buffer[src_offset],
                        buffer[src_offset + 1],
                        buffer[src_offset + 2],
                        buffer[src_offset + 3],
                    ]),
                );
            }
        }
    }

    Some(image)
}

/// 从全屏缓冲区裁剪指定区域为 RgbaImage
///
/// 这个函数结合了 stride 处理和裁剪功能
///
/// # 参数
/// - `full_buffer`: 全屏像素数据
/// - `full_width`: 全屏宽度
/// - `full_height`: 全屏高度
/// - `src_stride`: 源数据步长
/// - `crop_rect`: 裁剪区域
///
/// # 返回
/// 裁剪后的 RgbaImage
pub fn crop_stride_buffer_to_rgba(
    full_buffer: &[u8],
    full_width: u32,
    full_height: u32,
    src_stride: usize,
    crop_rect: egui::Rect,
) -> Option<RgbaImage> {
    // 验证裁剪区域
    let x = crop_rect.min.x.max(0.0) as u32;
    let y = crop_rect.min.y.max(0.0) as u32;
    let width = crop_rect.width().min(full_width as f32 - x as f32) as u32;
    let height = crop_rect.height().min(full_height as f32 - y as f32) as u32;

    if width == 0 || height == 0 {
        log::warn!("Invalid crop dimensions: {}x{}", width, height);
        return None;
    }

    // 使用 crop_pixel_buffer 提取数据
    let cropped = crop_pixel_buffer(
        full_buffer,
        full_width,
        src_stride,
        egui::Rect::from_min_size(
            egui::pos2(x as f32, y as f32),
            egui::vec2(width as f32, height as f32),
        ),
        4,
    );

    // 转换为 RgbaImage（数据已经是紧凑的）
    let mut image = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let offset = (y * width + x) as usize * 4;
            if offset + 3 < cropped.len() {
                image.put_pixel(
                    x,
                    y,
                    Rgba([cropped[offset], cropped[offset + 1], cropped[offset + 2], cropped[offset + 3]]),
                );
            }
        }
    }

    Some(image)
}

/// 计算对齐后的 Stride
///
/// 根据宽度和对齐要求计算需要的步长
///
/// # 参数
/// - `width`: 图像宽度
/// - `bytes_per_pixel`: 每像素字节数
/// - `alignment`: 对齐字节数（通常为 64 或 256）
///
/// # 返回
/// 对齐后的步长
///
/// # 示例
/// ```
/// use zjshot::image_utils::calculate_aligned_stride;
///
/// let stride = calculate_aligned_stride(1920, 4, 64);
/// // 1920 * 4 = 7680, 向上取整到 64 的倍数 = 7680 (已经是 64 的倍数)
/// ```
pub fn calculate_aligned_stride(width: u32, bytes_per_pixel: usize, alignment: usize) -> usize {
    let row_bytes = width as usize * bytes_per_pixel;
    ((row_bytes + alignment - 1) / alignment) * alignment
}

/// 创建紧凑的像素缓冲区（无 Stride）
///
/// 从带 Stride 的缓冲区中去除 padding，创建紧凑的像素数据
///
/// # 参数
/// - `src`: 源缓冲区
/// - `width`: 图像宽度
/// - `height`: 图像高度
/// - `src_stride`: 源步长
///
/// # 返回
/// 紧凑的像素数据（大小为 width * height * 4）
pub fn create_compact_buffer(src: &[u8], width: u32, height: u32, src_stride: usize) -> Vec<u8> {
    let compact_stride = width as usize * 4;
    let mut dst = vec![0u8; compact_stride * height as usize];

    for y in 0..height as usize {
        let src_start = y * src_stride;
        let src_end = src_start + compact_stride;
        let dst_start = y * compact_stride;

        if src_end <= src.len() {
            dst[dst_start..dst_start + compact_stride].copy_from_slice(&src[src_start..src_end]);
        }
    }

    dst
}

/// 图像区域复制（支持 Stride）
///
/// 将源图像的指定区域复制到目标缓冲区
///
/// # 参数
/// - `src`: 源图像
/// - `dst`: 目标缓冲区
/// - `src_stride`: 源步长
/// - `dst_stride`: 目标步长
/// - `src_rect`: 源区域
/// - `dst_pos`: 目标位置
///
/// # 返回
/// 复制是否成功
pub fn copy_region(
    src: &[u8],
    dst: &mut [u8],
    src_stride: usize,
    dst_stride: usize,
    src_rect: egui::Rect,
    dst_pos: (usize, usize),
) -> bool {
    let src_x = src_rect.min.x as usize;
    let src_y = src_rect.min.y as usize;
    let width = src_rect.width() as usize * 4; // RGBA
    let height = src_rect.height() as usize;
    let (dst_x, dst_y) = dst_pos;

    for row in 0..height {
        let src_offset = (src_y + row) * src_stride + src_x * 4;
        let dst_offset = (dst_y + row) * dst_stride + dst_x * 4;

        if src_offset + width <= src.len() && dst_offset + width <= dst.len() {
            dst[dst_offset..dst_offset + width].copy_from_slice(&src[src_offset..src_offset + width]);
        } else {
            log::warn!("Buffer bounds check failed in copy_region");
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crop_pixel_buffer() {
        // 创建 10x10 的测试图像，stride = 12 (有 padding)
        let width = 10u32;
        let stride = 48usize; // 10 * 4 = 40, 对齐到 16 的倍数 = 48
        let height = 10u32;
        
        let mut buffer = vec![0u8; stride * height as usize];
        
        // 填充可识别的模式
        for y in 0..height as usize {
            for x in 0..width as usize {
                let offset = y * stride + x * 4;
                buffer[offset] = x as u8;
                buffer[offset + 1] = y as u8;
                buffer[offset + 2] = 255;
                buffer[offset + 3] = 255;
            }
        }

        // 裁剪 4x4 的区域，从 (2, 3) 开始
        let selection = egui::Rect::from_min_size(
            egui::pos2(2.0, 3.0),
            egui::vec2(4.0, 4.0),
        );

        let cropped = crop_pixel_buffer(&buffer, width, stride, selection, 4);

        // 验证大小
        assert_eq!(cropped.len(), 4 * 4 * 4); // 4x4 RGBA

        // 验证第一个像素 (2, 3)
        assert_eq!(cropped[0], 2); // x
        assert_eq!(cropped[1], 3); // y
        assert_eq!(cropped[2], 255);
        assert_eq!(cropped[3], 255);
    }

    #[test]
    fn test_calculate_aligned_stride() {
        assert_eq!(calculate_aligned_stride(1920, 4, 64), 7680); // 1920*4 = 7680, 已是64倍数
        assert_eq!(calculate_aligned_stride(1921, 4, 64), 7744); // 1921*4 = 7684, 向上取整
        assert_eq!(calculate_aligned_stride(100, 4, 256), 512);  // 400 -> 512 (next multiple of 256)
    }

    #[test]
    fn test_create_compact_buffer() {
        let width = 4u32;
        let height = 3u32;
        let src_stride = 32usize; // 4*4=16, 对齐到 32
        
        let mut src = vec![0u8; src_stride * height as usize];
        
        // 填充红色
        for y in 0..height as usize {
            for x in 0..width as usize {
                let offset = y * src_stride + x * 4;
                src[offset] = 255;     // R
                src[offset + 1] = 0;   // G
                src[offset + 2] = 0;   // B
                src[offset + 3] = 255; // A
            }
        }

        let compact = create_compact_buffer(&src, width, height, src_stride);
        
        // 验证大小
        assert_eq!(compact.len(), (width * height * 4) as usize);
        
        // 验证第一个像素是红色
        assert_eq!(compact[0], 255);
        assert_eq!(compact[1], 0);
        assert_eq!(compact[2], 0);
        assert_eq!(compact[3], 255);
    }

    #[test]
    fn test_stride_buffer_to_rgba() {
        let width = 2u32;
        let height = 2u32;
        let stride = 16usize; // 2*4=8, 对齐到 16
        
        let mut buffer = vec![0u8; stride * height as usize];
        // 设置一个蓝色像素
        buffer[0] = 0;
        buffer[1] = 0;
        buffer[2] = 255;
        buffer[3] = 255;
        
        let image = stride_buffer_to_rgba(&buffer, width, height, stride);
        assert!(image.is_some());
        
        let img = image.unwrap();
        assert_eq!(img.width(), width);
        assert_eq!(img.height(), height);
        
        // 检查第一个像素
        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[0], 0);
        assert_eq!(pixel[1], 0);
        assert_eq!(pixel[2], 255);
        assert_eq!(pixel[3], 255);
    }
}
