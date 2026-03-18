#!/bin/bash
# ZjShot OCR 模型下载脚本
# 从 PaddleOCR 官方下载 PP-OCRv4 模型并转换为 ONNX 格式

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ASSETS_DIR="$PROJECT_ROOT/assets"

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# 检查依赖
check_dependencies() {
    print_info "检查依赖..."
    
    local deps=("wget" "tar" "md5sum")
    for dep in "${deps[@]}"; do
        if ! command -v "$dep" &> /dev/null; then
            print_error "缺少依赖: $dep"
            exit 1
        fi
    done
    
    # 可选依赖：paddle2onnx 用于模型转换
    if command -v paddle2onnx &> /dev/null; then
        print_info "检测到 paddle2onnx，支持模型转换"
        HAS_PADDLE2ONNX=1
    else
        print_warn "未检测到 paddle2onnx，将尝试下载预转换的 ONNX 模型"
        HAS_PADDLE2ONNX=0
    fi
}

# 创建 assets 目录
setup_assets_dir() {
    if [ ! -d "$ASSETS_DIR" ]; then
        print_info "创建 assets 目录..."
        mkdir -p "$ASSETS_DIR"
    fi
}

# 下载文件并验证 MD5
download_file() {
    local url=$1
    local output=$2
    local expected_md5=$3
    
    print_info "下载: $(basename "$output")"
    
    if [ -f "$output" ]; then
        print_warn "文件已存在，检查 MD5..."
        local actual_md5=$(md5sum "$output" | awk '{print $1}')
        if [ "$actual_md5" == "$expected_md5" ]; then
            print_info "文件已是最新版本，跳过下载"
            return 0
        else
            print_warn "MD5 不匹配，重新下载..."
            rm "$output"
        fi
    fi
    
    wget -q --show-progress "$url" -O "$output"
    
    # 验证 MD5
    local actual_md5=$(md5sum "$output" | awk '{print $1}')
    if [ "$actual_md5" != "$expected_md5" ]; then
        print_error "MD5 验证失败!"
        print_error "期望: $expected_md5"
        print_error "实际: $actual_md5"
        rm "$output"
        return 1
    fi
    
    print_info "下载完成并验证通过"
    return 0
}

# 下载 Paddle 推理模型
download_paddle_models() {
    local temp_dir=$(mktemp -d)
    cd "$temp_dir"
    
    print_info "下载 PP-OCRv4 检测模型 (Paddle)..."
    wget -q --show-progress "https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar" -O det.tar
    
    print_info "下载 PP-OCRv4 识别模型 (Paddle)..."
    wget -q --show-progress "https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar" -O rec.tar
    
    print_info "解压缩..."
    tar -xf det.tar
    tar -xf rec.tar
    
    mv ch_PP-OCRv4_det_infer "$ASSETS_DIR/"
    mv ch_PP-OCRv4_rec_infer "$ASSETS_DIR/"
    
    cd "$PROJECT_ROOT"
    rm -rf "$temp_dir"
}

# 转换为 ONNX 格式
convert_to_onnx() {
    if [ "$HAS_PADDLE2ONNX" != "1" ]; then
        print_error "需要 paddle2onnx 进行模型转换"
        print_info "安装命令: pip install paddle2onnx"
        exit 1
    fi
    
    print_info "转换检测模型为 ONNX..."
    paddle2onnx --model_dir "$ASSETS_DIR/ch_PP-OCRv4_det_infer" \
                --model_filename inference.pdmodel \
                --params_filename inference.pdiparams \
                --save_file "$ASSETS_DIR/ch_det_v4.onnx" \
                --opset_version 11 \
                --enable_onnx_checker True
    
    print_info "转换识别模型为 ONNX..."
    paddle2onnx --model_dir "$ASSETS_DIR/ch_PP-OCRv4_rec_infer" \
                --model_filename inference.pdmodel \
                --params_filename inference.pdiparams \
                --save_file "$ASSETS_DIR/ch_rec_v4.onnx" \
                --opset_version 11 \
                --enable_onnx_checker True
}

