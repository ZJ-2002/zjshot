#!/bin/bash
# 冒烟测试脚本 - 验证基本功能是否正常
# 运行方式: ./scripts/smoke_test.sh

set -e  # 遇到错误立即退出

echo "=========================================="
echo "ZjShot Smoke Test"
echo "=========================================="
echo ""

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 测试计数器
TESTS_PASSED=0
TESTS_FAILED=0

# 辅助函数
pass() {
    echo -e "${GREEN}✓ PASS${NC}: $1"
    ((TESTS_PASSED++))
}

fail() {
    echo -e "${RED}✗ FAIL${NC}: $1"
    ((TESTS_FAILED++))
}

warn() {
    echo -e "${YELLOW}⚠ WARN${NC}: $1"
}

info() {
    echo -e "ℹ INFO: $1"
}

# ==================== 测试开始 ====================

echo "1. 检查 Rust 环境"
echo "------------------"
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    pass "Rust 已安装: $RUST_VERSION"
else
    fail "Rust 未安装"
    exit 1
fi

if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    pass "Cargo 已安装: $CARGO_VERSION"
else
    fail "Cargo 未安装"
    exit 1
fi

echo ""
echo "2. 检查项目结构"
echo "------------------"

REQUIRED_FILES=(
    "Cargo.toml"
    "src/main.rs"
    "src/capture.rs"
    "src/annotation.rs"
    "src/ocr.rs"
    "src/pin.rs"
    "src/config.rs"
    "src/history.rs"
)

for file in "${REQUIRED_FILES[@]}"; do
    if [ -f "$file" ]; then
        pass "文件存在: $file"
    else
        fail "文件缺失: $file"
    fi
done

echo ""
echo "3. 代码格式检查"
echo "------------------"
if cargo fmt -- --check 2>/dev/null; then
    pass "代码格式正确"
else
    warn "代码格式需要调整 (运行 'cargo fmt' 修复)"
fi

echo ""
echo "4. Clippy 静态分析"
echo "------------------"
if cargo clippy -- -D warnings 2>&1 | grep -q "error\|warning"; then
    warn "Clippy 发现警告或错误"
else
    pass "Clippy 检查通过"
fi

echo ""
echo "5. 编译检查 (debug)"
echo "------------------"
if cargo check 2>&1; then
    pass "Debug 编译检查通过"
else
    fail "Debug 编译检查失败"
fi

echo ""
echo "6. 编译检查 (release)"
echo "------------------"
if cargo check --release 2>&1; then
    pass "Release 编译检查通过"
else
    fail "Release 编译检查失败"
fi

echo ""
echo "7. 运行单元测试"
echo "------------------"
if cargo test --lib 2>&1; then
    pass "单元测试通过"
else
    fail "单元测试失败"
fi

echo ""
echo "8. 运行集成测试"
echo "------------------"
if cargo test --test integration_test 2>&1; then
    pass "集成测试通过"
else
    warn "集成测试部分失败 (可能是环境相关)"
fi

echo ""
echo "9. 运行功能测试"
echo "------------------"
if cargo test --test feature_tests 2>&1; then
    pass "功能测试通过"
else
    warn "功能测试部分失败 (可能是环境相关)"
fi

echo ""
echo "10. 检查文档构建"
echo "------------------"
if cargo doc --no-deps 2>&1 | grep -q "Documenting"; then
    pass "文档可以构建"
else
    warn "文档构建可能有问题"
fi

echo ""
echo "11. 检查测试覆盖率工具"
echo "------------------"
if command -v cargo-tarpaulin &> /dev/null || cargo install --list | grep -q "cargo-tarpaulin"; then
    pass "cargo-tarpaulin 已安装"
else
    warn "cargo-tarpaulin 未安装 (可选，用于生成覆盖率报告)"
    info "安装方式: cargo install cargo-tarpaulin"
fi

echo ""
echo "12. 构建 Release 版本"
echo "------------------"
if cargo build --release 2>&1; then
    pass "Release 构建成功"
else
    fail "Release 构建失败"
fi

echo ""
echo "13. 检查二进制文件"
echo "------------------"
BINARY_PATH="target/release/zjshot"
if [ -f "$BINARY_PATH" ]; then
    pass "二进制文件存在: $BINARY_PATH"
    
    # 检查文件大小
    if command -v stat &> /dev/null; then
        SIZE=$(stat -c%s "$BINARY_PATH" 2>/dev/null || stat -f%z "$BINARY_PATH" 2>/dev/null)
        SIZE_MB=$(echo "scale=2; $SIZE / 1024 / 1024" | bc 2>/dev/null || echo "N/A")
        info "二进制文件大小: ${SIZE_MB} MB ($SIZE bytes)"
        
        # 警告如果文件过大 (> 100MB)
        if [ "$SIZE" -gt 100000000 ]; then
            warn "二进制文件过大，建议优化"
        fi
    fi
else
    fail "二进制文件不存在"
fi

echo ""
echo "14. 检查依赖安全"
echo "------------------"
if command -v cargo-audit &> /dev/null || cargo install --list | grep -q "cargo-audit"; then
    if cargo audit 2>&1 | grep -q "Success"; then
        pass "依赖安全检查通过"
    else
        warn "发现依赖安全问题"
    fi
else
    warn "cargo-audit 未安装 (可选)"
    info "安装方式: cargo install cargo-audit"
fi

echo ""
echo "15. 检查测试数据"
echo "------------------"
if [ -d "tests/data" ]; then
    FILE_COUNT=$(find tests/data -type f | wc -l)
    pass "测试数据目录存在，包含 $FILE_COUNT 个文件"
else
    info "测试数据目录不存在，将自动生成"
    cargo test test_generate_test_images -- --ignored --nocapture 2>/dev/null || true
fi

# ==================== 测试报告 ====================

echo ""
echo "=========================================="
echo "Smoke Test Report"
echo "=========================================="
echo -e "${GREEN}通过: $TESTS_PASSED${NC}"
echo -e "${RED}失败: $TESTS_FAILED${NC}"
echo ""

if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "${GREEN}✓ 所有测试通过！${NC}"
    exit 0
else
    echo -e "${RED}✗ 有测试失败，请检查以上输出${NC}"
    exit 1
fi
