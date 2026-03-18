# ZjShot 测试套件文档

本文档介绍 ZjShot 项目的完整测试验证套件。

## 测试套件概览

| 测试类型 | 文件/目录 | 用途 |
|---------|----------|------|
| 功能测试 | `tests/feature_tests.rs` | 测试完整功能流程 |
| 性能测试 | `benches/benchmarks.rs` | 基准性能测试 |
| 冒烟测试 | `scripts/smoke_test.sh` | CI/CD 快速验证 |
| 回归测试 | `tests/regression_tests.rs` | 防止功能退化 |
| 负载测试 | `tests/load_test.rs` | 长时间稳定性测试 |
| 手动测试 | `tests/MANUAL_TEST.md` | 人工验证清单 |
| 集成测试 | `tests/integration_test.rs` | 组件间集成测试 |
| 单元测试 | 各模块 `#[cfg(test)]` | 模块级单元测试 |

---

## 如何运行测试

### 1. 运行所有测试

```bash
cargo test
```

### 2. 运行特定测试

```bash
# 单元测试
cargo test --lib

# 功能测试
cargo test --test feature_tests

# 回归测试
cargo test --test regression_tests

# 集成测试
cargo test --test integration_test

# 负载测试（需要较长时间）
cargo test --test load_test -- --ignored --nocapture
```

### 3. 运行性能测试

```bash
# 安装 Criterion（如未安装）
cargo install cargo-criterion

# 运行基准测试
cargo bench

# 查看报告
cargo bench -- --noplot
```

### 4. 运行冒烟测试

```bash
# 确保脚本可执行
chmod +x scripts/smoke_test.sh

# 运行冒烟测试
./scripts/smoke_test.sh
```

### 5. 生成测试覆盖率报告

```bash
# 安装 cargo-tarpaulin
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Xml

# 或生成 HTML 报告
cargo tarpaulin --out Html
```

---

## 测试详细说明

### 功能测试 (`tests/feature_tests.rs`)

测试完整的功能流程：

- `test_full_screenshot_workflow` - 完整截图流程（捕获、裁剪、保存）
- `test_ocr_workflow` - OCR 文字识别流程
- `test_pin_workflow` - 贴图功能流程
- `test_annotation_workflow` - 标注功能流程
- `test_annotation_tools` - 各种标注工具测试
- `test_history_workflow` - 历史记录功能
- `test_config_workflow` - 配置加载/保存
- `test_clipboard_workflow` - 剪贴板操作
- `test_image_crop_edge_cases` - 裁剪边界条件
- `test_multi_format_save` - 多格式图像保存
- `test_batch_image_processing` - 批量图像处理性能
- `test_large_image_handling` - 大图像处理

### 性能测试 (`benches/benchmarks.rs`)

使用 Criterion 框架的基准测试：

- `benchmark_screenshot_capture` - 截图捕获性能
- `benchmark_image_crop` - 图像裁剪性能
- `benchmark_ocr_processing` - OCR 处理性能
- `benchmark_annotation_system` - 标注系统性能
- `benchmark_image_format_conversion` - 格式转换性能
- `benchmark_config_serialization` - 配置序列化性能
- `benchmark_history_operations` - 历史记录操作性能
- `benchmark_pixel_processing` - 像素处理性能
- `benchmark_memory_allocation` - 内存分配性能

### 冒烟测试 (`scripts/smoke_test.sh`)

快速验证基本功能的 Shell 脚本：

1. 检查 Rust 环境
2. 检查项目结构
3. 代码格式检查 (`cargo fmt`)
4. Clippy 静态分析
5. Debug 编译检查
6. Release 编译检查
7. 单元测试
8. 集成测试
9. 功能测试
10. 文档构建
11. 覆盖率工具检查
12. Release 构建
13. 二进制文件检查
14. 依赖安全审计
15. 测试数据检查

### 回归测试 (`tests/regression_tests.rs`)

确保新代码不破坏旧功能：

**截图功能回归：**
- 截图裁剪各种边界条件
- 图像保存和加载
- 不同格式支持

