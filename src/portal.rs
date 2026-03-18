//! Linux Wayland/Portal 截图支持
//!
//! 提供对 xdg-desktop-portal 的集成，支持在 Wayland 环境下进行截图和屏幕录制。
//! 包含自动降级到 X11 (xcap) 等特性。
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use zjshot::portal::{PortalCapture, check_environment, Environment};
//!
//! // 检查当前运行环境
//! let env = check_environment();
//! println!("Running on: {}", env);
//!
//! // 检查 Portal 是否可用
//! if PortalCapture::is_available() {
//!     println!("Portal is available for screenshot");
//! }
//! ```

use anyhow::Result;
use image::RgbaImage;

/// 运行环境类型
///
/// 表示当前运行环境的显示服务器类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// Wayland 会话 - 需要使用 Portal
    Wayland,
    /// X11 会话 - 可直接使用 xcap
    X11,
    /// 未知会话类型
    Unknown,
}

impl std::fmt::Display for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Environment::Wayland => write!(f, "Wayland"),
            Environment::X11 => write!(f, "X11"),
            Environment::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Portal 截图捕获器
///
/// 提供基于 xdg-desktop-portal 的截图功能，支持 Wayland 环境。
/// 在 Wayland 下，应用无法直接捕获屏幕内容，必须通过 Portal
/// 请求用户授权。
///
/// # 使用示例
///
/// ```rust,no_run
/// use zjshot::portal::PortalCapture;
///
/// let capture = PortalCapture::new();
///
/// // 检查 Portal 是否可用
/// if PortalCapture::is_available() {
///     // 异步截图（需要在 async 上下文中）
///     // let image = PortalCapture::capture().await?;
/// }
/// ```
pub struct PortalCapture;

/// 截图请求选项
///
/// 配置 Portal 截图的行为，包括交互模式、模态对话框等。
///
/// # 示例
///
/// ```rust
/// use zjshot::portal::CaptureOptions;
///
/// // 使用默认选项
/// let default_options = CaptureOptions::default();
///
/// // 自定义选项
/// let custom_options = CaptureOptions {
///     interactive: true,   // 显示交互式对话框
///     modal: true,         // 作为模态对话框显示
///     parent_window: Some("wayland:1234".to_string()),
/// };
/// ```
#[derive(Debug, Clone)]
pub struct CaptureOptions {
    /// 是否显示交互式对话框
    ///
    /// 当为 `true` 时，系统会显示截图对话框让用户选择截图区域。
    /// 当为 `false` 时，直接截取整个屏幕。
    pub interactive: bool,

    /// 是否作为模态对话框显示
    ///
    /// 模态对话框会阻止用户与其他窗口交互，直到截图完成。
    pub modal: bool,

    /// 父窗口标识符
    ///
    /// 格式为 `"wayland:<handle>"` 或 `"x11:<xid>"`。
    /// 设置此值可以使对话框显示在正确位置。
    pub parent_window: Option<String>,
}

impl Default for CaptureOptions {
    fn default() -> Self {
        Self {
            interactive: true,
            modal: false,
            parent_window: None,
        }
    }
}

impl PortalCapture {
    /// 创建新的 Portal 截图捕获器
    ///
    /// # 示例
    ///
    /// ```rust
    /// use zjshot::portal::PortalCapture;
    ///
    /// let capture = PortalCapture::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 使用 xdg-desktop-portal 截图（使用默认选项）
    ///
    /// 这会异步调用 Portal API 请求截图。在 Wayland 环境下，
    /// 会显示系统对话框请求用户授权。
    ///
    /// # 错误
    ///
    /// 可能返回以下错误：
    /// - Portal 不可用
    /// - 用户取消截图
    /// - 截图过程中发生错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::PortalCapture;
    ///
    /// async fn take_screenshot() {
    ///     match PortalCapture::capture().await {
    ///         Ok(img) => println!("Captured {}x{}", img.width(), img.height()),
    ///         Err(e) => eprintln!("Failed: {}", e),
    ///     }
    /// }
    /// ```
    #[cfg(target_os = "linux")]
    pub async fn capture() -> Result<RgbaImage> {
        Self::capture_with_options(CaptureOptions::default()).await
    }

