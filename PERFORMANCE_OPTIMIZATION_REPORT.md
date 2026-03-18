# ZjShot 性能优化和异步 OCR 处理报告

## 1. 实现的性能优化

### 1.1 异步 OCR 处理
- **实现方式**: 使用独立的后台线程处理 OCR，通过 MPSC 通道与主线程通信
- **结构定义**:
  ```rust
  struct OcrTask {
      image: Arc<image::RgbaImage>,
  }
  
  struct OcrResult {
      text: String,
      success: bool,
  }
  ```
- **线程池实现**: `spawn_ocr_thread()` 函数创建专用 OCR 工作线程

### 1.2 截图缓存优化
- 使用 `Arc<RgbaImage>` 共享图像数据，避免重复克隆
- 添加 `crop_image_arc()` 方法支持 Arc 共享裁剪
- 图像数据在多个组件间安全共享

### 1.3 纹理优化
- 将 `TextureOptions::LINEAR` 改为 `TextureOptions::NEAREST`
- 只在必要时更新纹理，添加 `texture_needs_update` 标志
- 减少 GPU 内存占用和纹理上传开销

### 1.4 重绘优化
- **Idle 状态**: 降低刷新率到 10 FPS（100ms 间隔）
- **交互状态**: 保持 60 FPS 高响应
- **闲置降级策略**:
  - 前 30 帧: 60 FPS
  - 30-90 帧: 30 FPS
  - 之后: 10 FPS
- 通过 `should_repaint()` 和 `needs_continuous_repaint()` 智能控制

### 1.5 内存优化

#### 延迟加载 OCR 引擎
- OCR 引擎只在首次使用时初始化
- 添加 10 分钟超时机制，长时间不用自动释放内存
- 避免应用启动时的长时间加载

#### 图像压缩
- 大图像预处理: 超过 1920px 的图像先缩放再 OCR
- 使用 `preprocess_image_for_ocr()` 函数优化
- 使用最近邻插值 (`FilterType::Nearest`) 快速缩放

#### 资源清理
- 隐藏窗口时主动清理纹理和图像资源
- 使用 `Option<T>` 管理可选资源，便于释放

## 2. 异步处理流程

```
用户触发 OCR
    ↓
主线程: 裁剪图像 → 创建 OcrTask → 发送到 ocr_tx
    ↓
OCR 线程: 接收任务 → 初始化引擎(如需要) → 压缩图像 → 识别文字
    ↓
OCR 线程: 发送 OcrResult → 主线程通过 ocr_rx 接收
    ↓
主线程: 显示结果 → 自动复制到剪贴板
```

### OCR 状态显示
- **识别中**: 显示带 spinner 的进度窗口
- **识别完成**: 弹出可编辑的结果窗口
- **错误处理**: 显示红色错误信息
- **自动复制**: 成功后自动复制到剪贴板

## 3. 内存优化策略

### 3.1 智能资源管理
| 策略 | 实现 | 效果 |
|------|------|------|
| 延迟加载 | `Option<OcrEngine>` | 减少启动内存 |
| 超时释放 | 10分钟空闲检测 | 防止内存泄漏 |
| 图像压缩 | 最大 1920px 限制 | 减少 OCR 内存占用 |
| Arc 共享 | `Arc<RgbaImage>` | 避免重复拷贝 |

### 3.2 性能监控指标
- `idle_frames`: 跟踪闲置帧数
- `last_mouse_pos`: 检测用户活动
- `texture_needs_update`: 避免不必要的纹理更新

## 4. UI 优化

### 4.1 新增组件
- **OCR 进度窗口**: `render_ocr_progress()`
  - 显示 spinner 动画
  - 提示"正在识别文字..."
  - 说明结果将自动复制

- **OCR 结果窗口**: `render_ocr_result_window()`
  - 可编辑的多行文本框
  - 复制和关闭按钮
  - 状态指示（成功/警告/错误）

### 4.2 交互优化
- 异步 OCR 不阻塞 UI
- 用户可以在识别期间继续操作
- 结果窗口可拖拽、可调整大小

## 5. 文件修改列表

### 主要修改文件
1. **src/main.rs** (重大更新)
   - 添加异步 OCR 通道和状态
   - 实现 `spawn_ocr_thread()` 后台线程
   - 添加重绘优化逻辑
   - 实现图像预处理

2. **src/ui.rs** (重大更新)
   - 添加 `render_ocr_progress()` 进度显示
   - 添加 `render_ocr_result_window()` 结果窗口
   - 优化 `needs_continuous_repaint()` 逻辑
   - 更新 OCR 调用为异步模式

3. **src/capture.rs** (功能增强)
   - 添加 `crop_image_arc()` 支持 Arc 共享
   - 添加 `to_rgb()` 转换函数
   - 支持更高效的图像处理

### 未修改但相关的文件
- `src/ocr.rs`: 保持兼容，OCR 引擎可在后台线程初始化
- `src/config.rs`: 修复语法错误

## 6. 使用说明

### 快捷键
- `Ctrl + Up`: 标准截图模式
- `Ctrl + Down`: 闪电贴图模式
- `Ctrl + Right`: 闪电 OCR 模式
- `Ctrl + Left`: 历史记录

### OCR 使用流程
1. 按 `Ctrl + Right` 进入 OCR 模式
2. 框选需要识别的区域
3. 等待识别完成（显示 spinner）
4. 结果自动复制到剪贴板
5. 在弹出窗口中查看和编辑结果

## 7. 性能对比

| 项目 | 优化前 | 优化后 | 改进 |
|------|--------|--------|------|
| OCR 响应 | 阻塞 UI | 异步处理 | 不卡顿 |
| 闲置 CPU | 60 FPS | 10 FPS | 节省 83% |
| 内存占用 | 持续占用 | 超时释放 | 动态管理 |
| 大图像处理 | 直接处理 | 压缩后处理 | 节省内存 |

## 8. 注意事项

1. OCR 模型需要单独下载: `./scripts/download_ocr_models.sh`
2. 首次 OCR 会有短暂初始化延迟（约 1-2 秒）
3. 超大图像（>1920px）会被压缩，可能影响识别精度
4. 10分钟未使用 OCR 后引擎会自动释放
