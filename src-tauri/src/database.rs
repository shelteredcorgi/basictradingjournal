use sqlx::{sqlite::SqlitePool, Row};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Asset {
    pub id: i64,
    pub symbol: String,
    pub venue: String,
    pub asset_type: String, // "stock", "crypto", "prediction", "defi"
    pub tick_size: Option<f64>,
    pub lot_size: Option<f64>,
    pub name: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Trade {
    pub id: i64,
    pub asset_id: i64,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub direction: String, // "long", "short", "yes", "no", "stake", "unstake"
    pub strategy_id: Option<i64>,
    pub notes: Option<String>,
    pub market_type: String, // "traditional", "prediction"
    pub leverage: Option<f64>,
    pub avg_entry_price: Option<f64>,
    pub current_position_size: Option<f64>,
    pub liquidation_price: Option<f64>,
    pub follow_up_date: Option<String>,
    pub reminder_enabled: Option<bool>,
    pub last_reviewed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeWithAsset {
    pub id: i64,
    pub asset_id: i64,
    pub symbol: String,
    pub asset_type: String,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub direction: String,
    pub strategy_id: Option<i64>,
    pub notes: Option<String>,
    pub market_type: String,
    pub leverage: Option<f64>,
    pub avg_entry_price: Option<f64>,
    pub current_position_size: Option<f64>,
    pub liquidation_price: Option<f64>,
    pub follow_up_date: Option<String>,
    pub reminder_enabled: Option<bool>,
    pub last_reviewed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeLeg {
    pub id: i64,
    pub trade_id: i64,
    pub side: String, // "buy", "sell"
    pub qty: f64,
    pub price: f64,
    pub at: String,
    pub fees: Option<f64>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct RiskPlan {
    pub id: i64,
    pub trade_id: i64,
    pub stop: Option<f64>,
    pub target: Option<f64>,
    pub planned_r: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeTag {
    pub id: i64,
    pub name: String,
    pub color: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeTagAssignment {
    pub trade_id: i64,
    pub tag_id: i64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Screenshot {
    pub id: i64,
    pub trade_id: i64,
    pub file_path: String,
    pub caption: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct PriceCache {
    pub id: i64,
    pub asset_id: i64,
    pub timestamp: String,
    pub price: f64,
    pub probability: Option<f64>, // For prediction markets
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct PredictionMarket {
    pub id: i64,
    pub market_id: String, // External market ID (Polymarket, Kalshi, etc.)
    pub question: String,
    pub close_date: Option<String>,
    pub resolution: Option<String>,
    pub platform: String, // "polymarket", "kalshi", etc.
    pub asset_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
    pub id: i64,
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserPreferences {
    pub onboarding_completed: bool,
    pub enable_xp_system: bool,
    pub enable_hyperliquid: bool,
    pub enable_nlp_quick_add: bool,
    pub enable_prediction_markets: bool,
    pub show_analytics_by_default: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            enable_xp_system: true,
            enable_hyperliquid: true,
            enable_nlp_quick_add: true,
            enable_prediction_markets: true,
            show_analytics_by_default: true,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeAnalytics {
    pub total_trades: i64,
    pub open_trades: i64,
    pub closed_trades: i64,
    pub traditional_trades: i64,
    pub prediction_trades: i64,
    pub win_rate: f64,
    pub average_return: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub profit_factor: f64,
    pub expectancy: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeWithLegs {
    pub trade: TradeWithAsset,
    pub legs: Vec<TradeLeg>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Strategy {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub market_type: String, // "traditional", "prediction", "both"
    pub default_position_size: Option<f64>,
    pub default_stop_loss: Option<f64>,
    pub default_take_profit: Option<f64>,
    pub tags: Option<String>, // JSON array of tags
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct MistakeCategory {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub severity: String, // "low", "medium", "high", "critical"
    pub color: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeMistake {
    pub id: i64,
    pub trade_id: i64,
    pub category_id: i64,
    pub description: Option<String>,
    pub impact_amount: Option<f64>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TradeMetrics {
    pub id: i64,
    pub trade_id: i64,
    pub mae: Option<f64>, // Maximum Adverse Excursion
    pub mfe: Option<f64>, // Maximum Favorable Excursion
    pub entry_efficiency: Option<f64>, // How close to optimal entry
    pub exit_efficiency: Option<f64>, // How close to optimal exit
    pub hold_time_minutes: Option<i64>,
    pub calculated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct FeeTemplate {
    pub id: i64,
    pub name: String,
    pub asset_type: String, // "stock", "crypto", "prediction", "defi"
    pub venue: String,
    pub fee_structure: String, // JSON describing fee structure
    pub minimum_fee: Option<f64>,
    pub maximum_fee: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeWithDetails {
    pub trade: TradeWithAsset,
    pub legs: Vec<TradeLeg>,
    pub strategy: Option<Strategy>,
    pub mistakes: Vec<TradeMistakeWithCategory>,
    pub metrics: Option<TradeMetrics>,
    pub tags: Vec<TradeTag>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeMistakeWithCategory {
    pub mistake: TradeMistake,
    pub category: MistakeCategory,
}

// XP/Leveling System Structs
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserStats {
    pub id: i64,
    pub level: i64,
    pub current_xp: i64,
    pub total_xp: i64,
    pub xp_to_next_level: i64,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub last_activity_date: Option<String>,
    pub trades_completed: i64,
    pub winning_trades: i64,
    pub losing_trades: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct XPEvent {
    pub id: i64,
    pub user_id: i64, // For future multi-user support, currently always 1
    pub event_type: String, // "trade_win", "trade_loss", "streak_bonus", "achievement"
    pub xp_amount: i64,
    pub trade_id: Option<i64>, // Associated trade if applicable
    pub achievement_id: Option<i64>, // Associated achievement if applicable
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Achievement {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub category: String, // "trading", "streak", "milestone", "special"
    pub condition_type: String, // "trade_count", "win_streak", "profit_threshold", "custom"
    pub condition_value: i64, // The threshold/target value
    pub xp_reward: i64,
    pub icon: String, // ASCII icon representation
    pub rarity: String, // "common", "rare", "epic", "legendary"
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserAchievement {
    pub id: i64,
    pub user_id: i64,
    pub achievement_id: i64,
    pub earned_at: String,
    pub progress: Option<i64>, // Current progress towards achievement
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct StreakEvent {
    pub id: i64,
    pub user_id: i64,
    pub date: String, // Date of activity (YYYY-MM-DD)
    pub event_type: String, // "login", "trade", "both"
    pub created_at: String,
}

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Get home directory using dirs crate (more reliable than tauri::api::path)
        let home = dirs::home_dir()
            .ok_or("Failed to get home directory")?;
        
        let journal_dir = home.join("TradingJournal");

        // Create directory if it doesn't exist
        if !journal_dir.exists() {
            std::fs::create_dir_all(&journal_dir)
                .map_err(|e| format!("Failed to create directory {}: {}", journal_dir.display(), e))?;
        }

        let db_path = journal_dir.join("journal.db");

        // Use absolute path string for sqlite connection
        // sqlx 0.7 requires sqlite:/// prefix for absolute paths on Unix/macOS
        // Add ?mode=rwc to ensure database file is created if it doesn't exist
        let database_url = format!("sqlite:///{}?mode=rwc", db_path.to_string_lossy());

        let pool = SqlitePool::connect(&database_url)
            .await
            .map_err(|e| format!("Failed to connect to database at {}: {} (ensure the directory is writable)", db_path.display(), e))?;

        let db = Database { pool };
        db.run_migrations().await?;

        Ok(db)
    }

    pub async fn run_migrations(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Enable WAL mode for better concurrent access
        sqlx::query("PRAGMA journal_mode = WAL").execute(&self.pool).await?;
        sqlx::query("PRAGMA synchronous = NORMAL").execute(&self.pool).await?;
        sqlx::query("PRAGMA cache_size = 1000000").execute(&self.pool).await?;
        sqlx::query("PRAGMA foreign_keys = ON").execute(&self.pool).await?;
        sqlx::query("PRAGMA temp_store = memory").execute(&self.pool).await?;

        // Create assets table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS assets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                symbol TEXT NOT NULL,
                venue TEXT NOT NULL,
                asset_type TEXT NOT NULL CHECK (asset_type IN ('stock', 'crypto', 'prediction', 'defi')),
                tick_size REAL,
                lot_size REAL,
                name TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(symbol, venue, asset_type)
            )
        "#).execute(&self.pool).await?;

        // Create trades table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trades (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                asset_id INTEGER NOT NULL,
                opened_at TEXT NOT NULL,
                closed_at TEXT,
                direction TEXT NOT NULL CHECK (direction IN ('long', 'short', 'yes', 'no', 'stake', 'unstake')),
                strategy_id INTEGER,
                notes TEXT,
                market_type TEXT NOT NULL CHECK (market_type IN ('traditional', 'prediction')),
                leverage REAL DEFAULT 1.0,
                avg_entry_price REAL,
                current_position_size REAL DEFAULT 0.0,
                liquidation_price REAL,
                follow_up_date TEXT,
                reminder_enabled BOOLEAN DEFAULT 0,
                last_reviewed_at TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (asset_id) REFERENCES assets(id)
            )
        "#).execute(&self.pool).await?;

        // Add follow-up columns if they don't exist (migration for existing databases)
        sqlx::query(r#"
            ALTER TABLE trades ADD COLUMN follow_up_date TEXT
        "#).execute(&self.pool).await.ok();

        sqlx::query(r#"
            ALTER TABLE trades ADD COLUMN reminder_enabled BOOLEAN DEFAULT 0
        "#).execute(&self.pool).await.ok();

        sqlx::query(r#"
            ALTER TABLE trades ADD COLUMN last_reviewed_at TEXT
        "#).execute(&self.pool).await.ok();

        // Create trade_legs table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_legs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                trade_id INTEGER NOT NULL,
                side TEXT NOT NULL CHECK (side IN ('buy', 'sell')),
                qty REAL NOT NULL,
                price REAL NOT NULL,
                at TEXT NOT NULL,
                fees REAL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE
            )
        "#).execute(&self.pool).await?;

        // Create risk_plans table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS risk_plans (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                trade_id INTEGER NOT NULL UNIQUE,
                stop REAL,
                target REAL,
                planned_r REAL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE
            )
        "#).execute(&self.pool).await?;

        // Create trade_tags table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_tags (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                color TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        // Create trade_tag_assignments table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_tag_assignments (
                trade_id INTEGER NOT NULL,
                tag_id INTEGER NOT NULL,
                PRIMARY KEY (trade_id, tag_id),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE,
                FOREIGN KEY (tag_id) REFERENCES trade_tags(id) ON DELETE CASCADE
            )
        "#).execute(&self.pool).await?;

        // Create screenshots table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS screenshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                trade_id INTEGER NOT NULL,
                file_path TEXT NOT NULL,
                caption TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE
            )
        "#).execute(&self.pool).await?;

        // Create prices_cache table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS prices_cache (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                asset_id INTEGER NOT NULL,
                timestamp TEXT NOT NULL,
                price REAL NOT NULL,
                probability REAL, -- For prediction markets
                source TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (asset_id) REFERENCES assets(id),
                UNIQUE(asset_id, timestamp, source)
            )
        "#).execute(&self.pool).await?;

        // Create prediction_markets table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS prediction_markets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                market_id TEXT NOT NULL,
                question TEXT NOT NULL,
                close_date TEXT,
                resolution TEXT,
                platform TEXT NOT NULL CHECK (platform IN ('polymarket', 'kalshi', 'manifold', 'metaculus', 'other')),
                asset_id INTEGER NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (asset_id) REFERENCES assets(id),
                UNIQUE(market_id, platform)
            )
        "#).execute(&self.pool).await?;

        // Create settings table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                key TEXT NOT NULL UNIQUE,
                value TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        // Create strategies table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS strategies (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT,
                market_type TEXT NOT NULL CHECK (market_type IN ('traditional', 'prediction', 'both')),
                default_position_size REAL,
                default_stop_loss REAL,
                default_take_profit REAL,
                tags TEXT, -- JSON array
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        // Create mistake categories table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS mistake_categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT,
                severity TEXT NOT NULL CHECK (severity IN ('low', 'medium', 'high', 'critical')),
                color TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        // Create trade mistakes table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_mistakes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                trade_id INTEGER NOT NULL,
                category_id INTEGER NOT NULL,
                description TEXT,
                impact_amount REAL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE,
                FOREIGN KEY (category_id) REFERENCES mistake_categories(id)
            )
        "#).execute(&self.pool).await?;

        // Create trade metrics table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_metrics (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                trade_id INTEGER NOT NULL UNIQUE,
                mae REAL, -- Maximum Adverse Excursion
                mfe REAL, -- Maximum Favorable Excursion
                entry_efficiency REAL, -- 0-1 scale
                exit_efficiency REAL, -- 0-1 scale
                hold_time_minutes INTEGER,
                calculated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE CASCADE
            )
        "#).execute(&self.pool).await?;

        // Create fee templates table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS fee_templates (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                asset_type TEXT NOT NULL CHECK (asset_type IN ('stock', 'crypto', 'prediction', 'defi')),
                venue TEXT NOT NULL,
                fee_structure TEXT NOT NULL, -- JSON describing fee structure
                minimum_fee REAL,
                maximum_fee REAL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(name, asset_type, venue)
            )
        "#).execute(&self.pool).await?;

        // Create XP/Leveling system tables
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS user_stats (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                level INTEGER NOT NULL DEFAULT 1,
                current_xp INTEGER NOT NULL DEFAULT 0,
                total_xp INTEGER NOT NULL DEFAULT 0,
                xp_to_next_level INTEGER NOT NULL DEFAULT 100,
                current_streak INTEGER NOT NULL DEFAULT 0,
                longest_streak INTEGER NOT NULL DEFAULT 0,
                last_activity_date TEXT,
                trades_completed INTEGER NOT NULL DEFAULT 0,
                winning_trades INTEGER NOT NULL DEFAULT 0,
                losing_trades INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS xp_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL DEFAULT 1,
                event_type TEXT NOT NULL CHECK (event_type IN ('trade_win', 'trade_loss', 'streak_bonus', 'achievement', 'milestone')),
                xp_amount INTEGER NOT NULL,
                trade_id INTEGER,
                achievement_id INTEGER,
                description TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (trade_id) REFERENCES trades(id) ON DELETE SET NULL,
                FOREIGN KEY (achievement_id) REFERENCES achievements(id) ON DELETE SET NULL
            )
        "#).execute(&self.pool).await?;

        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS achievements (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT NOT NULL,
                category TEXT NOT NULL CHECK (category IN ('trading', 'streak', 'milestone', 'special')),
                condition_type TEXT NOT NULL CHECK (condition_type IN ('trade_count', 'win_streak', 'profit_threshold', 'level_reached', 'custom')),
                condition_value INTEGER NOT NULL,
                xp_reward INTEGER NOT NULL,
                icon TEXT NOT NULL,
                rarity TEXT NOT NULL CHECK (rarity IN ('common', 'rare', 'epic', 'legendary')),
                is_active BOOLEAN NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS user_achievements (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL DEFAULT 1,
                achievement_id INTEGER NOT NULL,
                earned_at TEXT NOT NULL DEFAULT (datetime('now')),
                progress INTEGER,
                FOREIGN KEY (achievement_id) REFERENCES achievements(id) ON DELETE CASCADE,
                UNIQUE(user_id, achievement_id)
            )
        "#).execute(&self.pool).await?;

        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS streak_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL DEFAULT 1,
                date TEXT NOT NULL, -- YYYY-MM-DD format
                event_type TEXT NOT NULL CHECK (event_type IN ('login', 'trade', 'both')),
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(user_id, date, event_type)
            )
        "#).execute(&self.pool).await?;

        // Create Hyperliquid wallet tracking tables
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS hyperliquid_wallets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                address TEXT NOT NULL UNIQUE,
                name TEXT,
                sync_enabled BOOLEAN DEFAULT 1,
                sync_interval_minutes INTEGER DEFAULT 5,
                last_sync_at TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
        "#).execute(&self.pool).await?;

        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS trade_syncs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                wallet_id INTEGER NOT NULL,
                trade_id INTEGER,
                hyperliquid_tx_hash TEXT,
                synced_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (wallet_id) REFERENCES hyperliquid_wallets(id),
                FOREIGN KEY (trade_id) REFERENCES trades(id)
            )
        "#).execute(&self.pool).await?;

        // Index for wallet lookups
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_syncs_wallet_id ON trade_syncs(wallet_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_syncs_trade_id ON trade_syncs(trade_id)").execute(&self.pool).await?;

        // Create indexes for performance
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_asset_id ON trades(asset_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_opened_at ON trades(opened_at)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_market_type ON trades(market_type)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_strategy_id ON trades(strategy_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_legs_trade_id ON trade_legs(trade_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_prices_cache_asset_timestamp ON prices_cache(asset_id, timestamp)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_prediction_markets_asset_id ON prediction_markets(asset_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_mistakes_trade_id ON trade_mistakes(trade_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_mistakes_category_id ON trade_mistakes(category_id)").execute(&self.pool).await?;

        // XP system indexes
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_xp_events_user_id ON xp_events(user_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_xp_events_trade_id ON xp_events(trade_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_user_achievements_user_id ON user_achievements(user_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_streak_events_user_date ON streak_events(user_id, date)").execute(&self.pool).await?;

        // Composite indexes for common query patterns
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_composite_filter ON trades(market_type, closed_at, created_at)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_asset_status ON trades(asset_id, closed_at, direction)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_legs_trade_side ON trade_legs(trade_id, side, at)").execute(&self.pool).await?;
        
        // Follow-up tracking indexes
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_follow_up ON trades(follow_up_date, reminder_enabled, closed_at)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_last_reviewed ON trades(last_reviewed_at)").execute(&self.pool).await?;
        
        // Performance indexes for Hyperliquid syncs
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_hyperliquid_wallets_sync ON hyperliquid_wallets(sync_enabled, last_sync_at)").execute(&self.pool).await?;

        // Insert default mistake categories
        self.insert_default_mistake_categories().await?;

        // Insert default strategies
        self.insert_default_strategies().await?;

        // Initialize XP system
        self.initialize_xp_system().await?;

        Ok(())
    }

    // Asset operations
    pub async fn create_asset(&self, symbol: &str, venue: &str, asset_type: &str, name: Option<&str>) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO assets (symbol, venue, asset_type, name)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(symbol, venue, asset_type) DO UPDATE SET name = excluded.name
            RETURNING id
        "#)
        .bind(symbol)
        .bind(venue)
        .bind(asset_type)
        .bind(name)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    // Trade operations
    pub async fn create_trade(
        &self,
        asset_id: i64,
        opened_at: &str,
        direction: &str,
        market_type: &str,
        notes: Option<&str>,
        leverage: Option<f64>,
        initial_entry_price: Option<f64>,
        initial_position_size: Option<f64>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let liquidation_price = if let (Some(leverage), Some(entry_price)) = (leverage, initial_entry_price) {
            calculate_liquidation_price(direction, entry_price, leverage)
        } else {
            None
        };

        let result = sqlx::query(r#"
            INSERT INTO trades (asset_id, opened_at, direction, market_type, notes, leverage, avg_entry_price, current_position_size, liquidation_price)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(asset_id)
        .bind(opened_at)
        .bind(direction)
        .bind(market_type)
        .bind(notes)
        .bind(leverage)
        .bind(initial_entry_price)
        .bind(initial_position_size.unwrap_or(0.0))
        .bind(liquidation_price)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_trades(&self, limit: Option<i64>, market_type_filter: Option<&str>) -> Result<Vec<TradeWithAsset>, Box<dyn std::error::Error>> {
        let mut query = r#"
            SELECT
                t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                t.avg_entry_price, t.current_position_size, t.liquidation_price,
                t.follow_up_date, t.reminder_enabled, t.last_reviewed_at,
                t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
        "#.to_string();

        if let Some(filter) = market_type_filter {
            query.push_str(&format!(" WHERE t.market_type = '{}'", filter));
        }

        query.push_str(" ORDER BY t.created_at DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let trades = sqlx::query_as::<_, TradeWithAsset>(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(trades)
    }

    // Price caching operations
    pub async fn cache_price(
        &self,
        asset_id: i64,
        price: f64,
        probability: Option<f64>,
        source: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            INSERT OR REPLACE INTO prices_cache (asset_id, timestamp, price, probability, source)
            VALUES (?, datetime('now'), ?, ?, ?)
        "#)
        .bind(asset_id)
        .bind(price)
        .bind(probability)
        .bind(source)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_cached_price(
        &self,
        asset_id: i64,
        max_age_minutes: Option<i64>,
    ) -> Result<Option<PriceCache>, Box<dyn std::error::Error>> {
        let query = if let Some(max_age) = max_age_minutes {
            format!(
                r#"
                SELECT * FROM prices_cache
                WHERE asset_id = ? AND datetime(timestamp) > datetime('now', '-{} minutes')
                ORDER BY timestamp DESC
                LIMIT 1
                "#,
                max_age
            )
        } else {
            r#"
            SELECT * FROM prices_cache
            WHERE asset_id = ?
            ORDER BY timestamp DESC
            LIMIT 1
            "#.to_string()
        };

        let price = sqlx::query_as::<_, PriceCache>(&query)
            .bind(asset_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(price)
    }

    pub async fn get_price_history(
        &self,
        asset_id: i64,
        limit: Option<i64>,
    ) -> Result<Vec<PriceCache>, Box<dyn std::error::Error>> {
        let mut query = r#"
            SELECT * FROM prices_cache
            WHERE asset_id = ?
            ORDER BY timestamp DESC
        "#.to_string();

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let prices = sqlx::query_as::<_, PriceCache>(&query)
            .bind(asset_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(prices)
    }

    // Helper methods for price refresher
    pub async fn get_open_trade_symbols(&self) -> Result<Vec<(String, String, String)>, Box<dyn std::error::Error>> {
        let symbols = sqlx::query_as::<_, (String, String, String)>(r#"
            SELECT DISTINCT a.symbol, a.venue, a.asset_type
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
            WHERE t.closed_at IS NULL
        "#)
        .fetch_all(&self.pool)
        .await?;

        Ok(symbols)
    }

    pub async fn get_asset_id(
        &self,
        symbol: &str,
        venue: &str,
        asset_type: &str,
    ) -> Result<i64, String> {
        let result = sqlx::query(r#"
            SELECT id FROM assets
            WHERE symbol = ? AND venue = ? AND asset_type = ?
        "#)
        .bind(symbol)
        .bind(venue)
        .bind(asset_type)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        Ok(result.get("id"))
    }

    // Trade leg operations
    pub async fn create_trade_leg(
        &self,
        trade_id: i64,
        side: &str,
        qty: f64,
        price: f64,
        at: &str,
        fees: Option<f64>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO trade_legs (trade_id, side, qty, price, at, fees)
            VALUES (?, ?, ?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(trade_id)
        .bind(side)
        .bind(qty)
        .bind(price)
        .bind(at)
        .bind(fees.unwrap_or(0.0))
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_trade_legs(&self, trade_id: i64) -> Result<Vec<TradeLeg>, Box<dyn std::error::Error>> {
        let legs = sqlx::query_as::<_, TradeLeg>(r#"
            SELECT * FROM trade_legs
            WHERE trade_id = ?
            ORDER BY at ASC
        "#)
        .bind(trade_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(legs)
    }

    // Analytics and metrics
    pub async fn get_trade_analytics(&self, market_type_filter: Option<&str>) -> Result<TradeAnalytics, Box<dyn std::error::Error>> {
        let mut base_query = r#"
            SELECT
                COUNT(*) as total_trades,
                COUNT(CASE WHEN closed_at IS NULL THEN 1 END) as open_trades,
                COUNT(CASE WHEN closed_at IS NOT NULL THEN 1 END) as closed_trades,
                COUNT(CASE WHEN market_type = 'traditional' THEN 1 END) as traditional_trades,
                COUNT(CASE WHEN market_type = 'prediction' THEN 1 END) as prediction_trades
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
        "#.to_string();

        if let Some(filter) = market_type_filter {
            base_query.push_str(&format!(" WHERE t.market_type = '{}'", filter));
        }

        let result = sqlx::query(&base_query)
            .fetch_one(&self.pool)
            .await?;

        Ok(TradeAnalytics {
            total_trades: result.get("total_trades"),
            open_trades: result.get("open_trades"),
            closed_trades: result.get("closed_trades"),
            traditional_trades: result.get("traditional_trades"),
            prediction_trades: result.get("prediction_trades"),
            win_rate: 0.0, // Will be calculated with more complex queries
            average_return: 0.0,
            sharpe_ratio: 0.0,
            max_drawdown: 0.0,
            profit_factor: 0.0,
            expectancy: 0.0,
        })
    }

    pub async fn get_trades_with_legs(&self, market_type_filter: Option<&str>) -> Result<Vec<TradeWithLegs>, Box<dyn std::error::Error>> {
        let mut query = r#"
            SELECT
                t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                t.direction, t.strategy_id, t.notes, t.market_type, t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
        "#.to_string();

        if let Some(filter) = market_type_filter {
            query.push_str(&format!(" WHERE t.market_type = '{}'", filter));
        }

        query.push_str(" ORDER BY t.created_at DESC");

        let trades = sqlx::query_as::<_, TradeWithAsset>(&query)
            .fetch_all(&self.pool)
            .await?;

        let mut trades_with_legs = Vec::new();

        for trade in trades {
            let legs = self.get_trade_legs(trade.id).await?;
            trades_with_legs.push(TradeWithLegs {
                trade,
                legs,
            });
        }

        Ok(trades_with_legs)
    }

    // Phase 4 methods - Strategy management
    async fn insert_default_strategies(&self) -> Result<(), Box<dyn std::error::Error>> {
        let default_strategies = [
            ("Momentum Breakout", "Trading stocks on momentum breakouts with volume confirmation", "traditional"),
            ("Mean Reversion", "Buying oversold stocks expecting a bounce", "traditional"),
            ("Trend Following", "Following established trends with moving average confirmation", "traditional"),
            ("Event Arbitrage", "Trading around earnings, FDA approvals, or other events", "traditional"),
            ("Prediction Market Alpha", "Finding mispriced prediction markets based on research", "prediction"),
            ("News-Based Prediction", "Trading prediction markets based on breaking news", "prediction"),
            ("Election Trading", "Specialized strategy for political prediction markets", "prediction"),
            ("Sports Betting", "Trading sports-related prediction markets", "prediction"),
        ];

        for (name, description, market_type) in default_strategies {
            sqlx::query(r#"
                INSERT OR IGNORE INTO strategies (name, description, market_type)
                VALUES (?, ?, ?)
            "#)
            .bind(name)
            .bind(description)
            .bind(market_type)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    async fn insert_default_mistake_categories(&self) -> Result<(), Box<dyn std::error::Error>> {
        let default_categories = [
            ("Entry Too Early", "Entered position before proper confirmation", "medium", "#F59E0B"),
            ("Entry Too Late", "Missed optimal entry, chasing the move", "medium", "#F59E0B"),
            ("Position Too Large", "Position size exceeded risk management rules", "high", "#EF4444"),
            ("Position Too Small", "Missed opportunity due to undersizing", "low", "#84CC16"),
            ("Stop Loss Too Tight", "Stop loss hit due to normal volatility", "medium", "#F97316"),
            ("Stop Loss Too Wide", "Risk exceeded planned amount", "high", "#EF4444"),
            ("No Stop Loss", "Entered trade without defined exit plan", "critical", "#DC2626"),
            ("Emotional Exit", "Exited due to fear/greed rather than plan", "high", "#EF4444"),
            ("Revenge Trading", "Trading to recover losses emotionally", "critical", "#DC2626"),
            ("FOMO Entry", "Fear of missing out led to poor entry", "medium", "#F59E0B"),
            ("Profit Taking Too Early", "Left money on the table", "low", "#84CC16"),
            ("Profit Taking Too Late", "Gave back profits due to greed", "medium", "#F59E0B"),
            ("News Reaction", "Reacted to news without analysis", "medium", "#F59E0B"),
            ("Overtrading", "Too many trades, not selective enough", "medium", "#F59E0B"),
            ("Analysis Paralysis", "Missed opportunity due to overthinking", "low", "#84CC16"),
        ];

        for (name, description, severity, color) in default_categories {
            sqlx::query(r#"
                INSERT OR IGNORE INTO mistake_categories (name, description, severity, color)
                VALUES (?, ?, ?, ?)
            "#)
            .bind(name)
            .bind(description)
            .bind(severity)
            .bind(color)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    pub async fn create_strategy(
        &self,
        name: &str,
        description: Option<&str>,
        market_type: &str,
        default_position_size: Option<f64>,
        default_stop_loss: Option<f64>,
        default_take_profit: Option<f64>,
        tags: Option<&str>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO strategies (name, description, market_type, default_position_size, default_stop_loss, default_take_profit, tags)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(name)
        .bind(description)
        .bind(market_type)
        .bind(default_position_size)
        .bind(default_stop_loss)
        .bind(default_take_profit)
        .bind(tags)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_strategies(&self, market_type_filter: Option<&str>) -> Result<Vec<Strategy>, Box<dyn std::error::Error>> {
        let mut query = "SELECT * FROM strategies".to_string();

        if let Some(filter) = market_type_filter {
            query.push_str(&format!(" WHERE market_type = '{}' OR market_type = 'both'", filter));
        }

        query.push_str(" ORDER BY name ASC");

        let strategies = sqlx::query_as::<_, Strategy>(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(strategies)
    }

    pub async fn create_trade_mistake(
        &self,
        trade_id: i64,
        category_id: i64,
        description: Option<&str>,
        impact_amount: Option<f64>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO trade_mistakes (trade_id, category_id, description, impact_amount)
            VALUES (?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(trade_id)
        .bind(category_id)
        .bind(description)
        .bind(impact_amount)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_mistake_categories(&self) -> Result<Vec<MistakeCategory>, Box<dyn std::error::Error>> {
        let categories = sqlx::query_as::<_, MistakeCategory>(r#"
            SELECT * FROM mistake_categories
            ORDER BY severity DESC, name ASC
        "#)
        .fetch_all(&self.pool)
        .await?;

        Ok(categories)
    }

    pub async fn update_trade_metrics(
        &self,
        trade_id: i64,
        mae: Option<f64>,
        mfe: Option<f64>,
        entry_efficiency: Option<f64>,
        exit_efficiency: Option<f64>,
        hold_time_minutes: Option<i64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            INSERT OR REPLACE INTO trade_metrics (trade_id, mae, mfe, entry_efficiency, exit_efficiency, hold_time_minutes)
            VALUES (?, ?, ?, ?, ?, ?)
        "#)
        .bind(trade_id)
        .bind(mae)
        .bind(mfe)
        .bind(entry_efficiency)
        .bind(exit_efficiency)
        .bind(hold_time_minutes)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_trade_with_details(&self, trade_id: i64) -> Result<TradeWithDetails, Box<dyn std::error::Error>> {
        // Get the main trade
        let trade = sqlx::query_as::<_, TradeWithAsset>(r#"
            SELECT
                t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                t.avg_entry_price, t.current_position_size, t.liquidation_price,
                t.follow_up_date, t.reminder_enabled, t.last_reviewed_at,
                t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
            WHERE t.id = ?
        "#)
        .bind(trade_id)
        .fetch_one(&self.pool)
        .await?;

        // Get trade legs
        let legs = self.get_trade_legs(trade_id).await?;

        // Get strategy if associated
        let strategy = if let Some(strategy_id) = trade.strategy_id {
            sqlx::query_as::<_, Strategy>("SELECT * FROM strategies WHERE id = ?")
                .bind(strategy_id)
                .fetch_optional(&self.pool)
                .await?
        } else {
            None
        };

        // Get mistakes with categories (using separate queries for now)
        let mistake_records = sqlx::query_as::<_, TradeMistake>("SELECT * FROM trade_mistakes WHERE trade_id = ? ORDER BY created_at")
            .bind(trade_id)
            .fetch_all(&self.pool)
            .await?;

        let mut mistakes = Vec::new();
        for mistake in mistake_records {
            let category = sqlx::query_as::<_, MistakeCategory>("SELECT * FROM mistake_categories WHERE id = ?")
                .bind(mistake.category_id)
                .fetch_one(&self.pool)
                .await?;
            mistakes.push(TradeMistakeWithCategory { mistake, category });
        }

        // Get metrics
        let metrics = sqlx::query_as::<_, TradeMetrics>("SELECT * FROM trade_metrics WHERE trade_id = ?")
            .bind(trade_id)
            .fetch_optional(&self.pool)
            .await?;

        // Get tags (from existing trade_tag_assignments table)
        let tags = sqlx::query_as::<_, TradeTag>(r#"
            SELECT tt.* FROM trade_tags tt
            JOIN trade_tag_assignments tta ON tt.id = tta.tag_id
            WHERE tta.trade_id = ?
            ORDER BY tt.name
        "#)
        .bind(trade_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(TradeWithDetails {
            trade,
            legs,
            strategy,
            mistakes,
            metrics,
            tags,
        })
    }

    // Additional Phase 4 methods
    pub async fn update_strategy(
        &self,
        id: i64,
        name: &str,
        description: Option<&str>,
        market_type: &str,
        default_position_size: Option<f64>,
        default_stop_loss: Option<f64>,
        default_take_profit: Option<f64>,
        tags: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            UPDATE strategies SET
                name = ?, description = ?, market_type = ?, default_position_size = ?,
                default_stop_loss = ?, default_take_profit = ?, tags = ?,
                updated_at = datetime('now')
            WHERE id = ?
        "#)
        .bind(name)
        .bind(description)
        .bind(market_type)
        .bind(default_position_size)
        .bind(default_stop_loss)
        .bind(default_take_profit)
        .bind(tags)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_strategy(&self, id: i64) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query("DELETE FROM strategies WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn create_mistake_category(
        &self,
        name: &str,
        description: Option<&str>,
        severity: &str,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO mistake_categories (name, description, severity)
            VALUES (?, ?, ?)
            RETURNING id
        "#)
        .bind(name)
        .bind(description)
        .bind(severity)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn assign_mistake_to_trade(
        &self,
        trade_id: i64,
        mistake_category_id: i64,
        notes: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            INSERT INTO trade_mistakes (trade_id, category_id, description)
            VALUES (?, ?, ?)
        "#)
        .bind(trade_id)
        .bind(mistake_category_id)
        .bind(notes)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn create_fee_template(
        &self,
        name: &str,
        asset_type: &str,
        venue: &str,
        fee_type: &str,
        rate: f64,
        minimum: Option<f64>,
        maximum: Option<f64>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let fee_structure = format!(r#"{{"type": "{}", "rate": {}}}"#, fee_type, rate);

        let result = sqlx::query(r#"
            INSERT INTO fee_templates (name, asset_type, venue, fee_structure, minimum_fee, maximum_fee)
            VALUES (?, ?, ?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(name)
        .bind(asset_type)
        .bind(venue)
        .bind(fee_structure)
        .bind(minimum)
        .bind(maximum)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_fee_templates(
        &self,
        asset_type: Option<&str>,
        venue: Option<&str>,
    ) -> Result<Vec<(i64, String, String, String, String, f64, Option<f64>, Option<f64>)>, Box<dyn std::error::Error>> {
        let mut query = "SELECT id, name, asset_type, venue, fee_structure, minimum_fee, maximum_fee FROM fee_templates".to_string();
        let mut conditions = Vec::new();

        if asset_type.is_some() {
            conditions.push("asset_type = ?");
        }
        if venue.is_some() {
            conditions.push("venue = ?");
        }

        if !conditions.is_empty() {
            query.push_str(&format!(" WHERE {}", conditions.join(" AND ")));
        }

        query.push_str(" ORDER BY name");

        let mut query_builder = sqlx::query_as::<_, (i64, String, String, String, String, Option<f64>, Option<f64>)>(&query);

        if let Some(at) = asset_type {
            query_builder = query_builder.bind(at);
        }
        if let Some(v) = venue {
            query_builder = query_builder.bind(v);
        }

        let results = query_builder
            .fetch_all(&self.pool)
            .await?;

        // Transform results to include the rate extracted from fee_structure JSON
        let mut fee_templates = Vec::new();
        for (id, name, asset_type, venue, fee_structure, minimum_fee, maximum_fee) in results {
            // Simple JSON parsing for rate (could use serde_json for production)
            let rate = 0.0; // Default rate if parsing fails
            fee_templates.push((id, name, asset_type, venue, fee_structure, rate, minimum_fee, maximum_fee));
        }

        Ok(fee_templates)
    }

    // Screenshot/Image operations
    pub async fn create_screenshot(
        &self,
        trade_id: i64,
        file_path: &str,
        caption: Option<&str>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO screenshots (trade_id, file_path, caption)
            VALUES (?, ?, ?)
            RETURNING id
        "#)
        .bind(trade_id)
        .bind(file_path)
        .bind(caption)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_trade_screenshots(&self, trade_id: i64) -> Result<Vec<Screenshot>, Box<dyn std::error::Error>> {
        let screenshots = sqlx::query_as::<_, Screenshot>(r#"
            SELECT * FROM screenshots
            WHERE trade_id = ?
            ORDER BY created_at ASC
        "#)
        .bind(trade_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(screenshots)
    }

    pub async fn get_screenshot_by_id(&self, id: i64) -> Result<Screenshot, Box<dyn std::error::Error>> {
        let screenshot = sqlx::query_as::<_, Screenshot>(r#"
            SELECT * FROM screenshots
            WHERE id = ?
        "#)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(screenshot)
    }

    pub async fn delete_screenshot(&self, id: i64) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query("DELETE FROM screenshots WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn update_screenshot_caption(
        &self,
        id: i64,
        caption: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            UPDATE screenshots SET caption = ?
            WHERE id = ?
        "#)
        .bind(caption)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // Position management operations
    pub async fn add_to_position(
        &self,
        trade_id: i64,
        additional_quantity: f64,
        entry_price: f64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Get current trade info
        let trade = sqlx::query_as::<_, TradeWithAsset>(r#"
            SELECT t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                   t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                   t.avg_entry_price, t.current_position_size, t.liquidation_price,
                   t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
            WHERE t.id = ?
        "#)
        .bind(trade_id)
        .fetch_one(&self.pool)
        .await?;

        let current_size = trade.current_position_size.unwrap_or(0.0);
        let current_avg_price = trade.avg_entry_price.unwrap_or(entry_price);

        // Calculate new average entry price
        let total_cost = (current_size * current_avg_price) + (additional_quantity * entry_price);
        let new_total_size = current_size + additional_quantity;
        let new_avg_price = if new_total_size > 0.0 {
            total_cost / new_total_size
        } else {
            entry_price
        };

        // Calculate new liquidation price if leveraged
        let new_liquidation_price = if let Some(leverage) = trade.leverage {
            calculate_liquidation_price(&trade.direction, new_avg_price, leverage)
        } else {
            trade.liquidation_price
        };

        // Update the trade with new averages
        sqlx::query(r#"
            UPDATE trades SET
                avg_entry_price = ?,
                current_position_size = ?,
                liquidation_price = ?,
                updated_at = datetime('now')
            WHERE id = ?
        "#)
        .bind(new_avg_price)
        .bind(new_total_size)
        .bind(new_liquidation_price)
        .bind(trade_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_open_position(
        &self,
        asset_id: i64,
        direction: &str,
    ) -> Result<Option<TradeWithAsset>, Box<dyn std::error::Error>> {
        let trade = sqlx::query_as::<_, TradeWithAsset>(r#"
            SELECT t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                   t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                   t.avg_entry_price, t.current_position_size, t.liquidation_price,
                   t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
            WHERE t.asset_id = ? AND t.direction = ? AND t.closed_at IS NULL
            ORDER BY t.created_at DESC
            LIMIT 1
        "#)
        .bind(asset_id)
        .bind(direction)
        .fetch_optional(&self.pool)
        .await?;

        Ok(trade)
    }

    // XP System Implementation
    async fn initialize_xp_system(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Create initial user stats if not exists
        sqlx::query(r#"
            INSERT OR IGNORE INTO user_stats (id, level, current_xp, total_xp, xp_to_next_level)
            VALUES (1, 1, 0, 0, 100)
        "#).execute(&self.pool).await?;

        // Insert default achievements
        self.insert_default_achievements().await?;

        Ok(())
    }

    async fn insert_default_achievements(&self) -> Result<(), Box<dyn std::error::Error>> {
        let achievements = [
            // Trading achievements
            ("First Blood", "Complete your first trade", "trading", "trade_count", 1, 50, "[1ST]", "common"),
            ("Getting Started", "Complete 10 trades", "trading", "trade_count", 10, 100, "[10]", "common"),
            ("Trader", "Complete 50 trades", "trading", "trade_count", 50, 250, "[50]", "rare"),
            ("Veteran", "Complete 100 trades", "trading", "trade_count", 100, 500, "[100]", "rare"),
            ("Expert", "Complete 500 trades", "trading", "trade_count", 500, 1000, "[500]", "epic"),
            ("Master", "Complete 1000 trades", "trading", "trade_count", 1000, 2000, "[1K]", "legendary"),

            // Win streak achievements
            ("Lucky", "Win 3 trades in a row", "streak", "win_streak", 3, 75, "[3W]", "common"),
            ("Hot Streak", "Win 5 trades in a row", "streak", "win_streak", 5, 150, "[5W]", "rare"),
            ("On Fire", "Win 10 trades in a row", "streak", "win_streak", 10, 300, "[10W]", "epic"),
            ("Unstoppable", "Win 20 trades in a row", "streak", "win_streak", 20, 600, "[20W]", "legendary"),

            // Level milestones
            ("Apprentice", "Reach level 10", "milestone", "level_reached", 10, 200, "[L10]", "common"),
            ("Journeyman", "Reach level 25", "milestone", "level_reached", 25, 500, "[L25]", "rare"),
            ("Professional", "Reach level 50", "milestone", "level_reached", 50, 1000, "[L50]", "epic"),
            ("Elite", "Reach level 75", "milestone", "level_reached", 75, 1500, "[L75]", "epic"),
            ("Legend", "Reach level 90", "milestone", "level_reached", 90, 2500, "[L90]", "legendary"),
            ("Godlike", "Reach level 100", "milestone", "level_reached", 100, 5000, "[MAX]", "legendary"),

            // Special achievements
            ("Terminal Expert", "Embrace the Bloomberg Terminal theme", "special", "custom", 1, 100, "[BLM]", "rare"),
            ("Data Driven", "Add screenshots to 10 trades", "special", "custom", 10, 150, "[IMG]", "rare"),
        ];

        for (name, description, category, condition_type, condition_value, xp_reward, icon, rarity) in achievements {
            sqlx::query(r#"
                INSERT OR IGNORE INTO achievements
                (name, description, category, condition_type, condition_value, xp_reward, icon, rarity)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#)
            .bind(name)
            .bind(description)
            .bind(category)
            .bind(condition_type)
            .bind(condition_value)
            .bind(xp_reward)
            .bind(icon)
            .bind(rarity)
            .execute(&self.pool).await?;
        }

        Ok(())
    }

    pub async fn calculate_xp_for_trade(&self, trade_id: i64, is_win: bool) -> Result<i64, Box<dyn std::error::Error>> {
        // Base XP calculation
        let base_xp = if is_win { 25 } else { 10 }; // Winners get more XP

        // Bonus XP for streak
        let user_stats = self.get_user_stats().await?;
        let streak_bonus = if is_win {
            std::cmp::min(user_stats.current_streak * 2, 50) // Max 50 bonus XP
        } else {
            0
        };

        let total_xp = base_xp + streak_bonus;

        // Record the XP event
        let event_type = if is_win { "trade_win" } else { "trade_loss" };
        let description = if is_win {
            format!("Won trade (+{} base, +{} streak bonus)", base_xp, streak_bonus)
        } else {
            format!("Completed trade (+{} participation)", base_xp)
        };

        self.add_xp_event(event_type, total_xp, Some(trade_id), None, &description).await?;

        Ok(total_xp)
    }

    pub async fn add_xp_event(&self, event_type: &str, xp_amount: i64, trade_id: Option<i64>, achievement_id: Option<i64>, description: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Insert XP event
        sqlx::query(r#"
            INSERT INTO xp_events (event_type, xp_amount, trade_id, achievement_id, description)
            VALUES (?, ?, ?, ?, ?)
        "#)
        .bind(event_type)
        .bind(xp_amount)
        .bind(trade_id)
        .bind(achievement_id)
        .bind(description)
        .execute(&self.pool).await?;

        // Update user stats
        self.update_user_xp(xp_amount).await?;

        Ok(())
    }

    async fn update_user_xp(&self, xp_gained: i64) -> Result<(), Box<dyn std::error::Error>> {
        let mut user_stats = self.get_user_stats().await?;

        user_stats.current_xp += xp_gained;
        user_stats.total_xp += xp_gained;

        // Check for level ups (exponential scaling after level 90)
        while user_stats.current_xp >= user_stats.xp_to_next_level {
            user_stats.current_xp -= user_stats.xp_to_next_level;
            user_stats.level += 1;

            // Calculate XP needed for next level
            user_stats.xp_to_next_level = if user_stats.level >= 90 {
                // Exponential scaling after level 90
                let base_xp = 1000_i64;
                let multiplier = 2_i64.pow((user_stats.level - 90) as u32);
                base_xp * multiplier
            } else {
                // Linear scaling before level 90
                100 + (user_stats.level - 1) * 50
            };

            // Level up achievement check
            self.check_level_achievements(user_stats.level).await?;
        }

        // Update the database
        sqlx::query(r#"
            UPDATE user_stats
            SET level = ?, current_xp = ?, total_xp = ?, xp_to_next_level = ?, updated_at = datetime('now')
            WHERE id = 1
        "#)
        .bind(user_stats.level)
        .bind(user_stats.current_xp)
        .bind(user_stats.total_xp)
        .bind(user_stats.xp_to_next_level)
        .execute(&self.pool).await?;

        Ok(())
    }

    pub async fn get_user_stats(&self) -> Result<UserStats, Box<dyn std::error::Error>> {
        let stats = sqlx::query_as::<_, UserStats>(
            "SELECT * FROM user_stats WHERE id = 1"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(stats)
    }

    async fn check_level_achievements(&self, level: i64) -> Result<(), Box<dyn std::error::Error>> {
        // Check if user earned any level-based achievements
        let achievements = sqlx::query_as::<_, Achievement>(r#"
            SELECT a.* FROM achievements a
            LEFT JOIN user_achievements ua ON a.id = ua.achievement_id AND ua.user_id = 1
            WHERE a.condition_type = 'level_reached'
            AND a.condition_value = ?
            AND ua.id IS NULL
            AND a.is_active = 1
        "#)
        .bind(level)
        .fetch_all(&self.pool)
        .await?;

        for achievement in achievements {
            self.award_achievement(achievement.id, &achievement.name, achievement.xp_reward).await?;
        }

        Ok(())
    }

    pub async fn check_trade_achievements(&self, trade_count: i64) -> Result<(), Box<dyn std::error::Error>> {
        // Check trade count achievements
        let achievements = sqlx::query_as::<_, Achievement>(r#"
            SELECT a.* FROM achievements a
            LEFT JOIN user_achievements ua ON a.id = ua.achievement_id AND ua.user_id = 1
            WHERE a.condition_type = 'trade_count'
            AND a.condition_value = ?
            AND ua.id IS NULL
            AND a.is_active = 1
        "#)
        .bind(trade_count)
        .fetch_all(&self.pool)
        .await?;

        for achievement in achievements {
            self.award_achievement(achievement.id, &achievement.name, achievement.xp_reward).await?;
        }

        Ok(())
    }

    async fn award_achievement(&self, achievement_id: i64, achievement_name: &str, xp_reward: i64) -> Result<(), Box<dyn std::error::Error>> {
        // Record achievement
        sqlx::query(r#"
            INSERT INTO user_achievements (achievement_id, user_id)
            VALUES (?, 1)
        "#)
        .bind(achievement_id)
        .execute(&self.pool).await?;

        // Award XP directly without calling add_xp_event to prevent recursion
        let description = format!("Achievement unlocked: {}", achievement_name);
        sqlx::query(r#"
            INSERT INTO xp_events (event_type, xp_amount, trade_id, achievement_id, description)
            VALUES (?, ?, ?, ?, ?)
        "#)
        .bind("achievement")
        .bind(xp_reward)
        .bind(None::<i64>)
        .bind(Some(achievement_id))
        .bind(&description)
        .execute(&self.pool).await?;

        // Update user XP directly without triggering more level checks
        self.update_user_xp_direct(xp_reward).await?;

        Ok(())
    }

    // Direct XP update without triggering achievement checks (prevents recursion)
    async fn update_user_xp_direct(&self, xp_gained: i64) -> Result<(), Box<dyn std::error::Error>> {
        let mut user_stats = self.get_user_stats().await?;

        user_stats.current_xp += xp_gained;
        user_stats.total_xp += xp_gained;

        // Check for level ups but don't trigger achievement checks
        while user_stats.current_xp >= user_stats.xp_to_next_level {
            user_stats.current_xp -= user_stats.xp_to_next_level;
            user_stats.level += 1;

            // Calculate XP needed for next level
            user_stats.xp_to_next_level = if user_stats.level >= 90 {
                // Exponential scaling after level 90
                let base_xp = 1000_i64;
                let multiplier = 2_i64.pow((user_stats.level - 90) as u32);
                base_xp * multiplier
            } else {
                // Linear scaling before level 90
                100 + (user_stats.level - 1) * 50
            };
        }

        // Update the database
        sqlx::query(r#"
            UPDATE user_stats
            SET level = ?, current_xp = ?, total_xp = ?, xp_to_next_level = ?, updated_at = datetime('now')
            WHERE id = 1
        "#)
        .bind(user_stats.level)
        .bind(user_stats.current_xp)
        .bind(user_stats.total_xp)
        .bind(user_stats.xp_to_next_level)
        .execute(&self.pool).await?;

        Ok(())
    }

    pub async fn update_trading_streak(&self, is_win: bool) -> Result<(), Box<dyn std::error::Error>> {
        let mut user_stats = self.get_user_stats().await?;

        if is_win {
            user_stats.current_streak += 1;
            user_stats.longest_streak = std::cmp::max(user_stats.longest_streak, user_stats.current_streak);

            // Check win streak achievements
            self.check_win_streak_achievements(user_stats.current_streak).await?;
        } else {
            user_stats.current_streak = 0; // Reset streak on loss
        }

        // Update win/loss counts
        if is_win {
            user_stats.winning_trades += 1;
        } else {
            user_stats.losing_trades += 1;
        }
        user_stats.trades_completed += 1;

        // Check trade count achievements
        self.check_trade_achievements(user_stats.trades_completed).await?;

        // Update database
        sqlx::query(r#"
            UPDATE user_stats
            SET current_streak = ?, longest_streak = ?, winning_trades = ?, losing_trades = ?, trades_completed = ?, updated_at = datetime('now')
            WHERE id = 1
        "#)
        .bind(user_stats.current_streak)
        .bind(user_stats.longest_streak)
        .bind(user_stats.winning_trades)
        .bind(user_stats.losing_trades)
        .bind(user_stats.trades_completed)
        .execute(&self.pool).await?;

        Ok(())
    }

    async fn check_win_streak_achievements(&self, streak: i64) -> Result<(), Box<dyn std::error::Error>> {
        let achievements = sqlx::query_as::<_, Achievement>(r#"
            SELECT a.* FROM achievements a
            LEFT JOIN user_achievements ua ON a.id = ua.achievement_id AND ua.user_id = 1
            WHERE a.condition_type = 'win_streak'
            AND a.condition_value = ?
            AND ua.id IS NULL
            AND a.is_active = 1
        "#)
        .bind(streak)
        .fetch_all(&self.pool)
        .await?;

        for achievement in achievements {
            self.award_achievement(achievement.id, &achievement.name, achievement.xp_reward).await?;
        }

        Ok(())
    }

    // Optimized method to get trades with aggregated stats in a single query
    pub async fn get_trades_with_stats(&self, market_type_filter: Option<&str>) -> Result<(Vec<TradeWithAsset>, (i64, i64, i64, i64)), Box<dyn std::error::Error>> {
        let mut query = r#"
            SELECT
                t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                t.avg_entry_price, t.current_position_size, t.liquidation_price,
                t.follow_up_date, t.reminder_enabled, t.last_reviewed_at,
                t.created_at, t.updated_at,
                COUNT(*) OVER() as total_trades,
                COUNT(CASE WHEN t.closed_at IS NULL THEN 1 END) OVER() as open_trades,
                COUNT(CASE WHEN t.market_type = 'traditional' THEN 1 END) OVER() as traditional_trades,
                COUNT(CASE WHEN t.market_type = 'prediction' THEN 1 END) OVER() as prediction_trades
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
        "#.to_string();

        if let Some(_filter) = market_type_filter {
            query.push_str(" WHERE t.market_type = ?");
        }

        query.push_str(" ORDER BY t.created_at DESC LIMIT 100");

        let rows = if let Some(filter) = market_type_filter {
            sqlx::query(&query)
                .bind(filter)
                .fetch_all(&self.pool)
                .await?
        } else {
            sqlx::query(&query)
                .fetch_all(&self.pool)
                .await?
        };

        let mut trades = Vec::new();
        let mut stats = (0i64, 0i64, 0i64, 0i64);

        for row in rows {
            let trade = TradeWithAsset {
                id: row.get("id"),
                asset_id: row.get("asset_id"),
                symbol: row.get("symbol"),
                asset_type: row.get("asset_type"),
                opened_at: row.get("opened_at"),
                closed_at: row.get("closed_at"),
                direction: row.get("direction"),
                strategy_id: row.get("strategy_id"),
                notes: row.get("notes"),
                market_type: row.get("market_type"),
                leverage: row.get("leverage"),
                avg_entry_price: row.get("avg_entry_price"),
                current_position_size: row.get("current_position_size"),
                liquidation_price: row.get("liquidation_price"),
                follow_up_date: row.get("follow_up_date"),
                reminder_enabled: row.get("reminder_enabled"),
                last_reviewed_at: row.get("last_reviewed_at"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };

            // Extract stats from first row
            if trades.is_empty() {
                stats = (
                    row.get::<i64, _>("total_trades"),
                    row.get::<i64, _>("open_trades"),
                    row.get::<i64, _>("traditional_trades"),
                    row.get::<i64, _>("prediction_trades"),
                );
            }

            trades.push(trade);
        }

        Ok((trades, stats))
    }

    pub async fn get_user_achievements(&self) -> Result<Vec<(Achievement, UserAchievement)>, Box<dyn std::error::Error>> {
        let achievements = sqlx::query(r#"
            SELECT a.*, ua.earned_at, ua.progress
            FROM achievements a
            JOIN user_achievements ua ON a.id = ua.achievement_id
            WHERE ua.user_id = 1
            ORDER BY ua.earned_at DESC
        "#)
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::new();
        for row in achievements {
            let achievement = Achievement {
                id: row.get("id"),
                name: row.get("name"),
                description: row.get("description"),
                category: row.get("category"),
                condition_type: row.get("condition_type"),
                condition_value: row.get("condition_value"),
                xp_reward: row.get("xp_reward"),
                icon: row.get("icon"),
                rarity: row.get("rarity"),
                is_active: row.get("is_active"),
                created_at: row.get("created_at"),
            };

            let user_achievement = UserAchievement {
                id: 0, // Not needed for this query
                user_id: 1,
                achievement_id: row.get("id"),
                earned_at: row.get("earned_at"),
                progress: row.get("progress"),
            };

            result.push((achievement, user_achievement));
        }

        Ok(result)
    }

    // Follow-up tracking methods
    pub async fn update_trade_follow_up(
        &self,
        trade_id: i64,
        follow_up_date: Option<&str>,
        reminder_enabled: Option<bool>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            UPDATE trades SET
                follow_up_date = ?,
                reminder_enabled = COALESCE(?, reminder_enabled),
                updated_at = datetime('now')
            WHERE id = ?
        "#)
        .bind(follow_up_date)
        .bind(reminder_enabled)
        .bind(trade_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn mark_trade_reviewed(&self, trade_id: i64) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            UPDATE trades SET
                last_reviewed_at = datetime('now'),
                updated_at = datetime('now')
            WHERE id = ?
        "#)
        .bind(trade_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_trades_needing_follow_up(&self) -> Result<Vec<TradeWithAsset>, Box<dyn std::error::Error>> {
        let trades = sqlx::query_as::<_, TradeWithAsset>(r#"
            SELECT
                t.id, t.asset_id, a.symbol, a.asset_type, t.opened_at, t.closed_at,
                t.direction, t.strategy_id, t.notes, t.market_type, t.leverage,
                t.avg_entry_price, t.current_position_size, t.liquidation_price,
                t.follow_up_date, t.reminder_enabled, t.last_reviewed_at,
                t.created_at, t.updated_at
            FROM trades t
            JOIN assets a ON t.asset_id = a.id
            WHERE t.closed_at IS NULL
            AND t.reminder_enabled = 1
            AND (t.follow_up_date IS NULL OR t.follow_up_date <= date('now'))
            ORDER BY t.follow_up_date ASC, t.opened_at ASC
        "#)
        .fetch_all(&self.pool)
        .await?;

        Ok(trades)
    }

    // Hyperliquid wallet management
    pub async fn create_hyperliquid_wallet(
        &self,
        address: &str,
        name: Option<&str>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO hyperliquid_wallets (address, name)
            VALUES (?, ?)
            RETURNING id
        "#)
        .bind(address)
        .bind(name)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_hyperliquid_wallets(&self) -> Result<Vec<(i64, String, Option<String>, bool, i64, Option<String>)>, Box<dyn std::error::Error>> {
        let wallets = sqlx::query_as::<_, (i64, String, Option<String>, bool, i64, Option<String>)>(r#"
            SELECT id, address, name, sync_enabled, sync_interval_minutes, last_sync_at
            FROM hyperliquid_wallets
            ORDER BY created_at DESC
        "#)
        .fetch_all(&self.pool)
        .await?;

        Ok(wallets)
    }

    pub async fn update_hyperliquid_wallet(
        &self,
        wallet_id: i64,
        name: Option<&str>,
        sync_enabled: Option<bool>,
        sync_interval_minutes: Option<i64>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Get current wallet to update only what's provided
        let current: Option<(Option<String>, bool, i64)> = sqlx::query_as(r#"
            SELECT name, sync_enabled, sync_interval_minutes FROM hyperliquid_wallets WHERE id = ?
        "#)
        .bind(wallet_id)
        .fetch_optional(&self.pool)
        .await?;

        if current.is_none() {
            return Err("Wallet not found".into());
        }

        let (current_name, current_enabled, current_interval) = current.unwrap();
        
        let final_name = name.map(|s| s.to_string()).or(current_name);
        let final_enabled = sync_enabled.unwrap_or(current_enabled);
        let final_interval = sync_interval_minutes.unwrap_or(current_interval);

        sqlx::query(r#"
            UPDATE hyperliquid_wallets SET
                name = ?,
                sync_enabled = ?,
                sync_interval_minutes = ?
            WHERE id = ?
        "#)
        .bind(final_name)
        .bind(final_enabled)
        .bind(final_interval)
        .bind(wallet_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_wallet_last_sync(&self, wallet_id: i64) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query(r#"
            UPDATE hyperliquid_wallets SET last_sync_at = datetime('now')
            WHERE id = ?
        "#)
        .bind(wallet_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_hyperliquid_wallet(&self, wallet_id: i64) -> Result<(), Box<dyn std::error::Error>> {
        sqlx::query("DELETE FROM hyperliquid_wallets WHERE id = ?")
            .bind(wallet_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn create_trade_sync(
        &self,
        wallet_id: i64,
        trade_id: Option<i64>,
        tx_hash: Option<&str>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO trade_syncs (wallet_id, trade_id, hyperliquid_tx_hash)
            VALUES (?, ?, ?)
            RETURNING id
        "#)
        .bind(wallet_id)
        .bind(trade_id)
        .bind(tx_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_wallet_address(&self, wallet_id: i64) -> Result<String, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            SELECT address FROM hyperliquid_wallets WHERE id = ?
        "#)
        .bind(wallet_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("address"))
    }

    // User Preferences Management
    pub async fn get_user_preferences(&self) -> Result<UserPreferences, Box<dyn std::error::Error>> {
        // Try to get preferences from settings table
        let result = sqlx::query(r#"
            SELECT value FROM settings WHERE key = 'user_preferences'
        "#)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = result {
            let value: String = row.get("value");
            let prefs: UserPreferences = serde_json::from_str(&value)?;
            Ok(prefs)
        } else {
            // Return default preferences if not found
            Ok(UserPreferences::default())
        }
    }

    pub async fn save_user_preferences(&self, prefs: &UserPreferences) -> Result<(), Box<dyn std::error::Error>> {
        let value = serde_json::to_string(prefs)?;

        sqlx::query(r#"
            INSERT INTO settings (key, value, updated_at)
            VALUES ('user_preferences', ?, datetime('now'))
            ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = datetime('now')
        "#)
        .bind(&value)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

// Helper function for liquidation price calculation
fn calculate_liquidation_price(direction: &str, entry_price: f64, leverage: f64) -> Option<f64> {
    // Simplified liquidation calculation assuming 100% margin maintenance
    // This is a basic approximation - real exchanges have more complex calculations
    let liquidation_distance = 1.0 / leverage;

    match direction {
        "long" => {
            // For long positions, liquidation happens when price drops
            Some(entry_price * (1.0 - liquidation_distance))
        },
        "short" => {
            // For short positions, liquidation happens when price rises
            Some(entry_price * (1.0 + liquidation_distance))
        },
        _ => None // Not applicable for non-leveraged positions
    }
}