# ZjShot 构建指南

本文档介绍如何构建和安装 ZjShot。

## 快速开始

```bash
# 1. 构建发布版本
./build.sh

# 2. 安装到系统
sudo ./scripts/install.sh
```

## 构建脚本

### build.sh - 主构建脚本

增强的开发构建脚本，支持多种构建模式。

```bash
# 用法
./build.sh [OPTIONS]

# 选项
-h, --help      显示帮助信息
-d, --debug     构建调试版本（快速编译）
-r, --release   构建发布版本（优化）【默认】
-m, --min-size  构建最小体积版本（极致优化）
-c, --clean     清理后构建
-s, --skip-deps 跳过依赖检查
-v, --verbose   详细输出

# 示例
./build.sh -d              # 调试构建
./build.sh -m -c           # 清理后构建最小体积版本
./build.sh -r -v           # 详细输出的发布构建
```

### scripts/build-release.sh - 发布构建脚本

专门用于构建优化的发布版本，包含 UPX 压缩支持。

```bash
# 用法
./scripts/build-release.sh

# 功能
- 检查必需的模型文件
- 清理并构建最小体积版本
- 自动 UPX 压缩（如果可用）
- 显示构建统计和校验和
```

### scripts/build-release.bat - Windows 发布脚本

Windows 平台的发布构建脚本。

```batch
# 用法
.\scripts\build-release.bat
```

### scripts/install.sh - 安装脚本

安装 ZjShot 到系统。

```bash
# 用法
sudo ./scripts/install.sh [OPTIONS]

# 选项
-h, --help          显示帮助信息
-p, --prefix PATH   指定安装前缀（默认: /usr/local）
-b, --binary PATH   指定二进制文件路径
--no-desktop        不创建桌面入口
--uninstall         卸载 ZjShot

# 示例
sudo ./scripts/install.sh              # 默认安装
sudo ./scripts/install.sh -p /opt      # 安装到 /opt
sudo ./scripts/install.sh --uninstall  # 卸载
```

## 构建配置

### Cargo.toml Profile 配置

#### release（默认发布配置）
```toml
[profile.release]
opt-level = "z"      # 优化体积（s=速度, z=体积）
lto = true           # 链接时优化
codegen-units = 1    # 减少编译单元
panic = "abort"      # 移除栈回溯
strip = true         # 剥离符号表
debug = false        # 禁用调试信息
incremental = false  # 禁用增量编译
```

#### min-size（最小体积配置）
```toml
[profile.min-size]
inherits = "release"
opt-level = "z"
lto = "fat"          # 全程序链接时优化
panic = "abort"
strip = true
codegen-units = 1
```

### build.rs 功能

构建脚本自动处理：

1. **平台特化处理**
   - Windows: 隐藏控制台窗口 (`/SUBSYSTEM:WINDOWS`)
   - Linux: 检查 X11/XCB 库依赖
   - macOS: 链接 CoreGraphics 框架

2. **依赖检查**
   - 使用 `pkg-config` 检查系统库
   - 自动添加链接参数

3. **资源变更检测**
   - 监控模型文件变更
   - 自动触发重新编译

4. **构建信息注入**
   - 构建时间 (`BUILD_TIME`)
   - Git 提交哈希 (`GIT_HASH`)

## 优化说明

### 体积优化

| 配置项 | 效果 |
|--------|------|
| `opt-level = "z"` | 极致优化体积而非速度 |
| `lto = true` | 链接时优化，消除死代码 |
| `codegen-units = 1` | 全程序优化，进一步减积 |
| `panic = "abort"` | 移除栈回溯支持 |
| `strip = true` | 剥离调试符号 |

### UPX 压缩

如果系统安装了 UPX，发布脚本会自动使用它压缩二进制文件：

```bash
# Debian/Ubuntu
sudo apt-get install upx

# Fedora
sudo dnf install upx

# Arch
sudo pacman -S upx
```

UPX 通常可以减少 30-50% 的文件大小。

## 依赖要求

### 编译依赖

- Rust 1.70+ (`https://rustup.rs/`)
- pkg-config
- C 编译器 (gcc/clang)

### Linux 系统依赖

```bash
# Debian/Ubuntu
sudo apt-get install libx11-dev libxcb-randr0-dev libxcb-shm0-dev \
    libxcb-xfixes0-dev libxcb-shape0-dev libopencv-dev libasound2-dev

# Fedora
sudo dnf install libX11-devel libxcb-devel opencv-devel alsa-lib-devel

# Arch
sudo pacman -S libx11 libxcb libxrandr opencv alsa-lib
```

### 可选依赖

- UPX: 二进制压缩
- tokei: 代码统计

## 故障排除

### 构建失败

1. **检查 Rust 版本**
   ```bash
   rustc --version  # 需要 1.70+
   ```

2. **检查系统依赖**
   ```bash
   ./build.sh  # 会自动检查
   ```

3. **清理后重试**
   ```bash
   ./build.sh -c
   ```

### 运行时缺少库

```bash
# 检查依赖
ldd $(which zjshot)

# Linux: 安装缺少的库
sudo apt-get install libx11-6 libxcb1 libxcb-randr0 libopencv-core406
```

### OCR 功能不工作

确保模型文件已正确安装：

```bash
# 检查模型文件
ls ~/.local/share/zjshot/models/

# 重新安装模型
./scripts/download_models.sh
```

## 跨平台构建

### 从 Linux 构建 Windows 版本

```bash
# 安装 mingw 工具链
rustup target add x86_64-pc-windows-gnu

# 构建
cargo build --target x86_64-pc-windows-gnu --release
```

### 从 macOS 构建

```bash
# 安装 Xcode 命令行工具
xcode-select --install

# 构建
./build.sh
```
