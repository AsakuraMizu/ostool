//! 路由配置
//!
//! 定义和配置所有 HTTP 路由

use axum::{
    Router,
    routing::{get, post},
};
use tower_http::cors::{Any, CorsLayer};

use super::handlers::{
    AppState, get_config_handler, get_schema_handler, health_check, root_handler,
    save_config_handler, spa_fallback, static_handler, update_config_handler,
};

/// 创建应用路由
pub fn create_routes(state: AppState) -> Router {
    // 配置 CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // 主页面路由
        .route("/", get(root_handler))
        // API 路由
        .route(
            "/api/config",
            get(get_config_handler).post(update_config_handler),
        )
        .route("/api/config/save", post(save_config_handler))
        .route("/api/schema", get(get_schema_handler))
        .route("/api/health", get(health_check))
        // 静态资源路由
        .route("/assets/{*path}", get(static_handler))
        // SPA fallback
        .fallback(spa_fallback)
        // 添加中间件
        .layer(cors)
        // 注入应用状态
        .with_state(state)
}
