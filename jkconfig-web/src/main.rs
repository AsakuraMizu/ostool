//! jkconfig-web CLI
//!
//! Web UI 配置编辑器命令行工具

use clap::Parser;
use jkconfig_web::Jkconfig;
use std::path::PathBuf;

/// jkconfig-web - Web UI 配置编辑器
#[derive(Parser)]
#[command(name = "jkconfig-web")]
#[command(author = "周睿 <zrufo747@outlook.com>")]
#[command(about = "基于 Web UI 的配置编辑器", long_about = None)]
struct Cli {
    /// 配置文件路径
    #[arg(short = 'c', long = "config", default_value = ".config.toml")]
    config: PathBuf,

    /// Schema 文件路径 (默认为配置文件名加 '-schema.json' 后缀)
    #[arg(short = 's', long = "schema")]
    schema: Option<PathBuf>,

    /// 服务器端口
    #[arg(short = 'p', long = "port", default_value = "3000")]
    port: u16,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 解析命令行参数
    let cli = Cli::parse();

    // 确定 schema 文件路径 (在 config_path 移动之前计算)
    let schema_path = if let Some(schema) = cli.schema {
        schema
    } else {
        jkconfig_web::config::default_schema_path(&cli.config)
    };

    // 确定配置文件路径
    let config_path = Some(cli.config);

    // 创建 Jkconfig 实例
    let jkconfig = Jkconfig::from_paths(config_path, schema_path, cli.port)?;

    // 运行 Web 服务器
    jkconfig.run().await?;

    Ok(())
}