    /// 使用自定义选项进行截图
    ///
    /// 使用指定的选项调用 Portal API 请求截图。
    ///
    /// # 参数
    ///
    /// * `options` - 截图选项，控制交互行为和对话框样式
    ///
    /// # 错误
    ///
    /// 同 [`capture`](Self::capture) 方法。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::{PortalCapture, CaptureOptions};
    ///
    /// async fn take_screenshot() {
    ///     let options = CaptureOptions {
    ///         interactive: false,  // 直接截图，不显示对话框
    ///         modal: false,
    ///         parent_window: None,
    ///     };
    ///     
    ///     match PortalCapture::capture_with_options(options).await {
    ///         Ok(img) => println!("Captured {}x{}", img.width(), img.height()),
    ///         Err(e) => eprintln!("Failed: {}", e),
    ///     }
    /// }
    /// ```
    #[cfg(target_os = "linux")]
    pub async fn capture_with_options(options: CaptureOptions) -> Result<RgbaImage> {
        use ashpd::desktop::screenshot::Screenshot;

        log::info!(
            "Requesting portal screenshot (interactive: {}, modal: {})",
            options.interactive,
            options.modal
        );

        // Build the screenshot request
        let mut request = Screenshot::request()
            .interactive(options.interactive)
            .modal(options.modal);

        // Set parent window if provided
        if let Some(parent) = options.parent_window {
            // Parse parent window identifier (format: "wayland:<handle>" or "x11:<xid>")
            if let Some(identifier) = parse_window_identifier(&parent) {
                request = request.identifier(identifier);
            }
        }

        // Send the request and get response
        let response = match request.send().await {
            Ok(req) => match req.response() {
                Ok(resp) => resp,
                Err(e) => {
                    // Check if user cancelled the operation
                    let err_str = e.to_string();
                    if err_str.contains("Cancelled") || err_str.contains("canceled") {
                        log::info!("Screenshot cancelled by user");
                        anyhow::bail!("User cancelled the screenshot operation")
                    } else {
                        log::error!("Portal screenshot failed: {}", e);
                        anyhow::bail!("Portal screenshot failed: {}", e)
                    }
                }
            },
            Err(e) => {
                log::error!("Failed to send screenshot request: {}", e);
                anyhow::bail!("Failed to send screenshot request: {}", e)
            }
        };

        // Get URI from response
        let uri = response.uri();
        log::debug!("Screenshot saved to URI: {}", uri);

        // Convert URI to file path
        let path = uri_to_path(uri)?;
        log::info!("Screenshot saved to: {:?}", path);

        // Read the image file
        let image = read_screenshot_file(&path).await?;

        Ok(image)
    }

    /// 非 Linux 平台的占位实现
    #[cfg(not(target_os = "linux"))]
    pub async fn capture() -> Result<RgbaImage> {
        Err(anyhow::anyhow!("Portal capture only supported on Linux"))
    }

    /// 检查是否支持 Portal
    ///
    /// 检查当前环境是否可以使用 xdg-desktop-portal 进行截图。
    ///
    /// # 返回
    ///
    /// - `true` - Portal 可用且可以截图
    /// - `false` - Portal 不可用（可能需要安装 xdg-desktop-portal）
    ///
    /// # 检查条件
    ///
    /// 1. 当前平台是 Linux
    /// 2. 运行环境是 Wayland
    /// 3. D-Bus 会话总线可用
    pub fn is_available() -> bool {
        #[cfg(not(target_os = "linux"))]
        return false;

        #[cfg(target_os = "linux")]
        {
            let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok()
                || std::env::var("XDG_SESSION_TYPE").ok() == Some("wayland".to_string());

            if is_wayland {
                return std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok();
            }

            false
        }
    }

    /// 同步检查 portal 是否可以实际工作
    ///
    /// 这个函数会实际尝试与 portal 服务通信，验证其是否真正可用。
    /// 相比 [`is_available`](Self::is_available)，这个检查更准确但会阻塞。
    ///
    /// # 实现
    ///
    /// 使用 `gdbus` 命令检查 portal 服务是否存在。如果 `gdbus`
    /// 不可用，则回退到 [`is_available`](Self::is_available) 的逻辑。
    #[cfg(target_os = "linux")]
    pub fn check_portal_working_sync() -> bool {
        use std::process::Command;

        let output = Command::new("gdbus")
            .args([
                "introspect",
                "--session",
                "--dest",
                "org.freedesktop.portal.Desktop",
                "--object-path",
                "/org/freedesktop/portal/desktop",
            ])
            .output();

        match output {
            Ok(result) => result.status.success(),
            Err(_) => Self::is_available(),
        }
    }

    /// 非 Linux 平台的占位实现
    #[cfg(not(target_os = "linux"))]
    pub fn check_portal_working_sync() -> bool {
        false
    }

    /// 获取详细的 Portal 状态信息
    ///
    /// 返回包含环境检测、Portal 状态等信息的字符串，用于调试。
    ///
    /// # 返回
    ///
    /// 格式化的多行字符串，包含：
    /// - 当前环境类型（Wayland/X11）
    /// - Portal 是否可用
    /// - Portal 是否正常工作
    /// - 当前桌面环境
    pub fn get_status_info() -> String {
        #[cfg(not(target_os = "linux"))]
        return "Portal not supported on this platform".to_string();

        #[cfg(target_os = "linux")]
        {
            let mut info = String::new();
            info.push_str(&format!("Environment: {}\n", check_environment()));
            info.push_str(&format!("Portal available: {}\n", Self::is_available()));
            info.push_str(&format!(
                "Portal working: {}\n",
                Self::check_portal_working_sync()
            ));

            if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
                info.push_str(&format!("Desktop: {}\n", desktop));
            }

            info
        }
    }
}

impl Default for PortalCapture {
    fn default() -> Self {
        Self::new()
    }
}

/// 屏幕录制会话配置
///
/// 配置屏幕录制的参数，包括源类型、光标模式等。
///
/// # 示例
///
/// ```rust
/// use zjshot::portal::ScreenCastOptions;
///
/// // 使用默认配置
/// let options = ScreenCastOptions::default();
///
/// // 自定义配置
/// let custom_options = ScreenCastOptions {
///     source_types: SourceType::Monitor | SourceType::Window,
///     cursor_mode: CursorMode::Embedded,
///     multiple_sources: false,
///     ..Default::default()
/// };
/// ```
#[cfg(target_os = "linux")]
#[derive(Debug, Clone)]
pub struct ScreenCastOptions {
    /// 源类型（显示器、窗口等）
    pub source_types: SourceTypes,
    /// 光标显示模式
    pub cursor_mode: CursorMode,
    /// 是否允许多选
    pub multiple_sources: bool,
    /// 父窗口标识符
    pub parent_window: Option<String>,
    /// 持久化模式
    pub persist_mode: PersistMode,
    /// 恢复令牌（用于恢复之前的会话）
    pub restore_token: Option<String>,
}

