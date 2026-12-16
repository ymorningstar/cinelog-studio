#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use cinelog_core::providers;
use cinelog_core::{Store, Draft, generate, import_zip, letterboxd_url};
use std::sync::Mutex;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

struct AppState { store: Mutex<Store> }

#[tauri::command]
fn import_letterboxd(path: String, state: State<AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let result = import_zip(&*store, &path).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(result).map_err(|e| e.to_string())?)
}

#[tauri::command]
fn films(search: Option<String>, state: State<AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let films = store.films(search.as_deref(), false, 4000).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(films).map_err(|e| e.to_string())?)
}

#[tauri::command]
fn stats(state: State<AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(store.stats().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?)
}

#[tauri::command]
fn drafts(film_id: String, stars: f64, language: String, spoiler: bool, state: State<AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let film = store.film(&film_id).map_err(|e| e.to_string())?.ok_or("film not found")?;
    let items = generate(&film, stars, &language, spoiler);
    Ok(serde_json::json!({"drafts": items, "letterboxd": film.imdb_id.as_deref().map(letterboxd_url)}))
}

#[tauri::command]
fn providers_catalog() -> serde_json::Value { serde_json::to_value(providers::catalog()).unwrap_or_default() }

#[tauri::command]
fn discover_models(provider_id: String, api_key: String, base_url: Option<String>) -> Result<serde_json::Value, String> {
    match providers::discover_models(&provider_id, &api_key, base_url.as_deref()) {
        Ok(models) => Ok(serde_json::json!({"models": models, "source": "live"})),
        Err(error) => Ok(serde_json::json!({"models": providers::curated(&provider_id), "source": "curated", "error": error, "manual_entry": true})),
    }
}

#[tauri::command]
fn ai_drafts(film_id: String, stars: f64, language: String, spoiler: bool, provider_id: String, model: String, api_key: String, state: State<AppState>) -> Result<serde_json::Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let film = store.film(&film_id).map_err(|e| e.to_string())?.ok_or("film not found")?;
    match providers::ai_drafts(&film, stars, &language, spoiler, &provider_id, &model, &api_key, None) {
        Ok(items) => Ok(serde_json::json!({"drafts": items, "ai": true})),
        Err(error) => {
            let items: Vec<Draft> = generate(&film, stars, &language, spoiler);
            Ok(serde_json::json!({"drafts": items, "ai": false, "error": error}))
        }
    }
}

#[tauri::command]
async fn open_letterboxd(app: tauri::AppHandle, imdb_id: String) -> Result<(), String> {
    let url = letterboxd_url(&imdb_id);
    WebviewWindowBuilder::new(&app, format!("letterboxd-{imdb_id}"), WebviewUrl::External(url.parse().map_err(|e| format!("{e:?}"))?))
        .title("Letterboxd — human checkout")
        .inner_size(760.0, 900.0)
        .position(700.0, 80.0)
        .build().map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let path = std::env::var("CINELOG_DB").unwrap_or("cinelog.db".into());
            let store = Store::open(path).expect("open cinelog database");
            app.manage(AppState { store: Mutex::new(store) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![import_letterboxd, films, stats, drafts, providers_catalog, discover_models, ai_drafts, open_letterboxd])
        .run(tauri::generate_context!())
        .expect("error while running cinelog");
}
