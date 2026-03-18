//! OCR 识别结果弹窗模块
//!
//! 提供异步显示 OCR 识别结果的功能，支持文本编辑、复制到剪贴板等操作。
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use zjshot::ocr_popup::OcrResultWindow;
//! use std::sync::{Arc, Mutex};
//!
//! // 创建弹窗状态
//! let ocr_window = Arc::new(Mutex::new(OcrResultWindow::new()));
//!
//! // 在 egui update 循环中显示
//! let response = ocr_window.lock().unwrap().show(ctx);
//!
//! // 从异步任务更新结果
//! ocr_window.lock().unwrap().set_result(text, confidence, regions);
//! ocr_window.lock().unwrap().open();
//! ```

use eframe::egui;
use crate::ocr::TextRegion;
use crate::layout_restore::{LayoutRestorer, convert_ocr_regions};
use std::cell::Cell;

/// OCR 结果弹窗状态
pub struct OcrResultWindow {
    /// 弹窗是否可见
    pub is_visible: bool,
    /// 识别的文本内容
    pub text: String,
    /// 平均置信度
    pub confidence: f32,
    /// 识别的文本区域
    pub regions: Vec<TextRegion>,
    /// 编辑中的文本
    pub edited_text: String,
    /// 关闭时是否自动复制
    pub copy_on_close: bool,
    /// 弹窗标题
    pub title: String,
    /// 窗口大小
    pub window_size: egui::Vec2,
    /// 窗口位置（None 表示居中）
    pub window_pos: Option<egui::Pos2>,
    /// 是否已编辑
    pub is_edited: bool,
    /// 复制成功提示计时器
    copy_success_timer: Option<std::time::Instant>,
    /// 文本选择范围
    selection_range: Option<(usize, usize)>,
}

/// 弹窗响应
#[derive(Debug, Clone, PartialEq)]
pub enum OcrWindowResponse {
    /// 无操作
    None,
    /// 已复制到剪贴板
    Copied,
    /// 弹窗已关闭
    Closed,
    /// 文本已编辑
    Edited(String),
    /// 已保存（如果未来支持保存到文件）
    Saved,
}

impl Default for OcrResultWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl OcrResultWindow {
    /// 创建新的 OCR 结果弹窗
    pub fn new() -> Self {
        Self {
            is_visible: false,
            text: String::new(),
            confidence: 0.0,
            regions: Vec::new(),
            edited_text: String::new(),
            copy_on_close: false,
            title: "OCR 识别结果".to_string(),
            window_size: egui::vec2(500.0, 400.0),
            window_pos: None,
            is_edited: false,
            copy_success_timer: None,
            selection_range: None,
        }
    }

    /// 设置识别结果
    ///
    /// # Arguments
    /// * `text` - 识别的文本内容
    /// * `confidence` - 平均置信度（0.0 - 1.0）
    /// * `regions` - 识别的文本区域列表
    pub fn set_result(&mut self, text: String, confidence: f32, regions: Vec<TextRegion>) {
        self.text = text.clone();
        self.edited_text = text;
        self.confidence = confidence.clamp(0.0, 1.0);
        self.regions = regions;
        self.is_edited = false;
        self.selection_range = None;
    }

    /// 从 OCR 区域设置结果（自动进行排版还原）
    ///
    /// # Arguments
    /// * `regions` - OCR 识别的文本区域
    pub fn set_result_from_regions(&mut self, regions: Vec<TextRegion>) {
        self.regions = regions.clone();
        let restored_text = LayoutRestorer::restore_layout(convert_ocr_regions(&regions));
        
        // 计算平均置信度
        let avg_confidence = if regions.is_empty() {
            0.0
        } else {
            regions.iter().map(|r| r.confidence).sum::<f32>() / regions.len() as f32
        };
        
        self.set_result(restored_text, avg_confidence, regions);
    }

    /// 打开弹窗
    pub fn open(&mut self) {
        self.is_visible = true;
        self.copy_success_timer = None;
    }

    /// 关闭弹窗
    pub fn close(&mut self) {
        self.is_visible = false;
        
        // 如果启用了关闭时复制，则复制当前文本
        if self.copy_on_close && !self.edited_text.is_empty() {
            self.copy_to_clipboard();
        }
    }

    /// 切换弹窗显示状态
    pub fn toggle(&mut self) {
        if self.is_visible {
            self.close();
        } else {
            self.open();
        }
    }

    /// 检查弹窗是否打开
    pub fn is_open(&self) -> bool {
        self.is_visible
    }

