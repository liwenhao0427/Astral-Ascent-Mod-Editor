#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod catalog;
mod commands;
mod features;
mod game_data;
mod params;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::detect_game_dir,
            commands::verify,
            commands::init_baseline,
            commands::launch_game,
            commands::apply_all,
            commands::check_patches,
            commands::list_catalog,
            commands::save_editor_state,
            commands::load_editor_state,
            commands::list_backups,
            commands::create_backup,
            commands::restore_backup,
            commands::restore_all,
            commands::restore_param,
            commands::reveal_in_explorer,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
