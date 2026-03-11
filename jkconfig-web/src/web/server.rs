//! Web 服务器
//!
//! 启动和运行 axum Web 服务器

use std::net::SocketAddr;

use super::routes::create_routes;
use super::handlers::AppState;
use crate::Jkconfig;

/// 运行 Web 服务器
pub async fn run_server(jkconfig: Jkconfig) -> anyhow::Result<()> {
    // 获取端口号
    let port = jkconfig.port();

    // 创建应用状态
    let state = AppState { jkconfig };

    // 创建路由
    let app = create_routes(state);

    // 绑定地址
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    println!("🚀 Web 服务器启动成功！");
    println!("📍 访问地址: http://localhost:{}", port);
    println!("⏹️  按 Ctrl+C 停止服务器");

    // 启动服务器
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
