# 测试数据

此目录包含用于测试的示例数据。

## 文件说明

### 图像文件

- `test_screenshot_100x100.png` - 100x100 像素的测试图像
- `test_screenshot_800x600.png` - 800x600 像素的测试图像
- `test_text.png` - 用于 OCR 测试的文字图像

### 生成测试图像

可以使用以下命令生成测试图像：

```bash
cargo test test_generate_test_images -- --ignored
```

## 测试数据规范

1. **截图测试图像**: 纯色或简单图案的图像，用于测试截图和裁剪功能
2. **OCR 测试图像**: 包含文字的图像，用于测试 OCR 功能
3. **颜色测试图像**: 用于测试颜色处理功能
