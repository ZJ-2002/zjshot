#!/bin/bash

# ZjShot Installation Script
# 安装 ZjShot 到系统

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# 安装路径
INSTALL_PREFIX="${INSTALL_PREFIX:-/usr/local}"
BINARY_NAME="zjshot"
DESKTOP_ENTRY_NAME="zjshot.desktop"
ICON_NAME="zjshot.png"

# 显示帮助
show_help() {
    echo "ZjShot Installation Script"
    echo ""
    echo "Usage: sudo $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -h, --help          显示此帮助信息"
    echo "  -p, --prefix PATH   指定安装前缀（默认: /usr/local）"
    echo "  -b, --binary PATH   指定二进制文件路径"
    echo "  --no-desktop        不创建桌面入口"
    echo "  --uninstall         卸载 ZjShot"
    echo ""
    echo "Examples:"
    echo "  sudo $0                     # 默认安装"
    echo "  sudo $0 -p /opt             # 安装到 /opt"
    echo "  sudo $0 --uninstall         # 卸载"
}

# 解析参数
BINARY_PATH=""
NO_DESKTOP=false
UNINSTALL=false

while [[ $# -gt 0 ]]; do
    case $1 in
        -h|--help)
            show_help
            exit 0
            ;;
        -p|--prefix)
            INSTALL_PREFIX="$2"
            shift 2
            ;;
        -b|--binary)
            BINARY_PATH="$2"
            shift 2
            ;;
        --no-desktop)
            NO_DESKTOP=true
            shift
            ;;
        --uninstall)
            UNINSTALL=true
            shift
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            show_help
            exit 1
            ;;
    esac
done

# 检查是否为 root
if [ "$EUID" -ne 0 ] && [ "$UNINSTALL" = false ]; then
    echo -e "${RED}Error: Please run as root (use sudo)${NC}"
    exit 1
fi

# 卸载模式
if [ "$UNINSTALL" = true ]; then
    echo -e "${BLUE}==========================================${NC}"
    echo -e "${YELLOW}  Uninstalling ZjShot${NC}"
    echo -e "${BLUE}==========================================${NC}"
    echo ""
    
    # 停止运行中的进程
    if pgrep -x "$BINARY_NAME" > /dev/null; then
        echo -e "${YELLOW}Stopping $BINARY_NAME...${NC}"
        pkill -x "$BINARY_NAME" || true
    fi
    
    # 删除二进制文件
    if [ -f "$INSTALL_PREFIX/bin/$BINARY_NAME" ]; then
        rm -f "$INSTALL_PREFIX/bin/$BINARY_NAME"
        echo -e "${GREEN}✓ Removed: $INSTALL_PREFIX/bin/$BINARY_NAME${NC}"
    fi
    
    # 删除桌面入口
    if [ -f "/usr/share/applications/$DESKTOP_ENTRY_NAME" ]; then
        rm -f "/usr/share/applications/$DESKTOP_ENTRY_NAME"
        echo -e "${GREEN}✓ Removed: /usr/share/applications/$DESKTOP_ENTRY_NAME${NC}"
    fi
    
    # 删除图标
    if [ -f "/usr/share/pixmaps/$ICON_NAME" ]; then
        rm -f "/usr/share/pixmaps/$ICON_NAME"
        echo -e "${GREEN}✓ Removed: /usr/share/pixmaps/$ICON_NAME${NC}"
    fi
    
    echo ""
    echo -e "${GREEN}✓ Uninstall complete${NC}"
    echo ""
    echo -e "${YELLOW}Note: Configuration files in ~/.config/zjshot/ were not removed.${NC}"
    echo -e "      Run ${BLUE}rm -rf ~/.config/zjshot/${NC} to remove them."
    exit 0
fi

# 安装模式
echo -e "${BLUE}==========================================${NC}"
echo -e "${BLUE}  ZjShot Installation${NC}"
echo -e "${BLUE}==========================================${NC}"
echo ""
echo -e "Install prefix: ${CYAN}$INSTALL_PREFIX${NC}"
echo ""

# 查找二进制文件
if [ -z "$BINARY_PATH" ]; then
    # 自动查找
    if [ -f "target/min-size/zjshot" ]; then
        BINARY_PATH="target/min-size/zjshot"
    elif [ -f "target/release/zjshot" ]; then
        BINARY_PATH="target/release/zjshot"
    elif [ -f "target/debug/zjshot" ]; then
        BINARY_PATH="target/debug/zjshot"
    fi
fi

if [ -z "$BINARY_PATH" ] || [ ! -f "$BINARY_PATH" ]; then
    echo -e "${RED}Error: Could not find zjshot binary.${NC}"
    echo -e "${YELLOW}Please build first with:${NC}"
    echo -e "  ${BLUE}./build.sh${NC}"
    echo ""
    echo -e "Or specify the binary path:${NC}"
    echo -e "  ${BLUE}sudo $0 -b /path/to/zjshot${NC}"
    exit 1
fi

echo -e "Binary: ${CYAN}$BINARY_PATH${NC}"
echo -e "Size: ${GREEN}$(du -h "$BINARY_PATH" | cut -f1)${NC}"
echo ""

# 创建安装目录
mkdir -p "$INSTALL_PREFIX/bin"

