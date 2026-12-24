use std::fs;
use std::path::PathBuf;
use tauri::Manager;

fn data_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app_data_dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data dir: {e}"))?;
    Ok(dir.join("sepuluh_jari_data.json"))
}

#[tauri::command]
fn get_os_username() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "Siswa".to_string())
}

#[tauri::command]
fn load_app_data(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let path = data_file_path(&app)?;
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read app data: {e}"))?;
    Ok(Some(content))
}

#[tauri::command]
fn save_app_data(app: tauri::AppHandle, json: String) -> Result<(), String> {
    let path = data_file_path(&app)?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json.as_bytes())
        .map_err(|e| format!("Failed to write temp data: {e}"))?;
    fs::rename(&tmp_path, &path)
        .map_err(|e| format!("Failed to persist data: {e}"))?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_os_username,
            load_app_data,
            save_app_data
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sepuluh Jari");
}
