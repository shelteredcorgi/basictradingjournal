// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, State, AppHandle};
use std::sync::Arc;
use std::path::PathBuf;
use std::fs;
use tokio::sync::Mutex;

mod database;
mod price_engine;
mod providers;

use database::{Database, TradeWithAsset, TradeAnalytics, TradeWithLegs, TradeLeg, Strategy, MistakeCategory, TradeWithDetails, Screenshot, UserStats, Achievement, UserAchievement, UserPreferences};
use price_engine::{PriceEngine, ProviderConfig, Price};
use providers::{YahooFinanceProvider, CryptoProvider, PolymarketProvider, KalshiProvider};
use providers::hyperliquid::HyperliquidClient;

type DbState = Arc<Mutex<Option<Database>>>;
type PriceEngineState = Arc<Mutex<Option<PriceEngine>>>;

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
async fn init_price_engine(price_engine_state: State<'_, PriceEngineState>) -> Result<String, String> {
    let mut engine = PriceEngine::new();

    // Add Yahoo Finance provider
    let yahoo_config = ProviderConfig {
        name: "yahoo_finance".to_string(),
        enabled: true,
        priority: 1,
        api_key: None,
        rate_limit: Some(60),
        timeout_ms: 5000,
        custom_settings: std::collections::HashMap::new(),
    };
    engine.add_provider(Box::new(YahooFinanceProvider::new()), yahoo_config);

    // Add CoinGecko crypto provider
    let crypto_config = ProviderConfig {
        name: "coingecko".to_string(),
        enabled: true,
        priority: 2,
        api_key: None,
        rate_limit: Some(50),
        timeout_ms: 5000,
        custom_settings: std::collections::HashMap::new(),
    };
    engine.add_provider(Box::new(CryptoProvider::new()), crypto_config);

    // Add Polymarket provider
    let polymarket_config = ProviderConfig {
        name: "polymarket".to_string(),
        enabled: true,
        priority: 3,
        api_key: None,
        rate_limit: Some(100),
        timeout_ms: 10000,
        custom_settings: std::collections::HashMap::new(),
    };
    engine.add_provider(Box::new(PolymarketProvider::new()), polymarket_config);

    // Add Kalshi provider
    let kalshi_config = ProviderConfig {
        name: "kalshi".to_string(),
        enabled: true,
        priority: 4,
        api_key: None,
        rate_limit: Some(100),
        timeout_ms: 10000,
        custom_settings: std::collections::HashMap::new(),
    };
    engine.add_provider(Box::new(KalshiProvider::new()), kalshi_config);

    let mut engine_guard = price_engine_state.lock().await;
    *engine_guard = Some(engine);

    Ok("Price engine initialized successfully".to_string())
}