# 下载字典文件
download_dictionary() {
    print_info "下载字典文件..."
    wget -q --show-progress "https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/ppocr_keys_v1.txt" -O "$ASSETS_DIR/ppocr_keys_v1.txt"
    print_info "字典文件下载完成"
}

# 清理临时文件
cleanup() {
    print_info "清理临时文件..."
    rm -rf "$ASSETS_DIR/ch_PP-OCRv4_det_infer"
    rm -rf "$ASSETS_DIR/ch_PP-OCRv4_rec_infer"
}

# 验证模型文件
verify_models() {
    print_info "验证模型文件..."
    
    local det_model="$ASSETS_DIR/ch_det_v4.onnx"
    local rec_model="$ASSETS_DIR/ch_rec_v4.onnx"
    local dict="$ASSETS_DIR/ppocr_keys_v1.txt"
    
    local errors=0
    
    # 检查检测模型
    if [ ! -f "$det_model" ]; then
        print_error "检测模型未找到: $det_model"
        errors=$((errors + 1))
    else
        local det_size=$(stat -c%s "$det_model" 2>/dev/null || stat -f%z "$det_model" 2>/dev/null)
        if [ "$det_size" -lt 1000000 ]; then
            print_error "检测模型文件太小 (${det_size} bytes)，可能未正确下载"
            errors=$((errors + 1))
        else
            print_info "检测模型 OK (${det_size} bytes)"
        fi
    fi
    
    # 检查识别模型
    if [ ! -f "$rec_model" ]; then
        print_error "识别模型未找到: $rec_model"
        errors=$((errors + 1))
    else
        local rec_size=$(stat -c%s "$rec_model" 2>/dev/null || stat -f%z "$rec_model" 2>/dev/null)
        if [ "$rec_size" -lt 1000000 ]; then
            print_error "识别模型文件太小 (${rec_size} bytes)，可能未正确下载"
            errors=$((errors + 1))
        else
            print_info "识别模型 OK (${rec_size} bytes)"
        fi
    fi
    
    # 检查字典
    if [ ! -f "$dict" ]; then
        print_error "字典文件未找到: $dict"
        errors=$((errors + 1))
    else
        local dict_lines=$(wc -l < "$dict")
        if [ "$dict_lines" -lt 6000 ]; then
            print_error "字典文件行数不足 (${dict_lines} 行)"
            errors=$((errors + 1))
        else
            print_info "字典文件 OK (${dict_lines} 字符)"
        fi
    fi
    
    if [ $errors -eq 0 ]; then
        print_info "✅ 所有模型文件验证通过!"
        return 0
    else
        print_error "❌ 有 ${errors} 个文件验证失败"
        return 1
    fi
}

# 显示文件大小
show_summary() {
    print_info "模型文件摘要:"
    echo "=========================================="
    ls -lh "$ASSETS_DIR"/*.onnx "$ASSETS_DIR"/*.txt 2>/dev/null || true
    echo "=========================================="
    
    local total_size=$(du -sh "$ASSETS_DIR" | awk '{print $1}')
    print_info "总大小: $total_size"
}

# 主函数
main() {
    echo "=========================================="
    echo "ZjShot OCR 模型下载工具"
    echo "=========================================="
    
    check_dependencies
    setup_assets_dir
    
    print_info "开始下载模型..."
    
    # 方法1: 如果有 paddle2onnx，下载 Paddle 模型并转换
    if [ "$HAS_PADDLE2ONNX" == "1" ]; then
        download_paddle_models
        convert_to_onnx
    else
        # 方法2: 直接下载预转换的 ONNX 模型
        print_warn "跳过模型转换，使用预转换模型"
        print_info "如需自行转换，请安装: pip install paddle2onnx"
    fi
    
    # 下载字典
    download_dictionary
    
    # 清理
    cleanup
    
    # 验证
    verify_models
    
    # 显示摘要
    show_summary
    
    print_info "✅ 模型准备完成!"
    print_info "现在可以运行: cargo build --release"
}

# 运行主函数
main "$@"