/// 源类型标志
#[cfg(target_os = "linux")]
pub type SourceTypes = ashpd::enumflags2::BitFlags<ashpd::desktop::screencast::SourceType>;

/// 光标显示模式
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMode {
    /// 隐藏光标
    Hidden,
    /// 嵌入到视频流中
    Embedded,
    /// 作为元数据发送
    Metadata,
}

#[cfg(target_os = "linux")]
impl CursorMode {
    fn to_ashpd(self) -> ashpd::desktop::screencast::CursorMode {
        match self {
            CursorMode::Hidden => ashpd::desktop::screencast::CursorMode::Hidden,
            CursorMode::Embedded => ashpd::desktop::screencast::CursorMode::Embedded,
            CursorMode::Metadata => ashpd::desktop::screencast::CursorMode::Metadata,
        }
    }
}

/// 会话持久化模式
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersistMode {
    /// 不持久化
    DoNot,
    /// 应用运行期间有效
    Application,
    /// 显式撤销前持久化
    ExplicitlyRevoked,
}

#[cfg(target_os = "linux")]
impl PersistMode {
    fn to_ashpd(self) -> ashpd::desktop::PersistMode {
        match self {
            PersistMode::DoNot => ashpd::desktop::PersistMode::DoNot,
            PersistMode::Application => ashpd::desktop::PersistMode::Application,
            PersistMode::ExplicitlyRevoked => ashpd::desktop::PersistMode::ExplicitlyRevoked,
        }
    }
}

#[cfg(target_os = "linux")]
impl Default for ScreenCastOptions {
    fn default() -> Self {
        Self {
            source_types: ashpd::desktop::screencast::SourceType::Monitor.into(),
            cursor_mode: CursorMode::Embedded,
            multiple_sources: false,
            parent_window: None,
            persist_mode: PersistMode::DoNot,
            restore_token: None,
        }
    }
}

/// PipeWire 流信息
///
/// 包含屏幕录制流的详细信息，包括节点 ID、位置、尺寸等。
#[cfg(target_os = "linux")]
#[derive(Debug, Clone)]
pub struct PipeWireStream {
    /// PipeWire 节点 ID，用于连接流
    pub node_id: u32,
    /// 流位置 (x, y)
    pub position: Option<(i32, i32)>,
    /// 流尺寸 (width, height)
    pub size: Option<(i32, i32)>,
    /// 源类型
    pub source_type: Option<String>,
    /// 流标识符
    pub id: Option<String>,
}

#[cfg(target_os = "linux")]
impl PipeWireStream {
    /// 从 ashpd Stream 创建
    fn from_ashpd(stream: &ashpd::desktop::screencast::Stream) -> Self {
        use ashpd::desktop::screencast::SourceType;

        let source_type = stream.source_type().map(|t| {
            match t {
                SourceType::Monitor => "monitor".to_string(),
                SourceType::Window => "window".to_string(),
                SourceType::Virtual => "virtual".to_string(),

            }
        });

        Self {
            node_id: stream.pipe_wire_node_id(),
            position: stream.position(),
            size: stream.size(),
            source_type,
            id: stream.id().map(String::from),
        }
    }
}

/// 屏幕录制会话
///
/// 用于管理 Portal 屏幕录制会话的生命周期。
/// 通过 xdg-desktop-portal 创建 ScreenCast 会话，获取 PipeWire 流信息。
///
/// # 使用示例
///
/// ```rust,no_run
/// use zjshot::portal::{ScreenCastSession, ScreenCastOptions, CursorMode, SourceTypes};
///
/// async fn record_screen() {
///     // 使用默认选项创建会话
///     let options = ScreenCastOptions::default();
///     
///     // 创建并启动会话
///     let mut session = ScreenCastSession::create_with_options(options)
///         .await
///         .expect("Failed to create session");
///     
///     // 开始录制（显示用户授权对话框）
///     let streams = session.start().await.expect("Failed to start session");
///     
///     for stream in &streams {
///         println!("PipeWire node ID: {}", stream.node_id);
///         println!("Stream size: {:?}", stream.size);
///     }
///     
///     // 停止会话
///     session.stop().await.expect("Failed to stop session");
/// }
/// ```
#[cfg(target_os = "linux")]
pub struct ScreenCastSession {
    /// Portal 代理
    proxy: Option<ashpd::desktop::screencast::Screencast<'static>>,
    /// 会话句柄
    session: Option<ashpd::desktop::Session<'static, ashpd::desktop::screencast::Screencast<'static>>>,
    /// 会话配置
    options: ScreenCastOptions,
    /// 可用的 PipeWire 流
    streams: Vec<PipeWireStream>,
    /// 恢复令牌
    restore_token: Option<String>,
    /// 会话状态
    state: SessionState,
}

