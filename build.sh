#!/bin/bash

# ZjShot Build Script
# 增强版构建脚本，支持开发构建和检查

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# 默认配置
BUILD_TYPE="release"
CLEAN_BUILD=false
SKIP_DEPS=false
VERBOSE=false

# 显示帮助
show_help() {
    echo "ZjShot Build Script"
    echo ""
    echo "Usage: $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -h, --help      显示此帮助信息"
    echo "  -d, --debug     构建调试版本（快速编译）"
    echo "  -r, --release   构建发布版本（优化）【默认】"
    echo "  -m, --min-size  构建最小体积版本（极致优化）"
    echo "  -c, --clean     清理后构建"
    echo "  -s, --skip-deps 跳过依赖检查"
    echo "  -v, --verbose   详细输出"
    echo ""
    echo "Examples:"
    echo "  $0              # 构建发布版本"
    echo "  $0 -d           # 构建调试版本"
    echo "  $0 -m -c        # 清理后构建最小体积版本"
}

# 解析参数
while [[ $# -gt 0 ]]; do
    case $1 in
        -h|--help)
            show_help
            exit 0
            ;;
        -d|--debug)
            BUILD_TYPE="debug"
            shift
            ;;
        -r|--release)
            BUILD_TYPE="release"
            shift
            ;;
        -m|--min-size)
            BUILD_TYPE="min-size"
            shift
            ;;
        -c|--clean)
            CLEAN_BUILD=true
            shift
            ;;
        -s|--skip-deps)
            SKIP_DEPS=true
            shift
            ;;
        -v|--verbose)
            VERBOSE=true
            shift
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            show_help
            exit 1
            ;;
    esac
done

echo -e "${BLUE}==========================================${NC}"
echo -e "${BLUE}  ZjShot - Rust Screenshot Tool Builder${NC}"
echo -e "${BLUE}==========================================${NC}"
echo ""

# 检查依赖
if [ "$SKIP_DEPS" = false ]; then
    echo -e "${CYAN}Checking dependencies...${NC}"
    
    # 检查 Rust
    if ! command -v rustc &> /dev/null; then
        echo -e "${RED}Error: Rust is not installed. Please install Rust first.${NC}"
        echo "Visit: https://rustup.rs/"
        exit 1
    fi
    echo -e "${GREEN}✓ Rust found: $(rustc --version)${NC}"
    
    # 检查 cargo
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}Error: Cargo is not installed.${NC}"
        exit 1
    fi
    echo -e "${GREEN}✓ Cargo found${NC}"
    
    # Linux 依赖检查
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        echo ""
        echo -e "${CYAN}Checking system dependencies for Linux...${NC}"
        
        # 检测包管理器并安装
        if command -v apt-get &> /dev/null; then
            echo -e "${YELLOW}Detected Debian/Ubuntu system${NC}"
            
            # 检查必要的库
            MISSING_PKGS=""
            dpkg -l libx11-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libx11-dev"
            dpkg -l libxcb-randr0-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libxcb-randr0-dev"
            dpkg -l libxcb-shm0-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libxcb-shm0-dev"
            dpkg -l libxcb-xfixes0-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libxcb-xfixes0-dev"
            dpkg -l libxcb-shape0-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libxcb-shape0-dev"
            dpkg -l libopencv-dev &> /dev/null || MISSING_PKGS="$MISSING_PKGS libopencv-dev"
            
            if [ -n "$MISSING_PKGS" ]; then
                echo -e "${YELLOW}Installing missing packages:$MISSING_PKGS${NC}"
                sudo apt-get update
                sudo apt-get install -y $MISSING_PKGS libasound2-dev
            fi
            
        elif command -v dnf &> /dev/null; then
            echo -e "${YELLOW}Detected Fedora system${NC}"
            sudo dnf install -y \
                libX11-devel \
                libxcb-devel \
                opencv-devel \
                alsa-lib-devel || true
                
        elif command -v pacman &> /dev/null; then
            echo -e "${YELLOW}Detected Arch Linux system${NC}"
            sudo pacman -S --needed --noconfirm \
                libx11 \
                libxcb \
                libxrandr \
                opencv \
                alsa-lib || true
        fi
        
        echo -e "${GREEN}✓ System dependencies installed${NC}"
    fi
    
    echo ""
fi

# 检查 assets 目录
echo -e "${CYAN}Checking assets directory...${NC}"
if [ ! -d "assets" ]; then
    echo -e "${YELLOW}⚠ Assets directory not found! Creating...${NC}"
    mkdir -p assets
fi

# 检查模型文件
MISSING_MODELS=()
[ ! -f "assets/ch_det_v4.onnx" ] && MISSING_MODELS+=("ch_det_v4.onnx")
[ ! -f "assets/ch_rec_v4.onnx" ] && MISSING_MODELS+=("ch_rec_v4.onnx")
[ ! -f "assets/ppocr_keys_v1.txt" ] && MISSING_MODELS+=("ppocr_keys_v1.txt")

