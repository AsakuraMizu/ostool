//! 静态资源嵌入
//!
//! 使用 rust-embed 将前端资源嵌入到二进制文件中
//!
//! 注意：修改此文件会触发重新编译以更新嵌入的前端资源

use rust_embed::{EmbeddedFile, RustEmbed};

/// 嵌入的前端资源
#[derive(RustEmbed)]
#[folder = "web/dist/"]
pub struct Assets;

/// 获取嵌入的文件内容
pub fn get_file(path: &str) -> Option<(Vec<u8>, String)> {
    let file: EmbeddedFile = Assets::get(path.trim_start_matches('/'))?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let mime_str = mime.to_string();
    Some((file.data.to_vec(), mime_str))
}

/// 检查文件是否存在
#[allow(dead_code)]
pub fn file_exists(path: &str) -> bool {
    Assets::get(path.trim_start_matches('/')).is_some()
}
