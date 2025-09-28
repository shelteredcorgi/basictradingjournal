use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PriceError {
    #[error("Provider error: {0}")]
    ProviderError(String),
    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("Rate limited")]
    RateLimited,
    #[error("Symbol not found: {0}")]
    SymbolNotFound(String),
    #[error("Invalid symbol format: {0}")]
    InvalidSymbolFormat(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Price {
    pub symbol: String,
    pub price: f64,
    pub probability: Option<f64>, // For prediction markets
    pub timestamp: DateTime<Utc>,
    pub source: String,
    pub market_type: String, // "traditional" or "prediction"
    pub metadata: HashMap<String, String>, // Additional provider-specific data
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetInfo {
    pub symbol: String,
    pub name: Option<String>,
    pub asset_type: String, // "stock", "crypto", "prediction"
    pub venue: String,
    pub tick_size: Option<f64>,
    pub lot_size: Option<f64>,
}

/// Trait for price providers
#[async_trait]
pub trait PriceProvider: Send + Sync {
    /// Get the provider name
    fn name(&self) -> &str;

    /// Check if this provider supports the given symbol/venue combination
    fn supports(&self, symbol: &str, venue: &str, asset_type: &str) -> bool;

    /// Get current price for a symbol
    async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError>;

    /// Get multiple prices at once (batch operation)
    async fn get_prices(&self, symbols: &[(String, String, String)]) -> Result<Vec<Price>, PriceError> {
        let mut prices = Vec::new();
        for (symbol, venue, asset_type) in symbols {
            match self.get_price(symbol, venue, asset_type).await {
                Ok(price) => prices.push(price),
                Err(e) => eprintln!("Failed to get price for {}: {}", symbol, e),
            }
        }
        Ok(prices)
    }

    /// Get asset information (name, type, etc.)
    async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError>;

    /// Get rate limit information (requests per minute)
    fn rate_limit(&self) -> Option<u32>;
}

/// Configuration for price providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub enabled: bool,
    pub priority: u8, // Lower number = higher priority
    pub api_key: Option<String>,
    pub rate_limit: Option<u32>,
    pub timeout_ms: u64,
    pub custom_settings: HashMap<String, String>,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            enabled: true,
            priority: 100,
            api_key: None,
            rate_limit: Some(60), // 60 requests per minute
            timeout_ms: 5000,
            custom_settings: HashMap::new(),
        }
    }
}

/// Main price engine that coordinates multiple providers
pub struct PriceEngine {
    providers: Vec<Box<dyn PriceProvider>>,
    config: HashMap<String, ProviderConfig>,
    client: reqwest::Client,
}

