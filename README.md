# ZjShot - 极简跨平台截图工具

<p align="center">
  <img src="assets/icon.png" alt="ZjShot Logo" width="128" height="128">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-1.70%2B-orange.svg" alt="Rust: 1.70+"></a>
  <a href="https://github.com/yourusername/zjshot/releases"><img src="https://img.shields.io/badge/Platform-Linux%20%7C%20Windows-green.svg" alt="Platform: Linux | Windows"></a>
</p>

ZjShot 是一个使用 Rust 编写的轻量级、极速截图工具，专为 Linux 和 Windows 设计。

## ✨ 特性

- **⚡ 极速启动**: 纯 Rust + egui 实现，毫秒级响应
- **🎯 全局快捷键**: 无需主窗口，快捷键直接触发
- **🔍 智能截图**: 窗口/元素自动识别
- **📌 贴图功能**: 截图悬浮置顶，支持缩放和拖拽
- **🔤 OCR 识别**: 离线文字识别，基于 PaddleOCR
- **✏️ 标注编辑**: 矩形、箭头、画笔、文字、马赛克
- **📜 滚动截图**: 自动/手动滚动拼接长图（框架已搭建）
- **🕐 历史记录**: 截图历史管理和快速访问
- **💻 跨平台**: 支持 Linux (X11/Wayland) 和 Windows

## 📸 截图演示

| 功能 | 描述 |
|------|------|
| 标准截图 | 框选区域 + 标注编辑 |
| 快速贴图 | 截图悬浮置顶 |
| OCR 识别 | 文字自动识别并复制 |
| 历史记录 | 截图管理和快速访问 |

## 🚀 安装

### 系统要求

- **Rust**: 1.70 或更高版本
- **操作系统**: Linux (X11) 或 Windows
- **内存**: 至少 256MB 可用内存

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/yourusername/zjshot.git
cd zjshot

# 运行构建脚本
chmod +x build.sh
./build.sh

# 安装到系统
sudo cp target/release/zjshot /usr/local/bin/
```

### Linux 依赖安装

**Ubuntu/Debian:**
```bash
sudo apt-get install libx11-dev libxcb-randr0-dev libxcb-shm0-dev \
    libxcb-xfixes0-dev libxcb-shape0-dev libopencv-dev libasound2-dev
```

**Fedora:**
```bash
sudo dnf install libX11-devel libxcb-devel opencv-devel alsa-lib-devel
```

**Arch:**
```bash
sudo pacman -S libx11 libxcb libxrandr opencv alsa-lib
```

### Windows 安装

Windows 用户可以直接下载预编译的二进制文件，或从源码构建：

```bash
# Windows 无需额外依赖，直接构建即可
cargo build --release
```

### 使用包管理器（待支持）

```bash
# 未来计划支持
# Arch AUR
yay -S zjshot

# Homebrew (macOS - 未来支持)
brew install zjshot
```

## ⌨️ 快捷键

| 快捷键 | 功能 | 说明 |
|--------|------|------|
| `Ctrl + ↑` | 标准截图 | 带标注编辑功能 |
| `Ctrl + ↓` | 快速贴图 | 截图后直接悬浮 |
| `Ctrl + →` | OCR 识别 | 识别文字并复制到剪贴板 |
| `Ctrl + ←` | 历史记录 | 查看和管理历史截图 |

### 标注模式快捷键

| 快捷键 | 功能 |
|--------|------|
| `R` | 矩形工具 |
| `C` | 圆形工具 |
| `A` | 箭头工具 |
| `L` | 直线工具 |
| `B` | 画笔工具 |
| `T` | 文字工具 |
| `M` | 马赛克工具 |
| `V` | 选择工具 |
| `Ctrl + Z` | 撤销 |
| `Ctrl + Y` | 重做 |
| `Delete` | 删除选中标注 |

### 贴图窗口操作

| 操作 | 功能 |
|------|------|
| 左键拖拽 | 移动窗口 |
| 滚轮 | 缩放 (0.5x - 3.0x) |
| 右键 / ESC | 关闭窗口 |

## 📖 使用指南

### 启动程序

```bash
# 前台运行
zjshot

# 后台运行
zjshot &

# 使用 nohup
nohup zjshot > /dev/null 2>&1 &
```

### 标准截图流程

1. 按下 `Ctrl + ↑` 启动截图
2. 按住鼠标左键框选要截图的区域
3. 松开鼠标，显示工具栏
4. 选择操作：
   - **💾 保存**: 保存截图到文件
   - **📋 复制**: 复制到剪贴板
   - **📌 贴图**: 创建悬浮窗口
   - **🔤 OCR**: 识别文字
   - **✏️ 标注**: 添加标注
5. 按 `ESC` 取消并退出

### 快速贴图流程

1. 按下 `Ctrl + ↓` 启动贴图模式
2. 框选要贴图的区域
3. 自动创建悬浮窗口
4. 拖拽移动，滚轮缩放，右键关闭

### OCR 识别流程

1. 按下 `Ctrl + →` 启动 OCR 模式
2. 框选包含文字的区域
3. 文字自动识别并复制到剪贴板
4. 弹出结果窗口显示识别内容

### OCR 模型安装（可选）

ZjShot 支持离线 OCR，需要下载转换后的模型文件：

```bash
# 使用自动下载脚本
./scripts/download_models.sh

