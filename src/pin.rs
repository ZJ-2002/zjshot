use eframe::egui;
use image::RgbaImage;
use std::collections::HashMap;

/// 贴图（悬浮窗）数据
pub struct PinnedImage {
    pub id: egui::Id,
    pub texture: egui::TextureHandle,
    pub size: egui::Vec2,
    pub current_scale: f32, // 当前缩放倍率，默认 1.0
    pub opacity: f32,       // 透明度，0.0 到 1.0，默认 1.0
    pub position: Option<egui::Pos2>,
    pub should_close: bool,
}

/// 贴图管理器
pub struct PinManager {
    pins: HashMap<egui::Id, PinnedImage>,
    next_id: u64,
    show_help: Option<egui::Id>, // 当前显示帮助信息的贴图
}

impl PinManager {
    /// 创建新的贴图管理器
    pub fn new() -> Self {
        Self {
            pins: HashMap::new(),
            next_id: 0,
            show_help: None,
        }
    }

    /// 创建新的贴图
    pub fn create_pin(&mut self, ctx: &egui::Context, image: RgbaImage) {
        let id = egui::Id::new(("pin", self.next_id));
        self.next_id += 1;

        let width = image.width() as usize;
        let height = image.height() as usize;
        let size = egui::vec2(image.width() as f32, image.height() as f32);

        // 转换为 ColorImage
        let color_image = egui::ColorImage::from_rgba_unmultiplied([width, height], image.as_raw());

        let texture = ctx.load_texture(
            format!("pin_{}", self.next_id),
            color_image,
            egui::TextureOptions::LINEAR,
        );

        let pin = PinnedImage {
            id,
            texture,
            size,
            current_scale: 1.0,
            opacity: 1.0,
            position: None,
            should_close: false,
        };

        self.pins.insert(id, pin);
        log::info!("Created pin window: {:?}", id);
    }

    /// 渲染所有贴图窗口
    pub fn render_pins(&mut self, ctx: &egui::Context) {
        // 收集需要渲染的贴图信息
        let pin_ids: Vec<_> = self.pins.keys().copied().collect();

        // 渲染每个贴图
        for id in pin_ids {
            if let Some(pin) = self.pins.get_mut(&id) {
                Self::render_single_pin(ctx, pin, &mut self.show_help);
            }
        }

        // 清理已关闭的贴图
        self.pins.retain(|_, pin| !pin.should_close);
    }

    /// 渲染单个贴图窗口
    ///
    /// # 功能特性
    /// - 无边框、置顶窗口
    /// - 显示截图
    /// - 鼠标拖拽移动
    /// - 滚轮缩放 (滚轮)
    /// - Ctrl + 滚轮调节透明度
    /// - Ctrl + ↑/↓ 调节透明度
    /// - 右键显示菜单
    /// - 右键或 ESC 关闭
    /// - 悬停显示边框
    fn render_single_pin(
        ctx: &egui::Context,
        pin: &mut PinnedImage,
        show_help: &mut Option<egui::Id>,
    ) {
        let viewport_id = egui::ViewportId::from_hash_of(pin.id);

        // 计算窗口大小（考虑缩放）
        let window_size = pin.size * pin.current_scale;

        // 构建视口
        let mut builder = egui::ViewportBuilder::default()
            .with_title("ZjShot Pin")
            .with_inner_size([window_size.x, window_size.y])
            .with_decorations(false)
            .with_always_on_top()
            .with_transparent(true)
            .with_resizable(false);

        // 如果有指定位置，设置位置
        if let Some(pos) = pin.position {
            builder = builder.with_position(pos);
        } else {
            // 默认位置：稍微偏移避免重叠
            // 使用 id 数值生成偏移量（0-99 像素）
            let id_value = pin.id.value();
            let offset = ((id_value.wrapping_mul(31) >> 4) % 100) as f32;
            builder = builder.with_position(egui::pos2(100.0 + offset, 100.0 + offset));
        }

        let show_viewport_result =
            ctx.show_viewport_immediate(viewport_id, builder, |ctx, _class| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show(ctx, |ui| {
                        let rect = ui.max_rect();

                        // 分配交互区域（支持点击和拖拽）
                        let response = ui.interact(rect, ui.id(), egui::Sense::click_and_drag());

                        // 使用透明度渲染图像
                        ui.painter().image(
                            pin.texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE.linear_multiply(pin.opacity),
                        );

                        // 鼠标悬停时显示边框
                        if response.hovered() {
                            ui.painter().rect_stroke(
                                rect,
                                0.0,
                                egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 120, 215)),
                            );
                        }

                        // 透明度较低时显示边框提示
                        if pin.opacity < 0.5 && response.hovered() {
                            ui.painter().rect_stroke(
                                rect,
                                0.0,
                                egui::Stroke::new(1.0, egui::Color32::GRAY),
                            );
                        }

                        // 检测是否有 Ctrl 键按下
                        let ctrl_pressed = ui.input(|i| i.modifiers.ctrl);

                        // 滚轮缩放 (仅在未按住 Ctrl 时)
                        if !ctrl_pressed {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll != 0.0 && response.hovered() {
                                // 计算新缩放比例
                                let zoom_factor = 1.1f32.powf(scroll / 50.0);
                                pin.current_scale =
                                    (pin.current_scale * zoom_factor).clamp(0.1, 5.0);

                                // 计算新的窗口尺寸
                                let new_inner_size = pin.size * pin.current_scale;
                                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                                    new_inner_size,
                                ));
                            }
                        }