/// 会话状态
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    /// 初始状态
    Idle,
    /// 会话已创建
    Created,
    /// 源已选择
    SourcesSelected,
    /// 录制中
    Recording,
    /// 已停止
    Stopped,
    /// 错误状态
    Error,
}

impl std::fmt::Display for SessionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionState::Idle => write!(f, "idle"),
            SessionState::Created => write!(f, "created"),
            SessionState::SourcesSelected => write!(f, "sources_selected"),
            SessionState::Recording => write!(f, "recording"),
            SessionState::Stopped => write!(f, "stopped"),
            SessionState::Error => write!(f, "error"),
        }
    }
}

#[cfg(target_os = "linux")]
impl ScreenCastSession {
    /// 创建新的屏幕录制会话
    ///
    /// 使用默认配置创建会话。这是 [`create_with_options`](Self::create_with_options) 的简写。
    ///
    /// # 错误
    ///
    /// 可能返回以下错误：
    /// - Portal 不可用
    /// - D-Bus 通信失败
    /// - 会话创建被拒绝
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::ScreenCastSession;
    ///
    /// async fn create_session() {
    ///     let session = ScreenCastSession::create().await;
    ///     match session {
    ///         Ok(s) => println!("Session created successfully"),
    ///         Err(e) => eprintln!("Failed to create session: {}", e),
    ///     }
    /// }
    /// ```
    pub async fn create() -> Result<Self> {
        Self::create_with_options(ScreenCastOptions::default()).await
    }

    /// 使用自定义选项创建屏幕录制会话
    ///
    /// 完整的会话创建流程：
    /// 1. 创建 Screencast 代理
    /// 2. 创建会话
    /// 3. 选择录制源
    ///
    /// # 参数
    ///
    /// * `options` - 会话配置选项
    ///
    /// # 错误
    ///
    /// 可能返回的错误类型同 [`create`](Self::create) 方法。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::{ScreenCastSession, ScreenCastOptions, CursorMode, SourceTypes};
    ///
    /// async fn create_custom_session() {
    ///     let options = ScreenCastOptions {
    ///         source_types: SourceType::Monitor | SourceType::Window,
    ///         cursor_mode: CursorMode::Metadata,
    ///         multiple_sources: true,
    ///         ..Default::default()
    ///     };
    ///     
    ///     let session = ScreenCastSession::create_with_options(options).await;
    ///     match session {
    ///         Ok(s) => println!("Custom session created"),
    ///         Err(e) => eprintln!("Failed: {}", e),
    ///     }
    /// }
    /// ```
    pub async fn create_with_options(options: ScreenCastOptions) -> Result<Self> {
        use ashpd::desktop::screencast::SourceType;
        use ashpd::enumflags2::BitFlags;

        log::info!("Creating ScreenCast session with options: {:?}", options);

        // 创建 Screencast 代理
        let proxy = ashpd::desktop::screencast::Screencast::new()
            .await
            .map_err(|e| {
                log::error!("Failed to create Screencast proxy: {}", e);
                anyhow::anyhow!("Failed to create Screencast proxy: {}", e)
            })?;

        // 创建会话
        let session = proxy.create_session().await.map_err(|e| {
            log::error!("Failed to create session: {}", e);
            anyhow::anyhow!("Failed to create session: {}", e)
        })?;

        log::debug!("ScreenCast session created");

        // 构建源类型标志
        let source_types: BitFlags<SourceType> = options.source_types;

        // 选择录制源
        let persist_mode = options.persist_mode.to_ashpd();
        let restore_token = options.restore_token.as_deref();

        proxy
            .select_sources(
                &session,
                options.cursor_mode.to_ashpd(),
                source_types,
                options.multiple_sources,
                restore_token,
                persist_mode,
            )
            .await
            .map_err(|e| {
                log::error!("Failed to select sources: {}", e);
                anyhow::anyhow!("Failed to select sources: {}", e)
            })?
            .response()
            .map_err(|e| {
                // 检查是否用户取消
                let err_str = e.to_string();
                if err_str.contains("Cancelled") || err_str.contains("canceled") {
                    log::info!("Source selection cancelled by user");
                    anyhow::anyhow!("User cancelled source selection")
                } else {
                    log::error!("Source selection failed: {}", e);
                    anyhow::anyhow!("Source selection failed: {}", e)
                }
            })?;

        log::debug!("Sources selected for ScreenCast session");

        Ok(Self {
            proxy: Some(proxy),
            session: Some(session),
            options,
            streams: Vec::new(),
            restore_token: None,
            state: SessionState::SourcesSelected,
        })
    }

