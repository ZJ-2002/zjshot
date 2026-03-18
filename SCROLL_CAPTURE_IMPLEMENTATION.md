# ZjShot 滚动截图（长截图）功能实现报告

## 实现概述

成功实现了 zjshot 的滚动截图（长截图）功能，支持自动滚动捕获和图像智能拼接。

## 实现的功能

### 1. 滚动截图控制器 (`src/scroll_capture.rs`)

- **ScrollCaptureController**: 主控制器，管理整个滚动截图流程
- **ScrollCaptureSession**: 会话管理，保存捕获状态和帧数据
- **ScrollMode**: 支持两种模式
  - `Auto`: 自动滚动模式
  - `Manual`: 手动滚动模式（预留）
- **ScrollCaptureState**: 状态机管理
  - `Idle`: 空闲
  - `Recording`: 录制中
  - `Stitching`: 拼接中
  - `Finished`: 完成
  - `Error`: 错误

### 2. 图像拼接算法

实现了基于**模板匹配**的智能图像拼接：

```rust
/// 模板匹配找重叠区域
fn find_overlap_region_template_match(frame1: &RgbaImage, frame2: &RgbaImage) -> Option<u32>
```

**算法原理：**
1. 从 frame1 底部提取模板（默认 30% 区域）
2. 在 frame2 顶部搜索区域滑动匹配
3. 使用 MSE（均方误差）计算相似度
4. 返回最佳匹配位置的重叠高度

**优化措施：**
- 降采样处理：对于宽图像（>800px），先降采样再进行匹配
- 渐变融合：在重叠区域使用 20px 的渐变融合，避免拼接痕迹
- 相似度检测：检测连续帧相似度，自动停止滚动

**配置参数：**
- `SIMILARITY_THRESHOLD`: 0.95（相似度阈值，检测滚动到底）
- `TEMPLATE_MATCH_THRESHOLD`: 0.85（模板匹配阈值）
- `OVERLAP_SEARCH_RATIO`: 0.3（重叠区域搜索比例）
- `MIN_OVERLAP`: 50px（最小重叠像素）
- `MAX_OVERLAP`: 500px（最大重叠像素）

### 3. 自动滚动控制

```rust
/// 使用 enigo 模拟鼠标滚轮
pub fn simulate_mouse_scroll(amount: i32)
```

- 使用 enigo 0.2 库跨平台模拟鼠标滚轮
- 支持 Linux、Windows、macOS
- 可配置滚动量（默认 300 像素）
- 可配置滚动间隔（默认 800ms）

### 4. UI 集成 (`src/ui.rs`)

**工具栏按钮：**
```rust
if ui.button("📜 长截图").clicked() {
    self.start_scroll_capture(rect);
}
```

**进度指示窗口：**
- 显示当前捕获帧数
- 显示拼接后图像高度
- 显示当前状态（捕获中/拼接中/完成）
- 提示 ESC 停止捕获

### 5. 停止控制

**手动停止：**
- 按 ESC 键停止捕获并保存结果

**自动停止：**
- 检测画面不再变化（相似度 > 95%）
- 达到最大滚动次数（默认 100 次）
- 滚动失败（如到达页面底部）

## 使用流程

1. **启动长截图**：
   - 框选截图区域
   - 点击工具栏「📜 长截图」按钮

2. **自动捕获**：
   - 自动捕获第一帧
   - 模拟鼠标滚轮滚动
   - 捕获下一帧
   - 重复直到满足停止条件

3. **图像拼接**：
   - 使用模板匹配找重叠区域
   - 渐变融合拼接图像
   - 自动保存到配置目录

4. **手动控制**：
   - 随时按 ESC 停止捕获
   - 进度窗口显示捕获状态

## 文件修改

### 新增/修改的文件

1. `src/scroll_capture.rs` - 滚动截图核心实现（完全重写）
2. `src/main.rs` - 集成滚动截图控制器
3. `src/ui.rs` - 添加长截图按钮和进度窗口
4. `src/lib.rs` - 导出滚动截图类型
5. `src/tray.rs` - 修复条件编译问题

## 技术亮点

1. **智能拼接算法**：模板匹配 + 降采样优化，兼顾精度和性能
2. **自动结束检测**：画面相似度检测，无需手动停止
3. **渐变融合**：重叠区域平滑过渡，无明显拼接痕迹
4. **跨平台支持**：使用 enigo 库支持 Linux/Windows/macOS
5. **模块化设计**：控制器与会话分离，易于扩展手动模式

## 后续优化建议

1. 添加手动滚动模式（用户每滚动一次手动捕获一帧）
2. 支持水平滚动截图
3. 添加滚动速度配置
4. 支持导出为 PDF（多页）
5. 添加预览功能（拼接前预览效果）

## 编译说明

```bash
# 正常编译
cargo build --release

# 启用托盘功能（需要 GTK3）
cargo build --release --features tray
```

注意：enigo 库在某些 Linux 发行版可能需要额外的系统库支持。
