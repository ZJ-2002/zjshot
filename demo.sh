#!/bin/bash

# ZjShot 演示脚本

echo "=========================================="
echo "  ZjShot Screenshot Tool Demo"
echo "=========================================="
echo ""

# 检查是否已编译
if [ ! -f "target/release/zjshot" ]; then
    echo "Building ZjShot..."
    cargo build --release
    if [ $? -ne 0 ]; then
        echo "Build failed!"
        exit 1
    fi
fi

echo "ZjShot is ready!"
echo ""
echo "Starting ZjShot in background..."
echo ""

# 启动程序
./target/release/zjshot &
PID=$!

echo "ZjShot started with PID: $PID"
echo ""
echo "Try these shortcuts:"
echo "  Ctrl + Up     - Standard screenshot"
echo "  Ctrl + Down   - Pin screenshot"
echo "  Ctrl + Right  - OCR"
echo "  Ctrl + Left   - History"
echo ""
echo "Press Enter to stop ZjShot..."
read

# 停止程序
kill $PID 2>/dev/null

echo "ZjShot stopped."
