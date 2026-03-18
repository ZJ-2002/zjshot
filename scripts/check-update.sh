#!/bin/bash
# =============================================================================
# ZjShot 自动更新检查脚本
# =============================================================================
# 使用方法:
#   ./scripts/check-update.sh              # 检查更新
#   ./scripts/check-update.sh --install    # 检查并安装更新
#   ./scripts/check-update.sh --silent     # 静默检查（用于 cron）
# =============================================================================

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# 配置
GITHUB_REPO="zjshot/zjshot"
API_URL="https://api.github.com/repos/${GITHUB_REPO}/releases/latest"
INSTALL_DIR="/usr/local/bin"
PROJECT_NAME="zjshot"

# 选项
AUTO_INSTALL=false
SILENT=false
FORCE=false

# 解析参数
while [[ $# -gt 0 ]]; do
    case $1 in
        --install|-i)
            AUTO_INSTALL=true
            shift
            ;;
        --silent|-s)
            SILENT=true
            shift
            ;;
        --force|-f)
            FORCE=true
            shift
            ;;
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --install, -i    检查并安装更新"
            echo "  --silent, -s     静默模式（用于 cron）"
            echo "  --force, -f      强制重新安装"
            echo "  --help, -h       显示帮助"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
done

# 输出函数
print_msg() {
    if [ "$SILENT" = false ]; then
        echo -e "$1"
    fi
}

# 获取当前版本
get_current_version() {
    if command -v $PROJECT_NAME &> /dev/null; then
        $PROJECT_NAME --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' || echo "0.0.0"
    else
        echo "0.0.0"
    fi
}

# 获取最新版本
get_latest_version() {
    local response
    response=$(curl -sL "$API_URL" 2>/dev/null)
    
    if [ -z "$response" ] || echo "$response" | grep -q "Not Found"; then
        echo "error"
        return 1
    fi
    
    echo "$response" | grep '"tag_name":' | head -1 | cut -d'"' -f4 | sed 's/^v//'
}

# 获取下载链接
get_download_url() {
    local version="$1"
    local arch
    local platform
    
    # 检测架构
    case $(uname -m) in
        x86_64)
            arch="x64"
            ;;
        aarch64|arm64)
            arch="arm64"
            ;;
        *)
            arch="x64"
            ;;
    esac
    
    # 检测平台
    case $(uname -s) in
        Linux)
            platform="linux"
            ;;
        Darwin)
            platform="macos"
            ;;
        MINGW*|MSYS*|CYGWIN*)
            platform="windows"
            ;;
        *)
            platform="linux"
            ;;
    esac
    
    if [ "$platform" = "windows" ]; then
        echo "https://github.com/${GITHUB_REPO}/releases/download/v${version}/${PROJECT_NAME}-${version}-${platform}-${arch}.exe"
    else
        echo "https://github.com/${GITHUB_REPO}/releases/download/v${version}/${PROJECT_NAME}-${version}-${platform}-${arch}.tar.gz"
    fi
}

# 版本比较
version_compare() {
    if [ "$1" = "$2" ]; then
        echo "equal"
    elif [ "$1" = "$(echo -e "$1\n$2" | sort -V | head -n1)" ]; then
        echo "less"
    else
        echo "greater"
    fi
}

# 安装更新
install_update() {
    local version="$1"
    local download_url
    local temp_dir
    
    download_url=$(get_download_url "$version")
    temp_dir=$(mktemp -d)
    
    print_msg "${BLUE}Downloading ${PROJECT_NAME} v${version}...${NC}"
    
    if ! curl -sL "$download_url" -o "${temp_dir}/download"; then
        print_msg "${RED}Failed to download update${NC}"
        rm -rf "$temp_dir"
        return 1
    fi
    
    # 根据文件类型解压
    if [[ "$download_url" == *.tar.gz ]]; then
        print_msg "${YELLOW}Extracting archive...${NC}"
        tar xzf "${temp_dir}/download" -C "$temp_dir"
        
        # 查找二进制文件
        local binary
        binary=$(find "$temp_dir" -name "$PROJECT_NAME" -type f | head -1)
        
        if [ -z "$binary" ]; then
            print_msg "${RED}Binary not found in archive${NC}"
            rm -rf "$temp_dir"
            return 1
        fi
        
        # 备份旧版本
        if [ -f "${INSTALL_DIR}/${PROJECT_NAME}" ]; then
            print_msg "${YELLOW}Backing up current version...${NC}"
            cp "${INSTALL_DIR}/${PROJECT_NAME}" "${INSTALL_DIR}/${PROJECT_NAME}.backup"
        fi
        
        # 安装新版本
        print_msg "${YELLOW}Installing...${NC}"
        chmod +x "$binary"
        sudo cp "$binary" "${INSTALL_DIR}/${PROJECT_NAME}"
        
    elif [[ "$download_url" == *.exe ]]; then
        print_msg "${YELLOW}Windows installer downloaded to: ${temp_dir}/download${NC}"
        print_msg "${YELLOW}Please run the installer manually${NC}"
        mv "${temp_dir}/download" "${temp_dir}/${PROJECT_NAME}-setup.exe"
        explorer.exe "${temp_dir}" 2>/dev/null || true
    fi
    
    rm -rf "$temp_dir"
    
    print_msg "${GREEN}Update installed successfully!${NC}"
    print_msg "${CYAN}New version: $(${PROJECT_NAME} --version 2>/dev/null || echo 'unknown')${NC}"
}

# 主程序
main() {
    if [ "$SILENT" = false ]; then
        print_msg "${BLUE}========================================${NC}"
        print_msg "${BLUE}  ZjShot Update Checker${NC}"
        print_msg "${BLUE}========================================${NC}"
    fi
    
    # 获取版本
    local current_version
    local latest_version
    
    current_version=$(get_current_version)
    print_msg "${YELLOW}Current version: ${current_version}${NC}"
    
    latest_version=$(get_latest_version)
    
    if [ "$latest_version" = "error" ]; then
        print_msg "${RED}Failed to check for updates${NC}"
        print_msg "${YELLOW}Please check your internet connection${NC}"
        exit 1
    fi
    
    print_msg "${YELLOW}Latest version: ${latest_version}${NC}"
    
    # 比较版本
    local compare_result
    compare_result=$(version_compare "$latest_version" "$current_version")
    
    if [ "$compare_result" = "greater" ] || [ "$FORCE" = true ]; then
        if [ "$FORCE" = true ] && [ "$compare_result" = "equal" ]; then
            print_msg "${CYAN}Forcing reinstallation of version ${latest_version}...${NC}"
        else
            print_msg "${GREEN}A new version is available!${NC}"
        fi
        
        if [ "$AUTO_INSTALL" = true ]; then
            install_update "$latest_version"
        else
            if [ "$SILENT" = false ]; then
                print_msg ""
                print_msg "To install the update, run:"
                print_msg "  ${CYAN}$0 --install${NC}"
            fi
        fi
        
        exit 0
    elif [ "$compare_result" = "equal" ]; then
        print_msg "${GREEN}You are using the latest version.${NC}"
        exit 0
    else
        print_msg "${CYAN}You are using a newer version than the latest release.${NC}"
        exit 0
    fi
}

# 运行主程序
main
