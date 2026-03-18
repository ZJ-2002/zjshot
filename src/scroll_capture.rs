use crate::input_simulator::ScrollInputHandler;
use anyhow::Result;
use image::{Rgba, RgbaImage};
use std::time::Instant;

/// 滚动模式
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollMode {
    Auto,   // 自动滚动
    Manual, // 手动滚动
}

/// 滚动截图状态
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollCaptureState {
    Idle,
    Recording,
    Stitching,
    Finished,
    Error,
}

/// 进度信息
#[derive(Debug, Clone, Default)]
pub struct ScrollProgress {
    pub captured_frames: usize,
    pub current_height: u32,
    pub estimated_total_height: Option<u32>,
    pub is_scrolling: bool,
}

/// 图像相似度比较配置
const SIMILARITY_THRESHOLD: f64 = 0.95; // 相似度阈值，用于检测是否滚动到底
const TEMPLATE_MATCH_THRESHOLD: f32 = 0.85; // 模板匹配阈值
const OVERLAP_SEARCH_RATIO: f32 = 0.3; // 重叠区域搜索比例（从底部取多少作为模板）
const MIN_OVERLAP: u32 = 50; // 最小重叠像素
const MAX_OVERLAP: u32 = 500; // 最大重叠像素

/// 滚动截图会话
pub struct ScrollCaptureSession {
    pub mode: ScrollMode,
    pub state: ScrollCaptureState,
    pub frames: Vec<RgbaImage>,
    pub target_rect: Option<egui::Rect>,
    pub last_capture_time: Instant,
    pub capture_interval_ms: u64,
    pub scroll_amount: i32,
    pub stitched_image: Option<RgbaImage>,
    pub progress: ScrollProgress,
    pub scroll_count: u32,
    pub max_scrolls: u32, // 最大滚动次数，防止无限滚动
    pub last_frame_similarity: f64,
}

impl ScrollCaptureSession {
    pub fn new(mode: ScrollMode) -> Self {
        Self {
            mode,
            state: ScrollCaptureState::Idle,
            frames: Vec::new(),
            target_rect: None,
            last_capture_time: Instant::now(),
            capture_interval_ms: 800, // 默认800ms，给页面滚动和加载留出时间
            scroll_amount: 300,       // 默认滚动300像素
            stitched_image: None,
            progress: ScrollProgress::default(),
            scroll_count: 0,
            max_scrolls: 100, // 默认最多滚动100次
            last_frame_similarity: 0.0,
        }
    }

    /// 开始录制
    pub fn start(&mut self, rect: egui::Rect) {
        self.state = ScrollCaptureState::Recording;
        self.target_rect = Some(rect);
        self.frames.clear();
        self.stitched_image = None;
        self.scroll_count = 0;
        self.last_frame_similarity = 0.0;
        self.progress = ScrollProgress::default();
        log::info!(
            "Started scroll capture in {:?} mode, rect: {:?}",
            self.mode,
            rect
        );
    }

    /// 停止录制
    pub fn stop(&mut self) {
        self.state = ScrollCaptureState::Idle;
        log::info!(
            "Stopped scroll capture, captured {} frames",
            self.frames.len()
        );
    }

    /// 添加帧
    pub fn add_frame(&mut self, frame: RgbaImage) {
        // 检查与上一帧的相似度（仅在自动模式下）
        if self.mode == ScrollMode::Auto && !self.frames.is_empty() {
            let last_frame = self.frames.last().unwrap();
            self.last_frame_similarity = calculate_similarity(last_frame, &frame);

            // 如果相似度极高，可能是已经滚动到底
            if self.last_frame_similarity > SIMILARITY_THRESHOLD {
                log::info!(
                    "Detected end of scroll (similarity: {:.2}%)",
                    self.last_frame_similarity * 100.0
                );
                self.state = ScrollCaptureState::Finished;
                return;
            }
        }

        self.frames.push(frame);
        self.last_capture_time = Instant::now();
        self.progress.captured_frames = self.frames.len();

        // 估算总高度（简单估算：每帧高度 * 预期帧数）
        if let Some(first_frame) = self.frames.first() {
            let frame_height = first_frame.height();
            let estimated_frames =
                (self.max_scrolls as f32 * self.scroll_amount as f32 / frame_height as f32) as u32;
            self.progress.estimated_total_height = Some(frame_height * estimated_frames);
        }

        log::debug!(
            "Added frame {}, total: {}",
            self.frames.len(),
            self.frames.len()
        );
    }

