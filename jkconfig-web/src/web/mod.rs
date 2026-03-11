//! Web 模块
//!
//! 提供 Web 服务器和相关功能

mod embed;
mod handlers;
mod routes;
mod server;

pub use server::run_server;