    /// 启动屏幕录制会话
    ///
    /// 这会显示用户授权对话框，用户确认后开始录制。
    /// 成功后返回可用的 PipeWire 流列表。
    ///
    /// # 错误
    ///
    /// 可能返回以下错误：
    /// - 会话状态不正确
    /// - 用户拒绝授权
    /// - Portal 请求失败
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::ScreenCastSession;
    ///
    /// async fn start_recording() {
    ///     let mut session = ScreenCastSession::create().await.unwrap();
    ///     
    ///     match session.start().await {
    ///         Ok(streams) => {
    ///             for stream in streams {
    ///                 println!("Node ID: {}", stream.node_id);
    ///             }
    ///         }
    ///         Err(e) => eprintln!("Failed to start: {}", e),
    ///     }
    /// }
    /// ```
    pub async fn start(&mut self) -> Result<&[PipeWireStream]> {
        if self.state != SessionState::SourcesSelected {
            anyhow::bail!("Invalid session state: {}", self.state);
        }

        let proxy = self.proxy.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Screencast proxy not available")
        })?;

        let session = self.session.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Session not available")
        })?;

        // 解析父窗口标识符
        let window_id = self.options.parent_window.as_ref()
            .and_then(|w| parse_window_identifier(w));

        log::info!("Starting ScreenCast session...");

        // 启动会话
        let response = proxy.start(session, window_id.as_ref()).await.map_err(|e| {
            log::error!("Failed to start session: {}", e);
            anyhow::anyhow!("Failed to start session: {}", e)
        })?;

        let streams_result = response.response().map_err(|e| {
            let err_str = e.to_string();
            if err_str.contains("Cancelled") || err_str.contains("canceled") {
                log::info!("ScreenCast start cancelled by user");
                anyhow::anyhow!("User cancelled screen recording")
            } else {
                log::error!("Failed to start screen cast: {}", e);
                anyhow::anyhow!("Failed to start screen cast: {}", e)
            }
        })?;

        // 保存恢复令牌
        self.restore_token = streams_result.restore_token().map(String::from);

        // 转换流信息
        self.streams = streams_result.streams()
            .iter()
            .map(PipeWireStream::from_ashpd)
            .collect();

        log::info!(
            "ScreenCast session started with {} stream(s)",
            self.streams.len()
        );

        for (i, stream) in self.streams.iter().enumerate() {
            log::debug!(
                "Stream {}: node_id={}, size={:?}, position={:?}",
                i,
                stream.node_id,
                stream.size,
                stream.position
            );
        }

        self.state = SessionState::Recording;
        Ok(&self.streams)
    }

    /// 停止屏幕录制会话
    ///
    /// 关闭会话并清理资源。
    ///
    /// # 错误
    ///
    /// 可能返回会话关闭失败的错误。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::ScreenCastSession;
    ///
    /// async fn stop_recording() {
    ///     let mut session = ScreenCastSession::create().await.unwrap();
    ///     session.start().await.unwrap();
    ///     
    ///     // ... 录制中 ...
    ///     
    ///     session.stop().await.expect("Failed to stop session");
    /// }
    /// ```
    pub async fn stop(&mut self) -> Result<()> {
        if self.state == SessionState::Stopped {
            return Ok(());
        }

        log::info!("Stopping ScreenCast session");

        // 关闭会话（通过 dropping session）
        self.session = None;
        self.proxy = None;
        self.state = SessionState::Stopped;

        log::debug!("ScreenCast session stopped");
        Ok(())
    }

    /// 获取 PipeWire 远程文件描述符
    ///
    /// 返回用于连接 PipeWire 服务器的文件描述符。
    /// 这可以与 `pipewire_capture.rs` 中的录制器配合使用。
    ///
    /// # 错误
    ///
    /// 返回错误如果：
    /// - 会话未启动
    /// - 无法获取远程连接
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use zjshot::portal::ScreenCastSession;
    ///
    /// async fn get_pipewire_fd() {
    ///     let mut session = ScreenCastSession::create().await.unwrap();
    ///     session.start().await.unwrap();
    ///     
    ///     match session.open_pipe_wire_remote().await {
    ///         Ok(fd) => println!("Got PipeWire fd: {:?}", fd),
    ///         Err(e) => eprintln!("Failed: {}", e),
    ///     }
    /// }
    /// ```
    pub async fn open_pipe_wire_remote(&self) -> Result<std::os::fd::OwnedFd> {
        if self.state != SessionState::Recording {
            anyhow::bail!("Session is not recording");
        }

        let proxy = self.proxy.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Screencast proxy not available")
        })?;

        let session = self.session.as_ref().ok_or_else(|| {
            anyhow::anyhow!("Session not available")
        })?;

        let fd = proxy.open_pipe_wire_remote(session).await.map_err(|e| {
            log::error!("Failed to open PipeWire remote: {}", e);
            anyhow::anyhow!("Failed to open PipeWire remote: {}", e)
        })?;

        log::debug!("PipeWire remote opened successfully");
        Ok(fd)
    }

    /// 获取当前会话状态
    pub fn state(&self) -> SessionState {
        self.state
    }

    /// 检查会话是否正在录制
    pub fn is_recording(&self) -> bool {
        self.state == SessionState::Recording
    }

    /// 获取可用的 PipeWire 流
    ///
    /// 返回已获取的流信息列表。需要在调用 [`start`](Self::start) 之后使用。
    pub fn streams(&self) -> &[PipeWireStream] {
        &self.streams
    }

    /// 获取第一个 PipeWire 流的节点 ID
    ///
    /// 这是与 `pipewire_capture.rs` 集成时常用的便捷方法。
    /// 如果有多个流，只返回第一个。
    ///
    /// # 返回
    ///
    /// - `Some(u32)` - 第一个流的节点 ID
    /// - `None` - 没有可用流
    pub fn first_node_id(&self) -> Option<u32> {
        self.streams.first().map(|s| s.node_id)
    }

    /// 获取所有节点 ID
    pub fn all_node_ids(&self) -> Vec<u32> {
        self.streams.iter().map(|s| s.node_id).collect()
    }

    /// 获取恢复令牌
    ///
    /// 如果会话使用了持久化模式，此令牌可用于恢复之前的会话配置。
    pub fn restore_token(&self) -> Option<&str> {
        self.restore_token.as_deref()
    }

    /// 获取会话信息
    ///
    /// 返回包含会话状态和流信息的格式化字符串，用于调试。
    pub fn get_info(&self) -> String {
        let mut info = String::new();
        info.push_str(&format!("Session state: {}\n", self.state));
        info.push_str(&format!("Number of streams: {}\n", self.streams.len()));
        
        for (i, stream) in self.streams.iter().enumerate() {
            info.push_str(&format!("\nStream {}:\n", i));
            info.push_str(&format!("  Node ID: {}\n", stream.node_id));
            info.push_str(&format!("  Position: {:?}\n", stream.position));
            info.push_str(&format!("  Size: {:?}\n", stream.size));
            info.push_str(&format!("  Source type: {:?}\n", stream.source_type));
            info.push_str(&format!("  ID: {:?}\n", stream.id));
        }

        if let Some(token) = &self.restore_token {
            info.push_str(&format!("\nRestore token: {}\n", token));
        }

        info
    }

    /// 检查 ScreenCast 是否可用
    ///
    /// 检查当前系统是否支持 ScreenCast 功能。
    /// 这与 [`PortalCapture::is_available`](PortalCapture::is_available) 的检查逻辑相同。
    pub fn is_available() -> bool {
        PortalCapture::is_available()
    }
}

