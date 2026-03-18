#!/bin/bash
# ZjShot Release Build Script
# 用于构建优化的发布版本

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}==========================================${NC}"
echo -e "${BLUE}  ZjShot Release Builder${NC}"
echo -e "${BLUE}==========================================${NC}"
echo ""

# 获取脚本所在目录
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

# 检查 assets 目录
echo -e "${YELLOW}Checking assets...${NC}"
if [ ! -d "assets" ]; then
    echo -e "${RED}Error: assets directory not found!${NC}"
    mkdir -p assets
    echo -e "${YELLOW}Created empty assets directory${NC}"
fi

# 检查模型文件
MISSING_MODELS=0
if [ ! -f "assets/ch_det_v4.onnx" ]; then
    echo -e "${RED}  ✗ Missing: assets/ch_det_v4.onnx${NC}"
    MISSING_MODELS=1
fi
if [ ! -f "assets/ch_rec_v4.onnx" ]; then
    echo -e "${RED}  ✗ Missing: assets/ch_rec_v4.onnx${NC}"
    MISSING_MODELS=1
fi
if [ ! -f "assets/ppocr_keys_v1.txt" ]; then
    echo -e "${RED}  ✗ Missing: assets/ppocr_keys_v1.txt${NC}"
    MISSING_MODELS=1
fi

if [ $MISSING_MODELS -eq 1 ]; then
    echo ""
    echo -e "${YELLOW}OCR models are missing. You can download them using:${NC}"
    echo -e "  ${BLUE}./scripts/download_models.sh${NC}"
    echo ""
    echo -e "${YELLOW}Or download manually from:${NC}"
    echo "  - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar"
    echo "  - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar"
    echo ""
    echo -e "${YELLOW}Continue building without OCR models? (y/N)${NC}"
    read -r response
    if [[ ! "$response" =~ ^[Yy]$ ]]; then
        exit 1
    fi
else
    echo -e "${GREEN}  ✓ All required models found${NC}"
fi

# 清理之前的构建
echo ""
echo -e "${YELLOW}Cleaning previous build...${NC}"
cargo clean

# 编译发布版本
echo ""
echo -e "${YELLOW}Building release version...${NC}"
echo -e "${BLUE}This may take several minutes...${NC}"

# 使用最小体积配置
cargo build --profile min-size 2>&1 | tee build.log

# 检查构建结果
if [ ${PIPESTATUS[0]} -ne 0 ]; then
    echo ""
    echo -e "${RED}==========================================${NC}"
    echo -e "${RED}  Build Failed!${NC}"
    echo -e "${RED}==========================================${NC}"
    echo ""
    echo "Check build.log for details"
    exit 1
fi

# 确定目标路径
if [ -f "target/min-size/zjshot" ]; then
    TARGET_BINARY="target/min-size/zjshot"
elif [ -f "target/release/zjshot" ]; then
    TARGET_BINARY="target/release/zjshot"
else
    echo -e "${RED}Error: Binary not found!${NC}"
    exit 1
fi

echo ""
echo -e "${GREEN}✓ Build successful!${NC}"

# 检查 UPX 压缩
if command -v upx &> /dev/null; then
    echo ""
    echo -e "${YELLOW}Compressing with UPX...${NC}"
    
    # 备份原文件
    cp "$TARGET_BINARY" "${TARGET_BINARY}.backup"
    
    # 使用 UPX 压缩
    if upx --best --lzma "$TARGET_BINARY"; then
        echo -e "${GREEN}✓ UPX compression successful${NC}"
        rm "${TARGET_BINARY}.backup"
    else
        echo -e "${YELLOW}⚠ UPX compression failed, using original binary${NC}"
        mv "${TARGET_BINARY}.backup" "$TARGET_BINARY"
    fi
else
    echo ""
    echo -e "${YELLOW}Note: UPX not found. Install UPX for additional compression.${NC}"
    echo -e "      ${BLUE}sudo apt-get install upx${NC} (Debian/Ubuntu)"
    echo -e "      ${BLUE}sudo dnf install upx${NC} (Fedora)"
    echo -e "      ${BLUE}sudo pacman -S upx${NC} (Arch)"
fi

# 显示构建结果
echo ""
echo -e "${BLUE}==========================================${NC}"
echo -e "${GREEN}  Build Complete!${NC}"
echo -e "${BLUE}==========================================${NC}"
echo ""
echo -e "Binary: ${GREEN}$TARGET_BINARY${NC}"
echo ""
echo "File sizes:"
echo -e "  Binary: ${GREEN}$(du -h "$TARGET_BINARY" | cut -f1)${NC}"

# 统计代码量
if command -v tokei &> /dev/null; then
    echo ""
    echo "Code statistics:"
    tokei src/ 2>/dev/null | head -20 || true
fi

# 系统信息
echo ""
echo "Build info:"
echo "  Target: $(uname -m)-$(uname -s | tr '[:upper:]' '[:lower:]')"
echo "  Rust: $(rustc --version)"
echo "  Date: $(date '+%Y-%m-%d %H:%M:%S')"

# 文件校验
echo ""
echo "Checksums:"
if command -v sha256sum &> /dev/null; then
    echo "  SHA256: $(sha256sum "$TARGET_BINARY" | cut -d' ' -f1)"
fi
if command -v md5sum &> /dev/null; then
    echo "  MD5: $(md5sum "$TARGET_BINARY" | cut -d' ' -f1)"
fi

echo ""
echo -e "${GREEN}Next steps:${NC}"
echo -e "  - Run: ${BLUE}./$TARGET_BINARY${NC}"
echo -e "  - Install: ${BLUE}sudo ./scripts/install.sh${NC}"
echo ""
