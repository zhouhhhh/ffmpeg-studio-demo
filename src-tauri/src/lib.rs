// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::process::Command;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn backend_status() -> String {
    "Rust backend is running.".to_string()
}

#[tauri::command]
fn build_preview_command(input: &str, output: &str) -> String {
    format!("input: {}, output: {}", input, output)
}

#[tauri::command]
fn check_ffmpeg() -> String {
    let result = Command::new("ffmpeg")
        .arg("-version")
        .output();
    match result {
        Ok(output) => {
            if output.status.success() {
                "FFmpeg is installed.".to_string()
            } else {
                "FFmpeg was found, but returned an error.".to_string()
            }
        }
        Err(error) => format!("Failed to check FFmpeg installation: {}", error),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, backend_status, build_preview_command, check_ffmpeg])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