    /// 检查是否需要捕获下一帧（自动模式）
    pub fn should_capture(&self) -> bool {
        if self.state != ScrollCaptureState::Recording {
            return false;
        }

        if self.mode != ScrollMode::Auto {
            return false;
        }

        // 检查是否超过最大滚动次数
        if self.scroll_count >= self.max_scrolls {
            log::info!("Reached max scroll count: {}", self.max_scrolls);
            return false;
        }

        self.last_capture_time.elapsed().as_millis() as u64 >= self.capture_interval_ms
    }

    /// 检查是否完成
    pub fn is_finished(&self) -> bool {
        self.state == ScrollCaptureState::Finished
    }

    /// 执行自动滚动
    pub fn perform_scroll(&mut self) -> bool {
        if self.scroll_count >= self.max_scrolls {
            log::info!("Reached max scroll count");
            self.state = ScrollCaptureState::Finished;
            return false;
        }

        self.scroll_count += 1;
        self.progress.is_scrolling = true;

        // 使用 enigo 模拟鼠标滚轮
        simulate_mouse_scroll(-self.scroll_amount);

        log::debug!(
            "Auto-scroll #{}, amount: {}",
            self.scroll_count,
            self.scroll_amount
        );
        true
    }

    /// 停止滚动并设置完成状态
    pub fn finish(&mut self) {
        self.state = ScrollCaptureState::Finished;
        self.progress.is_scrolling = false;
        log::info!(
            "Scroll capture finished, {} frames captured",
            self.frames.len()
        );
    }

    /// 拼接所有帧（使用模板匹配找重叠区域）
    pub fn stitch_frames(&mut self) -> Result<RgbaImage> {
        if self.frames.is_empty() {
            anyhow::bail!("No frames to stitch");
        }

        if self.frames.len() == 1 {
            return Ok(self.frames[0].clone());
        }

        self.state = ScrollCaptureState::Stitching;
        log::info!(
            "Starting image stitching for {} frames...",
            self.frames.len()
        );

        let _width = self.frames[0].width();
        let mut result = self.frames[0].clone();
        let mut total_overlap: u64 = 0;

        for i in 1..self.frames.len() {
            let frame = &self.frames[i];

            // 使用模板匹配找重叠区域
            let overlap = find_overlap_region_template_match(&result, frame);

            if let Some(overlap_height) = overlap {
                total_overlap += overlap_height as u64;
                log::debug!("Frame {}: found overlap of {} pixels", i, overlap_height);
                result = append_frame_with_overlap(result, frame, overlap_height);
            } else {
                log::warn!("Frame {}: no overlap found, using default overlap", i);
                // 如果没有找到重叠，使用一个较小的默认值
                let default_overlap = (result.height() as f32 * 0.1).min(100.0) as u32;
                result = append_frame_with_overlap(result, frame, default_overlap);
            }

            self.progress.current_height = result.height();
        }

        let avg_overlap = if self.frames.len() > 1 {
            total_overlap as f32 / (self.frames.len() - 1) as f32
        } else {
            0.0
        };

        log::info!(
            "Stitching complete: {} frames -> {}x{} (avg overlap: {:.1}px)",
            self.frames.len(),
            result.width(),
            result.height(),
            avg_overlap
        );

        self.stitched_image = Some(result.clone());
        self.state = ScrollCaptureState::Finished;
        Ok(result)
    }
}

/// 计算两帧图像的相似度（用于检测滚动是否停止）
fn calculate_similarity(frame1: &RgbaImage, frame2: &RgbaImage) -> f64 {
    if frame1.width() != frame2.width() || frame1.height() != frame2.height() {
        return 0.0;
    }

    let mut total_diff: u64 = 0;
    let mut pixel_count: u64 = 0;

    for (p1, p2) in frame1.pixels().zip(frame2.pixels()) {
        // 计算像素差异（简化的L1距离）
        let diff = (p1[0] as i32 - p2[0] as i32).abs()
            + (p1[1] as i32 - p2[1] as i32).abs()
            + (p1[2] as i32 - p2[2] as i32).abs()
            + (p1[3] as i32 - p2[3] as i32).abs();
        total_diff += diff as u64;
        pixel_count += 1;
    }

    if pixel_count == 0 {
        return 1.0;
    }

    // 归一化到 [0, 1]，1.0 表示完全相同
    let max_diff_per_pixel = 255 * 4;
    let avg_diff = total_diff as f64 / pixel_count as f64 / max_diff_per_pixel as f64;
    1.0 - avg_diff.min(1.0)
}

