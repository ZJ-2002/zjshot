# Changelog

所有重要的变更都将记录在此文件中。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
并且本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [Unreleased]

### Added
- 滚动截图功能框架
- 视频录制功能框架（需要 FFmpeg）

### Changed
- 优化 OCR 识别性能

## [0.1.0] - 2024-03-17

### Added

#### 核心功能
- **基础截图功能**: 使用 `xcap` 库实现跨平台截图
  - 全屏截图
  - 多显示器支持
  - 窗口截图（API 支持）
- **全局快捷键**: 使用 `global-hotkey` 实现系统级快捷键
  - `Ctrl + ↑`: 标准截图
  - `Ctrl + ↓`: 快速贴图
  - `Ctrl + →`: OCR 识别
  - `Ctrl + ←`: 历史记录

#### 贴图功能
- 无边框置顶悬浮窗
- 鼠标拖拽移动
- 滚轮缩放（0.5x - 3.0x）
- 右键或 ESC 关闭
- 多贴图同时显示

#### 标注编辑
- 8 种标注工具：
  - 矩形框选
  - 圆形标注
  - 箭头指示
  - 直线绘制
  - 画笔涂鸦
  - 文字标注
  - 马赛克模糊
  - 选择工具
- 撤销/重做功能（Ctrl+Z/Y）
- 多种颜色选择
- 线条粗细调节
- 标注拖动调整

#### OCR 文字识别
- 基于 PaddleOCR 模型
- 离线识别，无需网络
- 支持中英文识别
- 自动复制到剪贴板
- 识别结果窗口显示
- 后台线程处理，不阻塞 UI

#### 历史记录
- 自动保存截图历史
- JSON 格式存储元数据
- 最多保存 100 条记录
- 支持复制、删除操作
- 缩略图支持（预留）

#### 剪贴板操作
- 复制截图到剪贴板
- 复制 OCR 文字结果
- 跨平台支持（Linux/Windows）

#### 配置系统
- JSON 配置文件
- 自定义保存路径
- 快捷键自定义
- 标注样式设置
- 自动保存选项

#### 性能优化
- 发布版本体积优化（约 5MB）
- 智能重绘策略
- OCR 引擎懒加载
- 内存使用优化
- 闲置时降低刷新率

#### 开发工具
- 完整的构建脚本
- 安装脚本
- 单元测试覆盖
- 集成测试框架
- 性能测试数据生成

### Technical Details

#### 依赖升级
- egui/eframe 0.27
- global-hotkey 0.5
- xcap 0.0.14
- ort 2.0.0-rc.9 (ONNX Runtime)

#### 架构设计
- 模块化设计，职责分离
- 状态机管理截图流程
- 异步 OCR 处理
- 资源自动清理

#### 文档
- README 使用说明
- 快速启动指南
- OCR 设置指南
- 构建文档
- API 文档注释

### Known Issues
- Wayland 支持有限（建议使用 XWayland）
- OCR 模型需要手动下载
- 滚动截图功能尚未完成
- 视频录制功能暂未启用

---

## 版本历史对比

| 版本 | 发布日期 | 主要特性 |
|------|----------|----------|
| 0.1.0 | 2024-03-17 | 初始版本，基础截图、贴图、OCR、标注 |

---

## 升级指南

### 从源码升级

```bash
# 拉取最新代码
git pull origin main

# 重新构建
./build.sh -r

# 重新安装
sudo cp target/release/zjshot /usr/local/bin/
```

### 配置迁移

配置文件位于 `~/.config/zjshot/config.json`，
升级时通常会自动兼容，如有问题可删除后重新生成：

```bash
# 备份旧配置
mv ~/.config/zjshot/config.json ~/.config/zjshot/config.json.bak

# 运行程序生成新配置
zjshot
```

---

## 贡献者

感谢所有为 ZjShot 做出贡献的开发者！

- [zjshot](https://github.com/yourusername) - 主要开发者

---

## 相关链接

- [GitHub 仓库](https://github.com/yourusername/zjshot)
- [问题反馈](https://github.com/yourusername/zjshot/issues)
- [发布页面](https://github.com/yourusername/zjshot/releases)
