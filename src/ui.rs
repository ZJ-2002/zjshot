//! UI 渲染模块

use crate::{history, scroll_capture::ScrollCaptureState};
use eframe::egui;

// 从 main.rs 导入的类型
use crate::{AnnotationTool, SelectionState, ShotMode, ZjShotApp};

impl ZjShotApp {
    /// 渲染截图捕获UI
    pub fn render_capture_ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let screen_rect = ctx.screen_rect();

        // 在单独的 scope 中处理以避免借用冲突
        let texture_id = self
            .screen_texture
            .as_ref()
            .map(|t: &egui::TextureHandle| t.id());

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                // 如果有纹理，绘制它
                if let Some(id) = texture_id {
                    ui.painter().image(
                        id,
                        screen_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }

                // 处理当前状态
                self.handle_capture_state(ui, ctx, screen_rect);
            });

        // 处理 ESC 键（在 show 外部）
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.hide_window(ctx);
        }

        // 只在必要时请求重绘
        if self.needs_continuous_repaint() {
            ctx.request_repaint();
        }
    }

    /// 检查是否需要连续重绘
    fn needs_continuous_repaint(&self) -> bool {
        match self.selection_state {
            SelectionState::Dragging { .. } => true,
            SelectionState::Editing => true,
            _ => self.ocr_processing || self.show_ocr_result,
        }
    }

    /// 处理捕获状态
    fn handle_capture_state(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
    ) {
        match self.selection_state {
            SelectionState::Idle => {
                self.render_idle_state(ui, screen_rect);
            }
            SelectionState::Dragging {
                start_pos,
                current_pos,
            } => {
                self.render_dragging_state(ui, ctx, screen_rect, start_pos, current_pos);
            }
            SelectionState::Selected { rect } => {
                self.render_selected_state(ui, ctx, screen_rect, rect);
            }
            SelectionState::Editing => {
                self.render_editing_state(ui, ctx, screen_rect);
            }
        }
    }

    /// 渲染待机状态
    fn render_idle_state(&mut self, ui: &mut egui::Ui, screen_rect: egui::Rect) {
        let mask_color = egui::Color32::from_black_alpha(80);

        // 绘制半透明遮罩
        ui.painter().rect_filled(screen_rect, 0.0, mask_color);

        // 获取鼠标位置并更新悬停检测
        let mouse_pos = ui
            .input(|i| i.pointer.hover_pos())
            .unwrap_or(screen_rect.center());
        self.update_hovered_window(mouse_pos);

        // 绘制所有检测到的窗口高亮（如果启用）
        if self.config.window_detect.enable_smart_detect && !self.detected_windows.is_empty() {
            // 绘制所有检测到的窗口（低透明度）
            for window in &self.detected_windows {
                // 跳过当前悬停的窗口（会单独高亮）
                if let Some(hovered) = self.hovered_window {
                    if (window.rect.min - hovered.rect.min).length() < 0.1 {
                        continue;
                    }
                }

                // 只绘制置信度高于阈值的窗口，使用很淡的高亮
                if window.confidence >= self.config.window_detect.detect_confidence_threshold {
                    self.draw_faint_highlight(ui, window);
                }
            }

            // 高亮悬停的窗口
            if let Some(window) = self.hovered_window {
                self.window_detector
                    .highlight_with_info(ui.painter(), &window, true);
            }
        }

        // 显示提示文字（根据是否启用智能检测显示不同提示）
        let hint_text = if self.config.window_detect.enable_smart_detect {
            "按住鼠标左键框选区域\n鼠标悬停自动识别窗口\n点击窗口自动选中\n按 ESC 退出"
        } else {
            "按住鼠标左键框选区域\n按 ESC 退出"
        };

        ui.painter().text(
            screen_rect.center(),
            egui::Align2::CENTER_CENTER,
            hint_text,
            egui::FontId::proportional(20.0),
            egui::Color32::WHITE,
        );

        // 检测鼠标点击/拖拽开始
        let response = ui.allocate_response(screen_rect.size(), egui::Sense::drag());

        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                // 如果悬停在窗口上，直接选中该窗口
                if self.config.window_detect.enable_smart_detect {
                    if let Some(window) = self.hovered_window {
                        // 根据模式处理
                        match self.current_mode {
                            ShotMode::Pin => {
                                self.create_pin(ui.ctx(), window.rect);
                                self.hide_window(ui.ctx());
                                return;
                            }
                            ShotMode::Ocr => {
                                self.perform_ocr_async(window.rect);
                                self.selection_state = SelectionState::Idle;
                                return;
                            }
                            _ => {
                                self.selection_state =
                                    SelectionState::Selected { rect: window.rect };
                                return;
                            }
                        }
                    }
                }

                // 否则开始拖拽选择
                self.selection_state = SelectionState::Dragging {
                    start_pos: pos,
                    current_pos: pos,
                };
            }
        }
    }

    /// 绘制淡色高亮（用于非悬停窗口）
    fn draw_faint_highlight(
        &self,
        ui: &mut egui::Ui,
        window: &crate::window_detect::DetectedWindow,
    ) {
        let base_color = window.window_type.color();
        let faint_color = base_color.linear_multiply(0.05);
        let stroke_color = base_color.linear_multiply(0.3);

        ui.painter().rect_filled(window.rect, 0.0, faint_color);
        ui.painter()
            .rect_stroke(window.rect, 0.0, egui::Stroke::new(1.0, stroke_color));
    }

    /// 渲染拖拽状态
    fn render_dragging_state(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
        start_pos: egui::Pos2,
        current_pos: egui::Pos2,
    ) {
        // 更新当前位置
        let response = ui.allocate_response(screen_rect.size(), egui::Sense::drag());

        let new_pos = response.interact_pointer_pos().unwrap_or(current_pos);

        if response.dragged() {
            self.selection_state = SelectionState::Dragging {
                start_pos,
                current_pos: new_pos,
            };
        } else if response.drag_stopped() {
            let rect = egui::Rect::from_two_pos(start_pos, new_pos);
            if rect.width() > 5.0 && rect.height() > 5.0 {
                // 根据模式处理
                match self.current_mode {
                    ShotMode::Pin => {
                        self.create_pin(ctx, rect);
                        self.hide_window(ctx);
                        return;
                    }
                    ShotMode::Ocr => {
                        // 使用异步 OCR
                        self.perform_ocr_async(rect);
                        // 不立即隐藏窗口，等待 OCR 结果
                        self.selection_state = SelectionState::Idle;
                    }
                    _ => {
                        self.selection_state = SelectionState::Selected { rect };
                    }
                }
            } else {
                self.selection_state = SelectionState::Idle;
            }
        }

        // 绘制镂空遮罩和选区
        let current_rect = egui::Rect::from_two_pos(start_pos, new_pos);
        self.draw_hollow_mask(ui, screen_rect, current_rect);
        self.draw_selection_border(ui, current_rect);

        // 显示尺寸信息
        let size_text = format!(
            "{} x {}",
            current_rect.width().round() as i32,
            current_rect.height().round() as i32
        );
        ui.painter().text(
            current_rect.left_bottom() + egui::vec2(5.0, -20.0),
            egui::Align2::LEFT_BOTTOM,
            size_text,
            egui::FontId::monospace(12.0),
            egui::Color32::WHITE,
        );

        // 在拖拽时更新悬停检测（用于吸附提示）
        let mouse_pos = ui.input(|i| i.pointer.hover_pos()).unwrap_or(new_pos);
        self.update_hovered_window(mouse_pos);

        // 如果拖拽接近某个窗口，显示吸附提示
        if self.config.window_detect.enable_smart_detect {
            if let Some(window) = self.hovered_window {
                // 检查当前选区是否接近某个检测到的窗口
                let current_rect = egui::Rect::from_two_pos(start_pos, new_pos);
                let similarity = self.calculate_rect_similarity(current_rect, window.rect);

                if similarity > 0.7 && similarity < 1.0 {
                    // 显示吸附提示
                    ui.painter().rect_stroke(
                        window.rect.expand(4.0),
                        4.0,
                        egui::Stroke::new(2.0, egui::Color32::YELLOW),
                    );
                    ui.painter().text(
                        window.rect.center_top() + egui::vec2(0.0, -15.0),
                        egui::Align2::CENTER_BOTTOM,
                        "↑ 释放自动吸附",
                        egui::FontId::monospace(12.0),
                        egui::Color32::YELLOW,
                    );
                }
            }
        }
    }

    /// 计算两个矩形的相似度 (0.0 - 1.0)
    fn calculate_rect_similarity(&self, rect1: egui::Rect, rect2: egui::Rect) -> f32 {
        let intersect_min =
            egui::Pos2::new(rect1.min.x.max(rect2.min.x), rect1.min.y.max(rect2.min.y));
        let intersect_max =
            egui::Pos2::new(rect1.max.x.min(rect2.max.x), rect1.max.y.min(rect2.max.y));

        if intersect_min.x >= intersect_max.x || intersect_min.y >= intersect_max.y {
            return 0.0;
        }

        let intersection_area =
            (intersect_max.x - intersect_min.x) * (intersect_max.y - intersect_min.y);
        let area1 = rect1.width() * rect1.height();
        let area2 = rect2.width() * rect2.height();
        let union_area = area1 + area2 - intersection_area;

        if union_area <= 0.0 {
            return 0.0;
        }

        intersection_area / union_area
    }

    /// 渲染选中状态
    fn render_selected_state(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
        rect: egui::Rect,
    ) {
        // 绘制遮罩和边框
        self.draw_hollow_mask(ui, screen_rect, rect);
        self.draw_selection_border(ui, rect);

        // 渲染工具栏
        self.render_toolbar(ctx, screen_rect, rect);
    }

    /// 渲染编辑状态
    fn render_editing_state(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
    ) {
        self.annotation_system.render(ui, ctx, screen_rect);

        // 如果有选中的矩形，渲染工具栏
        if let SelectionState::Selected { rect } = self.selection_state {
            self.render_toolbar(ctx, screen_rect, rect);
        }
    }

    /// 绘制镂空遮罩
    fn draw_hollow_mask(&self, ui: &mut egui::Ui, screen: egui::Rect, hole: egui::Rect) {
        let mask_color = egui::Color32::from_black_alpha(120);

        // 顶部
        ui.painter().rect_filled(
            egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, hole.min.y)),
            0.0,
            mask_color,
        );
        // 底部
        ui.painter().rect_filled(
            egui::Rect::from_min_max(egui::pos2(screen.min.x, hole.max.y), screen.max),
            0.0,
            mask_color,
        );
        // 左侧
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(screen.min.x, hole.min.y),
                egui::pos2(hole.min.x, hole.max.y),
            ),
            0.0,
            mask_color,
        );
        // 右侧
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(hole.max.x, hole.min.y),
                egui::pos2(screen.max.x, hole.max.y),
            ),
            0.0,
            mask_color,
        );
    }

    /// 绘制选区边框
    fn draw_selection_border(&self, ui: &mut egui::Ui, rect: egui::Rect) {
        // 外边框（白色）
        ui.painter()
            .rect_stroke(rect, 0.0, egui::Stroke::new(2.0, egui::Color32::WHITE));
        // 内边框（蓝色）
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 120, 215)),
        );

        // 四角标记
        let corner_size = 8.0;
        let corners = [
            (
                rect.left_top(),
                egui::vec2(corner_size, 0.0),
                egui::vec2(0.0, corner_size),
            ),
            (
                rect.right_top(),
                egui::vec2(-corner_size, 0.0),
                egui::vec2(0.0, corner_size),
            ),
            (
                rect.left_bottom(),
                egui::vec2(corner_size, 0.0),
                egui::vec2(0.0, -corner_size),
            ),
            (
                rect.right_bottom(),
                egui::vec2(-corner_size, 0.0),
                egui::vec2(0.0, -corner_size),
            ),
        ];

        for (pos, dx, dy) in corners.iter() {
            ui.painter().line_segment(
                [*pos, *pos + *dx],
                egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 120, 215)),
            );
            ui.painter().line_segment(
                [*pos, *pos + *dy],
                egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 120, 215)),
            );
        }
    }

    /// 渲染工具栏
    fn render_toolbar(
        &mut self,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
        selection_rect: egui::Rect,
    ) {
        // 计算工具栏位置
        let toolbar_width = 360.0;
        let toolbar_height = 50.0;
        let padding = 10.0;

        let mut toolbar_pos = egui::pos2(
            selection_rect.right() - toolbar_width,
            selection_rect.bottom() + padding,
        );

        // 边界检测
        if toolbar_pos.y + toolbar_height > screen_rect.max.y {
            toolbar_pos.y = selection_rect.bottom() - toolbar_height - padding;
        }
        if toolbar_pos.x < screen_rect.min.x {
            toolbar_pos.x = screen_rect.min.x + padding;
        }
        if toolbar_pos.x + toolbar_width > screen_rect.max.x {
            toolbar_pos.x = screen_rect.max.x - toolbar_width - padding;
        }

        // 克隆需要的数据以避免借用问题
        let current_tool = self.current_tool;
        let mut new_tool = current_tool;
        let mut pin_clicked = false;
        let mut ocr_clicked = false;
        let mut scroll_clicked = false;
        let mut copy_clicked = false;
        let mut save_clicked = false;
        let mut cancel_clicked = false;

        // 渲染工具栏窗口
        egui::Window::new("toolbar")
            .fixed_pos(toolbar_pos)
            .fixed_size([toolbar_width, toolbar_height])
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(
                egui::Frame::window(&ctx.style())
                    .inner_margin(egui::Margin::same(6.0))
                    .rounding(egui::Rounding::same(8.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::Vec2::ZERO,
                        blur: 4.0,
                        spread: 0.0,
                        color: egui::Color32::from_black_alpha(128),
                    }),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // 标注工具
                    ui.selectable_value(&mut new_tool, AnnotationTool::Rect, "⬜ 矩形");
                    ui.selectable_value(&mut new_tool, AnnotationTool::Arrow, "➡️ 箭头");
                    ui.selectable_value(&mut new_tool, AnnotationTool::Brush, "✏️ 画笔");
                    ui.selectable_value(&mut new_tool, AnnotationTool::Text, "T 文字");
                    ui.selectable_value(&mut new_tool, AnnotationTool::Mosaic, "🧩 马赛克");

                    ui.separator();

                    // 功能按钮
                    if ui.button("📌 贴图").clicked() {
                        pin_clicked = true;
                    }

                    if ui.button("🔤 OCR").clicked() {
                        ocr_clicked = true;
                    }

                    if ui.button("📜 长截图").clicked() {
                        scroll_clicked = true;
                    }

                    ui.separator();

                    if ui.button("📋 复制").clicked() {
                        copy_clicked = true;
                    }

                    if ui.button("💾 保存").clicked() {
                        save_clicked = true;
                    }

                    ui.separator();

                    if ui.button("✖ 取消").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        // 应用工具栏状态变化
        self.current_tool = new_tool;

        if pin_clicked {
            self.create_pin(ctx, selection_rect);
            self.hide_window(ctx);
        } else if ocr_clicked {
            self.perform_ocr_async(selection_rect);
        } else if scroll_clicked {
            self.start_scroll_capture(ctx, selection_rect);
        } else if copy_clicked {
            self.copy_to_clipboard(selection_rect);
            self.hide_window(ctx);
        } else if save_clicked {
            self.save_screenshot(selection_rect);
            self.hide_window(ctx);
        } else if cancel_clicked {
            self.hide_window(ctx);
        }
    }

    /// 渲染 OCR 进度窗口
    pub fn render_ocr_progress(&self, ctx: &egui::Context) {
        let screen_rect = ctx.screen_rect();
        let window_pos = screen_rect.center() - egui::vec2(100.0, 30.0);

        egui::Window::new("识别中...")
            .fixed_pos(window_pos)
            .fixed_size([200.0, 60.0])
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(
                egui::Frame::window(&ctx.style())
                    .inner_margin(egui::Margin::same(12.0))
                    .rounding(egui::Rounding::same(8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.spinner();
                    ui.add_space(10.0);
                    ui.label("正在识别文字...");
                });

                ui.add_space(4.0);
                ui.label("请稍候，结果将自动复制到剪贴板");
            });
    }

    /// 渲染 OCR 结果窗口
    pub fn render_ocr_result_window(&mut self, ctx: &egui::Context) {
        let screen_rect = ctx.screen_rect();
        let window_pos = egui::pos2(
            screen_rect.center().x - 175.0,
            screen_rect.center().y - 100.0,
        );

        let mut close_clicked = false;
        let mut copy_clicked = false;
        let ocr_result = self.ocr_result.clone();

        let mut edited_text = ocr_result.clone();

        egui::Window::new("OCR 识别结果")
            .default_pos(window_pos)
            .default_size([350.0, 200.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                // 显示识别到的文字（可编辑）
                egui::ScrollArea::vertical()
                    .max_height(120.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut edited_text)
                                .desired_width(f32::INFINITY)
                                .desired_rows(5),
                        );
                    });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button("📋 复制到剪贴板").clicked() {
                        copy_clicked = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("关闭").clicked() {
                            close_clicked = true;
                        }
                    });
                });

                // 显示状态信息
                if ocr_result.is_empty() {
                    ui.colored_label(egui::Color32::YELLOW, "⚠️ 未识别到文字");
                } else if ocr_result.starts_with("识别错误") || ocr_result.starts_with("引擎")
                {
                    ui.colored_label(egui::Color32::RED, format!("❌ {}", ocr_result));
                } else {
                    ui.colored_label(egui::Color32::GREEN, "✓ 识别成功，已复制到剪贴板");
                }
            });

        // 同步编辑后的文本
        self.ocr_result = edited_text;

        if copy_clicked {
            crate::clipboard::copy_text_to_clipboard(&self.ocr_result);
        }
        if close_clicked {
            self.show_ocr_result = false;
        }
    }

    /// 渲染历史记录窗口
    pub fn render_history_window(&mut self, ctx: &egui::Context) {
        let mut close_window = false;
        let mut refresh_history = false;
        let history_items = self.history.clone();

        egui::Window::new("截图历史")
            .default_pos([100.0, 100.0])
            .default_size([600.0, 400.0])
            .collapsible(true)
            .show(ctx, |ui| {
                if history_items.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label("暂无截图历史");
                    });
                    return;
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for item in &history_items {
                        let item_id = item.id.clone();
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(format!("📷 {}", item.filename));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.button("删除").clicked() {
                                            let _ = history::remove_from_history(&item_id);
                                            refresh_history = true;
                                        }
                                        if ui.button("复制").clicked() {
                                            if let Ok(img) = image::open(&item.path) {
                                                let rgba = img.to_rgba8();
                                                crate::clipboard::copy_image_to_clipboard(&rgba);
                                            }
                                        }
                                        ui.label(item.formatted_time());
                                    },
                                );
                            });
                            ui.label(format!("{} x {}", item.width, item.height));
                        });
                    }
                });

                if ui.button("清空历史").clicked() {
                    // TODO: 添加确认对话框
                }

                if ui.button("关闭").clicked() {
                    close_window = true;
                }
            });

        if close_window {
            self.show_history = false;
        }
        if refresh_history {
            self.history = history::get_history();
        }
    }

    /// 渲染滚动截图 UI
    pub fn render_scroll_capture_ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 显示滚动截图进行中指示器
        self.render_scroll_capture_progress(ctx);

        // 处理 ESC 键停止滚动截图
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.stop_scroll_capture(ctx);
        }

        // 请求连续重绘以更新进度
        ctx.request_repaint();
    }

    /// 渲染滚动截图进度窗口
    pub fn render_scroll_capture_progress(&self, ctx: &egui::Context) {
        let screen_rect = ctx.screen_rect();
        let window_size = egui::vec2(320.0, 160.0);
        let window_pos = screen_rect.center() - window_size * 0.5;

        // 获取进度信息
        let (frames, height, is_scrolling) =
            if let Some(progress) = self.scroll_controller.progress() {
                (
                    progress.captured_frames,
                    progress.current_height,
                    progress.is_scrolling,
                )
            } else {
                (0, 0, false)
            };

        let state_text = match self.scroll_controller.state() {
            ScrollCaptureState::Recording => {
                if is_scrolling {
                    "正在滚动..."
                } else {
                    "捕获中..."
                }
            }
            ScrollCaptureState::Stitching => "正在拼接图像...",
            ScrollCaptureState::Finished => "完成！",
            _ => "准备中...",
        };

        egui::Window::new("滚动截图")
            .fixed_pos(window_pos)
            .fixed_size(window_size)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(
                egui::Frame::window(&ctx.style())
                    .inner_margin(egui::Margin::same(16.0))
                    .rounding(egui::Rounding::same(12.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 4.0),
                        blur: 8.0,
                        spread: 0.0,
                        color: egui::Color32::from_black_alpha(160),
                    }),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    // 标题和状态
                    ui.heading("📜 滚动截图");
                    ui.add_space(8.0);
                    ui.label(state_text);
                    ui.add_space(12.0);

                    // 进度信息
                    ui.horizontal(|ui| {
                        ui.label(format!("已捕获帧数: {}", frames));
                    });

                    if height > 0 {
                        ui.horizontal(|ui| {
                            ui.label(format!("当前高度: {} px", height));
                        });
                    }

                    ui.add_space(12.0);

                    // 进度条动画
                    if self.scroll_controller.is_recording() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label("按 ESC 停止捕获");
                        });
                    }

                    ui.add_space(8.0);

                    // 操作按钮
                    ui.horizontal(|ui| {
                        if ui.button("⏹ 停止").clicked() {
                            // 停止信号通过外部处理
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("❌ 取消").clicked() {
                                // 取消信号通过外部处理
                            }
                        });
                    });
                });
            });
    }
}