/// 使用模板匹配找两帧图像的重叠区域
///
/// 从 frame1 底部提取模板，在 frame2 顶部区域滑动匹配
/// 返回最佳匹配位置的重叠高度
fn find_overlap_region_template_match(frame1: &RgbaImage, frame2: &RgbaImage) -> Option<u32> {
    let width = frame1.width();
    let height1 = frame1.height();
    let height2 = frame2.height();

    if width != frame2.width() {
        log::warn!("Frame width mismatch: {} vs {}", width, frame2.width());
        return None;
    }

    // 计算模板高度（取 frame1 底部的 OVERLAP_SEARCH_RATIO 比例）
    let template_height = ((height1 as f32 * OVERLAP_SEARCH_RATIO).max(MIN_OVERLAP as f32) as u32)
        .min(MAX_OVERLAP)
        .min(height1);

    // 搜索范围：在 frame2 的顶部区域
    let search_start = 0;
    let search_end = (height2 as f32 * OVERLAP_SEARCH_RATIO * 2.0).max(MIN_OVERLAP as f32) as u32;
    let search_end = search_end.min(height2 - template_height);

    if search_end <= search_start {
        return None;
    }

    let mut best_match_y = 0u32;
    let mut best_score = f64::MAX;

    // 为性能考虑，可以使用降采样
    let scale = if width > 800 { 2 } else { 1 };

    if scale > 1 {
        // 降采样处理
        let template =
            extract_and_downsample_template(frame1, height1 - template_height, height1, scale);
        let search_area =
            extract_and_downsample_template(frame2, 0, search_end + template_height, scale);

        let template_h_scaled = template.height();
        let search_h_scaled = search_area.height();

        for y in 0..=(search_h_scaled - template_h_scaled) {
            let score = calculate_template_mse_scaled(&search_area, &template, y);
            if score < best_score {
                best_score = score;
                best_match_y = y * scale;
            }
        }
    } else {
        // 原始分辨率处理
        for y in search_start..=search_end {
            let score = calculate_template_mse(
                frame2,
                frame1,
                y,
                height1 - template_height,
                template_height,
            );
            if score < best_score {
                best_score = score;
                best_match_y = y;
            }
        }
    }

    // 验证匹配质量
    let max_possible_mse = 255.0 * 255.0 * 4.0; // RGBA四个通道的最大误差
    let normalized_score = best_score / max_possible_mse;

    log::debug!(
        "Template match: best_y={}, score={:.4}, threshold={:.2}",
        best_match_y,
        normalized_score,
        1.0 - TEMPLATE_MATCH_THRESHOLD as f64
    );

    // 如果匹配质量太差，返回 None
    if normalized_score > (1.0 - TEMPLATE_MATCH_THRESHOLD as f64) {
        return None;
    }

    // 计算重叠高度
    let overlap = if best_match_y > 0 {
        height1 - best_match_y
    } else {
        height1
    };

    Some(overlap.clamp(MIN_OVERLAP, MAX_OVERLAP))
}

/// 提取并降采样模板
fn extract_and_downsample_template(
    image: &RgbaImage,
    y_start: u32,
    y_end: u32,
    scale: u32,
) -> RgbaImage {
    let width = image.width();
    let height = y_end - y_start;
    let new_width = width / scale;
    let new_height = height / scale;

    let mut result = RgbaImage::new(new_width, new_height);

    for y in 0..new_height {
        for x in 0..new_width {
            // 简单平均降采样
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            let mut a = 0u32;

            for dy in 0..scale {
                for dx in 0..scale {
                    let pixel = image.get_pixel(
                        (x * scale + dx).min(width - 1),
                        y_start + (y * scale + dy).min(height - 1),
                    );
                    r += pixel[0] as u32;
                    g += pixel[1] as u32;
                    b += pixel[2] as u32;
                    a += pixel[3] as u32;
                }
            }

            let count = scale * scale;
            result.put_pixel(
                x,
                y,
                Rgba([
                    (r / count) as u8,
                    (g / count) as u8,
                    (b / count) as u8,
                    (a / count) as u8,
                ]),
            );
        }
    }

    result
}

