# ZjShot 用户指南

本文档详细介绍 ZjShot 的使用方法和功能特性。

## 📑 目录

- [快速开始](#快速开始)
- [功能详解](#功能详解)
- [快捷键列表](#快捷键列表)
- [配置说明](#配置说明)
- [故障排除](#故障排除)

## 快速开始

### 首次使用

1. **安装依赖**（仅限 Linux）
   ```bash
   # Ubuntu/Debian
   sudo apt-get install libx11-dev libxcb-randr0-dev libopencv-dev
   
   # Fedora
   sudo dnf install libX11-devel libxcb-devel opencv-devel
   
   # Arch
   sudo pacman -S libx11 libxcb opencv
   ```

2. **启动程序**
   ```bash
   zjshot
   ```
   程序将在后台运行，等待快捷键触发。

3. **测试快捷键**
   - 按 `Ctrl + ↑` 测试标准截图
   - 按 `Ctrl + ↓` 测试贴图功能

### 基本操作流程

```
启动 → 快捷键触发 → 框选区域 → 选择操作 → 完成
```

## 功能详解

### 1. 标准截图

标准截图模式提供完整的截图和编辑功能。

**操作步骤：**
1. 按 `Ctrl + ↑` 进入截图模式
2. 屏幕变暗，显示半透明遮罩
3. 按住鼠标左键框选要截图的区域
4. 松开鼠标，显示工具栏

**工具栏选项：**

| 按钮 | 功能 | 说明 |
|------|------|------|
| ⬜ 矩形 | 矩形标注 | 绘制矩形框 |
| ➡️ 箭头 | 箭头标注 | 绘制箭头指示 |
| ✏️ 画笔 | 画笔涂鸦 | 自由绘制线条 |
| T 文字 | 文字标注 | 添加文字说明 |
| 🧩 马赛克 | 马赛克 | 模糊敏感信息 |
| 📌 贴图 | 创建贴图 | 悬浮置顶显示 |
| 🔤 OCR | 文字识别 | 识别并复制文字 |
| 📋 复制 | 复制到剪贴板 | 复制截图 |
| 💾 保存 | 保存文件 | 保存为图片 |
| ✖ 取消 | 取消操作 | 退出截图 |

**标注工具详细说明：**

#### 矩形工具
- 拖拽绘制矩形
- 支持填充颜色（按住 Shift）
- 可选边框粗细

#### 箭头工具
- 拖拽绘制箭头
- 自动计算箭头方向
- 可调节箭头大小

#### 画笔工具
- 自由绘制线条
- 支持不同粗细
- 按住绘制连续线条

#### 文字工具
- 点击放置文字
- 弹出输入框
- 支持多行文字

#### 马赛克工具
- 拖拽选择区域
- 像素化模糊效果
- 保护敏感信息

### 2. 贴图功能

贴图功能可以将截图以悬浮窗的形式置顶显示。

**使用场景：**
- 对照参考图片工作
- 临时记录重要信息
- 跨窗口复制内容

**操作方式：**

| 操作 | 功能 |
|------|------|
| 左键拖拽 | 移动贴图窗口 |
| 滚轮向上 | 放大 (最大 3x) |
| 滚轮向下 | 缩小 (最小 0.5x) |
| 右键 | 关闭贴图 |
| ESC | 关闭贴图 |

**快捷创建贴图：**
1. 按 `Ctrl + ↓` 进入贴图模式
2. 框选区域后自动创建贴图
3. 无需额外操作

### 3. OCR 文字识别

OCR 功能可以识别图片中的文字并自动复制到剪贴板。

**使用步骤：**
1. 按 `Ctrl + →` 进入 OCR 模式
2. 框选包含文字的区域
3. 等待识别完成
4. 文字自动复制到剪贴板

**支持的语言：**
- 中文（简体/繁体）
- 英文
- 数字
- 常用符号

**注意事项：**
- 首次使用需要下载 OCR 模型（约 15MB）
- 文字越清晰，识别率越高
- 支持离线识别，无需网络

**安装 OCR 模型：**
```bash
./scripts/download_models.sh
```

### 4. 历史记录

历史记录功能可以管理和快速访问之前的截图。

**打开历史记录：**
- 按 `Ctrl + ←` 打开历史窗口

**历史窗口功能：**

| 操作 | 功能 |
|------|------|
| 查看 | 显示截图文件名、尺寸、时间 |
| 复制 | 将历史截图复制到剪贴板 |
| 删除 | 删除单个历史截图 |
| 清空 | 清空所有历史记录 |

**存储位置：**
- 历史文件：`~/.local/share/zjshot/history.json`
- 截图文件：`~/.local/share/zjshot/history/`

**自动清理：**
- 最多保存 100 张历史截图
- 超出后自动删除最早的截图

## 快捷键列表

### 全局快捷键

| 快捷键 | 功能 | 模式 |
|--------|------|------|
| `Ctrl + ↑` | 标准截图 | 全局 |
| `Ctrl + ↓` | 快速贴图 | 全局 |
| `Ctrl + →` | OCR 识别 | 全局 |
| `Ctrl + ←` | 历史记录 | 全局 |

### 截图模式快捷键

| 快捷键 | 功能 |
|--------|------|
| `ESC` | 取消并退出 |
| `Ctrl + S` | 保存截图 |
| `Ctrl + C` | 复制到剪贴板 |
| `Enter` | 确认操作 |

### 标注工具快捷键

| 快捷键 | 工具 |
|--------|------|
| `V` | 选择工具 |
| `R` | 矩形工具 |
| `C` | 圆形工具 |
| `A` | 箭头工具 |
| `L` | 直线工具 |
| `B` | 画笔工具 |
| `T` | 文字工具 |
| `M` | 马赛克工具 |

### 编辑快捷键

| 快捷键 | 功能 |
|--------|------|
| `Ctrl + Z` | 撤销 |
| `Ctrl + Y` | 重做 |
| `Ctrl + Shift + Z` | 重做（备选）|
| `Delete` / `Backspace` | 删除选中标注 |
| `↑` / `↓` / `←` / `→` | 微调选中标注位置 |

### 颜色快捷键

| 快捷键 | 颜色 |
|--------|------|
| `1` | 红色 |
| `2` | 绿色 |
| `3` | 蓝色 |
| `4` | 黄色 |
| `5` | 白色 |
| `6` | 黑色 |

## 配置说明

### 配置文件位置

```
~/.config/zjshot/config.json
```

### 配置项详解

#### 保存设置

```json
{
  "save_path": "/home/username/Pictures/zjshot",
  "auto_save": false,
  "save_format": "Png"
}
```

| 配置项 | 说明 | 可选值 |
|--------|------|--------|
| `save_path` | 截图保存路径 | 任意有效路径 |
| `auto_save` | 是否自动保存 | `true` / `false` |
| `save_format` | 保存格式 | `Png` / `Jpeg` / `Webp` |

#### 快捷键配置

```json
{
  "hotkeys": {
    "capture_standard": "Ctrl+Up",
    "capture_pin": "Ctrl+Down",
    "capture_ocr": "Ctrl+Right",
    "capture_history": "Ctrl+Left"
  }
}
```

快捷键格式：`修饰键+按键`

- 修饰键：`Ctrl`, `Alt`, `Shift`, `Cmd` (macOS)
- 按键：`Up`, `Down`, `Left`, `Right`, `A`~`Z`, `F1`~`F12`, `Space`, `Tab` 等

#### 标注配置

```json
{
  "annotation": {
    "default_color": [255, 0, 0, 255],
    "default_stroke_width": 2.0,
    "show_ruler": false
  }
}
```

| 配置项 | 说明 | 范围 |
|--------|------|------|
| `default_color` | 默认标注颜色 | `[R, G, B, A]` (0-255) |
| `default_stroke_width` | 默认线条粗细 | 1.0 - 10.0 |
| `show_ruler` | 显示标尺 | `true` / `false` |

#### OCR 配置

```json
{
  "ocr_enabled": true
}
```

### 配置示例

**完整配置示例：**

```json
{
  "save_path": "/home/username/Pictures/Screenshots",
  "auto_save": true,
  "save_format": "Png",
  "copy_to_clipboard": true,
  "show_notification": true,
  "ocr_enabled": true,
  "hotkeys": {
    "capture_standard": "Ctrl+Shift+1",
    "capture_pin": "Ctrl+Shift+2",
    "capture_ocr": "Ctrl+Shift+3",
    "capture_history": "Ctrl+Shift+4"
  },
  "annotation": {
    "default_color": [0, 120, 215, 255],
    "default_stroke_width": 3.0,
    "show_ruler": true
  }
}
```

## 故障排除

### 常见问题

#### 1. 程序无法启动

**症状：** 运行 `zjshot` 后无任何反应

**排查步骤：**
1. 检查依赖是否安装完整
   ```bash
   # Linux
   ldd $(which zjshot)
   
   # 安装缺少的库
   sudo apt-get install libx11-6 libxcb1 libxcb-randr0
   ```

2. 检查是否有其他程序占用快捷键
   - 尝试修改快捷键配置
   - 检查系统快捷键设置

3. 查看日志输出
   ```bash
   RUST_LOG=debug zjshot
   ```

#### 2. 快捷键不生效

**症状：** 按下快捷键后无反应

**解决方案：**
1. 确认程序正在运行
   ```bash
   ps aux | grep zjshot
   ```

2. 检查快捷键冲突
   - 系统设置 → 键盘快捷键
   - 其他截图工具（如 Flameshot）

3. Wayland 用户
   - 目前对 Wayland 支持有限
   - 建议使用 XWayland 模式运行
   - 或在 X11 会话中运行

#### 3. OCR 识别失败

**症状：** OCR 结果显示"未检测到文字"或错误信息

**解决方案：**
1. 检查模型文件
   ```bash
   ls ~/.local/share/zjshot/models/
   # 应该包含 ch_det_v4.onnx, ch_rec_v4.onnx, ppocr_keys_v1.txt
   ```

2. 重新下载模型
   ```bash
   ./scripts/download_models.sh
   ```

3. 检查截图区域
   - 确保包含清晰的文字
   - 文字不宜过小
   - 避免过度倾斜

#### 4. 截图保存失败

**症状：** 点击保存后无文件生成

**解决方案：**
1. 检查保存路径权限
   ```bash
   ls -la ~/.config/zjshot/
   ```

2. 修改保存路径
   ```json
   {
     "save_path": "/tmp/zjshot"
   }
   ```

3. 手动创建目录
   ```bash
   mkdir -p ~/Pictures/zjshot
   ```

#### 5. 贴图窗口无法移动

**症状：** 贴图窗口位置固定，无法拖拽

**解决方案：**
1. 确保点击的是窗口内容区域
2. 尝试使用窗口管理器的移动功能（Alt + 拖拽）
3. 检查 compositor 设置

#### 6. 程序崩溃或闪退

**排查步骤：**
1. 获取崩溃信息
   ```bash
   RUST_BACKTRACE=1 zjshot
   ```

2. 检查系统资源
   ```bash
   free -h  # 内存
   df -h    # 磁盘空间
   ```

3. 清理配置后重试
   ```bash
   mv ~/.config/zjshot ~/.config/zjshot.bak
   zjshot  # 将创建新配置
   ```

### 性能优化

#### 减少内存占用

1. 限制历史记录数量（修改代码重新编译）
2. 关闭 OCR 功能（如不需要）
3. 定期清理历史记录

#### 提高响应速度

1. 使用发布版本（`cargo build --release`）
2. 关闭不必要的视觉效果
3. 减少同时打开的贴图窗口数量

### 获取帮助

如果以上方法无法解决问题：

1. 查看 [GitHub Issues](https://github.com/yourusername/zjshot/issues)
2. 提交新的 Issue，包含：
   - 操作系统版本
   - ZjShot 版本
   - 重现步骤
   - 错误日志

### 调试模式

启用详细日志输出：

```bash
# 设置日志级别
export RUST_LOG=debug

# 运行程序
zjshot

# 或输出到文件
zjshot 2>&1 | tee zjshot.log
```

日志级别：
- `error`: 仅错误
- `warn`: 警告和错误
- `info`: 一般信息（默认）
- `debug`: 调试信息
- `trace`: 最详细