    /// 复制文本到剪贴板
    pub fn copy_to_clipboard(&self) {
        let text_to_copy = if self.is_edited {
            &self.edited_text
        } else {
            &self.text
        };
        self.copy_to_clipboard_internal(text_to_copy);
    }

    /// 内部复制实现
    fn copy_to_clipboard_internal(&self, text: &str) {
        if text.is_empty() {
            return;
        }

        match arboard::Clipboard::new() {
            Ok(mut clipboard) => {
                if let Err(e) = clipboard.set_text(text) {
                    log::error!("Failed to copy to clipboard: {}", e);
                } else {
                    log::info!("OCR result copied to clipboard ({} chars)", text.len());
                }
            }
            Err(e) => {
                log::error!("Failed to create clipboard: {}", e);
            }
        }
    }

    /// 复制原始识别文本（未编辑版本）
    pub fn copy_original_text(&self) {
        self.copy_to_clipboard_internal(&self.text);
    }

    /// 获取当前显示的文本（编辑后的版本）
    pub fn get_current_text(&self) -> &str {
        if self.is_edited {
            &self.edited_text
        } else {
            &self.text
        }
    }

    /// 重置为原始文本
    pub fn reset_to_original(&mut self) {
        self.edited_text = self.text.clone();
        self.is_edited = false;
    }

    /// 全选文本
    pub fn select_all(&mut self) {
        self.selection_range = Some((0, self.edited_text.len()));
    }

    /// 清除选择
    pub fn clear_selection(&mut self) {
        self.selection_range = None;
    }