/// 计算模板匹配的 MSE (Mean Squared Error)
fn calculate_template_mse(
    search_image: &RgbaImage,
    template_image: &RgbaImage,
    search_y: u32,
    template_y: u32,
    template_height: u32,
) -> f64 {
    let width = search_image.width();
    let mut total_error: f64 = 0.0;
    let mut pixel_count: u64 = 0;

    for y in 0..template_height {
        let search_row = search_y + y;
        let template_row = template_y + y;

        if search_row >= search_image.height() || template_row >= template_image.height() {
            break;
        }

        for x in 0..width {
            let p1 = search_image.get_pixel(x, search_row);
            let p2 = template_image.get_pixel(x, template_row);

            // 计算平方误差
            let dr = (p1[0] as i32 - p2[0] as i32) as f64;
            let dg = (p1[1] as i32 - p2[1] as i32) as f64;
            let db = (p1[2] as i32 - p2[2] as i32) as f64;
            let da = (p1[3] as i32 - p2[3] as i32) as f64;

            total_error += dr * dr + dg * dg + db * db + da * da;
            pixel_count += 1;
        }
    }

    if pixel_count == 0 {
        return f64::MAX;
    }

    total_error / pixel_count as f64
}

/// 计算降采样后的模板匹配 MSE
fn calculate_template_mse_scaled(
    search_image: &RgbaImage,
    template: &RgbaImage,
    offset_y: u32,
) -> f64 {
    let width = search_image.width();
    let template_height = template.height();

    if width != template.width() {
        return f64::MAX;
    }

    let mut total_error: f64 = 0.0;
    let mut pixel_count: u64 = 0;

    for y in 0..template_height {
        let search_y = offset_y + y;
        if search_y >= search_image.height() {
            break;
        }

        for x in 0..width {
            let p1 = search_image.get_pixel(x, search_y);
            let p2 = template.get_pixel(x, y);

            let dr = (p1[0] as i32 - p2[0] as i32) as f64;
            let dg = (p1[1] as i32 - p2[1] as i32) as f64;
            let db = (p1[2] as i32 - p2[2] as i32) as f64;
            let da = (p1[3] as i32 - p2[3] as i32) as f64;

            total_error += dr * dr + dg * dg + db * db + da * da;
            pixel_count += 1;
        }
    }

    if pixel_count == 0 {
        return f64::MAX;
    }

    total_error / pixel_count as f64
}

/// 拼接两帧图像，使用给定的重叠高度
fn append_frame_with_overlap(base: RgbaImage, new_frame: &RgbaImage, overlap: u32) -> RgbaImage {
    let width = base.width();
    let base_height = base.height();
    let new_height = new_frame.height();

    // 计算新图像的高度
    let result_height = base_height + new_height - overlap;
    let mut result = RgbaImage::new(width, result_height);

    // 复制 base 的所有像素
    for y in 0..base_height {
        for x in 0..width {
            result.put_pixel(x, y, *base.get_pixel(x, y));
        }
    }

    // 复制 new_frame 的非重叠部分（带渐变融合）
    let blend_zone = overlap.min(20); // 渐变融合区域高度
    let start_y = base_height.saturating_sub(overlap);

    for y in 0..new_height {
        let result_y = start_y + y;
        if result_y >= result_height {
            break;
        }

        for x in 0..width {
            let new_pixel = *new_frame.get_pixel(x, y);

            if y < blend_zone && result_y < base_height {
                // 在融合区域内进行 alpha 混合
                let base_pixel = *base.get_pixel(x, result_y);
                let t = y as f32 / blend_zone as f32; // 插值因子

                let blended = Rgba([
                    lerp(base_pixel[0], new_pixel[0], t),
                    lerp(base_pixel[1], new_pixel[1], t),
                    lerp(base_pixel[2], new_pixel[2], t),
                    lerp(base_pixel[3], new_pixel[3], t),
                ]);
                result.put_pixel(x, result_y, blended);
            } else if result_y >= base_height {
                // 完全使用新帧的像素
                result.put_pixel(x, result_y, new_pixel);
            }
            // 在重叠但不融合的区域，保留 base 的像素
        }
    }

    result
}

/// 线性插值
fn lerp(a: u8, b: u8, t: f32) -> u8 {
    let t = t.clamp(0.0, 1.0);
    ((a as f32) * (1.0 - t) + (b as f32) * t) as u8
}

/// 使用 enigo 模拟鼠标滚轮
///
/// `amount`: 滚动量，正值向上滚动，负值向下滚动
pub fn simulate_mouse_scroll(amount: i32) {
    use enigo::{Axis, Enigo, Mouse, Settings};

    std::thread::spawn(move || {
        let settings = Settings::default();
        match Enigo::new(&settings) {
            Ok(mut enigo) => {
                // 滚轮值：enigo scroll 参数是 (length, axis)
                // length > 0 向上滚动，length < 0 向下滚动
                if let Err(e) = enigo.scroll(amount, Axis::Vertical) {
                    log::error!("Failed to scroll mouse: {}", e);
                } else {
                    log::debug!("Mouse scrolled by {}", amount);
                }
            }
            Err(e) => {
                log::error!("Failed to create Enigo instance: {}", e);
            }
        }
    });
}