# 复制二进制文件
echo -e "${CYAN}Installing binary...${NC}"
cp "$BINARY_PATH" "$INSTALL_PREFIX/bin/$BINARY_NAME"
chmod +x "$INSTALL_PREFIX/bin/$BINARY_NAME"
echo -e "${GREEN}✓ Installed: $INSTALL_PREFIX/bin/$BINARY_NAME${NC}"

# 创建桌面入口
if [ "$NO_DESKTOP" = false ] && [ -n "$DISPLAY" ]; then
    echo ""
    echo -e "${CYAN}Creating desktop entry...${NC}"
    
    # 查找图标
    ICON_PATH=""
    if [ -f "assets/icon.png" ]; then
        ICON_PATH="assets/icon.png"
    elif [ -f "assets/tray_icon.png" ]; then
        ICON_PATH="assets/tray_icon.png"
    fi
    
    # 复制图标
    if [ -n "$ICON_PATH" ]; then
        cp "$ICON_PATH" "/usr/share/pixmaps/$ICON_NAME" 2>/dev/null || \
        cp "$ICON_PATH" "$INSTALL_PREFIX/share/pixmaps/$ICON_NAME" 2>/dev/null || \
        echo -e "${YELLOW}⚠ Could not install icon${NC}"
        
        if [ -f "/usr/share/pixmaps/$ICON_NAME" ] || [ -f "$INSTALL_PREFIX/share/pixmaps/$ICON_NAME" ]; then
            echo -e "${GREEN}✓ Installed icon${NC}"
        fi
    fi
    
    # 创建 .desktop 文件
    DESKTOP_FILE="/usr/share/applications/$DESKTOP_ENTRY_NAME"
    
    cat > "$DESKTOP_FILE" << EOF
[Desktop Entry]
Name=ZjShot
Comment=Lightweight screenshot tool with OCR
Exec=$INSTALL_PREFIX/bin/$BINARY_NAME
Icon=$ICON_NAME
Type=Application
Categories=Graphics;Utility;
Keywords=screenshot;ocr;capture;image;
StartupNotify=false
Terminal=false
EOF
    
    chmod +x "$DESKTOP_FILE"
    echo -e "${GREEN}✓ Created desktop entry: $DESKTOP_FILE${NC}"
    
    # 更新桌面数据库
    if command -v update-desktop-database &> /dev/null; then
        update-desktop-database /usr/share/applications/ 2>/dev/null || true
    fi
fi

# 创建用户目录
echo ""
echo -e "${CYAN}Creating user directories...${NC}"

# 获取实际用户（处理 sudo 情况）
ACTUAL_USER="${SUDO_USER:-$USER}"
ACTUAL_HOME=$(eval echo "~$ACTUAL_USER")

mkdir -p "$ACTUAL_HOME/.config/zjshot"
mkdir -p "$ACTUAL_HOME/.local/share/zjshot/history"
mkdir -p "$ACTUAL_HOME/.local/share/zjshot/models"

# 复制模型到用户目录
if [ -f "assets/ch_det_v4.onnx" ]; then
    cp -n "assets/ch_det_v4.onnx" "$ACTUAL_HOME/.local/share/zjshot/models/" 2>/dev/null || true
fi
if [ -f "assets/ch_rec_v4.onnx" ]; then
    cp -n "assets/ch_rec_v4.onnx" "$ACTUAL_HOME/.local/share/zjshot/models/" 2>/dev/null || true
fi
if [ -f "assets/ppocr_keys_v1.txt" ]; then
    cp -n "assets/ppocr_keys_v1.txt" "$ACTUAL_HOME/.local/share/zjshot/models/" 2>/dev/null || true
fi

# 设置权限
chown -R "$ACTUAL_USER:$(id -gn "$ACTUAL_USER" 2>/dev/null || echo "$ACTUAL_USER")" \
    "$ACTUAL_HOME/.config/zjshot" \
    "$ACTUAL_HOME/.local/share/zjshot" 2>/dev/null || true

echo -e "${GREEN}✓ User directories created${NC}"

# 安装完成信息
echo ""
echo -e "${GREEN}==========================================${NC}"
echo -e "${GREEN}  Installation Complete!${NC}"
echo -e "${GREEN}==========================================${NC}"
echo ""
echo -e "ZjShot has been installed to: ${CYAN}$INSTALL_PREFIX/bin/$BINARY_NAME${NC}"
echo ""
echo -e "${CYAN}Usage:${NC}"
echo -e "  Run: ${BLUE}zjshot${NC} or ${BLUE}$INSTALL_PREFIX/bin/$BINARY_NAME${NC}"
echo ""
echo -e "${CYAN}Default shortcuts:${NC}"
echo "  Ctrl + Up     - Standard screenshot"
echo "  Ctrl + Down   - Pin screenshot"
echo "  Ctrl + Right  - OCR screenshot"
echo "  Ctrl + Left   - History"
echo ""
echo -e "${CYAN}Configuration:${NC}"
echo "  Config: ~/.config/zjshot/"
echo "  History: ~/.local/share/zjshot/history/"
echo "  Models: ~/.local/share/zjshot/models/"
echo ""
echo -e "${CYAN}Uninstall:${NC}"
echo -e "  Run: ${BLUE}sudo $0 --uninstall${NC}"
echo ""
