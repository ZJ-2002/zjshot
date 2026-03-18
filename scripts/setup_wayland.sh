#!/bin/bash
# Wayland 环境配置脚本
# 用于一键配置 ZjShot 在 Wayland 环境下的运行

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}======================================${NC}"
echo -e "${BLUE}  ZjShot Wayland 环境配置脚本${NC}"
echo -e "${BLUE}======================================${NC}"
echo ""

# 检测发行版
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        echo $ID
    elif type lsb_release >/dev/null 2>&1; then
        lsb_release -si | tr '[:upper:]' '[:lower:]'
    elif [ -f /etc/lsb-release ]; then
        . /etc/lsb-release
        echo $DISTRIB_ID | tr '[:upper:]' '[:lower:]'
    else
        echo "unknown"
    fi
}

DISTRO=$(detect_distro)
echo -e "${BLUE}检测到发行版: $DISTRO${NC}"

# 检查当前会话类型
check_session() {
    echo ""
    echo -e "${BLUE}检查会话类型...${NC}"
    
    if [ -n "$WAYLAND_DISPLAY" ]; then
        echo -e "${GREEN}✓ 当前运行在 Wayland 会话${NC}"
        echo "  WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
    elif [ "$XDG_SESSION_TYPE" = "wayland" ]; then
        echo -e "${GREEN}✓ 当前运行在 Wayland 会话${NC}"
        echo "  XDG_SESSION_TYPE=$XDG_SESSION_TYPE"
    elif [ "$XDG_SESSION_TYPE" = "x11" ]; then
        echo -e "${YELLOW}⚠ 当前运行在 X11 会话${NC}"
        echo "  X11 环境下 ZjShot 可以直接使用 xcap 截图"
    else
        echo -e "${YELLOW}⚠ 无法确定会话类型${NC}"
        echo "  XDG_SESSION_TYPE=$XDG_SESSION_TYPE"
    fi
    
    if [ -n "$XDG_CURRENT_DESKTOP" ]; then
        echo "  桌面环境: $XDG_CURRENT_DESKTOP"
    fi
}

check_session

# 检查并安装 xdg-desktop-portal
check_portal() {
    echo ""
    echo -e "${BLUE}检查 xdg-desktop-portal...${NC}"
    
    if command -v xdg-desktop-portal &> /dev/null; then
        echo -e "${GREEN}✓ xdg-desktop-portal 已安装${NC}"
        
        # 检查 portal 是否在运行
        if pgrep -x "xdg-desktop-portal" > /dev/null; then
            echo -e "${GREEN}✓ xdg-desktop-portal 正在运行${NC}"
        else
            echo -e "${YELLOW}⚠ xdg-desktop-portal 未运行${NC}"
            echo "  请尝试重新启动会话或手动启动："
            echo "  systemctl --user start xdg-desktop-portal"
        fi
    else
        echo -e "${YELLOW}⚠ xdg-desktop-portal 未安装${NC}"
        echo "  这是 Wayland 截图必需组件"
        
        read -p "是否安装 xdg-desktop-portal? (y/N) " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            install_portal
        fi
    fi
}

# 安装 xdg-desktop-portal
install_portal() {
    echo ""
    echo -e "${BLUE}安装 xdg-desktop-portal...${NC}"
    
    case $DISTRO in
        ubuntu|debian)
            sudo apt update
            sudo apt install -y xdg-desktop-portal
            ;;
        fedora)
            sudo dnf install -y xdg-desktop-portal
            ;;
        arch|manjaro)
            sudo pacman -S --noconfirm xdg-desktop-portal
            ;;
        opensuse|suse)
            sudo zypper install -y xdg-desktop-portal
            ;;
        *)
            echo -e "${RED}× 不支持的发行版，请手动安装 xdg-desktop-portal${NC}"
            exit 1
            ;;
    esac
    
    # 安装特定于桌面环境的 portal 后端
    install_portal_backend
}