/// 滚动截图控制器
pub struct ScrollCaptureController {
    pub session: Option<ScrollCaptureSession>,
    pub auto_scroll: bool,
    pub scroll_interval_ms: u64,
    input_handler: ScrollInputHandler,
}

impl ScrollCaptureController {
    pub fn new() -> Self {
        let input_handler = ScrollInputHandler::new();
        
        // 如果自动滚动不可用，打印提示
        if !input_handler.supports_auto_scroll() {
            log::warn!("Auto-scroll not available: {}", input_handler.get_hint());
        }
        
        Self {
            session: None,
            auto_scroll: input_handler.supports_auto_scroll(),
            scroll_interval_ms: 800,
            input_handler,
        }
    }

    /// 开始滚动截图
    pub fn start(&mut self, mode: ScrollMode, rect: egui::Rect) {
        let mut session = ScrollCaptureSession::new(mode);
        session.capture_interval_ms = self.scroll_interval_ms;
        session.start(rect);
        self.session = Some(session);
    }

    /// 停止并返回拼接结果
    pub fn stop(&mut self) -> Option<RgbaImage> {
        if let Some(session) = self.session.as_mut() {
            session.stop();

            match session.stitch_frames() {
                Ok(image) => {
                    self.session = None;
                    return Some(image);
                }
                Err(e) => {
                    log::error!("Failed to stitch frames: {}", e);
                }
            }
        }

        self.session = None;
        None
    }

    /// 捕获一帧
    pub fn capture_frame(&mut self, frame: RgbaImage) {
        if let Some(session) = self.session.as_mut() {
            session.add_frame(frame);
        }
    }

    /// 用户手动滚动后捕获（手动模式）
    pub fn user_scrolled(&mut self, frame: RgbaImage) {
        if let Some(session) = self.session.as_mut() {
            if session.mode == ScrollMode::Manual && session.state == ScrollCaptureState::Recording
            {
                session.add_frame(frame);
            }
        }
    }

    /// 获取当前状态
    pub fn state(&self) -> ScrollCaptureState {
        self.session
            .as_ref()
            .map(|s| s.state)
            .unwrap_or(ScrollCaptureState::Idle)
    }

    /// 获取进度信息
    pub fn progress(&self) -> Option<&ScrollProgress> {
        self.session.as_ref().map(|s| &s.progress)
    }

    /// 检查是否正在录制
    pub fn is_recording(&self) -> bool {
        self.session
            .as_ref()
            .map(|s| s.state == ScrollCaptureState::Recording)
            .unwrap_or(false)
    }

    /// 检查是否完成
    pub fn is_finished(&self) -> bool {
        self.session
            .as_ref()
            .map(|s| s.is_finished())
            .unwrap_or(false)
    }

    /// 获取当前模式
    pub fn current_mode(&self) -> Option<ScrollMode> {
        self.session.as_ref().map(|s| s.mode)
    }

    /// 执行自动滚动（自动模式）
    pub fn perform_auto_scroll(&mut self) -> bool {
        if let Some(session) = self.session.as_mut() {
            if session.mode == ScrollMode::Auto && session.state == ScrollCaptureState::Recording {
                // 使用新的输入处理器执行滚动
                if self.input_handler.supports_auto_scroll() {
                    let success = self.input_handler.scroll();
                    if success {
                        session.scroll_count += 1;
                        session.progress.is_scrolling = true;
                    }
                    return success;
                } else {
                    // 手动模式下，只增加计数但不执行实际滚动
                    log::debug!("Manual scroll mode: waiting for user scroll");
                    return false;
                }
            }
        }
        false
    }

    /// 检查是否支持自动滚动
    pub fn supports_auto_scroll(&self) -> bool {
        self.input_handler.supports_auto_scroll()
    }

    /// 获取输入环境提示
    pub fn get_input_hint(&self) -> String {
        self.input_handler.get_hint()
    }

    /// 检查是否应该捕获下一帧
    pub fn should_capture(&self) -> bool {
        if let Some(session) = self.session.as_ref() {
            return session.should_capture();
        }
        false
    }

    /// 完成滚动并返回结果
    pub fn finish(&mut self) -> Option<RgbaImage> {
        if let Some(session) = self.session.as_mut() {
            session.finish();
        }
        self.stop()
    }

    /// 取消滚动截图
    pub fn cancel(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.stop();
        }
        self.session = None;
    }
}

