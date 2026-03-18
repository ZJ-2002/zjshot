use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    println!(
        "cargo:warning=Building for {}/{}...",
        target_os, target_arch
    );

    // Windows 平台特化：隐藏控制台窗口
    if target_os == "windows" {
        println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
        println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");
        println!("cargo:warning=Windows subsystem set to WINDOWS (no console)");
    }

    // Linux 平台特化：检查动态库依赖
    if target_os == "linux" {
        // 检查必要的 X11 库
        let x11_status = Command::new("pkg-config")
            .args(["--exists", "x11"])
            .status();

        match x11_status {
            Ok(status) if status.success() => {
                println!("cargo:warning=X11 library found");
                // 添加链接参数
                println!("cargo:rustc-link-lib=X11");
            }
            _ => {
                println!("cargo:warning=X11 library not found via pkg-config, build may fail");
            }
        }

        // 检查 xcb 库（用于现代截图支持）
        let xcb_status = Command::new("pkg-config")
            .args(["--exists", "xcb", "xcb-randr", "xcb-shm", "xcb-xfixes"])
            .status();

        match xcb_status {
            Ok(status) if status.success() => {
                println!("cargo:warning=XCB libraries found");
            }
            _ => {
                println!("cargo:warning=Some XCB libraries may be missing");
            }
        }

        // 检查 OpenCV（用于图像处理）
        let opencv_status = Command::new("pkg-config")
            .args(["--exists", "opencv4"])
            .status();

        match opencv_status {
            Ok(status) if status.success() => {
                println!("cargo:warning=OpenCV 4.x found");
            }
            _ => {
                // 尝试 opencv
                let opencv_old = Command::new("pkg-config")
                    .args(["--exists", "opencv"])
                    .status();

                match opencv_old {
                    Ok(status) if status.success() => {
                        println!("cargo:warning=OpenCV found");
                    }
                    _ => {
                        println!("cargo:warning=OpenCV not found via pkg-config");
                    }
                }
            }
        }
    }

    // macOS 平台特化
    if target_os == "macos" {
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:warning=macOS frameworks linked");
    }

    // 检查 assets 目录是否存在
    let assets_dir = Path::new("assets");
    if !assets_dir.exists() {
        println!("cargo:warning=Assets directory not found! Creating...");
        std::fs::create_dir_all(assets_dir).ok();
    }

    // 资源变更检测 - 当这些文件变化时重新编译
    let resource_files = [
        "assets/ch_det_v4.onnx",
        "assets/ch_rec_v4.onnx",
        "assets/ppocr_keys_v1.txt",
        "assets/icon.png",
        "assets/tray_icon.png",
    ];

    for file in &resource_files {
        let path = Path::new(file);
        if path.exists() {
            println!("cargo:rerun-if-changed={}", file);
        }
    }

    // 配置变更检测
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");

    // 生成构建信息
    let build_time = Command::new("date")
        .args(["+%Y-%m-%d %H:%M:%S"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let git_hash = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let git_dirty = Command::new("git")
        .args(["diff", "--quiet"])
        .status()
        .map(|s| if s.success() { "" } else { "-dirty" })
        .unwrap_or("");

    println!("cargo:rustc-env=BUILD_TIME={}", build_time);
    println!("cargo:rustc-env=GIT_HASH={}{}", git_hash, git_dirty);

    println!("cargo:warning=Build configuration complete!");
}
