#!/bin/bash
# =============================================================================
# ZjShot Debian/Ubuntu .deb 包创建脚本
# =============================================================================
# 使用方法: ./scripts/create-deb.sh [version]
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

# 架构
ARCH="amd64"
PROJECT_NAME="zjshot"
DEB_NAME="${PROJECT_NAME}_${VERSION}_${ARCH}.deb"
BUILD_DIR="debian_build"

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}  创建 Debian 包 ${DEB_NAME}${NC}"
echo -e "${BLUE}========================================${NC}"

# 清理旧构建
echo -e "\n${YELLOW}[1/5] 清理旧构建...${NC}"
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR"

# 构建 release 版本
echo -e "\n${YELLOW}[2/5] 构建 Release 版本...${NC}"
cargo build --release

# 创建 debian 目录结构
echo -e "\n${YELLOW}[3/5] 创建目录结构...${NC}"
mkdir -p "${BUILD_DIR}/DEBIAN"
mkdir -p "${BUILD_DIR}/usr/bin"
mkdir -p "${BUILD_DIR}/usr/share/applications"
mkdir -p "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps"
mkdir -p "${BUILD_DIR}/usr/share/doc/${PROJECT_NAME}"
mkdir -p "${BUILD_DIR}/usr/share/man/man1"
mkdir -p "${BUILD_DIR}/etc/${PROJECT_NAME}"

# 复制二进制文件
cp "target/release/${PROJECT_NAME}" "${BUILD_DIR}/usr/bin/"
strip "${BUILD_DIR}/usr/bin/${PROJECT_NAME}"