if [ ${#MISSING_MODELS[@]} -gt 0 ]; then
    echo -e "${YELLOW}⚠ Missing OCR models:${NC}"
    for model in "${MISSING_MODELS[@]}"; do
        echo -e "  ${RED}✗ assets/$model${NC}"
    done
    echo ""
    echo -e "${CYAN}Download models using:${NC}"
    echo -e "  ${BLUE}./scripts/download_models.sh${NC}"
    echo ""
    echo -e "${CYAN}Or manually from:${NC}"
    echo "  - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar"
    echo "  - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar"
    echo ""
else
    echo -e "${GREEN}✓ All required models found${NC}"
fi

# 创建必要的目录
echo ""
echo -e "${CYAN}Creating directories...${NC}"
mkdir -p ~/.config/zjshot
mkdir -p ~/.local/share/zjshot/history
mkdir -p ~/.local/share/zjshot/models

# 复制模型到用户目录（如果不存在）
if [ -f "assets/ch_det_v4.onnx" ] && [ ! -f "$HOME/.local/share/zjshot/models/ch_det_v4.onnx" ]; then
    cp assets/ch_det_v4.onnx ~/.local/share/zjshot/models/
fi
if [ -f "assets/ch_rec_v4.onnx" ] && [ ! -f "$HOME/.local/share/zjshot/models/ch_rec_v4.onnx" ]; then
    cp assets/ch_rec_v4.onnx ~/.local/share/zjshot/models/
fi
if [ -f "assets/ppocr_keys_v1.txt" ] && [ ! -f "$HOME/.local/share/zjshot/models/ppocr_keys_v1.txt" ]; then
    cp assets/ppocr_keys_v1.txt ~/.local/share/zjshot/models/
fi

echo -e "${GREEN}✓ Directories created${NC}"

# 清理（如果需要）
if [ "$CLEAN_BUILD" = true ]; then
    echo ""
    echo -e "${CYAN}Cleaning previous build...${NC}"
    cargo clean
    echo -e "${GREEN}✓ Clean complete${NC}"
fi

# 构建项目
echo ""
echo -e "${CYAN}Building ZjShot (${BUILD_TYPE} mode)...${NC}"
echo -e "${BLUE}This may take a few minutes...${NC}"
echo ""

CARGO_ARGS=""
if [ "$VERBOSE" = true ]; then
    CARGO_ARGS="$CARGO_ARGS --verbose"
fi

case $BUILD_TYPE in
    debug)
        cargo build $CARGO_ARGS
        TARGET_BINARY="target/debug/zjshot"
        ;;
    release)
        cargo build --release $CARGO_ARGS
        TARGET_BINARY="target/release/zjshot"
        ;;
    min-size)
        cargo build --profile min-size $CARGO_ARGS
        TARGET_BINARY="target/min-size/zjshot"
        ;;
esac

# 检查构建结果
if [ -f "$TARGET_BINARY" ]; then
    echo ""
    echo -e "${GREEN}==========================================${NC}"
    echo -e "${GREEN}  Build Successful!${NC}"
    echo -e "${GREEN}==========================================${NC}"
    echo ""
    echo -e "Binary location: ${CYAN}$TARGET_BINARY${NC}"
    echo ""
    echo -e "File size: ${GREEN}$(du -h "$TARGET_BINARY" | cut -f1)${NC}"
    echo ""
    echo -e "${CYAN}Usage:${NC}"
    echo -e "  Run directly: ${BLUE}./$TARGET_BINARY${NC}"
    echo -e "  Install system-wide: ${BLUE}sudo ./scripts/install.sh${NC}"
    echo ""
    echo -e "${CYAN}Default shortcuts:${NC}"
    echo "  Ctrl + Up     - Standard screenshot"
    echo "  Ctrl + Down   - Pin screenshot"
    echo "  Ctrl + Right  - OCR screenshot"
    echo "  Ctrl + Left   - History"
    echo ""
    
    # 显示优化对比（如果是 release 或 min-size）
    if [ "$BUILD_TYPE" = "release" ] || [ "$BUILD_TYPE" = "min-size" ]; then
        echo -e "${CYAN}Build configuration:${NC}"
        if [ "$BUILD_TYPE" = "min-size" ]; then
            echo "  Profile: min-size (extreme size optimization)"
            echo "  - opt-level: z (size)"
            echo "  - lto: fat (full program optimization)"
            echo "  - panic: abort"
            echo "  - strip: true"
        else
            echo "  Profile: release"
            echo "  - opt-level: z (size)"
            echo "  - lto: true"
            echo "  - strip: true"
        fi
        echo ""
    fi
else
    echo ""
    echo -e "${RED}==========================================${NC}"
    echo -e "${RED}  Build Failed!${NC}"
    echo -e "${RED}==========================================${NC}"
    exit 1
fi
