# ZjShot 开发者文档

本文档面向希望了解 ZjShot 内部实现或参与开发的开发者。

## 📑 目录

- [项目架构](#项目架构)
- [模块说明](#模块说明)
- [开发环境搭建](#开发环境搭建)
- [构建流程](#构建流程)
- [如何贡献](#如何贡献)
- [代码规范](#代码规范)
- [测试](#测试)
- [发布流程](#发布流程)

## 项目架构

### 整体架构

```
┌─────────────────────────────────────────────────────────────┐
│                        ZjShot App                           │
├─────────────────────────────────────────────────────────────┤
│  UI Layer (ui.rs)                                           │
│  ├── 截图界面渲染                                             │
│  ├── 工具栏渲染                                               │
│  ├── OCR 结果窗口                                             │
│  └── 历史记录窗口                                             │
├─────────────────────────────────────────────────────────────┤
│  Core Layer                                                 │
│  ├── capture.rs      - 截图捕获                               │
│  ├── annotation.rs   - 标注系统                               │
│  ├── pin.rs          - 贴图管理                               │
│  ├── ocr.rs          - OCR 引擎                               │
│  ├── history.rs      - 历史记录                               │
│  ├── config.rs       - 配置管理                               │
│  ├── clipboard.rs    - 剪贴板操作                             │
│  └── scroll_capture.rs - 滚动截图                             │
├─────────────────────────────────────────────────────────────┤
│  Framework Layer                                            │
│  ├── eframe/egui     - GUI 框架                               │
│  ├── global-hotkey   - 全局快捷键                             │
│  └── xcap            - 截图库                                 │
└─────────────────────────────────────────────────────────────┘
```

### 数据流

```
快捷键触发 → 截图捕获 → 用户交互 → 处理结果 → 保存/复制/贴图
                ↓
           标注编辑 → 渲染叠加 → 导出图像
                ↓
           OCR 识别 → 文本输出 → 复制到剪贴板
```

### 状态机

```rust
pub enum ShotMode {
    Hidden,       // 后台隐藏状态
    Standard,     // 标准截图模式
    Pin,          // 贴图模式
    Ocr,          // OCR 模式
    History,      // 历史记录模式
    ScrollCapture,// 滚动截图模式
}

pub enum SelectionState {
    Idle,         // 等待输入
    Dragging,     // 拖拽框选
    Selected,     // 已选择区域
    Editing,      // 标注编辑
}
```

## 模块说明

### main.rs

**职责：** 应用程序入口和主循环

**主要结构：**
- `ZjShotApp`: 应用主结构体
- `ShotMode`: 应用运行模式枚举
- `SelectionState`: 截图状态机

**关键方法：**
- `new()`: 初始化应用，注册快捷键
- `start_capture()`: 启动截图模式
- `hide_window()`: 隐藏窗口，清理资源
- `update()`: 主循环更新函数

### capture.rs

**职责：** 截图捕获和图像处理

**主要结构：**
```rust
pub struct ScreenshotCapture;
pub enum ImageFormat { Png, Jpeg, Webp, Gif }
```

**核心功能：**
- `capture_fullscreen()`: 捕获全屏
- `capture_monitor()`: 捕获指定显示器
- `capture_window()`: 捕获指定窗口
- `crop_image()`: 裁剪图像
- `save_image()`: 保存图像

**依赖：** `xcap` 库提供底层截图能力

### annotation.rs

**职责：** 标注系统，支持多种标注工具

**主要结构：**
```rust
pub struct AnnotationSystem {
    annotations: VecDeque<Annotation>,  // 标注列表
    redo_stack: Vec<Annotation>,        // 重做栈
    current_style: AnnotationStyle,     // 当前样式
    current_tool: AnnotationTool,       // 当前工具
}

pub enum AnnotationTool {
    Rect, Circle, Arrow, Line, Brush, Text, Mosaic, Select,
}
```

**核心功能：**
- 多种标注工具（矩形、圆形、箭头、直线、画笔、文字、马赛克）
- 撤销/重做（Ctrl+Z/Y）
- 标注选择和拖动
- 样式设置（颜色、粗细）

**实现细节：**
- 使用 `VecDeque` 存储标注，新标注插入头部
- 撤销时将标注移到 `redo_stack`
- 渲染时从后往前遍历，确保层级正确

### ocr.rs

**职责：** OCR 文字识别

**主要结构：**
```rust
pub struct OcrEngine {
    det_session: Option<Session>,   // 检测模型
    rec_session: Option<Session>,   // 识别模型
    dictionary: Vec<String>,        // 字符字典
}

pub struct TextRegion {
    bbox: [f32; 8],     // 四边形坐标
    text: String,       // 识别文字
    confidence: f32,    // 置信度
}
```

**核心功能：**
- 文字区域检测
- 文字内容识别
- 结果排序（从上到下、从左到右）

**模型文件：**
- `ch_det_v4.onnx`: 检测模型（~4MB）
- `ch_rec_v4.onnx`: 识别模型（~11MB）
- `ppocr_keys_v1.txt`: 字符字典

**依赖：** `ort` (ONNX Runtime)

### pin.rs

**职责：** 贴图（悬浮窗）管理

**主要结构：**
```rust
pub struct PinManager {
    pins: HashMap<egui::Id, PinnedImage>,
    next_id: u64,
}

pub struct PinnedImage {
    id: egui::Id,
    texture: egui::TextureHandle,
    size: egui::Vec2,
    position: Option<egui::Pos2>,
    scale: f32,
}
```

**核心功能：**
- 创建无边框置顶窗口
- 支持拖拽移动
- 支持滚轮缩放（0.5x - 3.0x）
- 右键/ESC 关闭

**实现细节：**
- 使用 `egui::Viewport` 创建独立窗口
- 每个贴图有独立的视口 ID
- 缩放通过调整窗口大小实现

### history.rs

**职责：** 截图历史记录管理

**主要结构：**
```rust
pub struct HistoryManager {
    items: Vec<HistoryItem>,
    max_items: usize,  // 默认 100
}

pub struct HistoryItem {
    id: String,
    timestamp: u64,
    filename: String,
    path: PathBuf,
    width: u32,
    height: u32,
}
```

**核心功能：**
- 自动保存截图到历史
- JSON 格式存储元数据
- 自动清理旧记录
- 缩略图支持（预留）

**存储位置：**
- 元数据：`~/.local/share/zjshot/history.json`
- 图片文件：`~/.local/share/zjshot/history/`

### config.rs

**职责：** 配置管理

**主要结构：**
```rust
pub struct AppConfig {
    pub save_path: String,
    pub auto_save: bool,
    pub save_format: ImageFormat,
    pub copy_to_clipboard: bool,
    pub hotkeys: HotkeyConfig,
    pub annotation: AnnotationConfig,
}
```

**核心功能：**
- 加载/保存 JSON 配置
- 提供默认值
- 路径管理

**存储位置：** `~/.config/zjshot/config.json`

### ui.rs

**职责：** UI 渲染实现

**主要方法（在 `ZjShotApp` impl 块中）：**
- `render_capture_ui()`: 渲染截图界面
- `render_toolbar()`: 渲染工具栏
- `render_ocr_progress()`: 渲染 OCR 进度
- `render_ocr_result_window()`: 渲染 OCR 结果
- `render_history_window()`: 渲染历史记录

### clipboard.rs

**职责：** 剪贴板操作

**核心功能：**
- `copy_text_to_clipboard()`: 复制文本
- `copy_image_to_clipboard()`: 复制图片

**注意：** Windows 需要 ARGB 格式转换

### scroll_capture.rs

**职责：** 滚动截图（框架实现）

**状态：** 功能框架已搭建，完整实现待开发

## 开发环境搭建

### 系统要求

- **Rust**: 1.70 或更高版本
- **Git**: 用于克隆仓库
- **C 编译器**: gcc 或 clang

### Linux 依赖

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install -y \
    libx11-dev \
    libxcb-randr0-dev \
    libxcb-shm0-dev \
    libxcb-xfixes0-dev \
    libxcb-shape0-dev \
    libopencv-dev \
    libasound2-dev \
    pkg-config
```

**Fedora:**
```bash
sudo dnf install -y \
    libX11-devel \
    libxcb-devel \
    opencv-devel \
    alsa-lib-devel \
    pkgconfig
```

**Arch:**
```bash
sudo pacman -S \
    libx11 \
    libxcb \
    libxrandr \
    opencv \
    alsa-lib \
    pkgconf
```

### Windows 依赖

Windows 无需额外系统依赖，确保安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) 或 MSVC。

### 克隆仓库

```bash
git clone https://github.com/yourusername/zjshot.git
cd zjshot
```

### 安装 Rust 工具链

```bash
# 如果还没有安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 确保使用最新版本
rustup update
```

## 构建流程

### 开发构建（快速编译）

```bash
cargo build

# 运行
./target/debug/zjshot
```

### 发布构建（优化）

```bash
# 使用构建脚本
./build.sh -r

# 或直接使用 cargo
cargo build --release

# 二进制文件位置
./target/release/zjshot
```

### 最小体积构建

```bash
./build.sh -m

# 或
cargo build --profile min-size
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块测试
cargo test --lib capture
cargo test --lib annotation

# 带输出运行测试
cargo test -- --nocapture

# 运行集成测试
cargo test --test integration_test
```

### 代码检查

```bash
# 格式化代码
cargo fmt

# 检查代码
cargo clippy

# 检查所有目标
cargo check --all-targets
```

### 生成文档

```bash
# 生成并打开文档
cargo doc --open

# 包含私有项
cargo doc --document-private-items
```

## 如何贡献

### 贡献流程

1. **Fork 仓库**
   ```bash
   # 在 GitHub 上点击 Fork 按钮
   ```

2. **克隆你的 Fork**
   ```bash
   git clone https://github.com/YOUR_USERNAME/zjshot.git
   cd zjshot
   ```

3. **创建功能分支**
   ```bash
   git checkout -b feature/your-feature-name
   ```

4. **进行开发**
   - 编写代码
   - 添加测试
   - 更新文档

5. **提交更改**
   ```bash
   git add .
   git commit -m "feat: add your feature description"
   ```

6. **推送到 Fork**
   ```bash
   git push origin feature/your-feature-name
   ```

7. **创建 Pull Request**
   - 在 GitHub 上创建 PR
   - 描述你的更改
   - 关联相关 Issue

### 贡献类型

#### 报告 Bug

1. 检查是否已存在相关 Issue
2. 创建新 Issue，包含：
   - 问题描述
   - 复现步骤
   - 期望行为
   - 实际行为
   - 环境信息（OS, Rust 版本等）
   - 错误日志

#### 提交功能请求

1. 描述功能的用途
2. 说明期望的行为
3. 提供使用示例
4. 讨论可能的实现方案

#### 代码贡献

- 修复 Bug
- 实现新功能
- 改进性能
- 完善文档
- 添加测试

## 代码规范

### Rust 代码风格

遵循 [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) 和 [Rust Style Guide](https://doc.rust-lang.org/style-guide/)。

#### 命名规范

| 项目 | 规范 | 示例 |
|------|------|------|
| 类型 | PascalCase | `ScreenshotCapture`, `AnnotationTool` |
| 函数/方法 | snake_case | `capture_fullscreen()`, `set_tool()` |
| 变量 | snake_case | `save_path`, `current_tool` |
| 常量 | SCREAMING_SNAKE_CASE | `MAX_HISTORY_ITEMS` |
| 模块 | snake_case | `capture`, `annotation` |

#### 文档注释

所有公共 API 必须有文档注释：

```rust
/// 捕获全屏截图
///
/// 返回主显示器的截图图像。
///
/// # 错误
///
/// 如果没有找到显示器或截图失败，将返回错误。
///
/// # 示例
///
/// ```
/// let capture = ScreenshotCapture::new();
/// let img = capture.capture_fullscreen()?;
/// ```
pub fn capture_fullscreen(&self) -> Result<RgbaImage> {
    // ...
}
```

#### 错误处理

使用 `anyhow` 进行错误处理：

```rust
use anyhow::{Result, Context};

pub fn some_function() -> Result<()> {
    let data = std::fs::read("file.txt")
        .context("Failed to read file")?;
    // ...
    Ok(())
}
```

#### 日志记录

使用 `log` crate 进行日志记录：

```rust
log::info!("Screenshot saved to: {:?}", path);
log::warn!("OCR engine not initialized");
log::error!("Failed to capture screen: {}", e);
```

### 提交信息规范

遵循 [Conventional Commits](https://www.conventionalcommits.org/)：

```
<type>(<scope>): <subject>

<body>

<footer>
```

**类型：**
- `feat`: 新功能
- `fix`: Bug 修复
- `docs`: 文档更新
- `style`: 代码格式（不影响功能）
- `refactor`: 代码重构
- `perf`: 性能优化
- `test`: 测试相关
- `chore`: 构建/工具相关

**示例：**
```
feat(ocr): add support for English text recognition

Implement English language detection using PP-OCRv4 model.
Add language selection in config.

Closes #123
```

### 测试规范

#### 单元测试

为每个模块编写单元测试：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_new() {
        let capture = ScreenshotCapture::new();
        // 测试逻辑
    }

    #[test]
    fn test_crop_image() {
        // 测试边界情况
    }
}
```

#### 集成测试

在 `tests/` 目录下编写集成测试：

```rust
// tests/integration_test.rs
use zjshot::capture::ScreenshotCapture;

#[test]
fn test_full_capture_flow() {
    // 测试完整流程
}
```

## 测试

### 运行测试

```bash
# 所有测试
cargo test

# 特定模块
cargo test capture
cargo test annotation

# 忽略耗时测试
cargo test -- --skip slow

# 带输出
cargo test -- --nocapture
```

### 测试覆盖率

```bash
# 安装 tarpaulin
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Html

# 打开报告
open tarpaulin-report.html
```

### 持续集成

项目使用 GitHub Actions 进行 CI：

```yaml
# .github/workflows/ci.yml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test
      - run: cargo clippy -- -D warnings
      - run: cargo fmt --check
```

## 发布流程

### 版本号规范

使用 [Semantic Versioning](https://semver.org/lang/zh-CN/)：

- `MAJOR.MINOR.PATCH`
- 例如：`0.1.0`, `1.2.3`

### 发布步骤

1. **更新版本号**
   ```bash
   # 编辑 Cargo.toml
   version = "0.2.0"
   ```

2. **更新 CHANGELOG**
   ```markdown
   ## [0.2.0] - 2024-XX-XX
   ### Added
   - 新功能描述
   
   ### Fixed
   - Bug 修复描述
   ```

3. **创建 Git 标签**
   ```bash
   git add .
   git commit -m "chore(release): prepare for v0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

4. **构建发布版本**
   ```bash
   ./scripts/build-release.sh
   ```

5. **创建 GitHub Release**
   - 上传二进制文件
   - 填写发布说明

### 自动化发布

使用 GitHub Actions 自动发布：

```yaml
# .github/workflows/release.yml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Build
        run: ./scripts/build-release.sh
      - name: Release
        uses: softprops/action-gh-release@v1
        with:
          files: target/release/zjshot
```

## 调试技巧

### 启用详细日志

```bash
RUST_LOG=debug cargo run
```

### 使用 GDB/LLDB

```bash
# 构建调试版本
cargo build

# 启动调试器
rust-gdb ./target/debug/zjshot
# 或
rust-lldb ./target/debug/zjshot
```

### 性能分析

```bash
# 安装 flamegraph
cargo install flamegraph

# 生成火焰图
cargo flamegraph

# 查看
open flamegraph.svg
```

### 内存分析

```bash
# 使用 valgrind
valgrind --tool=memcheck --leak-check=full ./target/debug/zjshot
```

## 相关资源

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [egui Documentation](https://docs.rs/egui/)
- [ONNX Runtime](https://onnxruntime.ai/)

## 联系开发者

- GitHub Issues: [项目 Issues 页面](https://github.com/yourusername/zjshot/issues)
- 邮件：your.email@example.com

---

感谢你对 ZjShot 的贡献！