# 或手动下载（详见 docs/OCR_SETUP.md）
```

## ⚙️ 配置

配置文件位于 `~/.config/zjshot/config.json`：

```json
{
  "save_path": "/home/username/Pictures/zjshot",
  "auto_save": false,
  "save_format": "Png",
  "copy_to_clipboard": true,
  "show_notification": true,
  "ocr_enabled": true,
  "hotkeys": {
    "capture_standard": "Ctrl+Up",
    "capture_pin": "Ctrl+Down",
    "capture_ocr": "Ctrl+Right",
    "capture_history": "Ctrl+Left"
  },
  "annotation": {
    "default_color": [255, 0, 0, 255],
    "default_stroke_width": 2.0,
    "show_ruler": false
  }
}
```

### 配置项说明

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| `save_path` | string | `~/Pictures/zjshot` | 截图保存路径 |
| `auto_save` | boolean | `false` | 是否自动保存截图 |
| `save_format` | string | `Png` | 保存格式 (Png/Jpeg/Webp) |
| `copy_to_clipboard` | boolean | `true` | 是否自动复制到剪贴板 |
| `show_notification` | boolean | `true` | 是否显示通知 |
| `ocr_enabled` | boolean | `true` | 是否启用 OCR |

## 🛠️ 技术栈

- **GUI**: [egui](https://github.com/emilk/egui) + eframe
- **截图**: [xcap](https://github.com/nashaofu/xcap)
- **快捷键**: [global-hotkey](https://github.com/tauri-apps/global-hotkey)
- **剪贴板**: [arboard](https://github.com/1Password/arboard)
- **OCR**: ONNX Runtime + PP-OCRv4
- **图像处理**: image + imageproc

## 📁 项目结构

```
zjshot/
├── Cargo.toml          # 项目配置
├── build.sh            # 构建脚本
├── build.rs            # 编译时构建脚本
├── src/
│   ├── main.rs         # 程序入口
│   ├── capture.rs      # 截图功能
│   ├── annotation.rs   # 标注编辑
│   ├── ocr.rs          # OCR 识别
│   ├── pin.rs          # 贴图管理
│   ├── config.rs       # 配置管理
│   ├── history.rs      # 历史记录
│   ├── scroll_capture.rs # 滚动截图
│   ├── clipboard.rs    # 剪贴板操作
│   └── ui.rs           # UI 渲染
├── assets/             # 资源文件
│   ├── ch_det_v4.onnx  # OCR 检测模型
│   ├── ch_rec_v4.onnx  # OCR 识别模型
│   └── ppocr_keys_v1.txt # OCR 字典
├── scripts/            # 辅助脚本
│   ├── build-release.sh
│   ├── download_models.sh
│   └── install.sh
├── docs/               # 文档
│   ├── BUILD.md
│   ├── OCR_SETUP.md
│   ├── USER_GUIDE.md
│   └── DEVELOPMENT.md
└── tests/              # 测试文件
```

## 🗺️ 开发路线图

- [x] **Phase 1**: 基础架构
  - [x] 全局快捷键
  - [x] 无边框透明窗口
  - [x] 基础截图功能
  - [x] 鼠标框选
- [x] **Phase 2**: 核心功能
  - [x] 贴图悬浮窗
  - [x] 标注编辑系统
  - [x] 撤销/重做
- [x] **Phase 3**: AI 功能
  - [x] OCR 识别
  - [x] 智能窗口识别
- [ ] **Phase 4**: 进阶功能
  - [ ] 滚动截图
  - [ ] GIF/视频录制
  - [ ] 云同步

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

请阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 了解如何参与贡献。

## 📄 许可证

本项目采用 [MIT 许可证](LICENSE) 开源。

## 🙏 致谢

- [egui](https://github.com/emilk/egui) - 即时模式 GUI 框架
- [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) - OCR 模型
- [xcap](https://github.com/nashaofu/xcap) - 跨平台截图库
- [global-hotkey](https://github.com/tauri-apps/global-hotkey) - 全局快捷键

## 📞 问题反馈

如果你遇到任何问题或有功能建议，欢迎：

1. 提交 [GitHub Issue](https://github.com/yourusername/zjshot/issues)
2. 查看 [常见问题](docs/USER_GUIDE.md#故障排除)
3. 阅读 [开发文档](docs/DEVELOPMENT.md)

---

<p align="center">
  Made with ❤️ using Rust
</p>
