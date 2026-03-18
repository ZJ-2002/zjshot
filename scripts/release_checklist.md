# ZjShot 发布检查清单

## 📋 版本准备

### 代码检查
- [ ] 所有功能测试通过
- [ ] 代码审查完成
- [ ] 文档已更新
- [ ] CHANGELOG.md 已更新
- [ ] 版本号已更新 (Cargo.toml)
- [ ] README.md 中的版本号已更新

### 依赖检查
- [ ] `cargo audit` 无安全警告
- [ ] 所有依赖项都是最新的稳定版本
- [ ] `Cargo.lock` 已提交

## 🔨 构建

### 测试
- [ ] `cargo test` 全部通过
- [ ] `cargo clippy` 无警告
- [ ] `cargo fmt` 已运行
- [ ] 手动测试所有主要功能

### 多平台构建
- [ ] Linux x86_64
- [ ] Linux aarch64 (可选)
- [ ] macOS x86_64 (Intel)
- [ ] macOS ARM64 (Apple Silicon)
- [ ] Windows x86_64

### 包构建
- [ ] Debian/Ubuntu .deb 包
- [ ] Arch Linux PKGBUILD
- [ ] Windows NSIS 安装程序
- [ ] Docker 镜像

## 📝 发布

### GitHub Release
- [ ] 创建 git tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
- [ ] 推送 tag: `git push origin vX.Y.Z`
- [ ] 创建 GitHub Release
- [ ] 上传所有二进制文件
- [ ] 上传 .deb 包
- [ ] 上传 Windows 安装程序
- [ ] 发布说明完整

### 包管理器
- [ ] AUR 包已更新
- [ ] crates.io 已发布 (如果适用)
- [ ] Homebrew formula 已更新 (macOS)
- [ ] Scoop 包已更新 (Windows)
- [ ] Chocolatey 包已更新 (Windows)

## 🚀 发布后

### 验证
- [ ] 所有下载链接有效
- [ ] 校验和正确
- [ ] 安装包可以正常安装
- [ ] 程序可以正常运行

### 通知
- [ ] 发布到社交媒体
- [ ] 更新项目网站
- [ ] 通知用户邮件列表
- [ ] 更新 Discord/Slack 频道

### 文档
- [ ] 更新安装文档
- [ ] 更新 API 文档 (如果适用)
- [ ] 创建迁移指南 (如果适用)

---

## 快速发布命令

```bash
# 1. 准备发布
vim Cargo.toml                    # 更新版本号
vim CHANGELOG.md                  # 更新变更日志
git add -A
git commit -m "chore: prepare release v0.2.0"

# 2. 创建 tag
git tag -a v0.2.0 -m "Release v0.2.0"
git push origin main
git push origin v0.2.0

# 3. 构建发布包
./scripts/release.sh 0.2.0
./scripts/create-deb.sh 0.2.0
./scripts/create-pkgbuild.sh 0.2.0

# 4. 创建 Windows 安装程序
# 在 Windows 上运行: makensis scripts/create-installer.nsi

# 5. 创建 GitHub Release (使用 gh CLI)
gh release create v0.2.0 \
  releases/*.tar.gz \
  releases/*.zip \
  releases/*.deb \
  --title "ZjShot v0.2.0" \
  --notes-file CHANGELOG.md

# 6. 发布到 AUR
cd pkgbuild
./publish-aur.sh
```

---

## 版本号规范

使用 [语义化版本控制](https://semver.org/lang/zh-CN/)：

- **MAJOR**: 不兼容的 API 修改
- **MINOR**: 向下兼容的功能性新增
- **PATCH**: 向下兼容的问题修正

示例：
- `0.1.0` - 初始版本
- `0.2.0` - 新功能发布
- `0.2.1` - Bug 修复
- `1.0.0` - 稳定版本

---

## 紧急修复流程

如果发现严重 bug 需要紧急修复：

1. 从主分支创建 hotfix 分支
2. 修复 bug
3. 更新 PATCH 版本号
4. 快速测试
5. 发布新版本
6. 合并回主分支

```bash
git checkout -b hotfix/v0.1.1 v0.1.0
# 修复 bug
git commit -am "fix: critical bug fix"
./scripts/release.sh 0.1.1
gh release create v0.1.1 releases/*.tar.gz --title "ZjShot v0.1.1 (Hotfix)"
```