    /// 显示弹窗（在 egui update 循环中调用）
    ///
    /// # Arguments
    /// * `ctx` - egui 上下文
    ///
    /// # Returns
    /// 返回弹窗响应，指示用户操作
    pub fn show(&mut self, ctx: &egui::Context) -> OcrWindowResponse {
        if !self.is_visible {
            return OcrWindowResponse::None;
        }

        let mut response = OcrWindowResponse::None;
        
        // 更新复制成功提示计时器
        let show_copy_success = self.copy_success_timer
            .map(|t| t.elapsed().as_secs_f32() < 2.0)
            .unwrap_or(false);

        // 使用 Cell 来在闭包中跟踪操作
        let should_copy = Cell::new(false);
        let should_reset = Cell::new(false);
        let should_select_all = Cell::new(false);
        let is_visible_cell = Cell::new(true);
        
        // 使用作用域来管理借用
        let title = self.title.clone();
        let confidence = self.confidence;
        let is_edited = self.is_edited;
        let char_count = self.edited_text.chars().count();
        
        // 获取窗口位置和大小
        let window_pos = self.window_pos;
        let window_size = self.window_size;
        
        // 使用 Cell 来跟踪窗口关闭
        let show_window_cell = Cell::new(self.is_visible);
        
        let window_builder = egui::Window::new(&title)
            .open(&mut self.is_visible)
            .resizable(true)
            .collapsible(false)
            .min_size(egui::vec2(350.0, 250.0))
            .default_size(window_size)
            .frame(
                egui::Frame::window(&ctx.style())
                    .shadow(egui::epaint::Shadow {
                        color: egui::Color32::from_black_alpha(60),
                        offset: egui::vec2(0.0, 4.0),
                        blur: 16.0,
                        spread: 0.0,
                    })
            );

        let window_response = match window_pos {
            Some(pos) => window_builder.default_pos(pos),
            None => window_builder.anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO),
        }.show(ctx, |ui| {
            ui.vertical(|ui| {
                // 顶部信息栏
                ui.horizontal(|ui| {
                    let confidence_color = Self::get_confidence_color_static(confidence);

                    ui.label("置信度:");
                    ui.label(
                        egui::RichText::new(format!("{:.1}%", confidence * 100.0))
                            .color(confidence_color)
                            .strong()
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if show_copy_success {
                            ui.label(
                                egui::RichText::new("✓ 已复制")
                                    .color(egui::Color32::from_rgb(46, 204, 113))
                            );
                        }
                        ui.label(format!("{} 字符", char_count));
                    });
                });

                ui.separator();

                // 文本编辑区域
                let text_edit = egui::TextEdit::multiline(&mut self.edited_text)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(10)
                    .lock_focus(true)
                    .margin(egui::vec2(8.0, 8.0));

                let text_edit_response = ui.add_sized(
                    ui.available_size() - egui::vec2(0.0, 50.0),
                    text_edit,
                );

                if text_edit_response.changed() {
                    self.is_edited = self.edited_text != self.text;
                }

                ui.separator();

                // 底部按钮栏
                ui.horizontal(|ui| {
                    if ui.button("📋 复制").clicked() {
                        should_copy.set(true);
                        response = OcrWindowResponse::Copied;
                    }

                    if ui.button("↩ 重置").clicked() {
                        should_reset.set(true);
                    }

                    ui.separator();

                    if ui.button("全选").clicked() {
                        should_select_all.set(true);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ 关闭").clicked() {
                            is_visible_cell.set(false);
                            show_window_cell.set(false);
                        }

                        if is_edited {
                            ui.label(
                                egui::RichText::new("● 已编辑")
                                    .color(egui::Color32::from_rgb(52, 152, 219))
                                    .small()
                            );
                        }
                    });
                });
            });
        });

        // 处理按钮操作
        if should_copy.get() {
            self.copy_to_clipboard();
            self.copy_success_timer = Some(std::time::Instant::now());
        }
        if should_reset.get() {
            self.reset_to_original();
        }
        if should_select_all.get() {
            self.select_all();
        }

        // 保存窗口大小和位置
        if let Some(inner) = window_response {
            self.window_size = inner.response.rect.size();
            self.window_pos = Some(inner.response.rect.left_top());
        }

        // 处理关闭
        let was_closed_by_button = !is_visible_cell.get();
        let was_closed_by_x = !show_window_cell.get();
        
        if was_closed_by_button || was_closed_by_x {
            self.is_visible = false;
            if self.copy_on_close && !self.edited_text.is_empty() {
                self.copy_to_clipboard();
            }
            response = OcrWindowResponse::Closed;
        }

        response
    }

    /// 静态方法：获取置信度颜色
    fn get_confidence_color_static(confidence: f32) -> egui::Color32 {
        if confidence >= 0.9 {
            egui::Color32::from_rgb(46, 204, 113) // 绿色
        } else if confidence >= 0.7 {
            egui::Color32::from_rgb(241, 196, 15) // 黄色
        } else {
            egui::Color32::from_rgb(231, 76, 60) // 红色
        }
    }

    /// 获取置信度颜色（用于 UI 显示）
    pub fn get_confidence_color(&self) -> egui::Color32 {
        if self.confidence >= 0.9 {
            egui::Color32::from_rgb(46, 204, 113) // 绿色 - 高置信度
        } else if self.confidence >= 0.7 {
            egui::Color32::from_rgb(241, 196, 15) // 黄色 - 中等置信度
        } else {
            egui::Color32::from_rgb(231, 76, 60) // 红色 - 低置信度
        }
    }

    /// 获取置信度描述文本
    pub fn get_confidence_label(&self) -> &'static str {
        if self.confidence >= 0.9 {
            "高"
        } else if self.confidence >= 0.7 {
            "中"
        } else if self.confidence >= 0.5 {
            "低"
        } else {
            "极低"
        }
    }

    /// 清除所有结果
    pub fn clear(&mut self) {
        self.text.clear();
        self.edited_text.clear();
        self.confidence = 0.0;
        self.regions.clear();
        self.is_edited = false;
        self.selection_range = None;
    }

    /// 设置窗口标题
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// 设置是否关闭时自动复制
    pub fn set_copy_on_close(&mut self, enabled: bool) {
        self.copy_on_close = enabled;
    }

    /// 获取识别的文本区域数量
    pub fn region_count(&self) -> usize {
        self.regions.len()
    }

    /// 检查是否有识别结果
    pub fn has_result(&self) -> bool {
        !self.text.is_empty() || !self.regions.is_empty()
    }
}

/// 线程安全的 OCR 弹窗状态共享类型
pub type SharedOcrWindow = std::sync::Arc<std::sync::Mutex<OcrResultWindow>>;

/// 创建一个线程共享的 OCR 弹窗
pub fn create_shared_window() -> SharedOcrWindow {
    std::sync::Arc::new(std::sync::Mutex::new(OcrResultWindow::new()))
}

/// 从异步任务更新 OCR 弹窗结果的便捷函数
///
/// # Arguments
/// * `window` - 共享的弹窗状态
/// * `text` - 识别的文本
/// * `confidence` - 置信度
/// * `regions` - 文本区域
pub fn update_ocr_result_async(
    window: &SharedOcrWindow,
    text: String,
    confidence: f32,
    regions: Vec<TextRegion>,
) {
    if let Ok(mut w) = window.lock() {
        w.set_result(text, confidence, regions);
        w.open();
    } else {
        log::error!("Failed to lock OCR window for update");
    }
}