impl PriceEngine {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            providers: Vec::new(),
            config: HashMap::new(),
            client,
        }
    }

    /// Add a price provider
    pub fn add_provider(&mut self, provider: Box<dyn PriceProvider>, config: ProviderConfig) {
        self.config.insert(provider.name().to_string(), config);
        self.providers.push(provider);
    }

    /// Get providers sorted by priority (enabled only)
    fn get_sorted_providers(&self) -> Vec<&Box<dyn PriceProvider>> {
        let mut providers: Vec<_> = self.providers
            .iter()
            .filter(|p| {
                self.config
                    .get(p.name())
                    .map(|c| c.enabled)
                    .unwrap_or(false)
            })
            .collect();

        providers.sort_by_key(|p| {
            self.config
                .get(p.name())
                .map(|c| c.priority)
                .unwrap_or(255)
        });

        providers
    }

    /// Get current price for a symbol, trying providers in priority order
    pub async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
        let providers = self.get_sorted_providers();

        for provider in providers {
            if provider.supports(symbol, venue, asset_type) {
                match provider.get_price(symbol, venue, asset_type).await {
                    Ok(price) => return Ok(price),
                    Err(e) => {
                        eprintln!("Provider {} failed for {}: {}", provider.name(), symbol, e);
                        continue;
                    }
                }
            }
        }

        Err(PriceError::SymbolNotFound(format!("{}@{}", symbol, venue)))
    }

    /// Get multiple prices, distributing across providers optimally
    pub async fn get_prices(&self, symbols: &[(String, String, String)]) -> Result<Vec<Price>, PriceError> {
        let providers = self.get_sorted_providers();
        let mut prices = Vec::new();
        let mut failed_symbols = Vec::new();

        for (symbol, venue, asset_type) in symbols {
            let mut found = false;

            for provider in &providers {
                if provider.supports(symbol, venue, asset_type) {
                    match provider.get_price(symbol, venue, asset_type).await {
                        Ok(price) => {
                            prices.push(price);
                            found = true;
                            break;
                        }
                        Err(e) => {
                            eprintln!("Provider {} failed for {}: {}", provider.name(), symbol, e);
                            continue;
                        }
                    }
                }
            }

            if !found {
                failed_symbols.push(format!("{}@{}", symbol, venue));
            }
        }

        if !failed_symbols.is_empty() {
            eprintln!("Failed to get prices for: {}", failed_symbols.join(", "));
        }

        Ok(prices)
    }

    /// Get asset information
    pub async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
        let providers = self.get_sorted_providers();

        for provider in providers {
            if provider.supports(symbol, venue, asset_type) {
                match provider.get_asset_info(symbol, venue, asset_type).await {
                    Ok(info) => return Ok(info),
                    Err(e) => {
                        eprintln!("Provider {} failed to get asset info for {}: {}", provider.name(), symbol, e);
                        continue;
                    }
                }
            }
        }

        Err(PriceError::SymbolNotFound(format!("{}@{}", symbol, venue)))
    }

    /// Update provider configuration
    pub fn update_provider_config(&mut self, name: &str, config: ProviderConfig) {
        self.config.insert(name.to_string(), config);
    }

    /// Get HTTP client for providers
    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockProvider {
        name: String,
        supported_symbols: Vec<String>,
    }

    impl MockProvider {
        fn new(name: &str, symbols: Vec<&str>) -> Self {
            Self {
                name: name.to_string(),
                supported_symbols: symbols.into_iter().map(|s| s.to_string()).collect(),
            }
        }
    }

    #[async_trait]
    impl PriceProvider for MockProvider {
        fn name(&self) -> &str {
            &self.name
        }

        fn supports(&self, symbol: &str, _venue: &str, _asset_type: &str) -> bool {
            self.supported_symbols.contains(&symbol.to_string())
        }

        async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
            if !self.supports(symbol, venue, asset_type) {
                return Err(PriceError::SymbolNotFound(symbol.to_string()));
            }

            Ok(Price {
                symbol: symbol.to_string(),
                price: 100.0,
                probability: None,
                timestamp: Utc::now(),
                source: self.name.clone(),
                market_type: asset_type.to_string(),
                metadata: HashMap::new(),
            })
        }

        async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
            if !self.supports(symbol, venue, asset_type) {
                return Err(PriceError::SymbolNotFound(symbol.to_string()));
            }

            Ok(AssetInfo {
                symbol: symbol.to_string(),
                name: Some(format!("{} Test Asset", symbol)),
                asset_type: asset_type.to_string(),
                venue: venue.to_string(),
                tick_size: Some(0.01),
                lot_size: Some(1.0),
            })
        }

        fn rate_limit(&self) -> Option<u32> {
            Some(60)
        }
    }

    #[tokio::test]
    async fn test_price_engine_priority() {
        let mut engine = PriceEngine::new();

        // Add providers with different priorities
        let provider1 = Box::new(MockProvider::new("provider1", vec!["AAPL"]));
        let provider2 = Box::new(MockProvider::new("provider2", vec!["AAPL"]));

        let mut config1 = ProviderConfig::default();
        config1.priority = 2;
        config1.name = "provider1".to_string();

        let mut config2 = ProviderConfig::default();
        config2.priority = 1; // Higher priority (lower number)
        config2.name = "provider2".to_string();

        engine.add_provider(provider1, config1);
        engine.add_provider(provider2, config2);

        let price = engine.get_price("AAPL", "NASDAQ", "stock").await.unwrap();
        assert_eq!(price.source, "provider2"); // Should use higher priority provider
    }
}