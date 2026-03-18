#!/bin/bash
# =============================================================================
# ZjShot 多平台发布脚本
# =============================================================================
# 使用方法: ./scripts/release.sh [version]
# 示例: ./scripts/release.sh 0.2.0
# =============================================================================

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 获取版本号
if [ -n "$1" ]; then
    VERSION="$1"
else
    VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
fi

RELEASE_DIR="releases"
PROJECT_NAME="zjshot"

# 维护者信息
MAINTAINER="zjshot <zjshot@example.com>"
HOMEPAGE="https://github.com/zjshot/zjshot"

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}  Building ZjShot v${VERSION}${NC}"
echo -e "${BLUE}========================================${NC}"

# 清理旧构建
echo -e "\n${YELLOW}[1/7] 清理旧构建...${NC}"
rm -rf "$RELEASE_DIR"
mkdir -p "$RELEASE_DIR"

# 运行测试
echo -e "\n${YELLOW}[2/7] 运行测试套件...${NC}"
cargo test --release 2>&1 | tee "$RELEASE_DIR/test.log"
if [ ${PIPESTATUS[0]} -ne 0 ]; then
    echo -e "${RED}测试失败，请修复错误后重试${NC}"
    exit 1
fi

# 构建发布版本
echo -e "\n${YELLOW}[3/7] 构建 Linux x86_64 版本...${NC}"
cargo build --release --target x86_64-unknown-linux-gnu 2>&1 | tee -a "$RELEASE_DIR/build.log"
if [ -f "target/x86_64-unknown-linux-gnu/release/$PROJECT_NAME" ]; then
    cp "target/x86_64-unknown-linux-gnu/release/$PROJECT_NAME" "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-linux-x64"
    strip "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-linux-x64"
    tar czf "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-linux-x64.tar.gz" -C "$RELEASE_DIR" "${PROJECT_NAME}-${VERSION}-linux-x64"
    echo -e "${GREEN}✓ Linux x86_64 构建完成${NC}"
else
    echo -e "${YELLOW}⚠ Linux x86_64 目标未安装，跳过${NC}"
fi

# macOS x86_64
echo -e "\n${YELLOW}[4/7] 构建 macOS x86_64 版本...${NC}"
if rustup target list --installed | grep -q "x86_64-apple-darwin"; then
    cargo build --release --target x86_64-apple-darwin 2>&1 | tee -a "$RELEASE_DIR/build.log"
    if [ -f "target/x86_64-apple-darwin/release/$PROJECT_NAME" ]; then
        cp "target/x86_64-apple-darwin/release/$PROJECT_NAME" "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-macos-x64"
        strip "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-macos-x64"
        tar czf "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-macos-x64.tar.gz" -C "$RELEASE_DIR" "${PROJECT_NAME}-${VERSION}-macos-x64"
        echo -e "${GREEN}✓ macOS x86_64 构建完成${NC}"
    fi
else
    echo -e "${YELLOW}⚠ macOS x86_64 目标未安装，跳过${NC}"
fi

# macOS ARM64 (M1/M2/M3)
echo -e "\n${YELLOW}[5/7] 构建 macOS ARM64 版本...${NC}"
if rustup target list --installed | grep -q "aarch64-apple-darwin"; then
    cargo build --release --target aarch64-apple-darwin 2>&1 | tee -a "$RELEASE_DIR/build.log"
    if [ -f "target/aarch64-apple-darwin/release/$PROJECT_NAME" ]; then
        cp "target/aarch64-apple-darwin/release/$PROJECT_NAME" "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-macos-arm64"
        tar czf "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-macos-arm64.tar.gz" -C "$RELEASE_DIR" "${PROJECT_NAME}-${VERSION}-macos-arm64"
        echo -e "${GREEN}✓ macOS ARM64 构建完成${NC}"
    fi
else
    echo -e "${YELLOW}⚠ macOS ARM64 目标未安装，跳过${NC}"
fi

# Windows x86_64
echo -e "\n${YELLOW}[6/7] 构建 Windows x86_64 版本...${NC}"
if rustup target list --installed | grep -q "x86_64-pc-windows-gnu"; then
    cargo build --release --target x86_64-pc-windows-gnu 2>&1 | tee -a "$RELEASE_DIR/build.log"
    if [ -f "target/x86_64-pc-windows-gnu/release/$PROJECT_NAME.exe" ]; then
        cp "target/x86_64-pc-windows-gnu/release/$PROJECT_NAME.exe" "$RELEASE_DIR/${PROJECT_NAME}-${VERSION}-windows-x64.exe"
        # 创建 ZIP 压缩包
        cd "$RELEASE_DIR" && zip "${PROJECT_NAME}-${VERSION}-windows-x64.zip" "${PROJECT_NAME}-${VERSION}-windows-x64.exe" && cd ..
        echo -e "${GREEN}✓ Windows x86_64 构建完成${NC}"
    fi
else
    echo -e "${YELLOW}⚠ Windows x86_64 目标未安装，跳过${NC}"
fi

# 创建校验和
echo -e "\n${YELLOW}[7/7] 生成校验和...${NC}"
cd "$RELEASE_DIR"
sha256sum *.tar.gz *.zip 2>/dev/null > "sha256sums.txt" || true
cd ..

# 生成发布信息
cat > "$RELEASE_DIR/release-notes.txt" << EOF
ZjShot v${VERSION} 发布包
========================

维护者: ${MAINTAINER}
项目主页: ${HOMEPAGE}

包含文件:
$(ls -lh "$RELEASE_DIR" | grep -E '\.(tar\.gz|zip|exe)$' | awk '{print "  -", $9, "(" $5 ")"}')

校验和: 见 sha256sums.txt

安装说明:

Linux:
  tar xzf ${PROJECT_NAME}-${VERSION}-linux-x64.tar.gz
  sudo cp ${PROJECT_NAME}-${VERSION}-linux-x64 /usr/local/bin/zjshot
  sudo chmod +x /usr/local/bin/zjshot

macOS (Intel):
  tar xzf ${PROJECT_NAME}-${VERSION}-macos-x64.tar.gz
  sudo cp ${PROJECT_NAME}-${VERSION}-macos-x64 /usr/local/bin/zjshot
  sudo chmod +x /usr/local/bin/zjshot

macOS (Apple Silicon):
  tar xzf ${PROJECT_NAME}-${VERSION}-macos-arm64.tar.gz
  sudo cp ${PROJECT_NAME}-${VERSION}-macos-arm64 /usr/local/bin/zjshot
  sudo chmod +x /usr/local/bin/zjshot

Windows:
  直接运行 ${PROJECT_NAME}-${VERSION}-windows-x64.exe
  或使用安装程序 zjshot-setup.exe
EOF

# 显示结果
echo -e "\n${GREEN}========================================${NC}"
echo -e "${GREEN}  发布包创建成功！${NC}"
echo -e "${GREEN}========================================${NC}"
echo -e "\n发布目录: ${BLUE}$RELEASE_DIR/${NC}"
echo -e "\n文件列表:"
ls -lh "$RELEASE_DIR" | grep -v "^d" | tail -n +2

echo -e "\n${YELLOW}提示: 使用以下命令创建 GitHub Release${NC}"
echo -e "  gh release create v${VERSION} ${RELEASE_DIR}/*.tar.gz ${RELEASE_DIR}/*.zip --title "ZjShot v${VERSION}" --notes-file ${RELEASE_DIR}/release-notes.txt"
