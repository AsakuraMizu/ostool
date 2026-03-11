//! # jkconfig-web
//!
//! Web UI 配置编辑器库
//!
//! 提供基于 Web 的 JSON Schema 配置编辑功能

use anyhow::Result;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

pub mod config;
pub mod error;
pub mod web;

pub use error::{Error, Result as WebResult};

use config::{load_config, load_schema, save_config};

/// Web 配置编辑器实例
#[derive(Clone)]
pub struct Jkconfig {
    /// 当前配置值
    config: Arc<RwLock<Option<Value>>>,
    /// JSON Schema
    schema: Value,
    /// 服务器端口
    port: u16,
    /// 配置文件路径
    config_path: PathBuf,
}

impl Jkconfig {
    /// 创建新的 Jkconfig 实例
    pub fn new(
        config: Option<Value>,
        schema: Value,
        port: u16,
        config_path: PathBuf,
    ) -> Result<Self> {
        Ok(Self {
            config: Arc::new(RwLock::new(config)),
            schema,
            port,
            config_path,
        })
    }

    /// 从文件路径创建实例
    pub fn from_paths(
        config_path: Option<PathBuf>,
        schema_path: PathBuf,
        port: u16,
    ) -> Result<Self> {
        let config_file = config_path
            .clone()
            .unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG_PATH));
        let schema = load_schema(&schema_path)?;
        let config = load_config(&config_file)?;

        Ok(Self {
            config: Arc::new(RwLock::new(config)),
            schema,
            port,
            config_path: config_file,
        })
    }

    /// 运行 Web 服务器
    pub async fn run(self) -> Result<()> {
        web::run_server(self).await
    }

    /// 获取当前配置
    pub async fn get_config(&self) -> Option<Value> {
        self.config.read().await.clone()
    }

    /// 获取 schema
    pub fn schema(&self) -> &Value {
        &self.schema
    }

    /// 更新配置
    pub async fn update_config(&self, config: Value) {
        let mut guard = self.config.write().await;
        *guard = Some(config);
    }

    /// 保存配置到文件
    pub async fn save(&self) -> WebResult<()> {
        let guard = self.config.read().await;
        if let Some(ref config) = *guard {
            save_config(&self.config_path, config)?;
        }
        Ok(())
    }

    /// 获取端口号
    pub fn port(&self) -> u16 {
        self.port
    }

    /// 获取配置文件路径
    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }
}

const DEFAULT_CONFIG_PATH: &str = ".config.toml";
