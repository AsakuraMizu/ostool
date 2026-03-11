//! API 处理器
//!
//! 处理 HTTP 请求

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{StatusCode, header},
    response::{IntoResponse, Json, Response},
};
use serde_json::{Value, json};

use crate::Jkconfig;

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub jkconfig: Jkconfig,
}

/// 处理根路径 - 返回嵌入的 index.html
pub async fn root_handler(State(_state): State<AppState>) -> impl IntoResponse {
    let (index_html, _) = super::embed::get_file("index.html")
        .expect("index.html not embedded - this is a build error");

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html")
        .body(Body::from(index_html))
        .unwrap()
}

/// 获取当前配置
pub async fn get_config_handler(State(state): State<AppState>) -> impl IntoResponse {
    let config = state.jkconfig.get_config().await;
    Json(json!({
        "success": true,
        "data": config,
        "path": state.jkconfig.config_path()
    }))
}

/// 更新配置
pub async fn update_config_handler(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    if let Some(config) = payload.get("config") {
        state.jkconfig.update_config(config.clone()).await;
        (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "message": "Configuration updated successfully"
            })),
        )
    } else {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "error": "Missing 'config' field in request"
            })),
        )
    }
}

/// 保存配置到文件
pub async fn save_config_handler(State(state): State<AppState>) -> impl IntoResponse {
    match state.jkconfig.save().await {
        Ok(_) => Json(json!({
            "success": true,
            "message": "Configuration saved successfully"
        })),
        Err(e) => Json(json!({
            "success": false,
            "error": e.to_string()
        })),
    }
}

/// 获取 JSON Schema
pub async fn get_schema_handler(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "success": true,
        "data": state.jkconfig.schema()
    }))
}

/// 健康检查
pub async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "service": "jkconfig-web"
    }))
}

/// SPA fallback - 返回 index.html
pub async fn spa_fallback() -> impl IntoResponse {
    let (index_html, _) = super::embed::get_file("index.html")
        .expect("index.html not embedded - this is a build error");

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html")
        .body(Body::from(index_html))
        .unwrap()
}

/// 静态资源处理器
pub async fn static_handler(AxumPath(path): AxumPath<String>) -> impl IntoResponse {
    let asset_path = format!("assets/{}", path);
    if let Some((data, mime)) = super::embed::get_file(&asset_path) {
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .body(Body::from(data))
            .unwrap_or_else(|_| {
                Response::builder()
                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                    .body(Body::from("Internal error"))
                    .unwrap()
            })
    } else {
        // 对于不存在的文件，返回 index.html (SPA 路由)
        spa_fallback().await.into_response()
    }
}