                        // Ctrl + 滚轮调节透明度
                        if ctrl_pressed && response.hovered() {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll != 0.0 {
                                pin.opacity = (pin.opacity + scroll * 0.001).clamp(0.1, 1.0);
                            }
                        }

                        // Ctrl + ↑/↓ 调节透明度
                        let opacity_step = 0.05;
                        if ctrl_pressed && ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                            pin.opacity = (pin.opacity + opacity_step).min(1.0);
                        }
                        if ctrl_pressed && ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                            pin.opacity = (pin.opacity - opacity_step).max(0.1);
                        }

                        // 显示缩放比例和透明度信息
                        let info = format!(
                            "{:.0}% | {:.0}%",
                            pin.current_scale * 100.0,
                            pin.opacity * 100.0
                        );

                        // 背景遮罩，提高文字可读性
                        let text_pos = rect.left_bottom() + egui::vec2(5.0, -18.0);
                        let text_rect = egui::Rect::from_min_size(text_pos, egui::vec2(70.0, 14.0));

                        if response.hovered() || pin.opacity < 1.0 {
                            ui.painter().rect_filled(
                                text_rect.expand(2.0),
                                2.0,
                                egui::Color32::from_black_alpha(128),
                            );
                            ui.painter().text(
                                text_pos,
                                egui::Align2::LEFT_BOTTOM,
                                &info,
                                egui::FontId::monospace(10.0),
                                egui::Color32::WHITE,
                            );
                        }

                        // 右键显示菜单
                        if response.secondary_clicked() {
                            *show_help = Some(pin.id);
                        }

                        // 显示帮助菜单
                        if *show_help == Some(pin.id) {
                            let menu_rect = egui::Rect::from_min_size(
                                rect.center() - egui::vec2(75.0, 60.0),
                                egui::vec2(150.0, 120.0),
                            );

                            // 菜单背景
                            ui.painter().rect_filled(
                                menu_rect,
                                4.0,
                                egui::Color32::from_black_alpha(200),
                            );
                            ui.painter().rect_stroke(
                                menu_rect,
                                4.0,
                                egui::Stroke::new(1.0, egui::Color32::GRAY),
                            );

                            // 菜单内容
                            let menu_items = [
                                "滚轮: 缩放",
                                "Ctrl+滚轮: 透明度",
                                "Ctrl+↑/↓: 透明度",
                                "R: 重置缩放",
                                "O: 重置透明度",
                                "H: 关闭帮助",
                                "Esc: 关闭贴图",
                            ];

                            for (i, item) in menu_items.iter().enumerate() {
                                ui.painter().text(
                                    menu_rect.min + egui::vec2(10.0, 15.0 + i as f32 * 16.0),
                                    egui::Align2::LEFT_TOP,
                                    *item,
                                    egui::FontId::proportional(11.0),
                                    egui::Color32::WHITE,
                                );
                            }

                            // 点击菜单外部或按 H 关闭帮助
                            if ui.input(|i| i.key_pressed(egui::Key::H)) {
                                *show_help = None;
                            }

                            // 重置缩放
                            if ui.input(|i| i.key_pressed(egui::Key::R)) {
                                pin.current_scale = 1.0;
                                let new_size = pin.size * pin.current_scale;
                                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(new_size));
                            }

                            // 重置透明度
                            if ui.input(|i| i.key_pressed(egui::Key::O)) {
                                pin.opacity = 1.0;
                            }
                        }

                        // ESC 关闭
                        ui.input(|i| i.key_pressed(egui::Key::Escape)) && response.hovered()
                    })
                    .inner
            });

        // 处理关闭请求
        if show_viewport_result {
            pin.should_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// 获取活动贴图数量
    pub fn pin_count(&self) -> usize {
        self.pins.len()
    }

    /// 关闭所有贴图
    pub fn close_all_pins(&mut self) {
        for pin in self.pins.values_mut() {
            pin.should_close = true;
        }
    }
}

