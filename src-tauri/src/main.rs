// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, State};
use std::sync::Arc;
use tokio::sync::Mutex;

mod database;
use database::{Database, TradeWithAsset};

type DbState = Arc<Mutex<Option<Database>>>;

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn init_database(db_state: State<'_, DbState>) -> Result<String, String> {
    let database = Database::new().await.map_err(|e| e.to_string())?;

    let mut db_guard = db_state.lock().await;
    *db_guard = Some(database);

    Ok("Database initialized successfully".to_string())
}

#[tauri::command]
async fn create_asset(
    db_state: State<'_, DbState>,
    symbol: String,
    venue: String,
    asset_type: String,
    name: Option<String>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_asset(&symbol, &venue, &asset_type, name.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_trade(
    db_state: State<'_, DbState>,
    asset_id: i64,
    opened_at: String,
    direction: String,
    market_type: String,
    notes: Option<String>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_trade(asset_id, &opened_at, &direction, &market_type, notes.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_trades(
    db_state: State<'_, DbState>,
    limit: Option<i64>,
    market_type_filter: Option<String>,
) -> Result<Vec<TradeWithAsset>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trades(limit, market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(None)) as DbState)
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_window("main").unwrap();
                window.open_devtools();
            }

            // Initialize database
            let handle = app.handle();
            tauri::async_runtime::spawn(async move {
                let db_state: State<DbState> = handle.state();
                let _ = init_database(db_state).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            init_database,
            create_asset,
            create_trade,
            get_trades
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}