impl Default for ScrollCaptureController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scroll_mode() {
        let mode = ScrollMode::Auto;
        assert_eq!(mode, ScrollMode::Auto);

        let mode = ScrollMode::Manual;
        assert_eq!(mode, ScrollMode::Manual);
    }

    #[test]
    fn test_scroll_capture_session_new() {
        let session = ScrollCaptureSession::new(ScrollMode::Auto);
        assert_eq!(session.mode, ScrollMode::Auto);
        assert_eq!(session.state, ScrollCaptureState::Idle);
        assert!(session.frames.is_empty());
    }

    #[test]
    fn test_calculate_similarity_identical() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));

        let similarity = calculate_similarity(&img1, &img2);
        assert!((similarity - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_similarity_different() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(100, 100, Rgba([0, 255, 0, 255]));

        let similarity = calculate_similarity(&img1, &img2);
        // 红色vs绿色: 每通道差异255, 总差异=1020, 归一化=1020/(255*4)=1.0, 相似度=0
        // 但计算的是 avg_diff / max_diff = 255/255 = 1.0 for each channel...
        // 实际: (255+255+0+0)/4 = 127.5 avg diff per channel, normalized = 127.5/255 = 0.5, similarity = 0.5
        assert!(
            similarity >= 0.4 && similarity <= 0.6,
            "Expected similarity ~0.5, got {}",
            similarity
        );
    }

    #[test]
    fn test_append_frame_with_overlap() {
        let base = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let new_frame = RgbaImage::from_pixel(100, 100, Rgba([0, 255, 0, 255]));

        let result = append_frame_with_overlap(base, &new_frame, 50);

        assert_eq!(result.width(), 100);
        assert_eq!(result.height(), 150); // 100 + 100 - 50
    }

    #[test]
    fn test_lerp() {
        assert_eq!(lerp(0, 100, 0.0), 0);
        assert_eq!(lerp(0, 100, 1.0), 100);
        assert_eq!(lerp(0, 100, 0.5), 50);
    }

    #[test]
    fn test_scroll_capture_state_transitions() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);

        // 初始状态
        assert_eq!(session.state, ScrollCaptureState::Idle);

        // 开始录制
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);
        assert_eq!(session.state, ScrollCaptureState::Recording);

        // 停止录制
        session.stop();
        assert_eq!(session.state, ScrollCaptureState::Idle);
    }

    #[test]
    fn test_add_frame() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Manual);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);

        // 添加帧
        let frame = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        session.add_frame(frame);

        assert_eq!(session.frames.len(), 1);
        assert_eq!(session.progress.captured_frames, 1);
    }

    #[test]
    fn test_scroll_capture_controller() {
        let mut controller = ScrollCaptureController::new();

        // 初始状态
        assert!(!controller.is_recording());
        assert!(controller.session.is_none());

        // 开始录制
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        controller.start(ScrollMode::Manual, rect);

        assert!(controller.is_recording());
        assert_eq!(controller.current_mode(), Some(ScrollMode::Manual));

        // 取消录制
        controller.cancel();
        assert!(!controller.is_recording());
    }

    #[test]
    fn test_calculate_similarity_different_sizes() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(200, 200, Rgba([255, 0, 0, 255]));

        // 不同尺寸的图像应该返回0相似度
        let similarity = calculate_similarity(&img1, &img2);
        assert_eq!(similarity, 0.0);
    }

    #[test]
    fn test_append_frame_no_overlap() {
        let base = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let new_frame = RgbaImage::from_pixel(100, 100, Rgba([0, 255, 0, 255]));

        // 零重叠
        let result = append_frame_with_overlap(base, &new_frame, 0);
        assert_eq!(result.height(), 200);

        // 完全重叠
        let base = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let result = append_frame_with_overlap(base, &new_frame, 100);
        assert_eq!(result.height(), 100);
    }

    #[test]
    fn test_lerp_clamping() {
        // 测试边界值
        assert_eq!(lerp(0, 100, -0.1), 0); // 应该被限制到0
        assert_eq!(lerp(0, 100, 1.1), 100); // 应该被限制到100
    }

    #[test]
    fn test_scroll_progress_default() {
        let progress = ScrollProgress::default();
        assert_eq!(progress.captured_frames, 0);
        assert_eq!(progress.current_height, 0);
        assert_eq!(progress.estimated_total_height, None);
        assert!(!progress.is_scrolling);
    }

    #[test]
    fn test_scroll_capture_session_default_values() {
        let session = ScrollCaptureSession::new(ScrollMode::Auto);
        
        assert_eq!(session.capture_interval_ms, 800);
        assert_eq!(session.scroll_amount, 300);
        assert_eq!(session.max_scrolls, 100);
        assert_eq!(session.scroll_count, 0);
        assert_eq!(session.last_frame_similarity, 0.0);
    }

    #[test]
    fn test_scroll_capture_session_manual_mode() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Manual);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        
        session.start(rect);
        assert_eq!(session.state, ScrollCaptureState::Recording);
        assert_eq!(session.mode, ScrollMode::Manual);
        
        // 手动模式下添加帧不会检查相似度
        let frame1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        session.add_frame(frame1.clone());
        assert_eq!(session.frames.len(), 1);
        
        // 添加完全相同的帧也不会触发完成
        session.add_frame(frame1);
        assert_eq!(session.frames.len(), 2);
        assert!(!session.is_finished());
    }

    #[test]
    fn test_scroll_capture_session_auto_mode_similarity() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        
        session.start(rect);
        
        // 添加第一帧
        let frame = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        session.add_frame(frame.clone());
        
        // 添加完全相同的帧，应该触发完成
        session.add_frame(frame);
        
        // 检查是否检测到高相似度
        assert!(session.last_frame_similarity > 0.95);
        assert!(session.is_finished());
    }

    #[test]
    fn test_calculate_similarity_partial() {
        // 创建部分相似的图像
        let mut img1 = RgbaImage::new(100, 100);
        let mut img2 = RgbaImage::new(100, 100);
        
        for y in 0..100 {
            for x in 0..100 {
                img1.put_pixel(x, y, Rgba([128, 128, 128, 255]));
                // img2 有一半不同
                if x < 50 {
                    img2.put_pixel(x, y, Rgba([128, 128, 128, 255]));
                } else {
                    img2.put_pixel(x, y, Rgba([200, 200, 200, 255]));
                }
            }
        }
        
        let similarity = calculate_similarity(&img1, &img2);
        // 应该在中等范围
        assert!(similarity > 0.0 && similarity < 1.0);
    }

    #[test]
    fn test_should_capture_conditions() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);
        
        // 初始状态不应该捕获
        assert!(!session.should_capture());
        
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);
        
        // 手动模式下不应该自动捕获
        let mut manual_session = ScrollCaptureSession::new(ScrollMode::Manual);
        manual_session.start(rect);
        assert!(!manual_session.should_capture());
        
        // 达到最大滚动次数后不应该捕获
        session.scroll_count = session.max_scrolls;
        assert!(!session.should_capture());
    }

    #[test]
    fn test_is_finished_states() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);
        
        // 初始状态
        assert!(!session.is_finished());
        
        // 设置为完成状态
        session.state = ScrollCaptureState::Finished;
        assert!(session.is_finished());
        
        // 错误状态不是完成
        session.state = ScrollCaptureState::Error;
        assert!(!session.is_finished());
    }

    #[test]
    fn test_stitch_frames_single() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Manual);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);
        
        // 添加单帧
        let frame = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        session.add_frame(frame.clone());
        
        // 拼接应该返回原帧
        let result = session.stitch_frames().unwrap();
        assert_eq!(result.width(), 100);
        assert_eq!(result.height(), 100);
    }

    #[test]
    fn test_stitch_frames_empty() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Manual);
        
        // 空帧应该报错
        let result = session.stitch_frames();
        assert!(result.is_err());
    }

    #[test]
    fn test_append_frame_with_overlap_blending() {
        // 创建渐变图像测试融合
        let mut base = RgbaImage::new(100, 100);
        let mut new_frame = RgbaImage::new(100, 100);
        
        for y in 0..100 {
            for x in 0..100 {
                base.put_pixel(x, y, Rgba([255, 0, 0, 255])); // 红色
                new_frame.put_pixel(x, y, Rgba([0, 255, 0, 255])); // 绿色
            }
        }
        
        // 使用20像素的重叠区域（正好等于融合区域）
        let result = append_frame_with_overlap(base, &new_frame, 20);
        assert_eq!(result.width(), 100);
        assert_eq!(result.height(), 180); // 100 + 100 - 20
        
        // 检查融合区域的颜色（应该是红绿混合）
        let blend_y = 90; // 在融合区域内
        let pixel = result.get_pixel(50, blend_y);
        // 应该是中间色调
        assert!(pixel[0] > 0 && pixel[0] < 255); // R
        assert!(pixel[1] > 0 && pixel[1] < 255); // G
    }

    #[test]
    fn test_scroll_capture_controller_state_management() {
        let mut controller = ScrollCaptureController::new();
        
        // 初始状态
        assert_eq!(controller.state(), ScrollCaptureState::Idle);
        assert!(!controller.is_recording());
        assert!(!controller.is_finished());
        assert!(controller.progress().is_none());
        assert!(controller.current_mode().is_none());
        
        // 开始录制
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        controller.start(ScrollMode::Manual, rect);
        
        assert_eq!(controller.state(), ScrollCaptureState::Recording);
        assert!(controller.is_recording());
        assert_eq!(controller.current_mode(), Some(ScrollMode::Manual));
        assert!(controller.progress().is_some());
    }

    #[test]
    fn test_scroll_capture_controller_capture_frame() {
        let mut controller = ScrollCaptureController::new();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        
        controller.start(ScrollMode::Manual, rect);
        
        // 捕获帧
        let frame = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        controller.capture_frame(frame);
        
        // 检查进度
        let progress = controller.progress().unwrap();
        assert_eq!(progress.captured_frames, 1);
    }

    #[test]
    fn test_scroll_capture_controller_user_scrolled() {
        let mut controller = ScrollCaptureController::new();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        
        controller.start(ScrollMode::Manual, rect);
        
        // 用户滚动后捕获
        let frame = RgbaImage::from_pixel(100, 100, Rgba([0, 255, 0, 255]));
        controller.user_scrolled(frame);
        
        // 检查进度
        let progress = controller.progress().unwrap();
        assert_eq!(progress.captured_frames, 1);
    }

    #[test]
    fn test_scroll_capture_controller_cancel() {
        let mut controller = ScrollCaptureController::new();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        
        controller.start(ScrollMode::Manual, rect);
        assert!(controller.is_recording());
        
        // 取消录制
        controller.cancel();
        assert!(!controller.is_recording());
        assert!(controller.session.is_none());
    }

    #[test]
    fn test_scroll_capture_controller_default() {
        let controller: ScrollCaptureController = Default::default();
        
        assert!(controller.session.is_none());
        // auto_scroll 取决于环境（Wayland 需要 ydotool）
        // 不能假设一定是 true 或 false
        assert_eq!(controller.scroll_interval_ms, 800);
    }

    #[test]
    fn test_extract_and_downsample_template() {
        // 创建测试图像
        let mut image = RgbaImage::new(100, 100);
        for y in 0..100 {
            for x in 0..100 {
                image.put_pixel(x, y, Rgba([x as u8, y as u8, 128, 255]));
            }
        }
        
        // 提取并降采样
        let template = extract_and_downsample_template(&image, 50, 100, 2);
        
        assert_eq!(template.width(), 50); // 100 / 2
        assert_eq!(template.height(), 25); // 50 / 2
    }

    #[test]
    fn test_find_overlap_region_different_widths() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(200, 100, Rgba([255, 0, 0, 255]));
        
        // 不同宽度的图像应该返回 None
        let overlap = find_overlap_region_template_match(&img1, &img2);
        assert!(overlap.is_none());
    }

    #[test]
    fn test_calculate_template_mse_scaled_mismatch() {
        let img1 = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        let img2 = RgbaImage::from_pixel(50, 50, Rgba([255, 0, 0, 255]));
        
        // 宽度不匹配应该返回 MAX
        let mse = calculate_template_mse_scaled(&img1, &img2, 0);
        assert_eq!(mse, f64::MAX);
    }

    #[test]
    fn test_calculate_template_mse_early_exit() {
        let search = RgbaImage::from_pixel(10, 5, Rgba([255, 0, 0, 255]));
        let template = RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
        
        // 模板高度超过搜索区域应该提前退出
        let mse = calculate_template_mse_scaled(&search, &template, 0);
        // 应该返回有效的MSE值，但不会panic
        assert!(mse >= 0.0);
    }

    #[test]
    fn test_perform_scroll_max_scrolls() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);
        
        // 设置已达到最大滚动次数
        session.scroll_count = session.max_scrolls;
        
        // 尝试滚动应该失败
        assert!(!session.perform_scroll());
        assert_eq!(session.state, ScrollCaptureState::Finished);
    }

    #[test]
    fn test_session_stop_clears_state() {
        let mut session = ScrollCaptureSession::new(ScrollMode::Auto);
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 100.0));
        session.start(rect);
        
        // 添加一些帧
        let frame = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        session.add_frame(frame);
        
        // 停止
        session.stop();
        
        assert_eq!(session.state, ScrollCaptureState::Idle);
        assert!(!session.is_finished());
    }
}