# 安装特定桌面环境的 portal 后端
install_portal_backend() {
    echo ""
    echo -e "${BLUE}安装桌面环境特定的 portal 后端...${NC}"
    
    case "$XDG_CURRENT_DESKTOP" in
        *GNOME*|*gnome*)
            echo "检测到 GNOME 桌面环境"
            case $DISTRO in
                ubuntu|debian)
                    sudo apt install -y xdg-desktop-portal-gnome
                    ;;
                fedora)
                    sudo dnf install -y xdg-desktop-portal-gnome
                    ;;
                arch|manjaro)
                    sudo pacman -S --noconfirm xdg-desktop-portal-gnome
                    ;;
            esac
            echo -e "${GREEN}✓ 已安装 xdg-desktop-portal-gnome${NC}"
            echo ""
            echo -e "${YELLOW}注意：GNOME 用户可能需要启用 'AppIndicator' 扩展来显示托盘图标${NC}"
            echo "  访问 https://extensions.gnome.org/extension/615/appindicator-support/"
            ;;
        *KDE*|*kde*|*plasma*)
            echo "检测到 KDE Plasma 桌面环境"
            case $DISTRO in
                ubuntu|debian)
                    sudo apt install -y xdg-desktop-portal-kde
                    ;;
                fedora)
                    sudo dnf install -y xdg-desktop-portal-kde
                    ;;
                arch|manjaro)
                    sudo pacman -S --noconfirm xdg-desktop-portal-kde
                    ;;
            esac
            echo -e "${GREEN}✓ 已安装 xdg-desktop-portal-kde${NC}"
            ;;
        *sway*)
            echo "检测到 Sway 窗口管理器"
            case $DISTRO in
                ubuntu|debian)
                    sudo apt install -y xdg-desktop-portal-wlr
                    ;;
                fedora)
                    sudo dnf install -y xdg-desktop-portal-wlr
                    ;;
                arch|manjaro)
                    sudo pacman -S --noconfirm xdg-desktop-portal-wlr
                    ;;
            esac
            echo -e "${GREEN}✓ 已安装 xdg-desktop-portal-wlr${NC}"
            ;;
        *Hyprland*)
            echo "检测到 Hyprland 窗口管理器"
            case $DISTRO in
                ubuntu|debian)
                    sudo apt install -y xdg-desktop-portal-hyprland || sudo apt install -y xdg-desktop-portal-wlr
                    ;;
                fedora)
                    sudo dnf install -y xdg-desktop-portal-hyprland || sudo dnf install -y xdg-desktop-portal-wlr
                    ;;
                arch|manjaro)
                    sudo pacman -S --noconfirm xdg-desktop-portal-hyprland
                    ;;
            esac
            echo -e "${GREEN}✓ 已安装 xdg-desktop-portal-hyprland${NC}"
            ;;
        *)
            echo -e "${YELLOW}未知桌面环境，安装通用 wlr 后端${NC}"
            case $DISTRO in
                ubuntu|debian)
                    sudo apt install -y xdg-desktop-portal-wlr
                    ;;
                fedora)
                    sudo dnf install -y xdg-desktop-portal-wlr
                    ;;
                arch|manjaro)
                    sudo pacman -S --noconfirm xdg-desktop-portal-wlr
                    ;;
            esac
            ;;
    esac
}

check_portal

# 检查 D-Bus
check_dbus() {
    echo ""
    echo -e "${BLUE}检查 D-Bus...${NC}"
    
    if [ -n "$DBUS_SESSION_BUS_ADDRESS" ]; then
        echo -e "${GREEN}✓ D-Bus 会话总线已设置${NC}"
        echo "  DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS"
    elif [ -S "$XDG_RUNTIME_DIR/bus" ]; then
        echo -e "${GREEN}✓ D-Bus 会话总线可用${NC}"
        export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
        echo "  已设置 DBUS_SESSION_BUS_ADDRESS"
    else
        echo -e "${YELLOW}⚠ D-Bus 会话总线未设置${NC}"
        echo "  这可能会导致 portal 无法正常工作"
    fi
}

check_dbus

# 创建配置目录
setup_config() {
    echo ""
    echo -e "${BLUE}设置配置目录...${NC}"
    
    CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/zjshot"
    mkdir -p "$CONFIG_DIR"
    echo -e "${GREEN}✓ 配置目录已创建: $CONFIG_DIR${NC}"
}

setup_config

# 显示使用提示
show_tips() {
    echo ""
    echo -e "${GREEN}======================================${NC}"
    echo -e "${GREEN}  ZjShot Wayland 配置完成!${NC}"
    echo -e "${GREEN}======================================${NC}"
    echo ""
    echo -e "${BLUE}使用提示:${NC}"
    echo ""
    echo "1. 在 Wayland 下运行 ZjShot:"
    echo "   cargo run"
    echo ""
    echo "2. 如果 Wayland 下遇到问题，可以强制使用 XWayland:"
    echo "   WAYLAND_DISPLAY=\"\" cargo run"
    echo ""
    echo "3. 默认快捷键:"
    echo "   Ctrl + ↑    标准截图"
    echo "   Ctrl + ↓    快速贴图"
    echo "   Ctrl + →    OCR 识别"
    echo "   Ctrl + ←    历史记录"
    echo ""
    echo "4. 如果截图不工作，请检查:"
    echo "   - xdg-desktop-portal 是否安装"
    echo "   - 对应的 portal 后端是否安装（如 xdg-desktop-portal-gnome）"
    echo "   - portal 服务是否正在运行"
    echo ""
    echo "5. 查看日志获取更多信息:"
    echo "   RUST_LOG=info cargo run"
    echo ""
}

show_tips
