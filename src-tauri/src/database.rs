use sqlx::{sqlite::SqlitePool, Row};
use serde::{Deserialize, Serialize};
use tauri::api::path::home_dir;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Asset {
    pub id: i64,
    pub symbol: String,
    pub venue: String,
    pub asset_type: String, // "stock", "crypto", "prediction"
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
    pub direction: String, // "long", "short", "yes", "no"
    pub strategy_id: Option<i64>,
    pub notes: Option<String>,
    pub market_type: String, // "traditional", "prediction"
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

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let home = home_dir().ok_or("Failed to get home directory")?;
        let journal_dir = home.join("TradingJournal");

        // Create directory if it doesn't exist
        if !journal_dir.exists() {
            std::fs::create_dir_all(&journal_dir)?;
        }

        let db_path = journal_dir.join("journal.db");
        let database_url = format!("sqlite:{}", db_path.to_string_lossy());

        let pool = SqlitePool::connect(&database_url).await?;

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
                asset_type TEXT NOT NULL CHECK (asset_type IN ('stock', 'crypto', 'prediction')),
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
                direction TEXT NOT NULL CHECK (direction IN ('long', 'short', 'yes', 'no')),
                strategy_id INTEGER,
                notes TEXT,
                market_type TEXT NOT NULL CHECK (market_type IN ('traditional', 'prediction')),
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (asset_id) REFERENCES assets(id)
            )
        "#).execute(&self.pool).await?;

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

        // Create indexes for performance
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_asset_id ON trades(asset_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_opened_at ON trades(opened_at)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trades_market_type ON trades(market_type)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_trade_legs_trade_id ON trade_legs(trade_id)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_prices_cache_asset_timestamp ON prices_cache(asset_id, timestamp)").execute(&self.pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_prediction_markets_asset_id ON prediction_markets(asset_id)").execute(&self.pool).await?;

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
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let result = sqlx::query(r#"
            INSERT INTO trades (asset_id, opened_at, direction, market_type, notes)
            VALUES (?, ?, ?, ?, ?)
            RETURNING id
        "#)
        .bind(asset_id)
        .bind(opened_at)
        .bind(direction)
        .bind(market_type)
        .bind(notes)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.get("id"))
    }

    pub async fn get_trades(&self, limit: Option<i64>, market_type_filter: Option<&str>) -> Result<Vec<TradeWithAsset>, Box<dyn std::error::Error>> {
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

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        let trades = sqlx::query_as::<_, TradeWithAsset>(&query)
            .fetch_all(&self.pool)
            .await?;

        Ok(trades)
    }
}