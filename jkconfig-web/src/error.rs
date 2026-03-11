//! 错误类型定义
//!
//! 定义应用中使用的错误类型

use thiserror::Error;

/// 应用错误类型
#[derive(Error, Debug)]
pub enum Error {
    /// IO 错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON 解析错误
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// TOML 解析错误
    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),

    /// TOML 序列化错误
    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    /// 配置文件未找到
    #[error("Config file not found: {0}")]
    ConfigNotFound(String),

    /// Schema 文件未找到
    #[error("Schema file not found: {0}")]
    SchemaNotFound(String),

    /// 不支持的文件类型
    #[error("Unsupported file type: {0}")]
    UnsupportedFileType(String),

    /// 保存配置失败
    #[error("Failed to save config: {0}")]
    SaveFailed(String),

    /// 时间相关错误
    #[error("Time error: {0}")]
    Time(#[from] std::time::SystemTimeError),
}

/// 应用结果类型
pub type Result<T> = std::result::Result<T, Error>;
