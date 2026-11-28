#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs, path::PathBuf};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const APP_TITLE: &str = "Corex-Xorion";
const APP_VERSION: &str = "1.1.0";
const APP_URL: &str = "https://perchance.org/corex-xorion";

fn resource_path(app: &tauri::AppHandle, relative_path: &str) -> PathBuf {
    app.path()
        .resource_dir()
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default())
        .join(relative_path)
}

fn configure_browser_arguments(app: &tauri::AppHandle) {
    let disabled_file = resource_path(app, "ressources/disabled");

    if let Ok(contents) = fs::read_to_string(disabled_file) {
        let arguments = contents
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| if line.starts_with("--") { line.to_owned() } else { format!("--{line}") })
            .collect::<Vec<_>>()
            .join(" ");

        if !arguments.is_empty() {
            unsafe {
                std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", arguments);
            }
        }
    }
}

fn create_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    let app_handle = app.clone();
    let builder = WebviewWindowBuilder::new(
        app,
        "main",
        WebviewUrl::External(APP_URL.parse().expect("Invalid application URL")),
    )
    .title(APP_TITLE)
    .inner_size(1000.0, 700.0)
    .min_inner_size(700.0, 550.0)
    .resizable(true)
    .user_agent(&format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36 Corex-Xorion/{APP_VERSION}"
    ))
    .initialization_script(include_str!("../../index.js"))
    .on_navigation(move |url| {
        let is_perchance = url.host_str() == Some("perchance.org")
            || url.host_str().is_some_and(|host| host.ends_with(".perchance.org"));

        if !is_perchance {
            let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
        }

        is_perchance
    });

    builder.build()?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            } else {
                let _ = create_main_window(app);
            }
        }))
        .setup(|app| {
            configure_browser_arguments(app.handle());
            create_main_window(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Corex-Xorion");
}
