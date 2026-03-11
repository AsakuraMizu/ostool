//! 构建脚本
//!
//! 自动构建 Web 前端资源并确保 rust-embed 能找到它们

use std::{
    env,
    path::Path,
    process::{Command, Stdio},
};

fn main() {
    let web_dir = Path::new("web");
    let dist_dir = web_dir.join("dist");

    // 监听前端源文件变化
    println!("cargo:rerun-if-changed={}/src", web_dir.display());
    println!("cargo:rerun-if-changed={}/index.html", web_dir.display());
    println!("cargo:rerun-if-changed={}/package.json", web_dir.display());
    println!(
        "cargo:rerun-if-changed={}/vite.config.ts",
        web_dir.display()
    );
    println!("cargo:rerun-if-changed={}/tsconfig.json", web_dir.display());

    // 检查是否跳过前端构建（可通过 SKIP_FRONTEND=1 环境变量控制）
    if env::var("SKIP_FRONTEND").is_ok() {
        println!("🔧 Skipping frontend build (SKIP_FRONTEND=1)");
        if !dist_dir.exists() {
            panic!(
                "Frontend assets not found and build is skipped. \
                 Either unset SKIP_FRONTEND or build manually: cd web && npm install && npm run build"
            );
        }
        return;
    }

    // 检查 npm 是否可用
    // 尝试 npm 和 npm.cmd (Windows)
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let npm_check = Command::new(npm_cmd)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let npm_available = match npm_check {
        Ok(status) => status.success(),
        Err(_) => {
            // 如果 npm.cmd 失败，尝试 npm
            Command::new("npm")
                .arg("--version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .ok()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    };

    if !npm_available {
        if !dist_dir.exists() {
            panic!(
                "npm not found and frontend assets not built. \
                 Please install Node.js and npm, or build manually: cd web && npm install && npm run build"
            );
        }
        println!("⚠️  npm not found, using existing frontend assets");
        return;
    }

    // 检查是否需要重新构建
    let needs_build = needs_frontend_rebuild(web_dir, &dist_dir);

    if needs_build {
        println!("📦 Building frontend assets...");

        // 执行 npm install
        let install_status = Command::new(npm_cmd)
            .arg("ci")
            .current_dir(web_dir)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status();

        if let Ok(status) = install_status {
            if !status.success() {
                println!("⚠️  npm ci failed, trying npm install...");
                let status = Command::new(npm_cmd)
                    .arg("install")
                    .current_dir(web_dir)
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit())
                    .status()
                    .expect("Failed to run npm install");

                if !status.success() {
                    panic!("npm install failed");
                }
            }
        } else {
            panic!("Failed to run npm install");
        }

        // 执行 npm run build
        let build_status = Command::new(npm_cmd)
            .arg("run")
            .arg("build")
            .current_dir(web_dir)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .expect("Failed to run npm build");

        if !build_status.success() {
            panic!("Frontend build failed");
        }

        println!("✅ Frontend assets built successfully");
    } else {
        println!("✅ Frontend assets up to date");
    }

    // 验证构建产物存在
    if !dist_dir.exists() {
        panic!(
            "Frontend build completed but dist directory not found. \
             Please check the build output above."
        );
    }

    let index_html = dist_dir.join("index.html");
    if !index_html.exists() {
        panic!(
            "Frontend build completed but index.html not found. \
             Please check the Vite configuration."
        );
    }
}

/// 检查是否需要重新构建前端
fn needs_frontend_rebuild(web_dir: &Path, dist_dir: &Path) -> bool {
    // 如果 dist 目录不存在，需要构建
    if !dist_dir.exists() {
        return true;
    }

    // 检查关键源文件是否比 dist 更新
    let source_files = [
        web_dir.join("package.json"),
        web_dir.join("vite.config.ts"),
        web_dir.join("tsconfig.json"),
        web_dir.join("index.html"),
    ];

    // 获取 dist 目录的最后修改时间
    let dist_time = dist_dir.metadata().and_then(|m| m.modified()).ok();

    let dist_time = match dist_time {
        Some(t) => t,
        None => return true,
    };

    // 检查 src 目录下的任何文件
    let src_dir = web_dir.join("src");
    if src_dir.exists() {
        if let Ok(src_entries) = std::fs::read_dir(&src_dir) {
            for entry in src_entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(file_time) = metadata.modified() {
                        if file_time > dist_time {
                            return true;
                        }
                    }
                }
            }
        }
    }

    // 检查关键配置文件
    for file in &source_files {
        if file.exists() {
            if let Ok(metadata) = file.metadata() {
                if let Ok(file_time) = metadata.modified() {
                    if file_time > dist_time {
                        return true;
                    }
                }
            }
        }
    }

    false
}
