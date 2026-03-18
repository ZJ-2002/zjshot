//! 输入模拟模块
//!
//! 提供跨平台的输入模拟功能，支持：
//! - Linux: X11 (enigo), Wayland (ydotool 或手动模式)
//! - Windows: enigo
//!
//! 在 Wayland 环境下，由于安全限制，直接输入模拟受限。
//! 本模块自动检测环境并选择最佳策略。

use std::process::Command;
use std::sync::OnceLock;

/// 输入模拟后端
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputBackend {
    /// X11 环境 (使用 enigo)
    X11,
    /// Wayland + ydotool
    Ydotool,
    /// Wayland + wtype (替代方案)
    Wtype,
    /// Windows 原生
    Windows,
    /// macOS 原生
    MacOS,
    /// 手动模式（仅提示用户）
    Manual,
}

impl InputBackend {
    /// 获取后端名称
    pub fn name(&self) -> &'static str {
        match self {
            InputBackend::X11 => "X11 (enigo)",
            InputBackend::Ydotool => "Wayland (ydotool)",
            InputBackend::Wtype => "Wayland (wtype)",
            InputBackend::Windows => "Windows",
            InputBackend::MacOS => "macOS",
            InputBackend::Manual => "手动模式",
        }
    }

    /// 是否支持自动滚动
    pub fn supports_auto_scroll(&self) -> bool {
        !matches!(self, InputBackend::Manual)
    }
}

impl std::fmt::Display for InputBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// 输入模拟器
pub struct InputSimulator {
    backend: InputBackend,
    available: bool,
}

/// 全局后端缓存
static DETECTED_BACKEND: OnceLock<InputBackend> = OnceLock::new();

impl InputSimulator {
    /// 创建新的输入模拟器
    ///
    /// 自动检测最佳后端
    pub fn new() -> Self {
        let backend = Self::detect_backend();
        let available = backend.supports_auto_scroll();

        log::info!("Input simulator initialized: {} (available: {})", backend, available);

        Self { backend, available }
    }

    /// 获取当前后端
    pub fn backend(&self) -> InputBackend {
        self.backend
    }

    /// 检查是否可用
    pub fn is_available(&self) -> bool {
        self.available
    }

    /// 检测最佳后端
    pub fn detect_backend() -> InputBackend {
        *DETECTED_BACKEND.get_or_init(|| {
            #[cfg(target_os = "linux")]
            {
                Self::detect_linux_backend()
            }

            #[cfg(target_os = "windows")]
            {
                InputBackend::Windows
            }

            #[cfg(target_os = "macos")]
            {
                InputBackend::MacOS
            }

            #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
            {
                InputBackend::Manual
            }
        })
    }

    /// 检测 Linux 后端
    #[cfg(target_os = "linux")]
    fn detect_linux_backend() -> InputBackend {
        // 检查是否为 Wayland
        let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok()
            || std::env::var("XDG_SESSION_TYPE").ok() == Some("wayland".to_string());

        if is_wayland {
            log::info!("Wayland session detected, checking for input tools...");

            // 优先检查 ydotool
            if Self::check_ydotool() {
                log::info!("ydotool is available");
                return InputBackend::Ydotool;
            }

            // 检查 wtype
            if Self::check_wtype() {
                log::info!("wtype is available");
                return InputBackend::Wtype;
            }

            log::warn!("No Wayland input tools found, falling back to manual mode");
            InputBackend::Manual
        } else {
            log::info!("X11 session detected");
            InputBackend::X11
        }
    }

