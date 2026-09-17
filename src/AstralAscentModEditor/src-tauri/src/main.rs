#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod catalog;
mod catalog_edit;
mod commands;
mod config;
mod features;
mod game_data;
mod module_chance;
mod module_list;
mod module_names;
mod module_specs;
mod modules;
mod modules_special;
mod params;
mod plan;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::detect_game_dir,
            commands::load_config,
            commands::save_config,
            commands::config_location,
            commands::verify,
            commands::init_baseline,
            commands::launch_game,
            commands::open_save_dir,
            commands::save_dir_path,
            commands::open_data_file,
            commands::apply_all,
            commands::preview_changes,
            commands::check_patches,
            commands::list_catalog,
            commands::list_options,
            commands::list_modules,
            commands::list_module,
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