**标注功能回归：**
- 各种标注工具创建
- 撤销/重做功能
- 清空功能

**OCR 功能回归：**
- 引擎初始化
- 字典解析
- 简单文字检测

**配置功能回归：**
- 默认配置
- 序列化/反序列化

**历史记录回归：**
- 历史项创建
- 时间格式化

**贴图功能回归：**
- 贴图管理器创建
- 基本操作

**边界条件回归：**
- 极小图像处理
- 空标注操作
- 负坐标处理

### 负载测试 (`tests/load_test.rs`)

长时间运行和高强度使用场景：

- `test_continuous_screenshot_stability` - 连续 100 次截图稳定性
- `test_memory_usage_over_time` - 内存使用监控
- `test_annotation_system_under_load` - 标注系统高负载
- `test_ocr_concurrent_processing` - OCR 并发处理
- `test_config_file_stress` - 配置文件压力测试
- `test_history_manager_performance` - 历史记录管理器性能
- `test_comprehensive_stress` - 综合压力测试

**注意：** 这些测试默认被忽略，需要显式运行：
```bash
cargo test --test load_test -- --ignored --nocapture
```

### 手动测试 (`tests/MANUAL_TEST.md`)

需要人工验证的测试项：

1. 截图功能测试
2. 标注功能测试
3. OCR 功能测试
4. 贴图功能测试
5. 历史记录功能测试
6. 配置功能测试
7. 托盘功能测试
8. 性能测试
9. 兼容性测试
10. 异常处理测试

---

## 测试覆盖率

### 当前覆盖模块

| 模块 | 单元测试 | 集成测试 | 功能测试 | 回归测试 |
|------|---------|---------|---------|---------|
| capture | ✓ | ✓ | ✓ | ✓ |
| annotation | ✓ | ✓ | ✓ | ✓ |
| ocr | ✓ | ✓ | ✓ | ✓ |
| pin | ✓ | - | ✓ | ✓ |
| config | ✓ | ✓ | ✓ | ✓ |
| history | ✓ | ✓ | ✓ | ✓ |
| clipboard | - | - | ✓ | - |

### 覆盖率目标

- **单元测试覆盖率：** > 60%
- **集成测试覆盖率：** > 40%
- **关键功能覆盖率：** > 80%

---

## CI/CD 集成

测试在 GitHub Actions 工作流中自动运行：

```yaml
# .github/workflows/ci.yml
- name: Run tests
  run: cargo test

- name: Run smoke tests
  run: ./scripts/smoke_test.sh

- name: Generate coverage
  run: cargo tarpaulin --out Xml
```

---

## 添加新测试

### 添加单元测试

在源文件的 `#[cfg(test)]` 模块中添加：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_feature() {
        // 测试代码
    }
}
```

### 添加功能测试

在 `tests/feature_tests.rs` 中添加：

```rust
#[test]
fn test_new_feature_workflow() {
    // 测试完整流程
}
```

### 添加回归测试

在 `tests/regression_tests.rs` 中添加：

```rust
#[test]
fn regression_test_existing_feature() {
    // 确保现有功能正常工作
}
```

### 添加性能测试

在 `benches/benchmarks.rs` 中添加：

```rust
fn benchmark_new_feature(c: &mut Criterion) {
    c.bench_function("new_feature", |b| {
        b.iter(|| {
            // 被测试的代码
        });
    });
}
```

---

## 故障排除

### 测试失败常见问题

1. **缺少显示服务器**
   - 部分测试需要图形环境
   - 在 CI 环境中可能需要虚拟显示

2. **权限问题**
   - 确保有写入临时目录的权限
   - 截图功能可能需要特殊权限

3. **内存不足**
   - 负载测试可能需要大量内存
   - 在资源受限的环境中跳过负载测试

### 调试测试

```bash
# 显示测试输出
cargo test -- --nocapture

# 运行单个测试
cargo test test_name -- --nocapture

# 使用调试模式运行
cargo test --features debug
```

---

## 更新日志

| 日期 | 版本 | 变更 |
|------|------|------|
| 2024 | 0.1.0 | 初始测试套件创建 |
