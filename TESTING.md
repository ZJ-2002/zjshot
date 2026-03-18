# 测试和 CI/CD 文档

本文档介绍 zjshot 项目的测试策略和 CI/CD 配置。

## 目录

- [测试](#测试)
  - [单元测试](#单元测试)
  - [集成测试](#集成测试)
  - [运行测试](#运行测试)
- [CI/CD](#cicd)
  - [GitHub Actions 工作流](#github-actions-工作流)
  - [发布流程](#发布流程)
- [代码质量](#代码质量)

## 测试

### 单元测试

单元测试位于各个源文件的 `#[cfg(test)]` 模块中：

| 模块 | 测试文件 | 测试内容 |
|------|---------|---------|
| capture | `src/capture.rs` | 截图功能、图像裁剪、格式转换 |
| annotation | `src/annotation.rs` | 标注创建、撤销/重做、样式设置 |
| config | `src/config.rs` | 配置加载/保存、序列化、默认值 |
| ocr | `src/ocr.rs` | OCR 引擎、字典解析、文字检测 |
| history | `src/history.rs` | 历史记录管理 |
| pin | `src/pin.rs` | 贴图功能 |

### 集成测试

集成测试位于 `tests/` 目录：

- `tests/integration_test.rs` - 图像处理、工作流程测试
- `tests/test_data_generator.rs` - 测试数据生成工具

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行单元测试
cargo test --lib

# 运行集成测试
cargo test --test integration_test

# 运行特定模块的测试
cargo test capture::tests

# 运行测试并显示输出
cargo test -- --nocapture

# 生成测试覆盖率报告（需要 cargo-tarpaulin）
cargo tarpaulin --out Xml
```

## CI/CD

### GitHub Actions 工作流

#### CI 工作流 (`.github/workflows/ci.yml`)

在每次 push 和 pull_request 时触发：

1. **代码质量检查 (lint)**
   - 格式化检查 (`cargo fmt`)
   - Clippy 检查 (`cargo clippy`)

2. **多平台测试 (test)**
   - Ubuntu、Windows、macOS
   - 编译检查
   - 单元测试
   - 集成测试
   - 文档测试

3. **代码覆盖率 (coverage)**
   - 使用 cargo-tarpaulin 生成覆盖率报告
   - 上传到 Codecov

4. **安全审计 (security)**
   - 使用 cargo-audit 检查依赖漏洞

#### 发布工作流 (`.github/workflows/release.yml`)

在推送版本标签（如 `v1.0.0`）时触发：

1. **多平台构建**
   - Linux x86_64 / aarch64
   - Windows x86_64
   - macOS x86_64 / aarch64 (Apple Silicon)

2. **自动生成 Release**
   - 生成 changelog
   - 上传构建产物
   - 创建 GitHub Release

### 代码质量配置

#### Rustfmt (`.rustfmt.toml`)

代码格式化配置：
- 最大行宽：100
- 缩进：4 空格
- 自动排序 imports

```bash
# 检查格式化
cargo fmt -- --check

# 自动格式化
cargo fmt
```

#### Clippy (`clippy.toml`)

静态分析配置：
- 启用所有默认 lint
- 拒绝可疑代码模式
- 认知复杂度阈值：30

```bash
# 运行 clippy
cargo clippy -- -D warnings

# 自动修复部分问题
cargo fix
```

## 发布流程

1. **创建版本标签**
   ```bash
   git tag -a v1.0.0 -m "Release version 1.0.0"
   git push origin v1.0.0
   ```

2. **GitHub Actions 自动执行**
   - 多平台构建
   - 生成 Release
   - 上传产物

3. **下载构建产物**
   - Linux: `zjshot-linux-x86_64.tar.gz`
   - Windows: `zjshot-windows-x86_64.zip`
   - macOS: `zjshot-macos-x86_64.tar.gz`

## 测试数据

测试数据位于 `tests/data/` 目录：

```bash
# 生成测试图像
cargo test test_generate_test_images -- --ignored --nocapture
```

## 依赖更新

项目配置了 Dependabot 自动检查依赖更新：
- Cargo 依赖：每周一检查
- GitHub Actions：每周一检查