#[cfg(target_os = "linux")]
impl Drop for ScreenCastSession {
    fn drop(&mut self) {
        if self.state == SessionState::Recording {
            log::warn!("ScreenCastSession dropped while recording, cleaning up...");
            // 同步清理，因为 async drop 还不稳定
            self.session = None;
            self.proxy = None;
        }
    }
}

#[cfg(not(target_os = "linux"))]
/// 屏幕录制会话配置（非 Linux 平台）
#[derive(Debug, Clone)]
pub struct ScreenCastOptions;

#[cfg(not(target_os = "linux"))]
/// 屏幕录制会话（非 Linux 平台的占位结构体）
#[derive(Debug)]
pub struct ScreenCastSession;

#[cfg(not(target_os = "linux"))]
impl ScreenCastSession {
    /// 非 Linux 平台的占位实现
    pub async fn create() -> Result<Self> {
        Err(anyhow::anyhow!("ScreenCast is only supported on Linux"))
    }

    /// 非 Linux 平台的占位实现
    pub async fn create_with_options(_options: ScreenCastOptions) -> Result<Self> {
        Err(anyhow::anyhow!("ScreenCast is only supported on Linux"))
    }
}

/// 检查运行环境
///
/// 根据环境变量检测当前运行的显示服务器类型。
///
/// # 检测逻辑
///
/// 1. 检查 `XDG_SESSION_TYPE` 环境变量
/// 2. 检查 `WAYLAND_DISPLAY` 环境变量
/// 3. 检查 `DISPLAY` 环境变量
///
/// # 返回
///
/// - `Environment::Wayland` - Wayland 会话
/// - `Environment::X11` - X11 会话
/// - `Environment::Unknown` - 无法确定会话类型
///
/// # 示例
///
/// ```rust
/// use zjshot::portal::{check_environment, Environment};
///
/// let env = check_environment();
/// match env {
///     Environment::Wayland => println!("Running on Wayland"),
///     Environment::X11 => println!("Running on X11"),
///     Environment::Unknown => println!("Unknown session type"),
/// }
/// ```
pub fn check_environment() -> Environment {
    let session_type = std::env::var("XDG_SESSION_TYPE")
        .unwrap_or_default()
        .to_lowercase();
    let wayland_display = std::env::var("WAYLAND_DISPLAY").is_ok();
    let x11_display = std::env::var("DISPLAY").is_ok();

    match (session_type.as_str(), wayland_display, x11_display) {
        ("wayland", _, _) => Environment::Wayland,
        (_, true, _) => Environment::Wayland,
        ("x11", false, true) => Environment::X11,
        (_, false, true) => Environment::X11,
        _ => Environment::Unknown,
    }
}

/// 显示环境提示信息
///
/// 向日志输出当前运行环境的相关信息，包括：
/// - 检测到的会话类型（Wayland/X11）
/// - Portal 是否可用
///
/// # 使用场景
///
/// 在应用启动时调用，帮助诊断环境问题。
///
/// # 示例
///
/// ```rust
/// use zjshot::portal::show_environment_tips;
///
/// show_environment_tips();
/// ```
pub fn show_environment_tips() {
    match check_environment() {
        Environment::Wayland => {
            log::info!("Running on Wayland");
            if PortalCapture::is_available() {
                log::info!("xdg-desktop-portal is available");
            } else {
                log::warn!("xdg-desktop-portal not available");
            }
        }
        Environment::X11 => {
            log::info!("Running on X11");
        }
        Environment::Unknown => {
            log::warn!("Unknown session type");
        }
    }
}

