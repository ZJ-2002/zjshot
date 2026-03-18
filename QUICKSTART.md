# ZjShot 快速启动指南

## 编译成功 ✅

ZjShot 截图工具已成功构建！

```bash
# 运行程序
cd /home/zj-normal/zjtask/zjshot
cargo run --release

# 或者运行开发版本
cargo run
```

## 默认快捷键

| 快捷键 | 功能 |
|--------|------|
| `Ctrl + ↑` | 标准截图（带标注编辑） |
| `Ctrl + ↓` | 快速贴图 |
| `Ctrl + →` | OCR 识别 |
| `Ctrl + ←` | 历史记录 |

## 功能特性

### 已实现 ✅

1. **核心截图**
   - 全屏截图（使用 xcap）
   - 鼠标拖拽框选
   - 镂空遮罩效果
   - 实时尺寸显示

2. **贴图悬浮窗**
   - 无边框置顶窗口
   - 鼠标拖拽移动
   - 滚轮缩放（0.5x - 3.0x）
   - 右键/ESC 关闭

3. **标注编辑**
   - 矩形、圆形
   - 箭头、直线
   - 画笔涂鸦
   - 文字标注
   - 马赛克效果
   - 撤销/重做 (Ctrl+Z/Y)

4. **OCR 识别**
   - 文字区域检测（简化版）
   - 支持下载完整模型

5. **历史记录**
   - 自动保存截图
   - 历史记录管理
   - 快速复制/删除

6. **剪贴板**
   - 复制截图到剪贴板
   - 复制 OCR 文字

## 项目结构

```
zjshot/
├── src/
│   ├── main.rs           # 程序入口
│   ├── capture.rs        # 截图功能
│   ├── ui.rs             # UI 渲染
│   ├── annotation.rs     # 标注系统
│   ├── pin.rs            # 贴图管理
│   ├── ocr.rs            # OCR 引擎
│   ├── history.rs        # 历史记录
│   ├── config.rs         # 配置管理
│   ├── clipboard.rs      # 剪贴板操作
│   └── scroll_capture.rs # 滚动截图（框架）
├── Cargo.toml
├── README.md
├── QUICKSTART.md         # 本文件
├── build.sh              # 构建脚本
├── scripts/
│   └── download_models.sh # OCR 模型下载
└── docs/
    └── OCR_SETUP.md      # OCR 设置指南
```

## 依赖安装

### Ubuntu/Debian

```bash
sudo apt-get install libx11-dev libxcb-randr0-dev libopencv-dev clang
```

### Fedora

```bash
sudo dnf install libX11-devel libxcb-devel opencv-devel clang
```

### Arch

```bash
sudo pacman -S libx11 libxcb opencv clang
```

## OCR 模型安装（可选）

```bash
./scripts/download_models.sh
```

模型将下载到 `~/.local/share/zjshot/models/`。

## 配置

配置文件位置：`~/.config/zjshot/config.json`

首次运行会自动创建默认配置。

## 使用流程

### 标准截图

1. 按 `Ctrl + ↑`
2. 按住鼠标左键框选区域
3. 松开鼠标，显示工具栏
4. 选择操作：保存/复制/贴图/OCR/标注

### 快速贴图

1. 按 `Ctrl + ↓`
2. 框选区域
3. 自动创建悬浮窗
4. 拖拽移动，滚轮缩放，右键关闭

### OCR 识别

1. 按 `Ctrl + →`
2. 框选文字区域
3. 文字自动复制到剪贴板
4. 弹出结果窗口

## 开发状态

- **Phase 1** ✅ 基础骨架（完成）
- **Phase 2** ✅ 视觉与标注（完成）
- **Phase 3** ✅ AI 集成（基础版完成）
- **Phase 4** 🚧 进阶功能（滚动截图框架已搭建）

## 已知问题

1. Wayland 支持有限（建议使用 XWayland）
2. OCR 需要手动下载模型
3. 滚动截图功能待完善
4. 视频录制功能暂未启用（需要 FFmpeg）

## 贡献

欢迎提交 Issue 和 PR！