# 创建控制文件
echo -e "\n${YELLOW}[4/5] 创建控制文件...${NC}"
cat > "${BUILD_DIR}/DEBIAN/control" << EOF
Package: ${PROJECT_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: libx11-6, libgtk-3-0, libgdk-pixbuf2.0-0, libglib2.0-0
Recommends: libopencv-core406 | libopencv-core4.5d | libopencv-core4.5
Maintainer: zjshot <zjshot@example.com>
Homepage: https://github.com/zjshot/zjshot
Description: Lightweight screenshot tool
 A fast, lightweight screenshot tool for Linux.
 Features:
  - Area screenshot selection
  - Full screen capture
  - Window capture
  - Image editing and annotation
  - OCR text recognition
  - Clipboard integration
EOF

# 创建桌面文件
cat > "${BUILD_DIR}/usr/share/applications/${PROJECT_NAME}.desktop" << EOF
[Desktop Entry]
Name=ZjShot
Comment=Lightweight screenshot tool
Exec=${PROJECT_NAME}
Icon=${PROJECT_NAME}
Type=Application
Terminal=false
Categories=Graphics;Utility;
Keywords=screenshot;capture;screen;image;
StartupNotify=true
EOF

# 创建图标（如果 assets 目录有图标则复制，否则创建空文件）
if [ -f "assets/icon.png" ]; then
    cp "assets/icon.png" "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps/${PROJECT_NAME}.png"
else
    # 创建一个简单的占位图标
    touch "${BUILD_DIR}/usr/share/icons/hicolor/256x256/apps/${PROJECT_NAME}.png"
fi

# 创建版权文件
cat > "${BUILD_DIR}/usr/share/doc/${PROJECT_NAME}/copyright" << EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: zjshot
Source: https://github.com/zjshot/zjshot

Files: *
Copyright: 2024 zjshot
License: MIT

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.
EOF

# 创建 changelog
cat > "${BUILD_DIR}/usr/share/doc/${PROJECT_NAME}/changelog" << EOF
${PROJECT_NAME} (${VERSION}) unstable; urgency=medium

  * Initial release

 -- zjshot <zjshot@example.com>  $(date -R)
EOF
gzip -9 -n "${BUILD_DIR}/usr/share/doc/${PROJECT_NAME}/changelog"

# 创建 man 手册页
cat > "${BUILD_DIR}/usr/share/man/man1/${PROJECT_NAME}.1" << EOF
.TH ZJSHOT 1 "$(date +%Y-%m-%d)" "${VERSION}" "User Commands"
.SH NAME
${PROJECT_NAME} \- lightweight screenshot tool
.SH SYNOPSIS
.B ${PROJECT_NAME}
[\fIOPTIONS\fR]
.SH DESCRIPTION
.B ${PROJECT_NAME}
is a fast, lightweight screenshot tool for Linux with support for area selection,
full screen capture, window capture, image editing, and OCR text recognition.
.SH OPTIONS
.TP
.BR \-h ", " \-\-help
Show help message and exit
.TP
.BR \-v ", " \-\-version
Show version information
.TP
.BR \-a ", " \-\-area
Capture a selected area
.TP
.BR \-f ", " \-\-fullscreen
Capture the entire screen
.TP
.BR \-w ", " \-\-window
Capture the active window
.TP
.BR \-s ", " \-\-save " " \fIDIR\fR
Set the save directory
.TP
.BR \-\-ocr
Enable OCR text recognition
.SH FILES
.TP
.I ~/.config/${PROJECT_NAME}/config.toml
Configuration file
.TP
.I ~/.local/share/${PROJECT_NAME}/
Default save directory for screenshots
.SH AUTHOR
Written by zjshot.
.SH REPORTING BUGS
Report bugs at: <https://github.com/zjshot/zjshot/issues>
.SH COPYRIGHT
Copyright © 2024 zjshot
License: MIT
EOF
gzip -9 -n "${BUILD_DIR}/usr/share/man/man1/${PROJECT_NAME}.1"

# 设置权限
echo -e "\n${YELLOW}[5/5] 设置权限...${NC}"
find "${BUILD_DIR}" -type d -exec chmod 755 {} \;
find "${BUILD_DIR}" -type f -exec chmod 644 {} \;
chmod 755 "${BUILD_DIR}/usr/bin/${PROJECT_NAME}"
chmod 755 "${BUILD_DIR}/DEBIAN"

# 创建 postinst 脚本
cat > "${BUILD_DIR}/DEBIAN/postinst" << 'EOF'
#!/bin/bash
set -e

# 更新图标缓存
if [ -x /usr/bin/gtk-update-icon-cache ]; then
    gtk-update-icon-cache -f /usr/share/icons/hicolor || true
fi

# 更新桌面数据库
if [ -x /usr/bin/update-desktop-database ]; then
    update-desktop-database /usr/share/applications || true
fi

# 创建配置文件目录
mkdir -p /etc/zjshot

echo "ZjShot has been installed successfully!"
echo "Run 'zjshot --help' to get started."
EOF
chmod 755 "${BUILD_DIR}/DEBIAN/postinst"

# 创建 prerm 脚本
cat > "${BUILD_DIR}/DEBIAN/prerm" << 'EOF'
#!/bin/bash
set -e

# 清理操作（如果需要）
EOF
chmod 755 "${BUILD_DIR}/DEBIAN/prerm"

# 构建 .deb 包
echo -e "\n${YELLOW}构建 .deb 包...${NC}"
dpkg-deb --root-owner-group --build "$BUILD_DIR" "$DEB_NAME"

# 验证包
echo -e "\n${YELLOW}验证包...${NC}"
dpkg-deb --info "$DEB_NAME"
dpkg-deb --contents "$DEB_NAME"

# 移动包到 releases 目录
mkdir -p releases
cp "$DEB_NAME" releases/

# 清理
cp "${BUILD_DIR}/DEBIAN/control" "./control.template"
rm -rf "$BUILD_DIR"

echo -e "\n${GREEN}========================================${NC}"
echo -e "${GREEN}  Debian 包创建成功！${NC}"
echo -e "${GREEN}========================================${NC}"
echo -e "\n包文件: ${BLUE}${DEB_NAME}${NC}"
echo -e "大小: ${BLUE}$(du -h "$DEB_NAME" | cut -f1)${NC}"
echo -e "\n安装命令:"
echo -e "  ${YELLOW}sudo dpkg -i ${DEB_NAME}${NC}"
echo -e "  ${YELLOW}sudo apt-get install -f  # 如果缺少依赖${NC}"
echo -e "\n卸载命令:"
echo -e "  ${YELLOW}sudo dpkg -r ${PROJECT_NAME}${NC}"
