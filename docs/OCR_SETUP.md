# OCR 设置指南

ZjShot 使用 PaddleOCR 的 PP-OCRv4 模型进行离线文字识别。这些模型需要在编译前下载并放置在 `assets/` 目录中。

## 快速开始

### 方法 1: 使用自动下载脚本（推荐）

```bash
cd /path/to/zjshot
./scripts/download_models.sh
```

### 方法 2: 手动下载

1. **下载 PP-OCRv4 检测模型** (~4.2MB):
   ```bash
   wget https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar
   tar -xf ch_PP-OCRv4_det_infer.tar
   ```

2. **下载 PP-OCRv4 识别模型** (~11MB):
   ```bash
   wget https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar
   tar -xf ch_PP-OCRv4_rec_infer.tar
   ```

3. **转换为 ONNX 格式**:
   ```bash
   pip install paddle2onnx
   
   # 转换检测模型
   paddle2onnx --model_dir ./ch_PP-OCRv4_det_infer \
               --model_filename inference.pdmodel \
               --params_filename inference.pdiparams \
               --save_file ./assets/ch_det_v4.onnx \
               --opset_version 11
   
   # 转换识别模型
   paddle2onnx --model_dir ./ch_PP-OCRv4_rec_infer \
               --model_filename inference.pdmodel \
               --params_filename inference.pdiparams \
               --save_file ./assets/ch_rec_v4.onnx \
               --opset_version 11
   ```

4. **下载字典文件** (~15KB):
   ```bash
   wget https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/ppocr_keys_v1.txt \
        -O ./assets/ppocr_keys_v1.txt
   ```

## 文件结构

下载完成后，`assets/` 目录应该包含以下文件:

```
assets/
├── ch_det_v4.onnx      # 检测模型 (~4.2MB)
├── ch_rec_v4.onnx      # 识别模型 (~11MB)
├── ppocr_keys_v1.txt   # 中文字典 (~15KB)
└── icon.png            # 应用图标
```

## 验证模型

运行以下命令验证模型文件:

```bash
# 检查文件大小
ls -lh assets/

# 预期输出:
# ch_det_v4.onnx    4.2M
# ch_rec_v4.onnx   11.0M
# ppocr_keys_v1.txt  15K
```

## 模型嵌入机制

ZjShot 使用 Rust 的 `include_bytes!` 宏将模型文件嵌入到二进制中:

```rust
// src/ocr.rs
const DET_MODEL_BYTES: &[u8] = include_bytes!("../assets/ch_det_v4.onnx");
const REC_MODEL_BYTES: &[u8] = include_bytes!("../assets/ch_rec_v4.onnx");
const DICTIONARY_STR: &str = include_str!("../assets/ppocr_keys_v1.txt");
```

**优点**:
- **单文件分发**: 无需额外携带模型文件
- **零配置**: 程序启动时自动从内存加载模型
- **安全性**: 用户无法轻易修改模型文件

**缺点**:
- 二进制文件较大 (~15MB 额外体积)
- 首次编译时间较长

## 延迟加载机制

ZjShot 实现了智能的延迟加载机制:

1. **首次使用加载**: 模型在首次调用 OCR 时才加载到内存
2. **内存自动释放**: 10 分钟未使用自动建议释放
3. **单例模式**: 全局共享一个引擎实例

```rust
// 获取引擎实例（模型未加载）
let engine = OcrEngine::get_instance();

// 首次使用时自动加载
let regions = engine.run_full_ocr(&image)?;
```

## 故障排除

### 1. 模型加载失败

**错误信息**: `Detection model loading failed`

**解决方案**:
- 检查模型文件是否存在且大小正确
- 重新运行下载脚本

### 2. OCR 识别结果为空

**可能原因**:
- 图像中确实没有文字
- 文字太小或太模糊
- 模型文件损坏

**解决方案**:
- 尝试更清晰的截图
- 重新下载模型文件

### 3. 内存占用过高

ZjShot 实现了内存优化:
- 延迟加载减少启动内存
- 批量识别提高效率
- 空闲时建议释放内存

## 性能参考

在典型配置下 (CPU: Intel i5-10400):

| 操作 | 时间 |
|-----|-----|
| 检测模型加载 | ~200ms |
| 识别模型加载 | ~500ms |
| 单张图片 OCR | ~150-300ms |
| 20 行文字批处理 | ~150ms |

## 相关链接

- [PaddleOCR 官方仓库](https://github.com/PaddlePaddle/PaddleOCR)
- [Paddle2ONNX 工具](https://github.com/PaddlePaddle/Paddle2ONNX)
- [ONNX Runtime](https://onnxruntime.ai/)