#[tauri::command]
async fn get_current_price(
    price_engine_state: State<'_, PriceEngineState>,
    symbol: String,
    venue: String,
    asset_type: String,
) -> Result<Price, String> {
    let engine_guard = price_engine_state.lock().await;
    let engine = engine_guard.as_ref().ok_or("Price engine not initialized")?;

    engine
        .get_price(&symbol, &venue, &asset_type)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_multiple_prices(
    price_engine_state: State<'_, PriceEngineState>,
    symbols: Vec<(String, String, String)>,
) -> Result<Vec<Price>, String> {
    let engine_guard = price_engine_state.lock().await;
    let engine = engine_guard.as_ref().ok_or("Price engine not initialized")?;

    engine
        .get_prices(&symbols)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cache_price(
    db_state: State<'_, DbState>,
    asset_id: i64,
    price: f64,
    probability: Option<f64>,
    source: String,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .cache_price(asset_id, price, probability, &source)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Price cached successfully".to_string())
}

#[tauri::command]
async fn get_provider_settings(
    db_state: State<'_, DbState>,
) -> Result<Vec<(String, String)>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    let settings = sqlx::query_as::<_, (String, String)>(r#"
        SELECT key, value FROM settings
        WHERE key LIKE 'provider_%'
        ORDER BY key
    "#)
    .fetch_all(&database.pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(settings)
}

#[tauri::command]
async fn update_provider_setting(
    db_state: State<'_, DbState>,
    key: String,
    value: String,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    sqlx::query(r#"
        INSERT OR REPLACE INTO settings (key, value)
        VALUES (?, ?)
    "#)
    .bind(&key)
    .bind(&value)
    .execute(&database.pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok("Setting updated successfully".to_string())
}

#[tauri::command]
async fn create_trade_leg(
    db_state: State<'_, DbState>,
    trade_id: i64,
    side: String,
    qty: f64,
    price: f64,
    at: String,
    fees: Option<f64>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_trade_leg(trade_id, &side, qty, price, &at, fees)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_trade_legs(
    db_state: State<'_, DbState>,
    trade_id: i64,
) -> Result<Vec<TradeLeg>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trade_legs(trade_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_trade_analytics(
    db_state: State<'_, DbState>,
    market_type_filter: Option<String>,
) -> Result<TradeAnalytics, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trade_analytics(market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_trades_with_legs(
    db_state: State<'_, DbState>,
    market_type_filter: Option<String>,
) -> Result<Vec<TradeWithLegs>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trades_with_legs(market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_trades_csv(
    db_state: State<'_, DbState>,
    market_type_filter: Option<String>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    let trades_with_legs = database
        .get_trades_with_legs(market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    // Generate CSV content
    let mut csv_content = String::new();
    csv_content.push_str("Trade ID,Symbol,Asset Type,Market Type,Direction,Opened At,Closed At,Status,Net P&L,Gross P&L,Total Fees,Notes\n");

    for trade_with_legs in trades_with_legs {
        let trade = &trade_with_legs.trade;
        let legs = &trade_with_legs.legs;

        // Calculate P&L
        let (gross_pnl, net_pnl, total_fees) = calculate_trade_pnl_simple(legs);

        let status = if trade.closed_at.is_some() { "Closed" } else { "Open" };
        let closed_at = trade.closed_at.as_deref().unwrap_or("N/A");

        csv_content.push_str(&format!(
            "{},{},{},{},{},{},{},{},{:.2},{:.2},{:.2},\"{}\"\n",
            trade.id,
            trade.symbol,
            trade.asset_type,
            trade.market_type,
            trade.direction,
            trade.opened_at,
            closed_at,
            status,
            net_pnl,
            gross_pnl,
            total_fees,
            trade.notes.as_deref().unwrap_or("").replace('"', "\"\"")
        ));
    }

    Ok(csv_content)
}

#[tauri::command]
async fn find_open_position(
    db_state: State<'_, DbState>,
    asset_id: i64,
    direction: String,
) -> Result<Option<TradeWithAsset>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .find_open_position(asset_id, &direction)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_to_position(
    db_state: State<'_, DbState>,
    trade_id: i64,
    additional_quantity: f64,
    entry_price: f64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .add_to_position(trade_id, additional_quantity, entry_price)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Position updated successfully".to_string())
}

// Phase 4: Strategy Management Commands
#[tauri::command]
async fn create_strategy(
    db_state: State<'_, DbState>,
    name: String,
    description: Option<String>,
    market_type: String,
    default_position_size: Option<f64>,
    default_stop_loss: Option<f64>,
    default_take_profit: Option<f64>,
    tags: Option<String>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_strategy(&name, description.as_deref(), &market_type, default_position_size, default_stop_loss, default_take_profit, tags.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_strategies(
    db_state: State<'_, DbState>,
    market_type_filter: Option<String>,
) -> Result<Vec<Strategy>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_strategies(market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_strategy(
    db_state: State<'_, DbState>,
    id: i64,
    name: String,
    description: Option<String>,
    market_type: String,
    default_position_size: Option<f64>,
    default_stop_loss: Option<f64>,
    default_take_profit: Option<f64>,
    tags: Option<String>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .update_strategy(id, &name, description.as_deref(), &market_type, default_position_size, default_stop_loss, default_take_profit, tags.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    Ok("Strategy updated successfully".to_string())
}

#[tauri::command]
async fn delete_strategy(
    db_state: State<'_, DbState>,
    id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .delete_strategy(id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Strategy deleted successfully".to_string())
}

// Phase 4: Mistake Taxonomy Commands
#[tauri::command]
async fn create_mistake_category(
    db_state: State<'_, DbState>,
    name: String,
    description: Option<String>,
    severity: String,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_mistake_category(&name, description.as_deref(), &severity)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mistake_categories(
    db_state: State<'_, DbState>,
) -> Result<Vec<MistakeCategory>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_mistake_categories()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn assign_mistake_to_trade(
    db_state: State<'_, DbState>,
    trade_id: i64,
    mistake_category_id: i64,
    notes: Option<String>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .assign_mistake_to_trade(trade_id, mistake_category_id, notes.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    Ok("Mistake assigned to trade successfully".to_string())
}

// Phase 4: Trade Metrics Commands
#[tauri::command]
async fn update_trade_metrics(
    db_state: State<'_, DbState>,
    trade_id: i64,
    mae: Option<f64>,
    mfe: Option<f64>,
    entry_efficiency: Option<f64>,
    exit_efficiency: Option<f64>,
    hold_time_minutes: Option<i64>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .update_trade_metrics(trade_id, mae, mfe, entry_efficiency, exit_efficiency, hold_time_minutes)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Trade metrics updated successfully".to_string())
}

#[tauri::command]
async fn get_trade_with_details(
    db_state: State<'_, DbState>,
    trade_id: i64,
) -> Result<TradeWithDetails, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trade_with_details(trade_id)
        .await
        .map_err(|e| e.to_string())
}

// Phase 4: Fee Template Commands
#[tauri::command]
async fn create_fee_template(
    db_state: State<'_, DbState>,
    name: String,
    asset_type: String,
    venue: String,
    fee_type: String,
    rate: f64,
    minimum: Option<f64>,
    maximum: Option<f64>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_fee_template(&name, &asset_type, &venue, &fee_type, rate, minimum, maximum)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_fee_templates(
    db_state: State<'_, DbState>,
    asset_type: Option<String>,
    venue: Option<String>,
) -> Result<Vec<(i64, String, String, String, String, f64, Option<f64>, Option<f64>)>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_fee_templates(asset_type.as_deref(), venue.as_deref())
        .await
        .map_err(|e| e.to_string())
}

// Image storage commands
#[tauri::command]
async fn save_image(
    app_handle: AppHandle,
    db_state: State<'_, DbState>,
    trade_id: i64,
    image_data: Vec<u8>,
    file_name: String,
    caption: Option<String>,
) -> Result<String, String> {
    // Get the app data directory for storing images
    let app_data_dir = app_handle
        .path_resolver()
        .app_data_dir()
        .ok_or("Failed to resolve app data directory")?;

    let images_dir = app_data_dir.join("images");

    // Create images directory if it doesn't exist
    if !images_dir.exists() {
        fs::create_dir_all(&images_dir).map_err(|e| e.to_string())?;
    }

    // Generate unique filename with timestamp to avoid conflicts
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S_%3f").to_string();
    let file_path_buf = PathBuf::from(&file_name);
    let file_extension = file_path_buf
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png");
    let unique_filename = format!("trade_{}_{}.{}", trade_id, timestamp, file_extension);
    let file_path = images_dir.join(&unique_filename);

    // Write the image data to file
    fs::write(&file_path, image_data).map_err(|e| e.to_string())?;

    // Store the file reference in database
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    let file_path_str = file_path.to_string_lossy().to_string();
    database
        .create_screenshot(trade_id, &file_path_str, caption.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    Ok(file_path_str)
}

#[tauri::command]
async fn get_trade_images(
    db_state: State<'_, DbState>,
    trade_id: i64,
) -> Result<Vec<Screenshot>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trade_screenshots(trade_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_trade_image(
    db_state: State<'_, DbState>,
    screenshot_id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    // Get the screenshot record to find the file path
    let screenshot = database
        .get_screenshot_by_id(screenshot_id)
        .await
        .map_err(|e| e.to_string())?;

    // Delete the file from filesystem
    if let Err(e) = fs::remove_file(&screenshot.file_path) {
        eprintln!("Warning: Failed to delete image file {}: {}", screenshot.file_path, e);
    }

    // Delete the database record
    database
        .delete_screenshot(screenshot_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Image deleted successfully".to_string())
}

#[tauri::command]
async fn read_image_file(file_path: String) -> Result<Vec<u8>, String> {
    fs::read(&file_path).map_err(|e| format!("Failed to read image file: {}", e))
}

// Helper function for P&L calculation
fn calculate_trade_pnl_simple(legs: &[TradeLeg]) -> (f64, f64, f64) {
    let mut position = 0.0;
    let mut total_cost = 0.0;
    let mut total_fees = 0.0;
    let mut realized_pnl = 0.0;

    for leg in legs {
        total_fees += leg.fees.unwrap_or(0.0);

        if leg.side == "buy" {
            position += leg.qty;
            total_cost += leg.qty * leg.price;
        } else if leg.side == "sell" {
            if position > 0.0 {
                let avg_cost_per_share = total_cost / position;
                let shares_being_sold = leg.qty.min(position);
                let proceeds_from_sale = shares_being_sold * leg.price;
                let cost_of_shares_sold = shares_being_sold * avg_cost_per_share;

                realized_pnl += proceeds_from_sale - cost_of_shares_sold;
                position -= shares_being_sold;
                total_cost -= cost_of_shares_sold;
            }
        }
    }

    let gross_pnl = realized_pnl;
    let net_pnl = gross_pnl - total_fees;

    (gross_pnl, net_pnl, total_fees)
}

// Background price refresher
async fn start_price_refresher(
    db_state: Arc<Mutex<Option<Database>>>,
    price_engine_state: Arc<Mutex<Option<PriceEngine>>>,
) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300)); // Refresh every 5 minutes

    loop {
        interval.tick().await;

        // Get all unique assets from open trades
        let symbols_to_refresh = {
            let db_guard = db_state.lock().await;
            if let Some(database) = db_guard.as_ref() {
                match database.get_open_trade_symbols().await {
                    Ok(symbols) => symbols,
                    Err(e) => {
                        eprintln!("Failed to get open trade symbols: {}", e);
                        continue;
                    }
                }
            } else {
                continue;
            }
        };

        if symbols_to_refresh.is_empty() {
            continue;
        }

        // Get prices for all symbols
        let prices = {
            let engine_guard = price_engine_state.lock().await;
            if let Some(engine) = engine_guard.as_ref() {
                match engine.get_prices(&symbols_to_refresh).await {
                    Ok(prices) => prices,
                    Err(e) => {
                        eprintln!("Failed to get prices: {}", e);
                        continue;
                    }
                }
            } else {
                continue;
            }
        };

        // Cache the prices
        {
            let db_guard = db_state.lock().await;
            if let Some(database) = db_guard.as_ref() {
                for price in prices {
                    match database.get_asset_id(&price.symbol, &"AUTO", &price.market_type).await {
                        Ok(asset_id) => {
                            let _ = database.cache_price(
                                asset_id,
                                price.price,
                                price.probability,
                                &price.source,
                            ).await;
                        }
                        Err(e) => {
                            eprintln!("Failed to get asset ID for {}: {}", price.symbol, e);
                        }
                    }
                }
            }
        }

        println!("Refreshed prices for {} symbols", symbols_to_refresh.len());
    }
}

// Background Hyperliquid sync task
async fn start_hyperliquid_sync(db_state: Arc<Mutex<Option<Database>>>) {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60)); // Check every minute

    loop {
        interval.tick().await;

        // Get all wallets that need syncing
        let wallets_to_sync = {
            let db_guard = db_state.lock().await;
            if let Some(database) = db_guard.as_ref() {
                match database.get_hyperliquid_wallets().await {
                    Ok(wallets) => wallets
                        .into_iter()
                        .filter(|(_, _, _, sync_enabled, sync_interval_minutes, last_sync_at)| {
                            if !sync_enabled {
                                return false;
                            }
                            
                            // Check if enough time has passed
                            if let Some(last_sync) = last_sync_at {
                                if let Ok(last_sync_time) = chrono::DateTime::parse_from_rfc3339(last_sync) {
                                    let now = chrono::Utc::now();
                                    // Convert FixedOffset to Utc for comparison
                                    let last_sync_utc = last_sync_time.with_timezone(&chrono::Utc);
                                    let elapsed = (now - last_sync_utc).num_minutes();
                                    return elapsed >= *sync_interval_minutes as i64;
                                }
                            }
                            
                            true // Sync if never synced
                        })
                        .collect::<Vec<_>>(),
                    Err(e) => {
                        eprintln!("Failed to get Hyperliquid wallets: {}", e);
                        vec![]
                    }
                }
            } else {
                vec![]
            }
        };

        // Sync each wallet (call the sync command)
        for (wallet_id, _, _, _, _, _) in wallets_to_sync {
            let db_state_clone = db_state.clone();
            
            tauri::async_runtime::spawn(async move {
                // Use the sync command which handles full sync logic
                let result = sync_hyperliquid_wallet_internal(&db_state_clone, wallet_id).await;
                match result {
                    Ok(msg) => println!("Background sync successful for wallet {}: {}", wallet_id, msg),
                    Err(e) => eprintln!("Background sync failed for wallet {}: {}", wallet_id, e),
                }
            });
        }
    }
}

// Internal sync function (used by both command and background task)
async fn sync_hyperliquid_wallet_internal(
    db_state: &Arc<Mutex<Option<Database>>>,
    wallet_id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    // Get wallet address
    let address = database
        .get_wallet_address(wallet_id)
        .await
        .map_err(|e| e.to_string())?;

    drop(db_guard); // Release lock before async operations

    // Initialize Hyperliquid client
    let mut client = HyperliquidClient::new();

    // Fetch user state and fills
    let user_state = client.get_user_state(&address)
        .await
        .map_err(|e| format!("Failed to fetch user state: {}", e))?;

    let fills = client.get_user_fills_24h(&address)
        .await
        .map_err(|e| format!("Failed to fetch fills: {}", e))?;

    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    // Process positions and create/update trades
    let mut synced_count = 0;
    let mut client_mut = HyperliquidClient::new();

    for asset_position in user_state.asset_positions {
        let position = asset_position.position;
        
        // Skip if position size is 0
        if position.szi == 0.0 {
            continue;
        }

        // Resolve asset name
        let asset_name = client_mut.resolve_asset_name(&position.coin)
            .await
            .map_err(|e| format!("Failed to resolve asset name: {}", e))?;

        // Determine direction
        let direction = if position.szi > 0.0 { "long" } else { "short" };

        // Create or find existing trade
        let asset_id = database
            .create_asset(&asset_name, "HYPERLIQUID", "crypto", None)
            .await
            .map_err(|e| e.to_string())?;

        // Check for existing open position
        let existing_position = database
            .find_open_position(asset_id, direction)
            .await
            .map_err(|e| e.to_string())?;

        if let Some(existing) = existing_position {
            // Update existing position
            database
                .add_to_position(existing.id, position.szi.abs(), position.entry_px)
                .await
                .map_err(|e| e.to_string())?;
        } else {
            // Create new trade
            let trade_id = database
                .create_trade(
                    asset_id,
                    &chrono::Utc::now().to_rfc3339(),
                    direction,
                    "traditional",
                    Some("Synced from Hyperliquid wallet"),
                    None,
                    Some(position.entry_px),
                    Some(position.szi.abs()),
                )
                .await
                .map_err(|e| e.to_string())?;

            // Create trade leg
            database
                .create_trade_leg(
                    trade_id,
                    if direction == "long" { "buy" } else { "sell" },
                    position.szi.abs(),
                    position.entry_px,
                    &chrono::Utc::now().to_rfc3339(),
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;

            synced_count += 1;
        }
    }

    // Process fills (trade history)
    for fill in fills {
        // Resolve asset name
        let asset_name = client_mut.resolve_asset_name(&fill.coin)
            .await
            .map_err(|e| format!("Failed to resolve asset name: {}", e))?;

        // Create asset
        let asset_id = database
            .create_asset(&asset_name, "HYPERLIQUID", "crypto", None)
            .await
            .map_err(|e| e.to_string())?;

        // Convert timestamp
        let timestamp = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(fill.time)
            .unwrap_or_else(|| chrono::Utc::now())
            .to_rfc3339();

        // Determine direction
        let direction = if fill.side == "B" { "long" } else { "short" };

        // Create trade from fill
        let trade_id = database
            .create_trade(
                asset_id,
                &timestamp,
                direction,
                "traditional",
                Some(&format!("Synced fill from Hyperliquid: {}", fill.dir)),
                None,
                Some(fill.px),
                Some(fill.sz.abs()),
            )
            .await
            .map_err(|e| e.to_string())?;

        // Create trade leg
        database
            .create_trade_leg(
                trade_id,
                if fill.side == "B" { "buy" } else { "sell" },
                fill.sz.abs(),
                fill.px,
                &timestamp,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;

        // Record sync
        database
            .create_trade_sync(wallet_id, Some(trade_id), fill.hash.as_deref())
            .await
            .map_err(|e| e.to_string())?;

        synced_count += 1;
    }

    // Update last sync time
    database
        .update_wallet_last_sync(wallet_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Synced {} trades/positions", synced_count))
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
    leverage: Option<f64>,
    initial_entry_price: Option<f64>,
    initial_position_size: Option<f64>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_trade(asset_id, &opened_at, &direction, &market_type, notes.as_deref(), leverage, initial_entry_price, initial_position_size)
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

// XP System Commands
#[tauri::command]
async fn get_user_stats(
    db_state: State<'_, DbState>,
) -> Result<UserStats, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_user_stats()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_user_achievements(
    db_state: State<'_, DbState>,
) -> Result<Vec<(Achievement, UserAchievement)>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_user_achievements()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn calculate_xp_for_trade(
    db_state: State<'_, DbState>,
    trade_id: i64,
    is_win: bool,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .calculate_xp_for_trade(trade_id, is_win)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_trading_streak(
    db_state: State<'_, DbState>,
    is_win: bool,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .update_trading_streak(is_win)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Trading streak updated successfully".to_string())
}

#[tauri::command]
async fn get_trades_with_stats(
    db_state: State<'_, DbState>,
    market_type_filter: Option<String>,
) -> Result<(Vec<TradeWithAsset>, (i64, i64, i64, i64)), String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trades_with_stats(market_type_filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_trade_follow_up(
    db_state: State<'_, DbState>,
    trade_id: i64,
    follow_up_date: Option<String>,
    reminder_enabled: Option<bool>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .update_trade_follow_up(trade_id, follow_up_date.as_deref(), reminder_enabled)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Follow-up updated successfully".to_string())
}

#[tauri::command]
async fn mark_trade_reviewed(
    db_state: State<'_, DbState>,
    trade_id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .mark_trade_reviewed(trade_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Trade marked as reviewed".to_string())
}

#[tauri::command]
async fn get_trades_needing_follow_up(
    db_state: State<'_, DbState>,
) -> Result<Vec<TradeWithAsset>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_trades_needing_follow_up()
        .await
        .map_err(|e| e.to_string())
}

// Hyperliquid wallet commands
#[tauri::command]
async fn connect_hyperliquid_wallet(
    db_state: State<'_, DbState>,
    address: String,
    name: Option<String>,
) -> Result<i64, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .create_hyperliquid_wallet(&address, name.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_hyperliquid_wallets(
    db_state: State<'_, DbState>,
) -> Result<Vec<(i64, String, Option<String>, bool, i64, Option<String>)>, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_hyperliquid_wallets()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_hyperliquid_wallet(
    db_state: State<'_, DbState>,
    wallet_id: i64,
    name: Option<String>,
    sync_enabled: Option<bool>,
    sync_interval_minutes: Option<i64>,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .update_hyperliquid_wallet(wallet_id, name.as_deref(), sync_enabled, sync_interval_minutes)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Wallet updated successfully".to_string())
}

#[tauri::command]
async fn disconnect_hyperliquid_wallet(
    db_state: State<'_, DbState>,
    wallet_id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .delete_hyperliquid_wallet(wallet_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Wallet disconnected successfully".to_string())
}

#[tauri::command]
async fn sync_hyperliquid_wallet(
    db_state: State<'_, DbState>,
    wallet_id: i64,
) -> Result<String, String> {
    let db_state_arc = db_state.inner().clone();
    sync_hyperliquid_wallet_internal(&db_state_arc, wallet_id).await
}

#[tauri::command]
async fn get_hyperliquid_positions(
    db_state: State<'_, DbState>,
    wallet_id: i64,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    let address = database
        .get_wallet_address(wallet_id)
        .await
        .map_err(|e| e.to_string())?;

    let mut client = HyperliquidClient::new();
    let user_state = client.get_user_state(&address)
        .await
        .map_err(|e| format!("Failed to fetch positions: {}", e))?;

    // Format positions as JSON
    serde_json::to_string(&user_state)
        .map_err(|e| format!("Failed to serialize positions: {}", e))
}

// User Preferences
#[tauri::command]
async fn get_user_preferences(db_state: State<'_, DbState>) -> Result<UserPreferences, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .get_user_preferences()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_user_preferences(
    db_state: State<'_, DbState>,
    preferences: UserPreferences,
) -> Result<String, String> {
    let db_guard = db_state.lock().await;
    let database = db_guard.as_ref().ok_or("Database not initialized")?;

    database
        .save_user_preferences(&preferences)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Preferences saved successfully".to_string())
}

// Database Backup
#[tauri::command]
async fn backup_database(app_handle: AppHandle) -> Result<String, String> {
    use std::path::PathBuf;
    use tauri::api::dialog::blocking::FileDialogBuilder;

    // Get home directory and database path
    let home = dirs::home_dir().ok_or("Failed to get home directory")?;
    let db_path = home.join("TradingJournal").join("journal.db");

    if !db_path.exists() {
        return Err("Database file not found".to_string());
    }

    // Open file save dialog
    let save_path = FileDialogBuilder::new()
        .set_file_name(&format!("trading_journal_backup_{}.db", chrono::Utc::now().format("%Y%m%d_%H%M%S")))
        .save_file();

    if let Some(path) = save_path {
        // Copy database file
        std::fs::copy(&db_path, &path)
            .map_err(|e| format!("Failed to backup database: {}", e))?;

        Ok(format!("Database backed up to: {}", path.display()))
    } else {
        Err("Backup cancelled".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(None)) as DbState)
        .manage(Arc::new(Mutex::new(None)) as PriceEngineState)
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_window("main").unwrap();
                window.open_devtools();
            }

            // Initialize database and price engine
            let handle = app.handle();
            let db_state_clone = app.state::<DbState>().inner().clone();
            let price_engine_state_clone = app.state::<PriceEngineState>().inner().clone();

            tauri::async_runtime::spawn(async move {
                let db_state: State<DbState> = handle.state();
                let price_engine_state: State<PriceEngineState> = handle.state();

                let _ = init_database(db_state).await;
                let _ = init_price_engine(price_engine_state).await;
            });

            // Start background price refresher
            let db_state_for_price = db_state_clone.clone();
            tauri::async_runtime::spawn(async move {
                // Wait a bit for initialization to complete
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                start_price_refresher(db_state_for_price, price_engine_state_clone).await;
            });

            // Start Hyperliquid auto-sync
            tauri::async_runtime::spawn(async move {
                // Wait for initialization
                tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
                start_hyperliquid_sync(db_state_clone).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            init_database,
            init_price_engine,
            get_current_price,
            get_multiple_prices,
            cache_price,
            get_provider_settings,
            update_provider_setting,
            create_asset,
            create_trade,
            get_trades,
            create_trade_leg,
            get_trade_legs,
            get_trade_analytics,
            get_trades_with_legs,
            export_trades_csv,
            find_open_position,
            add_to_position,
            // Phase 4: Strategy Management
            create_strategy,
            get_strategies,
            update_strategy,
            delete_strategy,
            // Phase 4: Mistake Taxonomy
            create_mistake_category,
            get_mistake_categories,
            assign_mistake_to_trade,
            // Phase 4: Trade Metrics
            update_trade_metrics,
            get_trade_with_details,
            // Phase 4: Fee Templates
            create_fee_template,
            get_fee_templates,
            // Image Storage
            save_image,
            get_trade_images,
            delete_trade_image,
            read_image_file,
            // XP System
            get_user_stats,
            get_user_achievements,
            calculate_xp_for_trade,
            update_trading_streak,
            // Optimized queries
            get_trades_with_stats,
            // Follow-up tracking
            update_trade_follow_up,
            mark_trade_reviewed,
            get_trades_needing_follow_up,
            // Hyperliquid integration
            connect_hyperliquid_wallet,
            get_hyperliquid_wallets,
            update_hyperliquid_wallet,
            disconnect_hyperliquid_wallet,
            sync_hyperliquid_wallet,
            get_hyperliquid_positions,
            // User Preferences
            get_user_preferences,
            save_user_preferences,
            // Database Backup
            backup_database
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}