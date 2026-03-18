@echo off
:: ZjShot Release Build Script for Windows
:: 用于构建优化的发布版本

setlocal enabledelayedexpansion

echo ==========================================
echo   ZjShot Release Builder (Windows)
echo ==========================================
echo.

:: 获取脚本所在目录
set "SCRIPT_DIR=%~dp0"
set "PROJECT_DIR=%SCRIPT_DIR%.."

cd /d "%PROJECT_DIR%"

:: 检查 assets 目录
echo Checking assets...
if not exist "assets" (
    echo [WARNING] Assets directory not found! Creating...
    mkdir assets
)

:: 检查模型文件
set MISSING_MODELS=0
if not exist "assets\ch_det_v4.onnx" (
    echo [MISSING] assets\ch_det_v4.onnx
    set MISSING_MODELS=1
)
if not exist "assets\ch_rec_v4.onnx" (
    echo [MISSING] assets\ch_rec_v4.onnx
    set MISSING_MODELS=1
)
if not exist "assets\ppocr_keys_v1.txt" (
    echo [MISSING] assets\ppocr_keys_v1.txt
    set MISSING_MODELS=1
)

if %MISSING_MODELS%==1 (
    echo.
    echo OCR models are missing. You can download them using:
    echo   .\scripts\download_models.bat
    echo.
    echo Or download manually from:
    echo   - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_det_infer.tar
    echo   - https://paddleocr.bj.bcebos.com/PP-OCRv4/chinese/ch_PP-OCRv4_rec_infer.tar
    echo.
    echo Continue building without OCR models? [Y/N]
    set /p response=
    if /I not "!response!"=="Y" exit /b 1
) else (
    echo [OK] All required models found
)

:: 检查 Rust
echo.
echo Checking Rust installation...
rustc --version >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Rust is not installed!
    echo Please install Rust from: https://rustup.rs/
    exit /b 1
)
echo [OK] Rust found: 
rustc --version

:: 清理之前的构建
echo.
echo Cleaning previous build...
cargo clean
if errorlevel 1 (
    echo [WARNING] Clean failed, continuing anyway...
)

:: 编译发布版本
echo.
echo Building release version...
echo This may take several minutes...

:: 使用 release 配置（Windows 暂不支持自定义 profile）
cargo build --release
if errorlevel 1 (
    echo.
    echo ==========================================
    echo   Build Failed!
    echo ==========================================
    exit /b 1
)

set "TARGET_BINARY=target\release\zjshot.exe"

if not exist "%TARGET_BINARY%" (
    echo [ERROR] Binary not found!
    exit /b 1
)

echo.
echo [OK] Build successful!

:: 尝试使用 UPX 压缩
echo.
echo Checking for UPX...
upx --version >nul 2>&1
if not errorlevel 1 (
    echo Compressing with UPX...
    copy "%TARGET_BINARY%" "%TARGET_BINARY%.backup" >nul
    upx --best --lzma "%TARGET_BINARY%"
    if errorlevel 1 (
        echo [WARNING] UPX compression failed, using original binary
        move /Y "%TARGET_BINARY%.backup" "%TARGET_BINARY%" >nul
    ) else (
        echo [OK] UPX compression successful
        del "%TARGET_BINARY%.backup" >nul 2>&1
    )
) else (
    echo Note: UPX not found. Install UPX for additional compression.
    echo        Download from: https://github.com/upx/upx/releases
)

:: 显示构建结果
echo.
echo ==========================================
echo   Build Complete!
echo ==========================================
echo.
echo Binary: %TARGET_BINARY%
echo.

:: 文件大小
for %%I in ("%TARGET_BINARY%") do (
    set "FILE_SIZE=%%~zI"
)
echo File size: %FILE_SIZE% bytes

:: 人类可读格式
powershell -Command "
    $size = %FILE_SIZE%
    $units = @('B', 'KB', 'MB', 'GB')
    $unitIndex = 0
    while ($size -ge 1024 -and $unitIndex -lt 3) {
        $size = $size / 1024
        $unitIndex++
    }
    Write-Host ('File size: {0:N2} {1}' -f $size, $units[$unitIndex])
"

:: 文件版本信息
echo.
echo File info:
powershell -Command "(Get-Item '%TARGET_BINARY%').VersionInfo | Select-Object FileVersion, ProductVersion | Format-List"

:: 校验和
echo.
echo Checksums:
certutil -hashfile "%TARGET_BINARY%" SHA256 | findstr /v "CertUtil"
certutil -hashfile "%TARGET_BINARY%" MD5 | findstr /v "CertUtil"

echo.
echo ==========================================
echo Next steps:
echo   - Run: %TARGET_BINARY%
echo   - The binary can be distributed directly
echo ==========================================

pause
