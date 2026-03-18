#!/bin/bash
# =============================================================================
# ZjShot Arch Linux PKGBUILD 创建脚本
# =============================================================================
# 使用方法: ./scripts/create-pkgbuild.sh [version]
# 然后复制生成的 PKGBUILD 到 AUR 仓库
# =============================================================================

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# 获取版本号
if [ -n "$1" ]; then
    VERSION="$1"
else
    VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
fi

PROJECT_NAME="zjshot"
PKGREL=1

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}  创建 Arch Linux PKGBUILD${NC}"
echo -e "${BLUE}  版本: ${VERSION}-${PKGREL}${NC}"
echo -e "${BLUE}========================================${NC}"

# 创建 PKGBUILD 目录
mkdir -p "pkgbuild"

# 生成 PKGBUILD
cat > "pkgbuild/PKGBUILD" << EOF
# Maintainer: zjshot <zjshot@example.com>
pkgname=${PROJECT_NAME}
pkgver=${VERSION}
pkgrel=${PKGREL}
pkgdesc="A lightweight, fast screenshot tool for Linux"
arch=('x86_64' 'aarch64')
url="https://github.com/zjshot/${PROJECT_NAME}"
license=('MIT')
depends=('gtk3' 'glib2' 'gdk-pixbuf2' 'libx11' 'openssl')
makedepends=('rust' 'cargo')
optdepends=(
    'opencv: for advanced image processing'
    'tesseract: for OCR support'
)
provides=('${PROJECT_NAME}')
conflicts=('${PROJECT_NAME}')
source=("\${pkgname}-\${pkgver}.tar.gz::https://github.com/zjshot/\${pkgname}/archive/v\${pkgver}.tar.gz")
sha256sums=('SKIP')

build() {
    cd "\${pkgname}-\${pkgver}"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    cargo build --frozen --release --all-features
}

check() {
    cd "\${pkgname}-\${pkgver}"
    export RUSTUP_TOOLCHAIN=stable
    cargo test --frozen --all-features
}

package() {
    cd "\${pkgname}-\${pkgver}"
    
    # 安装二进制文件
    install -Dm755 "target/release/\${pkgname}" "\${pkgdir}/usr/bin/\${pkgname}"
    
    # 安装许可证
    install -Dm644 LICENSE "\${pkgdir}/usr/share/licenses/\${pkgname}/LICENSE"
    
    # 安装 README
    install -Dm644 README.md "\${pkgdir}/usr/share/doc/\${pkgname}/README.md"
    
    # 安装桌面文件
    install -Dm644 "assets/\${pkgname}.desktop" "\${pkgdir}/usr/share/applications/\${pkgname}.desktop"
    
    # 安装图标
    install -Dm644 "assets/icon.png" "\${pkgdir}/usr/share/icons/hicolor/256x256/apps/\${pkgname}.png"
    
    # 安装 man 手册
    install -Dm644 "docs/\${pkgname}.1" "\${pkgdir}/usr/share/man/man1/\${pkgname}.1"
    
    # 安装示例配置文件
    install -Dm644 "docs/config.example.toml" "\${pkgdir}/etc/\${pkgname}/config.toml"
}
EOF

# 生成 .SRCINFO
cat > "pkgbuild/.SRCINFO" << EOF
pkgbase = ${PROJECT_NAME}
	pkgdesc = A lightweight, fast screenshot tool for Linux
	pkgver = ${VERSION}
	pkgrel = ${PKGREL}
	url = https://github.com/zjshot/${PROJECT_NAME}
	arch = x86_64
	arch = aarch64
	license = MIT
	makedepends = rust
	makedepends = cargo
	depends = gtk3
	depends = glib2
	depends = gdk-pixbuf2
	depends = libx11
	depends = openssl
	optdepends = opencv: for advanced image processing
	optdepends = tesseract: for OCR support
	provides = ${PROJECT_NAME}
	conflicts = ${PROJECT_NAME}
	source = ${PROJECT_NAME}-${VERSION}.tar.gz::https://github.com/zjshot/${PROJECT_NAME}/archive/v${VERSION}.tar.gz
	sha256sums = SKIP

pkgname = ${PROJECT_NAME}
EOF

