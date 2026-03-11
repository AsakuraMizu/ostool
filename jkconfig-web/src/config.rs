//! 配置文件加载和保存
//!
//! 处理配置和 schema 文件的读取与写入

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use serde_json::Value;
use toml;

use crate::error::{Error, Result};

/// 根据配置文件路径生成默认 schema 路径
pub fn default_schema_path(config: &Path) -> PathBuf {
    let binding = config.file_name().unwrap().to_string_lossy();
    let mut name_split = binding.split(".").collect::<Vec<_>>();
    if name_split.len() > 1 {
        name_split.pop();
    }

    let name = format!("{}-schema.json", name_split.join("."));

    if let Some(parent) = config.parent() {
        parent.join(name)
    } else {
        PathBuf::from(name)
    }
}

/// 加载 JSON Schema
pub fn load_schema(path: &Path) -> Result<Value> {
    if !path.exists() {
        return Err(Error::SchemaNotFound(path.display().to_string()));
    }

    let content = fs::read_to_string(path)?;
    let schema: Value = serde_json::from_str(&content)?;
    Ok(schema)
}

/// 加载配置文件
pub fn load_config(path: &Path) -> Result<Option<Value>> {
    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(path)?;

    if content.trim().is_empty() {
        return Ok(None);
    }

    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    let value = match ext {
        "json" => serde_json::from_str(&content)?,
        "toml" | "tml" => {
            let v: toml::Value = toml::from_str(&content)?;
            serde_json::to_value(v)?
        }
        _ => {
            return Err(Error::UnsupportedFileType(ext.to_string()));
        }
    };

    Ok(Some(value))
}

/// 递归删除 JSON Value 中所有 null 字段（TOML 不支持 null）
fn strip_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let cleaned = map
                .into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_nulls(v)))
                .collect();
            Value::Object(cleaned)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(strip_nulls).collect()),
        other => other,
    }
}

/// 保存配置文件
pub fn save_config(path: &Path, value: &Value) -> Result<()> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    let content = match ext {
        "toml" | "tml" => {
            let cleaned = strip_nulls(value.clone());
            toml::to_string_pretty(&cleaned)?
        }
        "json" => serde_json::to_string_pretty(value)?,
        _ => {
            return Err(Error::UnsupportedFileType(ext.to_string()));
        }
    };

    // 创建备份
    if path.exists() {
        let backup_name = format!(
            "bk-{:?}.{}",
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_err(|e| Error::SaveFailed(e.to_string()))?
                .as_secs(),
            ext
        );
        let backup_path = path.with_extension(backup_name);
        fs::copy(path, &backup_path)?;
    }

    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_schema_path() {
        let config = Path::new("config.toml");
        let schema = default_schema_path(config);
        assert_eq!(schema, PathBuf::from("config-schema.json"));
    }

    #[test]
    fn test_default_schema_path_with_dir() {
        let config = Path::new("/some/dir/app.config.toml");
        let schema = default_schema_path(config);
        assert_eq!(schema, PathBuf::from("/some/dir/app.config-schema.json"));
    }
}