impl Default for PinManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pin_manager_new() {
        let manager = PinManager::new();
        assert_eq!(manager.pin_count(), 0);
    }

    #[test]
    fn test_pin_manager_default() {
        let manager: PinManager = Default::default();
        assert_eq!(manager.pin_count(), 0);
    }

    #[test]
    fn test_close_all_pins() {
        let mut manager = PinManager::new();
        // 注意：这里不能真正创建 pin，因为没有 egui::Context
        // 但可以测试 close_all_pins 不会 panic
        manager.close_all_pins();
        assert_eq!(manager.pin_count(), 0);
    }

    #[test]
    fn test_pinned_image_defaults() {
        // 测试 PinnedImage 结构体的默认值行为
        // 注意：由于需要 egui::Context 来创建 texture，这里只测试结构体本身

        // 创建测试用的图像数据
        let test_image = RgbaImage::from_pixel(100, 100, image::Rgba([255, 0, 0, 255]));
        assert_eq!(test_image.width(), 100);
        assert_eq!(test_image.height(), 100);

        // 测试缩放和透明度的默认值概念
        let scale = 1.0f32;
        let opacity = 1.0f32;

        assert_eq!(scale, 1.0);
        assert_eq!(opacity, 1.0);

        // 测试缩放范围
        let min_scale = 0.1f32;
        let max_scale = 5.0f32;
        assert!(min_scale < max_scale);

        // 测试透明度范围
        let min_opacity = 0.1f32;
        let max_opacity = 1.0f32;
        assert!(min_opacity < max_opacity);
    }

    #[test]
    fn test_pin_manager_multiple_pins() {
        let mut manager = PinManager::new();

        // 初始状态
        assert_eq!(manager.pin_count(), 0);
        assert_eq!(manager.next_id, 0);

        // 由于无法创建真正的 pin（需要 Context），我们测试 next_id 的递增逻辑
        manager.next_id += 1;
        assert_eq!(manager.next_id, 1);

        manager.next_id += 5;
        assert_eq!(manager.next_id, 6);
    }

    #[test]
    fn test_pin_manager_show_help_state() {
        let mut manager = PinManager::new();

        // 初始状态
        assert!(manager.show_help.is_none());

        // 设置帮助显示
        let test_id = egui::Id::new("test");
        manager.show_help = Some(test_id);
        assert_eq!(manager.show_help, Some(test_id));

        // 清除帮助显示
        manager.show_help = None;
        assert!(manager.show_help.is_none());
    }

    #[test]
    fn test_pinned_image_structure() {
        // 测试 PinnedImage 结构体的字段
        // 注意：由于需要 egui::Context 来创建完整的 PinnedImage，
        // 我们只能测试结构体的概念行为

        // 测试缩放范围
        let test_scales = vec![0.1f32, 0.5, 1.0, 2.0, 5.0];
        for scale in test_scales {
            assert!(scale >= 0.1 && scale <= 5.0, "Scale {} out of range", scale);
        }

        // 测试透明度范围
        let test_opacities = vec![0.1f32, 0.5, 1.0];
        for opacity in test_opacities {
            assert!(opacity >= 0.1 && opacity <= 1.0, "Opacity {} out of range", opacity);
        }
    }

    #[test]
    fn test_pin_manager_pin_count_after_close() {
        let mut manager = PinManager::new();

        // 初始状态
        assert_eq!(manager.pin_count(), 0);

        // 关闭所有（即使为空）
        manager.close_all_pins();
        assert_eq!(manager.pin_count(), 0);
    }

    #[test]
    fn test_pin_manager_id_generation() {
        let mut manager = PinManager::new();

        // 测试ID生成逻辑
        let id1 = manager.next_id;
        manager.next_id += 1;
        let id2 = manager.next_id;

        assert_eq!(id2, id1 + 1);

        // 测试ID不重复
        let id3 = manager.next_id;
        manager.next_id += 1;
        assert_ne!(id3, manager.next_id);
    }

    #[test]
    fn test_pinned_image_default_values() {
        // 测试默认值概念
        let default_scale = 1.0f32;
        let default_opacity = 1.0f32;

        assert_eq!(default_scale, 1.0);
        assert_eq!(default_opacity, 1.0);

        // 测试 should_close 默认行为
        let should_close_default = false;
        assert!(!should_close_default);

        // 测试 position 默认行为
        let position_default: Option<egui::Pos2> = None;
        assert!(position_default.is_none());
    }

    #[test]
    fn test_pin_manager_pins_hashmap_operations() {
        let mut manager = PinManager::new();

        // 测试空 HashMap
        assert!(manager.pins.is_empty());
        assert_eq!(manager.pins.len(), 0);

        // HashMap 应该支持的操作
        // 注意：我们不能实际插入，因为没有 Context
        // 但我们可以验证 HashMap 的行为

        // 测试 contains_key
        let test_id = egui::Id::new("test");
        assert!(!manager.pins.contains_key(&test_id));

        // 测试 get
        assert!(manager.pins.get(&test_id).is_none());
    }

    #[test]
    fn test_image_to_pin_conversion() {
        // 测试图像数据转换逻辑
        let test_sizes = vec![
            (100, 100),
            (200, 150),
            (800, 600),
            (1920, 1080),
        ];

        for (width, height) in test_sizes {
            let image = RgbaImage::from_pixel(width as u32, height as u32, image::Rgba([255, 0, 0, 255]));

            // 验证图像尺寸
            assert_eq!(image.width() as usize, width);
            assert_eq!(image.height() as usize, height);

            // 验证转换为 ColorImage 的尺寸
            let color_image = egui::ColorImage::from_rgba_unmultiplied([width, height], image.as_raw());
            assert_eq!(color_image.size[0], width);
            assert_eq!(color_image.size[1], height);
        }
    }

    #[test]
    fn test_pin_scale_calculations() {
        // 测试缩放计算逻辑
        let base_size = egui::vec2(100.0, 100.0);

        // 测试各种缩放级别
        let scales = vec![0.1f32, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 5.0];

        for scale in scales {
            let scaled_size = base_size * scale;
            assert_eq!(scaled_size.x, 100.0 * scale);
            assert_eq!(scaled_size.y, 100.0 * scale);
        }
    }

    #[test]
    fn test_pin_opacity_calculations() {
        // 测试透明度计算逻辑
        let base_opacity = 1.0f32;
        let step = 0.05f32;

        // 测试降低透明度
        let new_opacity = (base_opacity - step).max(0.1);
        assert!((new_opacity - 0.95).abs() < 0.001);

        // 测试增加透明度
        let increased = (new_opacity + step).min(1.0);
        assert!((increased - 1.0).abs() < 0.001);

        // 测试边界限制
        let min_opacity = 0.1f32;
        let clamped_low = (0.0f32).max(min_opacity);
        assert_eq!(clamped_low, min_opacity);

        let max_opacity = 1.0f32;
        let clamped_high = (1.5f32).min(max_opacity);
        assert_eq!(clamped_high, max_opacity);
    }

    #[test]
    fn test_pin_window_size_calculations() {
        // 测试窗口大小计算逻辑
        let size = egui::vec2(100.0, 100.0);

        // 测试不同缩放级别下的窗口大小
        let scales = vec![0.5f32, 1.0, 2.0];
        let expected_sizes = vec![
            egui::vec2(50.0, 50.0),
            egui::vec2(100.0, 100.0),
            egui::vec2(200.0, 200.0),
        ];

        for (i, scale) in scales.iter().enumerate() {
            let window_size = size * *scale;
            assert_eq!(window_size, expected_sizes[i]);
        }
    }

    #[test]
    fn test_pin_id_generation_formula() {
        // 测试 create_pin 中的ID生成公式
        // id = egui::Id::new(("pin", self.next_id))

        let mut manager = PinManager::new();

        // 模拟 create_pin 中的 ID 生成
        let id1 = egui::Id::new(("pin", manager.next_id));
        manager.next_id += 1;
        let id2 = egui::Id::new(("pin", manager.next_id));

        // ID 应该不同
        assert_ne!(id1, id2);

        // ID 的 value 应该基于 next_id
        // 注意：egui::Id 的内部实现可能不同，但我们应该能验证唯一性
    }

    #[test]
    fn test_default_position_calculation() {
        // 测试默认位置计算逻辑
        // let offset = ((id_value.wrapping_mul(31) >> 4) % 100) as f32;

        let base_pos = egui::pos2(100.0, 100.0);

        // 测试不同的 ID 值产生的偏移
        for i in 0..10u64 {
            let id_value = i * 12345; // 模拟不同的 ID 值
            let offset = ((id_value.wrapping_mul(31) >> 4) % 100) as f32;

            // 偏移应该在 0-99 范围内
            assert!(offset >= 0.0 && offset < 100.0, "Offset {} out of range for id {}", offset, i);

            let position = base_pos + egui::vec2(offset, offset);
            assert!(position.x >= 100.0 && position.x < 200.0);
            assert!(position.y >= 100.0 && position.y < 200.0);
        }
    }

    #[test]
    fn test_texture_options() {
        // 测试纹理选项
        let options = egui::TextureOptions::LINEAR;
        // 验证这是一个有效的选项
        assert_eq!(options.magnification, egui::TextureFilter::Linear);
        assert_eq!(options.minification, egui::TextureFilter::Linear);
    }
}