# 创建安装脚本
cat > "pkgbuild/${PROJECT_NAME}.install" << 'EOF'
post_install() {
    echo "ZjShot has been installed!"
    echo "Run 'zjshot --help' to get started."
    echo ""
    echo "Quick start:"
    echo "  zjshot --area     # Capture selected area"
    echo "  zjshot --fullscreen  # Capture full screen"
    echo "  zjshot --window   # Capture active window"
    
    # 更新图标缓存
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor
    
    # 更新桌面数据库
    update-desktop-database -q
}

post_upgrade() {
    post_install
}

pre_remove() {
    echo "Removing ZjShot..."
}

post_remove() {
    # 清理图标缓存
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor
    
    # 更新桌面数据库
    update-desktop-database -q
    
    echo "ZjShot has been removed."
}
EOF

# 创建辅助脚本 - 本地构建测试
cat > "pkgbuild/build-local.sh" << 'EOF'
#!/bin/bash
# 本地构建测试脚本

set -e

echo "Building package locally..."

# 检查 PKGBUILD
namcap PKGBUILD

# 构建包
makepkg -si --noconfirm

# 检查构建的包
namcap *.pkg.tar.zst

echo "Build completed!"
EOF
chmod +x "pkgbuild/build-local.sh"

# 创建 AUR 发布脚本
cat > "pkgbuild/publish-aur.sh" << EOF
#!/bin/bash
# AUR 发布脚本

set -e

AUR_REPO="ssh://aur@aur.archlinux.org/${PROJECT_NAME}.git"
TEMP_DIR="\$(mktemp -d)"

echo "Cloning AUR repository..."
git clone "\${AUR_REPO}" "\${TEMP_DIR}"

echo "Copying files..."
cp PKGBUILD .SRCINFO "\${TEMP_DIR}/"

cd "\${TEMP_DIR}"

echo "Committing changes..."
git add -A
git commit -m "Update to version ${VERSION}"

echo "Pushing to AUR..."
git push origin master

echo "Cleaning up..."
cd -
rm -rf "\${TEMP_DIR}"

echo "AUR package updated successfully!"
EOF
chmod +x "pkgbuild/publish-aur.sh"

# 生成 AUR 使用说明
cat > "pkgbuild/README.md" << EOF
# AUR 打包文件

此目录包含 Arch Linux AUR (Arch User Repository) 所需的打包文件。

## 文件说明

- **PKGBUILD**: 主要的构建脚本
- **.SRCINFO**: 包的元数据信息
- **${PROJECT_NAME}.install**: 安装/卸载钩子脚本
- **build-local.sh**: 本地构建测试脚本
- **publish-aur.sh**: 发布到 AUR 的脚本

## 本地构建

\`\`\`bash
cd pkgbuild
./build-local.sh
\`\`\`

或者手动:

\`\`\`bash
cd pkgbuild
makepkg -si
\`\`\`

## 发布到 AUR

1. 确保你有 AUR 账户和 SSH 密钥配置
2. 运行发布脚本:

\`\`\`bash
cd pkgbuild
./publish-aur.sh
\`\`\`

或者手动:

\`\`\`bash
cd pkgbuild
# 克隆 AUR 仓库
git clone ssh://aur@aur.archlinux.org/${PROJECT_NAME}.git aur-${PROJECT_NAME}

# 复制文件
cp PKGBUILD .SRCINFO aur-${PROJECT_NAME}/

# 提交
cd aur-${PROJECT_NAME}
git add -A
git commit -m "Update to version ${VERSION}"
git push origin master
\`\`\`

## 用户安装方法

### 使用 yay (推荐)

\`\`\`bash
yay -S ${PROJECT_NAME}
\`\`\`

### 使用 paru

\`\`\`bash
paru -S ${PROJECT_NAME}
\`\`\`

### 手动安装

\`\`\`bash
git clone https://aur.archlinux.org/${PROJECT_NAME}.git
cd ${PROJECT_NAME}
makepkg -si
\`\`\`
EOF

# 生成校验和
cd pkgbuild
updpkgsums 2>/dev/null || true
cd ..

echo -e "\n${GREEN}========================================${NC}"
echo -e "${GREEN}  PKGBUILD 创建成功！${NC}"
echo -e "${GREEN}========================================${NC}"
echo -e "\n生成文件:"
ls -la pkgbuild/

echo -e "\n${YELLOW}使用说明:${NC}"
echo -e "  本地构建:  ${BLUE}cd pkgbuild && ./build-local.sh${NC}"
echo -e "  发布 AUR:  ${BLUE}cd pkgbuild && ./publish-aur.sh${NC}"