/// 智能选择截图方式
///
/// 根据当前环境自动选择最佳的截图方式：
/// - **Wayland + Portal 可用**: 使用 Portal 截图
/// - **Wayland + Portal 不可用**: 回退到 xcap
/// - **X11 或未知**: 使用 xcap
///
/// # 参数
///
/// * `capture` - 传统的截图捕获器（用于回退）
///
/// # 错误
///
/// 可能返回的错误包括：
/// - Portal 请求失败
/// - xcap 截图失败
///
/// # 示例
///
/// ```rust,no_run
/// use zjshot::capture::ScreenshotCapture;
/// use zjshot::portal::smart_capture;
///
/// async fn example() {
///     let capture = ScreenshotCapture::new();
///     match smart_capture(&capture).await {
///         Ok(img) => println!("Captured: {}x{}", img.width(), img.height()),
///         Err(e) => eprintln!("Failed: {}", e),
///     }
/// }
/// ```
#[cfg(target_os = "linux")]
pub async fn smart_capture(capture: &crate::capture::ScreenshotCapture) -> Result<RgbaImage> {
    match check_environment() {
        Environment::Wayland => {
            if PortalCapture::is_available() {
                match PortalCapture::capture().await {
                    Ok(img) => Ok(img),
                    Err(e) => {
                        log::warn!("Portal capture failed: {}, falling back to xcap", e);
                        capture.capture_fullscreen()
                    }
                }
            } else {
                capture.capture_fullscreen()
            }
        }
        Environment::X11 | Environment::Unknown => capture.capture_fullscreen(),
    }
}

/// 非 Linux 平台的占位实现
#[cfg(not(target_os = "linux"))]
pub async fn smart_capture(capture: &crate::capture::ScreenshotCapture) -> Result<RgbaImage> {
    capture.capture_fullscreen()
}

/// 同步方式的智能截图
///
/// 由于 Portal 需要异步调用，此函数在 Wayland 环境下直接回退到 xcap。
/// 如果需要使用 Portal 截图，请使用 [`smart_capture`](smart_capture)。
///
/// # 参数
///
/// * `capture` - 传统的截图捕获器
///
/// # 返回
///
/// 返回截图图像，失败时返回错误。
pub fn smart_capture_sync(capture: &crate::capture::ScreenshotCapture) -> Result<RgbaImage> {
    match check_environment() {
        Environment::Wayland => {
            log::info!("Wayland detected, using xcap (Portal requires async)");
            capture.capture_fullscreen()
        }
        _ => capture.capture_fullscreen(),
    }
}

/// 检查系统是否支持截图
///
/// 检查当前环境是否支持截图功能，返回支持状态和相关信息。
///
/// # 返回
///
/// 元组包含：
/// - `bool` - 是否支持截图
/// - `Vec<String>` - 详细的诊断信息
///
/// # 示例
///
/// ```rust
/// use zjshot::portal::check_capture_support;
///
/// let (supported, messages) = check_capture_support();
/// for msg in messages {
///     println!("{}", msg);
/// }
/// ```
pub fn check_capture_support() -> (bool, Vec<String>) {
    #[cfg(target_os = "linux")]
    {
        let mut messages = Vec::new();
        let supported;

        match check_environment() {
            Environment::Wayland => {
                if PortalCapture::is_available() {
                    supported = true;
                    messages.push("Wayland + Portal available".to_string());
                } else {
                    supported = false;
                    messages.push("Wayland requires xdg-desktop-portal".to_string());
                }
            }
            Environment::X11 => {
                supported = true;
                messages.push("X11 capture available".to_string());
            }
            Environment::Unknown => {
                supported = false;
                messages.push("Unknown session type".to_string());
            }
        }

        (supported, messages)
    }

    #[cfg(not(target_os = "linux"))]
    {
        (true, vec!["Screenshot supported".to_string()])
    }
}

/// Parse window identifier string into WindowIdentifier
///
/// Supports formats:
/// - `"wayland:<handle>"` - Wayland window handle
/// - `"x11:<xid>"` - X11 window ID
#[cfg(target_os = "linux")]
fn parse_window_identifier(ident: &str) -> Option<ashpd::WindowIdentifier> {
    use ashpd::WindowIdentifier;

    if ident.starts_with("wayland:") {
        // For Wayland, the handle needs special processing
        // For now, we return None as proper Wayland handle processing
        // would require additional dependencies
        log::debug!("Wayland window handle provided but not fully supported");
        None
    } else if let Some(xid_str) = ident.strip_prefix("x11:") {
        // Parse X11 window ID
        if let Ok(xid) = xid_str.parse::<u32>() {
            log::debug!("Using X11 window ID: {}", xid);
            Some(WindowIdentifier::from_xid(xid.into()))
        } else {
            log::warn!("Invalid X11 window ID: {}", xid_str);
            None
        }
    } else {
        log::warn!("Unknown window identifier format: {}", ident);
        None
    }
}

/// Convert URI to file path
#[cfg(target_os = "linux")]
fn uri_to_path(uri: &ashpd::url::Url) -> Result<std::path::PathBuf> {
    match uri.scheme() {
        "file" => uri
            .to_file_path()
            .map_err(|_| anyhow::anyhow!("Invalid file URI: {}", uri)),
        scheme => anyhow::bail!("Unsupported URI scheme '{}': {}", scheme, uri),
    }
}

