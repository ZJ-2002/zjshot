#!/bin/bash

# ZJShot OCR 模型下载脚本
# 下载 PP-OCRv4 模型并转换为 ONNX 格式

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ASSETS_DIR="${SCRIPT_DIR}/../assets"
DOWNLOAD_DIR="${SCRIPT_DIR}/../.model_cache"

echo "=========================================="
echo "  ZJShot OCR Model Downloader"
echo "=========================================="

# 创建目录
mkdir -p "${ASSETS_DIR}"
mkdir -p "${DOWNLOAD_DIR}"

echo ""
echo "Step 1: Downloading PP-OCRv4 models..."
echo "------------------------------------------"

# PP-OCRv4 模型下载链接
# 检测模型
det_model_url="https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar"
# 识别模型
rec_model_url="https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar"
# 字典文件
dict_url="https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/ppocr_keys_v1.txt"

# 下载函数
download_file() {
    local url=$1
    local output=$2
    
    if [ -f "$output" ]; then
        echo "  ✓ $output already exists, skipping..."
        return 0
    fi
    
    echo "  Downloading $(basename $output)..."
    if command -v wget &> /dev/null; then
        wget -q --show-progress "$url" -O "$output" || {
            echo "  ✗ Failed to download with wget, trying curl..."
            curl -L -o "$output" "$url" || return 1
        }
    elif command -v curl &> /dev/null; then
        curl -L --progress-bar -o "$output" "$url" || return 1
    else
        echo "  ✗ Error: Neither wget nor curl is installed!"
        exit 1
    fi
    
    echo "  ✓ Downloaded to $output"
}

# 检测并安装 paddle2onnx
install_paddle2onnx() {
    echo ""
    echo "Step 2: Checking paddle2onnx..."
    echo "------------------------------------------"
    
    if command -v paddle2onnx &> /dev/null; then
        echo "  ✓ paddle2onnx is already installed"
        return 0
    fi
    
    echo "  Installing paddle2onnx..."
    
    # 检查 Python 和 pip
    if ! command -v pip3 &> /dev/null && ! command -v pip &> /dev/null; then
        echo "  ✗ Error: pip is not installed!"
        echo "  Please install Python and pip first."
        exit 1
    fi
    
    PIP_CMD=$(command -v pip3 || command -v pip)
    
    # 安装 paddle2onnx
    $PIP_CMD install paddle2onnx --user 2>/dev/null || {
        echo "  Attempting system-wide installation..."
        $PIP_CMD install paddle2onnx || {
            echo "  ✗ Failed to install paddle2onnx"
            exit 1
        }
    }
    
    echo "  ✓ paddle2onnx installed successfully"
}

# 转换模型为 ONNX
convert_to_onnx() {
    local input_dir=$1
    local output_name=$2
    local local_output="${ASSETS_DIR}/${output_name}"
    
    echo "  Converting $(basename $input_dir) to ONNX..."
    
    # 检查 paddle2onnx
    if ! command -v paddle2onnx &> /dev/null; then
        echo "  ✗ paddle2onnx not found in PATH"
        return 1
    fi
    
    # 执行转换
    paddle2onnx --model_dir "$input_dir" \
                --model_filename inference.pdmodel \
                --params_filename inference.pdiparams \
                --save_file "$local_output" \
                --enable_dev_version True \
                --opset_version 11 2>&1 || {
        echo "  ✗ Conversion failed"
        return 1
    }
    
    echo "  ✓ Converted to $local_output"
}

# 下载字典文件
echo ""
echo "Downloading dictionary file..."
download_file "$dict_url" "${ASSETS_DIR}/ppocr_keys_v1.txt"

# 下载检测模型
echo ""
echo "Downloading detection model..."
det_tar="${DOWNLOAD_DIR}/ch_PP-OCRv4_det_infer.tar"
if [ ! -f "$det_tar" ]; then
    download_file "$det_model_url" "$det_tar"
fi

# 解压检测模型
echo ""
echo "Extracting detection model..."
if [ ! -d "${DOWNLOAD_DIR}/ch_PP-OCRv4_det_infer" ]; then
    tar -xf "$det_tar" -C "$DOWNLOAD_DIR"
    echo "  ✓ Extracted detection model"
fi

# 下载识别模型
echo ""
echo "Downloading recognition model..."
rec_tar="${DOWNLOAD_DIR}/ch_PP-OCRv4_rec_infer.tar"
if [ ! -f "$rec_tar" ]; then
    download_file "$rec_model_url" "$rec_tar"
fi

# 解压识别模型
echo ""
echo "Extracting recognition model..."
if [ ! -d "${DOWNLOAD_DIR}/ch_PP-OCRv4_rec_infer" ]; then
    tar -xf "$rec_tar" -C "$DOWNLOAD_DIR"
    echo "  ✓ Extracted recognition model"
fi

# 安装 paddle2onnx
install_paddle2onnx

# 转换为 ONNX
echo ""
echo "Step 3: Converting models to ONNX format..."
echo "------------------------------------------"

# 转换检测模型
if [ ! -f "${ASSETS_DIR}/ch_det_v4.onnx" ] || [ "${DOWNLOAD_DIR}/ch_PP-OCRv4_det_infer/inference.pdmodel" -nt "${ASSETS_DIR}/ch_det_v4.onnx" ]; then
    convert_to_onnx "${DOWNLOAD_DIR}/ch_PP-OCRv4_det_infer" "ch_det_v4.onnx"
else
    echo "  ✓ Detection model (ch_det_v4.onnx) already exists"
fi

# 转换识别模型
if [ ! -f "${ASSETS_DIR}/ch_rec_v4.onnx" ] || [ "${DOWNLOAD_DIR}/ch_PP-OCRv4_rec_infer/inference.pdmodel" -nt "${ASSETS_DIR}/ch_rec_v4.onnx" ]; then
    convert_to_onnx "${DOWNLOAD_DIR}/ch_PP-OCRv4_rec_infer" "ch_rec_v4.onnx"
else
    echo "  ✓ Recognition model (ch_rec_v4.onnx) already exists"
fi

# 清理
echo ""
echo "Step 4: Cleaning up..."
echo "------------------------------------------"
read -p "  Delete downloaded cache files? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    rm -rf "$DOWNLOAD_DIR"
    echo "  ✓ Cache cleaned"
else
    echo "  Cache kept at: $DOWNLOAD_DIR"
fi

# 验证结果
echo ""
echo "=========================================="
echo "  Installation Complete!"
echo "=========================================="
echo ""
echo "Model files in ${ASSETS_DIR}:"
ls -lh "${ASSETS_DIR}"/*.onnx "${ASSETS_DIR}"/*.txt 2>/dev/null || echo "  (Some files may be missing)"
echo ""
echo "Next steps:"
echo "  1. Run 'cargo build' to compile with embedded models"
echo "  2. Run './target/debug/zjshot' to start the application"
echo ""
echo "Note: If models are not found, ensure the assets directory"
echo "      is at the project root and contains valid ONNX files."
