# Wayland 支持实现文档

## 概述

ZjShot 现已支持 Wayland 环境下的截图功能。通过集成 `xdg-desktop-portal`，在 Wayland 会话中可以正常进行截图操作。

## 实现内容

### 1. 模块文件：`src/portal.rs`

提供了完整的 Wayland/Portal 支持：

- **环境检测** (`check_environment()`)
  - 检测当前会话类型（Wayland/X11/Unknown）
  - 通过检查 `XDG_SESSION_TYPE`、`WAYLAND_DISPLAY`、`DISPLAY` 环境变量

- **Portal 截图** (`PortalCapture`)
  - 异步截图支持 (`capture()`)
  - 自定义选项支持 (`CaptureOptions`)
  - 可用性检查 (`is_available()`)
  - 状态信息获取 (`get_status_info()`)

- **智能截图选择** (`smart_capture()`)
  - Wayland 环境：优先使用 Portal
  - X11 环境：使用 xcap
  - 自动降级处理

- **屏幕录制支持** (`ScreenCastSession`)
  - 占位实现，预留接口

### 2. 截图模块集成：`src/capture.rs`

新增方法：

- `capture_fullscreen_async()` - 异步全屏截图
- `check_support()` - 检查截图支持状态
- `get_environment_info()` - 获取环境信息

### 3. 依赖配置：`Cargo.toml`

新增依赖：
```toml
[target.'cfg(target_os = "linux")'.dependencies]
ashpd = "0.7"
zbus = "4.0"

# URL 编码解码
urlencoding = "2.1"
```

## 使用方式

### 环境检测

```rust
use zjshot::portal;

// 检测当前环境
let env = portal::check_environment();
println!("当前环境: {}", env); // Wayland / X11 / Unknown
```

### 异步截图（推荐用于 Wayland）

```rust
use zjshot::capture::ScreenshotCapture;

let capture = ScreenshotCapture::new();
match capture.capture_fullscreen_async().await {
    Ok(img) => println!("截图成功: {}x{}", img.width(), img.height()),
    Err(e) => eprintln!("截图失败: {}", e),
}
```

### 智能截图

```rust
use zjshot::portal;
use zjshot::capture::ScreenshotCapture;

let capture = ScreenshotCapture::new();
let img = portal::smart_capture(&capture).await?;
```

### 检查支持状态

```rust
let capture = ScreenshotCapture::new();
let (supported, messages) = capture.check_support();
for msg in messages {
    println!("{}", msg);
}
```

## Wayland 注意事项

### 必要条件

1. **xdg-desktop-portal** 必须安装：
   ```bash
   # Debian/Ubuntu
   sudo apt install xdg-desktop-portal
   
   # 桌面环境特定的实现
   sudo apt install xdg-desktop-portal-gtk  # GNOME
   sudo apt install xdg-desktop-portal-kde   # KDE
   sudo apt install xdg-desktop-portal-wlr   # Sway
   ```

2. **D-Bus 会话总线** 必须可用

### 用户体验

- Wayland 截图会弹出系统对话框请求授权
- 用户需要手动选择截图区域
- 这是 Wayland 安全模型的正常行为

### 降级策略

如果 Portal 不可用：
1. 自动尝试 xcap（在 XWayland 下可能工作）
2. 提供清晰的错误信息
3. 建议用户使用 XWayland 模式

## 测试

运行测试：
```bash
cargo test portal::
```

检查环境：
```bash
cargo run -- 2>&1 | head -20
```

## 未来改进

1. **完整的 ScreenCast 实现** - 支持屏幕录制/GIF
2. **多显示器支持** - Portal API 支持选择特定显示器
3. **更好的错误处理** - 提供更详细的故障排除信息
4. **性能优化** - 减少 Portal 通信延迟

## 参考

- [xdg-desktop-portal 文档](https://flatpak.github.io/xdg-desktop-portal/)
- [ashpd crate](https://docs.rs/ashpd/)
- [Wayland 协议](https://wayland.freedesktop.org/)