/// 从异步任务使用区域更新 OCR 弹窗的便捷函数
///
/// # Arguments
/// * `window` - 共享的弹窗状态
/// * `regions` - OCR 识别的文本区域
pub fn update_ocr_result_from_regions_async(
    window: &SharedOcrWindow,
    regions: Vec<TextRegion>,
) {
    if let Ok(mut w) = window.lock() {
        w.set_result_from_regions(regions);
        w.open();
    } else {
        log::error!("Failed to lock OCR window for update");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_result_window_new() {
        let window = OcrResultWindow::new();
        assert!(!window.is_visible);
        assert!(window.text.is_empty());
        assert_eq!(window.confidence, 0.0);
        assert!(!window.is_edited);
        assert!(!window.copy_on_close);
    }

    #[test]
    fn test_set_result() {
        let mut window = OcrResultWindow::new();
        let regions = vec![
            TextRegion {
                bbox: [10.0, 10.0, 100.0, 10.0, 100.0, 50.0, 10.0, 50.0],
                text: "Hello".to_string(),
                confidence: 0.95,
            },
        ];

        window.set_result("Hello World".to_string(), 0.85, regions);

        assert_eq!(window.text, "Hello World");
        assert_eq!(window.edited_text, "Hello World");
        assert_eq!(window.confidence, 0.85);
        assert_eq!(window.region_count(), 1);
    }

    #[test]
    fn test_edit_tracking() {
        let mut window = OcrResultWindow::new();
        window.set_result("Original".to_string(), 0.9, vec![]);
        
        assert!(!window.is_edited);
        
        window.edited_text = "Modified".to_string();
        window.is_edited = window.edited_text != window.text;
        
        assert!(window.is_edited);
    }

    #[test]
    fn test_reset_to_original() {
        let mut window = OcrResultWindow::new();
        window.set_result("Original".to_string(), 0.9, vec![]);
        window.edited_text = "Modified".to_string();
        window.is_edited = true;

        window.reset_to_original();

        assert_eq!(window.edited_text, "Original");
        assert!(!window.is_edited);
    }

    #[test]
    fn test_confidence_colors() {
        let mut window = OcrResultWindow::new();
        
        window.confidence = 0.95;
        let high_color = window.get_confidence_color();
        assert_eq!(high_color, egui::Color32::from_rgb(46, 204, 113));

        window.confidence = 0.8;
        let medium_color = window.get_confidence_color();
        assert_eq!(medium_color, egui::Color32::from_rgb(241, 196, 15));

        window.confidence = 0.5;
        let low_color = window.get_confidence_color();
        assert_eq!(low_color, egui::Color32::from_rgb(231, 76, 60));
    }

    #[test]
    fn test_confidence_labels() {
        let mut window = OcrResultWindow::new();
        
        window.confidence = 0.95;
        assert_eq!(window.get_confidence_label(), "高");
        
        window.confidence = 0.8;
        assert_eq!(window.get_confidence_label(), "中");
        
        window.confidence = 0.6;
        assert_eq!(window.get_confidence_label(), "低");
        
        window.confidence = 0.3;
        assert_eq!(window.get_confidence_label(), "极低");
    }

    #[test]
    fn test_has_result() {
        let mut window = OcrResultWindow::new();
        assert!(!window.has_result());

        window.text = "Some text".to_string();
        assert!(window.has_result());

        window.text.clear();
        window.regions.push(TextRegion {
            bbox: [0.0; 8],
            text: "".to_string(),
            confidence: 0.0,
        });
        assert!(window.has_result());
    }

    #[test]
    fn test_open_close() {
        let mut window = OcrResultWindow::new();
        
        assert!(!window.is_open());
        
        window.open();
        assert!(window.is_open());
        
        window.close();
        assert!(!window.is_open());
        
        window.open();
        window.toggle();
        assert!(!window.is_open());
        
        window.toggle();
        assert!(window.is_open());
    }

    #[test]
    fn test_create_shared_window() {
        let shared = create_shared_window();
        {
            let window = shared.lock().unwrap();
            assert!(!window.is_open());
        }
        {
            let mut window = shared.lock().unwrap();
            window.open();
        }
        {
            let window = shared.lock().unwrap();
            assert!(window.is_open());
        }
    }

    #[test]
    fn test_update_ocr_result_async() {
        let shared = create_shared_window();
        let regions = vec![
            TextRegion {
                bbox: [10.0, 10.0, 100.0, 10.0, 100.0, 50.0, 10.0, 50.0],
                text: "Test".to_string(),
                confidence: 0.9,
            },
        ];

        update_ocr_result_async(&shared, "Test Result".to_string(), 0.9, regions);

        let window = shared.lock().unwrap();
        assert!(window.is_open());
        assert_eq!(window.text, "Test Result");
        assert_eq!(window.confidence, 0.9);
    }
}
