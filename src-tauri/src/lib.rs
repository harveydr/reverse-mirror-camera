// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use base64::decode;
use std::fs::write;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn save_image(file_path: &str, base64: &str) -> Result<(), String> {
    // 解码 base64 数据
    let decoded = decode(base64).map_err(|e| format!("Failed to decode base64: {}", e))?;
    
    // 写入文件
    write(file_path, decoded).map_err(|e| format!("Failed to write file: {}", e))?;
    
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![greet, save_image])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
