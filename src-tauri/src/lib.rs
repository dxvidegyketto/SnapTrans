mod capture;
mod ocr;
mod translate;

use serde::Serialize;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[derive(Clone, Serialize)]
pub struct TranslationResult {
    original: String,
    translated: String,
}

#[tauri::command]
async fn translate_region(
    app: tauri::AppHandle,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    source_lang: String,
    target_lang: String,
) -> Result<TranslationResult, String> {
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.hide();
    }

    println!("Kijelölés: x={x}, y={y}, w={width}, h={height}");

    let png_bytes = capture::capture_region(x, y, width, height)?;
    println!("Kép mérete: {} bájt", png_bytes.len());

    let original = tauri::async_runtime::spawn_blocking(move || ocr::extract_text(&png_bytes))
        .await
        .map_err(|e| format!("Szálkezelési hiba: {e}"))??;
    println!("OCR eredmény: {:?}", original);

    let translated = if original.is_empty() {
        String::new()
    } else {
        translate::translate_text(&original, &source_lang, &target_lang).await?
    };

    let result = TranslationResult {
        original,
        translated,
    };

    let _ = app.emit("translation-result", result.clone());
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }

    Ok(result)
}

#[tauri::command]
fn show_overlay(app: tauri::AppHandle) {
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.show();
        let _ = overlay.set_focus();
    }
}

#[tauri::command]
fn hide_overlay(app: tauri::AppHandle) {
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.hide();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if let Some(overlay) = app.get_webview_window("overlay") {
                            let _ = overlay.show();
                            let _ = overlay.set_focus();
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyT);
            app.global_shortcut().register(shortcut)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            translate_region,
            show_overlay,
            hide_overlay
        ])
        .run(tauri::generate_context!())
        .expect("Hiba a SnapTrans indításakor");
}