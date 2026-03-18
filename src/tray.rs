//! 系统托盘图标支持模块
//!
//! 此模块为 ZjShot 提供系统托盘图标功能。
//!
//! 平台支持：
//! - Linux: 需要 GTK3 开发库和 `tray` feature
//! - Windows: 需要 `tray` feature
//! - macOS: 暂不支持
//!
//! 启用方法：
//! ```bash
//! cargo build --features tray
//! ```

use std::sync::mpsc::{channel, Receiver, Sender};

/// 托盘菜单事件
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrayEvent {
    /// 截图
    Capture,
    /// 贴图
    Pin,
    /// OCR
    Ocr,
    /// 设置
    Settings,
    /// 显示/隐藏主窗口
    ToggleWindow,
    /// 退出应用
    Quit,
}

/// 托盘图标管理器
pub struct TrayManager {
    #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
    inner: Option<TrayManagerInner>,
    #[cfg(not(all(feature = "tray", any(target_os = "linux", target_os = "windows"))))]
    _dummy: (),
    event_sender: Sender<TrayEvent>,
    event_receiver: Receiver<TrayEvent>,
}

#[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
struct TrayManagerInner {
    #[allow(dead_code)]
    tray_icon: tray_icon::TrayIcon,
}

impl TrayManager {
    /// 创建新的托盘管理器
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
            inner: None,
            #[cfg(not(all(feature = "tray", any(target_os = "linux", target_os = "windows"))))]
            _dummy: (),
            event_sender: tx,
            event_receiver: rx,
        }
    }

    /// 获取事件接收器
    pub fn event_receiver(&self) -> &Receiver<TrayEvent> {
        &self.event_receiver
    }

    /// 创建托盘图标
    ///
    /// 在 Linux 上需要 GTK3 开发库。如果未安装或 feature 未启用，会返回错误但不会影响程序运行。
    pub fn create_tray(&mut self) -> anyhow::Result<()> {
        #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
        {
            self.create_tray_impl()
        }
        #[cfg(not(all(feature = "tray", any(target_os = "linux", target_os = "windows"))))]
        {
            log::info!("Tray icon feature not enabled or platform not supported");
            Err(anyhow::anyhow!("Tray feature not enabled"))
        }
    }

    #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
    fn create_tray_impl(&mut self) -> anyhow::Result<()> {
        use tray_icon::{
            menu::{Menu, MenuItem, PredefinedMenuItem},
            TrayIconBuilder,
        };

        // 创建菜单
        let menu = Menu::new();

        // 截图菜单项
        let capture_item = MenuItem::new("截图", true, None);
        let tx_capture = self.event_sender.clone();
        capture_item.set_callback(move |_| {
            let _ = tx_capture.send(TrayEvent::Capture);
        });
        menu.append(&capture_item)?;

        // 贴图菜单项
        let pin_item = MenuItem::new("贴图", true, None);
        let tx_pin = self.event_sender.clone();
        pin_item.set_callback(move |_| {
            let _ = tx_pin.send(TrayEvent::Pin);
        });
        menu.append(&pin_item)?;

        // OCR 菜单项
        let ocr_item = MenuItem::new("OCR 识别", true, None);
        let tx_ocr = self.event_sender.clone();
        ocr_item.set_callback(move |_| {
            let _ = tx_ocr.send(TrayEvent::Ocr);
        });
        menu.append(&ocr_item)?;

        // 分隔线
        menu.append(&PredefinedMenuItem::separator())?;

        // 显示/隐藏窗口
        let toggle_item = MenuItem::new("显示/隐藏窗口", true, None);
        let tx_toggle = self.event_sender.clone();
        toggle_item.set_callback(move |_| {
            let _ = tx_toggle.send(TrayEvent::ToggleWindow);
        });
        menu.append(&toggle_item)?;

        // 分隔线
        menu.append(&PredefinedMenuItem::separator())?;

        // 退出菜单项
        let quit_item = MenuItem::new("退出", true, None);
        let tx_quit = self.event_sender.clone();
        quit_item.set_callback(move |_| {
            let _ = tx_quit.send(TrayEvent::Quit);
        });
        menu.append(&quit_item)?;

        // 加载托盘图标
        let icon = self.load_icon()?;

        // 创建托盘图标
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("ZjShot - 截图工具")
            .with_icon(icon)
            .build()?;

        self.inner = Some(TrayManagerInner { tray_icon: tray });

        // 启动事件监听
        self.start_event_listener();

        log::info!("Tray icon created successfully");
        Ok(())
    }

    #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
    fn start_event_listener(&self) {
        use tray_icon::TrayIconEvent;

        let tx = self.event_sender.clone();

        // 监听托盘图标点击事件
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            match event {
                TrayIconEvent::Click { button, .. } => {
                    match button {
                        // 左键单击：显示/隐藏窗口
                        tray_icon::MouseButton::Left => {
                            let _ = tx.send(TrayEvent::ToggleWindow);
                        }
                        // 双击：触发截图
                        tray_icon::MouseButton::DoubleLeft => {
                            let _ = tx.send(TrayEvent::Capture);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }));
    }

    /// 加载托盘图标
    #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
    fn load_icon(&self) -> anyhow::Result<tray_icon::Icon> {
        // 尝试从文件加载图标
        let icon_path = std::path::PathBuf::from("assets/icon.png");

        if icon_path.exists() {
            let image = image::open(&icon_path)?;
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            let icon = tray_icon::Icon::from_rgba(rgba.into_raw(), width, height)?;
            return Ok(icon);
        }

        // 如果文件不存在，使用默认图标
        log::warn!("Icon file not found at {:?}, using default icon", icon_path);
        self.create_default_icon()
    }

    /// 创建默认图标
    #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
    fn create_default_icon(&self) -> anyhow::Result<tray_icon::Icon> {
        // 创建一个 64x64 的蓝色图标
        const SIZE: u32 = 64;
        let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);

        for y in 0..SIZE {
            for x in 0..SIZE {
                // 创建一个圆形图标效果
                let center_x = SIZE as f32 / 2.0;
                let center_y = SIZE as f32 / 2.0;
                let dx = x as f32 - center_x;
                let dy = y as f32 - center_y;
                let distance = (dx * dx + dy * dy).sqrt();
                let max_distance = SIZE as f32 / 2.0;

                if distance <= max_distance {
                    // 蓝色主题 (#3498db)
                    rgba.push(52); // R
                    rgba.push(152); // G
                    rgba.push(219); // B
                    rgba.push(255); // A
                } else {
                    // 透明
                    rgba.push(0);
                    rgba.push(0);
                    rgba.push(0);
                    rgba.push(0);
                }
            }
        }

        let icon = tray_icon::Icon::from_rgba(rgba, SIZE, SIZE)?;
        Ok(icon)
    }

    /// 设置托盘提示文本
    pub fn set_tooltip(&self, _tooltip: &str) {
        #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
        {
            if let Some(ref inner) = self.inner {
                let _ = inner.tray_icon.set_tooltip(Some(_tooltip));
            }
        }
    }

    /// 更新托盘图标
    #[allow(dead_code)]
    pub fn set_icon(&mut self, icon_path: &str) -> anyhow::Result<()> {
        #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
        {
            if self.inner.is_some() {
                let image = image::open(icon_path)?;
                let rgba = image.to_rgba8();
                let (width, height) = rgba.dimensions();
                let icon = tray_icon::Icon::from_rgba(rgba.into_raw(), width, height)?;

                if let Some(ref inner) = self.inner {
                    inner.tray_icon.set_icon(Some(icon))?;
                }
            }
        }
        let _ = icon_path;
        Ok(())
    }
}

impl Default for TrayManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TrayManager {
    fn drop(&mut self) {
        #[cfg(all(feature = "tray", any(target_os = "linux", target_os = "windows")))]
        {
            // 清理托盘图标
            self.inner = None;
        }
    }
}