    /// 检查 ydotool 是否可用
    fn check_ydotool() -> bool {
        Command::new("which")
            .arg("ydotool")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// 检查 wtype 是否可用
    fn check_wtype() -> bool {
        Command::new("which")
            .arg("wtype")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// 模拟鼠标滚轮滚动
    ///
    /// # 参数
    /// * `amount` - 滚动量，正值向上滚动，负值向下滚动
    ///
    /// # 返回
    /// 是否成功执行滚动
    pub fn scroll(&self, amount: i32) -> bool {
        if !self.available {
            log::warn!("Input simulator not available, cannot perform auto-scroll");
            return false;
        }

        match self.backend {
            InputBackend::X11 | InputBackend::Windows | InputBackend::MacOS => {
                self.scroll_with_enigo(amount)
            }
            InputBackend::Ydotool => self.scroll_with_ydotool(amount),
            InputBackend::Wtype => self.scroll_with_wtype(amount),
            InputBackend::Manual => {
                log::info!("Manual mode: please scroll manually");
                false
            }
        }
    }

    /// 使用 enigo 滚动（X11, Windows, macOS）
    fn scroll_with_enigo(&self, amount: i32) -> bool {
        use enigo::{Axis, Enigo, Mouse, Settings};

        match Enigo::new(&Settings::default()) {
            Ok(mut enigo) => {
                if let Err(e) = enigo.scroll(amount, Axis::Vertical) {
                    log::error!("Failed to scroll with enigo: {}", e);
                    false
                } else {
                    log::debug!("Scrolled {} with enigo", amount);
                    true
                }
            }
            Err(e) => {
                log::error!("Failed to create Enigo instance: {}", e);
                false
            }
        }
    }

    /// 使用 ydotool 滚动
    fn scroll_with_ydotool(&self, amount: i32) -> bool {
        // ydotool 的滚轮值与 enigo 不同，需要调整
        // ydotool wheel 120 相当于一个"点击"
        let ydotool_amount = amount / 3; // 调整比例
        let ydotool_amount = ydotool_amount.clamp(-10, 10);

        let output = Command::new("ydotool")
            .args(["click", "--wheel", &ydotool_amount.to_string()])
            .output();

        match output {
            Ok(result) => {
                if result.status.success() {
                    log::debug!("Scrolled {} with ydotool", ydotool_amount);
                    true
                } else {
                    let stderr = String::from_utf8_lossy(&result.stderr);
                    log::error!("ydotool scroll failed: {}", stderr);
                    false
                }
            }
            Err(e) => {
                log::error!("Failed to execute ydotool: {}", e);
                false
            }
        }
    }

    /// 使用 wtype 滚动
    fn scroll_with_wtype(&self, _amount: i32) -> bool {
        // wtype 不支持直接的滚轮操作，需要使用其他方式
        log::warn!("wtype does not support mouse wheel scrolling, falling back to manual mode");
        false
    }

    /// 获取环境提示信息
    ///
    /// 返回给用户显示的提示信息
    pub fn get_environment_hint(&self) -> String {
        match self.backend {
            InputBackend::X11 => {
                "X11 环境：自动滚动已启用".to_string()
            }
            InputBackend::Ydotool => {
                "Wayland + ydotool：自动滚动已启用".to_string()
            }
            InputBackend::Wtype => {
                "Wayland + wtype：自动滚动受限，建议安装 ydotool".to_string()
            }
            InputBackend::Manual => {
                "Wayland 环境：检测到您正在使用 Wayland\n\
                 由于安全限制，自动滚动功能受限。\n\n\
                 建议安装 ydotool:\n\
                 Ubuntu/Debian: sudo apt install ydotool\n\
                 Arch: sudo pacman -S ydotool\n\
                 Fedora: sudo dnf install ydotool\n\n\
                 或者使用手动滚动模式。"
                    .to_string()
            }
            _ => format!("{}: 自动滚动已启用", self.backend.name()),
        }
    }

    /// 检查是否需要显示安装提示
    pub fn should_show_install_hint(&self) -> bool {
        matches!(self.backend, InputBackend::Manual)
    }

    /// 获取安装指南
    pub fn get_install_guide(&self) -> String {
        match self.backend {
            InputBackend::Manual => {
                "Wayland 环境需要安装额外的工具才能支持自动滚动:\n\n\
                推荐: ydotool\n\
                - Ubuntu/Debian: sudo apt install ydotool\n\
                - Arch Linux: sudo pacman -S ydotool\n\
                - Fedora: sudo dnf install ydotool\n\n\
                安装后请重启 ZjShot。\n\n\
                替代方案: 使用手动滚动模式，在滚动截图时手动滚动页面。"
                    .to_string()
            }
            _ => String::new(),
        }
    }
}

impl Default for InputSimulator {
    fn default() -> Self {
        Self::new()
    }
}

/// 滚动截图输入处理器
///
/// 专门处理长截图时的输入模拟
pub struct ScrollInputHandler {
    simulator: InputSimulator,
    scroll_amount: i32,
    scroll_delay_ms: u64,
}

impl ScrollInputHandler {
    /// 创建新的滚动输入处理器
    pub fn new() -> Self {
        Self {
            simulator: InputSimulator::new(),
            scroll_amount: 300, // 默认滚动 300 像素
            scroll_delay_ms: 500, // 滚动后等待 500ms
        }
    }

    /// 使用指定参数创建
    pub fn with_params(scroll_amount: i32, scroll_delay_ms: u64) -> Self {
        Self {
            simulator: InputSimulator::new(),
            scroll_amount,
            scroll_delay_ms,
        }
    }

    /// 执行一次滚动
    pub fn scroll(&self) -> bool {
        self.simulator.scroll(-self.scroll_amount) // 负值向下滚动
    }

    /// 获取当前后端
    pub fn backend(&self) -> InputBackend {
        self.simulator.backend()
    }

    /// 检查是否支持自动滚动
    pub fn supports_auto_scroll(&self) -> bool {
        self.simulator.is_available()
    }

    /// 获取环境提示
    pub fn get_hint(&self) -> String {
        self.simulator.get_environment_hint()
    }

    /// 获取滚动延迟
    pub fn scroll_delay(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.scroll_delay_ms)
    }

    /// 更新滚动参数
    pub fn set_scroll_amount(&mut self, amount: i32) {
        self.scroll_amount = amount;
    }

    /// 更新滚动延迟
    pub fn set_scroll_delay(&mut self, delay_ms: u64) {
        self.scroll_delay_ms = delay_ms;
    }
}

impl Default for ScrollInputHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取输入环境状态报告
pub fn get_input_status_report() -> String {
    let simulator = InputSimulator::new();
    let mut report = String::new();

    report.push_str("=== 输入模拟环境状态 ===\n");
    report.push_str(&format!("后端: {}\n", simulator.backend()));
    report.push_str(&format!("可用: {}\n", if simulator.is_available() { "是" } else { "否" }));
    
    if simulator.should_show_install_hint() {
        report.push_str("\n提示:\n");
        report.push_str(&simulator.get_install_guide());
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_backend_name() {
        assert_eq!(InputBackend::X11.name(), "X11 (enigo)");
        assert_eq!(InputBackend::Ydotool.name(), "Wayland (ydotool)");
        assert_eq!(InputBackend::Manual.name(), "手动模式");
    }

    #[test]
    fn test_input_backend_display() {
        let backend = InputBackend::X11;
        assert_eq!(format!("{}", backend), "X11 (enigo)");
    }

    #[test]
    fn test_input_backend_supports_auto_scroll() {
        assert!(InputBackend::X11.supports_auto_scroll());
        assert!(InputBackend::Ydotool.supports_auto_scroll());
        assert!(!InputBackend::Manual.supports_auto_scroll());
    }

    #[test]
    fn test_scroll_input_handler_creation() {
        let handler = ScrollInputHandler::new();
        // 检查能正常创建
        assert!(handler.scroll_delay().as_millis() > 0);
    }

    #[test]
    fn test_scroll_input_handler_with_params() {
        let handler = ScrollInputHandler::with_params(500, 1000);
        assert_eq!(handler.scroll_delay().as_millis(), 1000);
    }

    #[test]
    fn test_input_simulator_creation() {
        let simulator = InputSimulator::new();
        // 检查能正常创建
        let _backend = simulator.backend();
    }

    #[test]
    fn test_get_input_status_report() {
        let report = get_input_status_report();
        assert!(!report.is_empty());
        assert!(report.contains("输入模拟环境状态"));
    }

    #[test]
    fn test_manual_mode_hint() {
        let simulator = InputSimulator {
            backend: InputBackend::Manual,
            available: false,
        };

        let hint = simulator.get_environment_hint();
        assert!(hint.contains("Wayland"));
        assert!(hint.contains("ydotool"));
    }

    #[test]
    fn test_should_show_install_hint() {
        let simulator = InputSimulator {
            backend: InputBackend::Manual,
            available: false,
        };
        assert!(simulator.should_show_install_hint());

        let simulator = InputSimulator {
            backend: InputBackend::X11,
            available: true,
        };
        assert!(!simulator.should_show_install_hint());
    }
}