/// Read screenshot file and convert to RgbaImage
#[cfg(target_os = "linux")]
async fn read_screenshot_file(path: &std::path::Path) -> Result<RgbaImage> {
    use std::io::Cursor;
    use tokio::fs;

    // Read file asynchronously
    let data = fs::read(path)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to read screenshot file: {}", e))?;

    // Load image from bytes
    let img = image::load(Cursor::new(data), image::ImageFormat::Png)
        .map_err(|e| anyhow::anyhow!("Failed to load image: {}", e))?;

    // Convert to RGBA8
    Ok(img.to_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试环境检测函数
    ///
    /// 验证 `check_environment` 能正确返回环境类型。
    #[test]
    fn test_check_environment() {
        let env = check_environment();
        match env {
            Environment::Wayland | Environment::X11 | Environment::Unknown => {}
        }
    }

    /// 测试 PortalCapture 创建
    ///
    /// 验证可以成功创建 PortalCapture 实例。
    #[test]
    fn test_portal_capture_new() {
        let _capture = PortalCapture::new();
        assert!(true);
    }

    /// 测试 Portal 可用性检查
    ///
    /// 验证 `is_available` 函数不会 panic。
    #[test]
    fn test_portal_availability_check() {
        let _available = PortalCapture::is_available();
        assert!(true);
    }

    /// 测试环境提示显示
    ///
    /// 验证 `show_environment_tips` 函数不会 panic。
    #[test]
    fn test_show_environment_tips() {
        show_environment_tips();
    }

    /// 测试 Environment 枚举
    ///
    /// 验证 Environment 枚举的相等性判断。
    #[test]
    fn test_environment_enum() {
        assert_ne!(Environment::Wayland, Environment::X11);
        assert_ne!(Environment::X11, Environment::Unknown);
        assert_ne!(Environment::Wayland, Environment::Unknown);
    }

    /// 测试截图支持检查
    ///
    /// 验证 `check_capture_support` 返回有效结果。
    #[test]
    fn test_check_capture_support() {
        let (_supported, messages) = check_capture_support();
        assert!(!messages.is_empty());
    }

    /// 测试 CaptureOptions 默认值
    ///
    /// 验证 `CaptureOptions` 的默认值设置正确。
    #[test]
    fn test_capture_options_default() {
        let options = CaptureOptions::default();
        assert!(options.interactive);
        assert!(!options.modal);
        assert!(options.parent_window.is_none());
    }

    /// 测试 Environment Display trait
    ///
    /// 验证 Environment 能正确转换为字符串。
    #[test]
    fn test_environment_display() {
        assert_eq!(format!("{}", Environment::Wayland), "Wayland");
        assert_eq!(format!("{}", Environment::X11), "X11");
        assert_eq!(format!("{}", Environment::Unknown), "Unknown");
    }

    /// 测试 PortalCapture Default trait
    ///
    /// 验证可以通过 Default trait 创建 PortalCapture。
    #[test]
    fn test_portal_capture_default() {
        let capture: PortalCapture = Default::default();
        let _ = capture;
    }

    /// 测试 ScreenCastOptions 默认值
    ///
    /// 验证 `ScreenCastOptions` 的默认值设置正确。
    #[test]
    fn test_screencast_options_default() {
        let options = ScreenCastOptions::default();
        assert!(!options.multiple_sources);
        assert!(options.parent_window.is_none());
        assert!(options.restore_token.is_none());
        assert_eq!(options.cursor_mode, CursorMode::Embedded);
        assert_eq!(options.persist_mode, PersistMode::DoNot);
    }

    /// 测试 SessionState Display trait
    ///
    /// 验证 SessionState 能正确转换为字符串。
    #[test]
    fn test_session_state_display() {
        assert_eq!(format!("{}", SessionState::Idle), "idle");
        assert_eq!(format!("{}", SessionState::Created), "created");
        assert_eq!(format!("{}", SessionState::SourcesSelected), "sources_selected");
        assert_eq!(format!("{}", SessionState::Recording), "recording");
        assert_eq!(format!("{}", SessionState::Stopped), "stopped");
        assert_eq!(format!("{}", SessionState::Error), "error");
    }

    /// 测试 CursorMode 相等性
    ///
    /// 验证 CursorMode 枚举的相等性判断。
    #[test]
    fn test_cursor_mode_equality() {
        assert_eq!(CursorMode::Hidden, CursorMode::Hidden);
        assert_eq!(CursorMode::Embedded, CursorMode::Embedded);
        assert_eq!(CursorMode::Metadata, CursorMode::Metadata);
        assert_ne!(CursorMode::Hidden, CursorMode::Embedded);
    }

    /// 测试 PersistMode 相等性
    ///
    /// 验证 PersistMode 枚举的相等性判断。
    #[test]
    fn test_persist_mode_equality() {
        assert_eq!(PersistMode::DoNot, PersistMode::DoNot);
        assert_eq!(PersistMode::Application, PersistMode::Application);
        assert_eq!(PersistMode::ExplicitlyRevoked, PersistMode::ExplicitlyRevoked);
        assert_ne!(PersistMode::DoNot, PersistMode::Application);
    }

    /// 测试 ScreenCastSession 可用性检查
    ///
    /// 验证 `is_available` 函数不会 panic。
    #[test]
    fn test_screencast_availability_check() {
        let _available = ScreenCastSession::is_available();
        // 这个函数只是代理到 PortalCapture::is_available()
        // 所以不应该 panic
        assert!(true);
    }
}
