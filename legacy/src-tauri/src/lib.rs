mod config;

use config::{
  convert_config, detect_format, parse_config, serialize_config, ConfigField,
  ConfigFormat, ParseResult, SerializeResult,
};

#[tauri::command]
fn parse_config_content(content: String, format: String) -> ParseResult {
  let config_format = ConfigFormat::from_str(&format).unwrap_or(ConfigFormat::Json);
  parse_config(&content, &config_format)
}

#[tauri::command]
fn serialize_config_content(
  fields: Vec<ConfigField>,
  format: String,
) -> SerializeResult {
  let config_format = ConfigFormat::from_str(&format).unwrap_or(ConfigFormat::Json);
  serialize_config(&fields, &config_format)
}

#[tauri::command]
fn detect_config_format(content: String) -> Option<String> {
  detect_format(&content).map(|f| match f {
    ConfigFormat::Env => "env".to_string(),
    ConfigFormat::Json => "json".to_string(),
    ConfigFormat::Yaml => "yaml".to_string(),
    ConfigFormat::Toml => "toml".to_string(),
  })
}

#[tauri::command]
fn convert_config_format(
  fields: Vec<ConfigField>,
  from_format: String,
  to_format: String,
) -> SerializeResult {
  let from = ConfigFormat::from_str(&from_format).unwrap_or(ConfigFormat::Json);
  let to = ConfigFormat::from_str(&to_format).unwrap_or(ConfigFormat::Json);
  convert_config(&fields, &from, &to)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_clipboard_manager::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_fs::init())
    .invoke_handler(tauri::generate_handler![
      parse_config_content,
      serialize_config_content,
      detect_config_format,
      convert_config_format,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
