# 🤝 Contributing to ZjShot

感谢你对 ZjShot 感兴趣！作为一个追求极致轻量和性能的截图工具，我们非常欢迎任何形式的贡献。

## 📋 目录

- [行为准则](#行为准则)
- [如何贡献](#如何贡献)
  - [报告 Bug](#报告-bug)
  - [提出功能建议](#提出功能建议)
  - [提交代码](#提交代码)
- [开发环境配置](#开发环境配置)
  - [系统依赖](#系统依赖)
  - [构建项目](#构建项目)
  - [运行测试](#运行测试)
- [代码规范](#代码规范)
- [提交规范](#提交规范)
- [架构说明](#架构说明)

## 行为准则

- 尊重所有参与者
- 保持专业和建设性的态度
- 接受不同的观点和建设性批评
- 专注于对社区最有利的事情

## 如何贡献

### 报告 Bug

如果你发现了 Bug，请通过 [GitHub Issues](https://github.com/yourusername/zjshot/issues) 报告，并包含以下信息：

1. **系统信息**: 操作系统版本、桌面环境（GNOME/KDE/i3等）
2. **复现步骤**: 详细描述如何触发该问题
3. **预期行为**: 描述你期望发生什么
4. **实际行为**: 描述实际发生了什么
5. **错误日志**: 如果有错误信息或日志，请一并提供

```markdown
**系统信息:**
- OS: Ubuntu 22.04
- DE: GNOME 42
- ZjShot 版本: v0.1.0

**复现步骤:**
1. 按下 Ctrl+Up 启动截图
2. 选择区域
3. 点击 OCR 按钮

**预期行为:**
正常识别文字

**实际行为:**
程序崩溃/无响应

**错误日志:**
```
thread 'main' panicked at ...
```
```

### 提出功能建议

我们欢迎新的功能建议！请通过 GitHub Issues 提交，并包含：

1. **功能描述**: 清晰描述这个功能是什么
2. **使用场景**: 描述这个功能在什么情况下有用
3. **可能的实现方案**: 如果你有想法，可以简单描述

### 提交代码

1. Fork 本仓库
2. 创建你的功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交你的修改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 创建一个 Pull Request

## 开发环境配置

### 系统依赖

#### Linux (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y \
    libwayland-dev \
    libx11-dev \
    libxkbcommon-dev \
    libayatana-appindicator3-dev \
    libdbus-1-dev \
    libopencv-dev \
    clang \
    pkg-config
```

#### Linux (Fedora)

```bash
sudo dnf install -y \
    wayland-devel \
    libX11-devel \
    libxkbcommon-devel \
    libappindicator-gtk3-devel \
    dbus-devel \
    opencv-devel \
    clang \
    pkgconfig
```

#### Linux (Arch)

```bash
sudo pacman -S \
    wayland \
    libx11 \
    libxkbcommon \
    libappindicator-gtk3 \
    dbus \
    opencv \
    clang \
    pkgconf
```

#### Windows

Windows 开发不需要额外安装系统依赖，直接安装 Rust 即可。

如果需要 OpenCV 支持，可以通过 vcpkg 安装：

```powershell
vcpkg install opencv4
```

### 构建项目

```bash
# 克隆仓库
git clone https://github.com/yourusername/zjshot.git
cd zjshot

# 构建 Debug 版本
cargo build

# 构建 Release 版本
cargo build --release

# 运行
cargo run
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test test_name

# 运行测试并显示输出
cargo test -- --nocapture
```

## 代码规范

### Rust 代码风格

- 使用 `cargo fmt` 格式化代码
- 使用 `cargo clippy` 检查代码质量
- 所有公共 API 必须有文档注释
- 复杂逻辑需要添加行内注释

### 性能要求

- 避免在 `update` 循环中进行昂贵的内存分配
- 使用 `Vec::with_capacity` 预分配内存
- 优先使用迭代器而非循环
- 避免不必要的克隆

### 错误处理

- 使用 `anyhow` 进行错误传播
- 错误信息应该清晰且对用户友好
- 使用 `log` crate 记录日志

### 示例代码

```rust
/// 计算两个数的和
/// 
/// # Examples
/// 
/// ```
/// let result = add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## 提交规范

### Commit Message 格式

我们使用 [Conventional Commits](https://www.conventionalcommits.org/) 规范：

```
<type>(<scope>): <subject>

<body>

<footer>
```

#### Type

- **feat**: 新功能
- **fix**: Bug 修复
- **docs**: 文档更新
- **style**: 代码格式（不影响代码运行的变动）
- **refactor**: 重构（既不是新增功能，也不是修改 bug 的代码变动）
- **perf**: 性能优化
- **test**: 增加测试
- **chore**: 构建过程或辅助工具的变动

#### Scope

可选，用于说明 commit 影响的范围，如：

- `ocr`: OCR 模块
- `capture`: 截图模块
- `annotation`: 标注模块
- `pin`: 贴图模块
- `ui`: UI 模块
- `config`: 配置模块

#### 示例

```
feat(ocr): 添加 OCR 批处理优化

将多个文本区域一次性送入识别模型，
提高 3-5 倍推理速度。

fix(ui): 修复工具栏位置计算错误

docs(readme): 更新安装说明
```

### Pull Request 规范

1. **标题**: 使用清晰的标题描述改动
2. **描述**: 详细描述改动的内容和原因
3. **关联 Issue**: 如果有关联的 Issue，请在描述中引用 (`Fixes #123`)
4. **测试**: 确保所有测试通过
5. **文档**: 更新相关的文档

## 架构说明

### 项目结构

```
zjshot/
├── src/
│   ├── main.rs           # 程序入口
│   ├── lib.rs            # 库入口
│   ├── annotation.rs     # 标注编辑系统
│   ├── capture.rs        # 截图功能
│   ├── clipboard.rs      # 剪贴板操作
│   ├── config.rs         # 配置管理
│   ├── db.rs             # 数据库操作
│   ├── history.rs        # 历史记录
│   ├── layout_restore.rs # 智能排版还原
│   ├── ocr.rs            # OCR 识别
│   ├── pin.rs            # 贴图管理
│   ├── portal.rs         # Wayland Portal 支持
│   ├── scroll_capture.rs # 滚动截图
│   ├── tray.rs           # 系统托盘
│   ├── ui.rs             # UI 渲染
│   └── window_detect.rs  # 智能窗口检测
├── assets/               # 资源文件
│   ├── ch_det_v4.onnx    # OCR 检测模型
│   ├── ch_rec_v4.onnx    # OCR 识别模型
│   └── ppocr_keys_v1.txt # OCR 字典
├── docs/                 # 文档
├── scripts/              # 辅助脚本
├── tests/                # 测试文件
├── Cargo.toml            # 项目配置
├── build.rs              # 构建脚本
└── README.md             # 项目说明
```

### 核心模块

#### OCR 模块 (`ocr.rs`)

- 使用 PaddleOCR 模型进行文字识别
- 支持延迟加载和内存自动释放
- 批处理优化提高推理速度

#### 标注模块 (`annotation.rs`)

- 支持多种标注类型：矩形、圆形、箭头、画笔、文字、马赛克
- 撤销/重做功能
- 控制点调整

#### 贴图模块 (`pin.rs`)

- 多视口悬浮窗口
- 滚轮缩放
- 透明度调节

### 性能优化

- **OCR 延迟加载**: 模型在首次使用时加载
- **内存自动释放**: OCR 引擎空闲超时时建议释放内存
- **批处理推理**: 多个文本区域一次性送入模型
- **智能重绘**: 根据交互状态动态调整重绘频率

## 获取帮助

如果你有任何问题或需要帮助：

1. 查看 [README.md](README.md) 和 [文档](docs/)
2. 搜索 [GitHub Issues](https://github.com/yourusername/zjshot/issues)
3. 创建新的 Issue 提问

---

再次感谢你的贡献！❤️
