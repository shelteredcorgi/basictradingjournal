use async_trait::async_trait;
use chrono::Utc;
use serde::Deserialize;
use std::collections::HashMap;

use crate::price_engine::{PriceProvider, Price, AssetInfo, PriceError};

#[derive(Debug, Deserialize)]
struct CoinGeckoResponse {
    #[serde(flatten)]
    prices: HashMap<String, CoinGeckoPriceData>,
}

#[derive(Debug, Clone, Deserialize)]
struct CoinGeckoPriceData {
    usd: f64,
    last_updated_at: Option<i64>,
}

pub struct CryptoProvider {
    client: reqwest::Client,
}

impl CryptoProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent("trading-journal/1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    fn normalize_symbol(&self, symbol: &str) -> String {
        // Convert common symbols to CoinGecko IDs
        match symbol.to_uppercase().as_str() {
            "BTC" => "bitcoin".to_string(),
            "ETH" => "ethereum".to_string(),
            "SOL" => "solana".to_string(),
            "DOGE" => "dogecoin".to_string(),
            "ADA" => "cardano".to_string(),
            "DOT" => "polkadot".to_string(),
            "AVAX" => "avalanche-2".to_string(),
            "MATIC" => "matic-network".to_string(),
            "LINK" => "chainlink".to_string(),
            "UNI" => "uniswap".to_string(),
            _ => symbol.to_lowercase(),
        }
    }

    async fn fetch_price(&self, symbol: &str) -> Result<CoinGeckoPriceData, PriceError> {
        let coin_id = self.normalize_symbol(symbol);
        let url = format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd&include_last_updated_at=true",
            coin_id
        );

        let response = self.client
            .get(&url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(PriceError::ProviderError(format!(
                "CoinGecko API returned status: {}",
                response.status()
            )));
        }

        let gecko_response: CoinGeckoResponse = response
            .json()
            .await
            .map_err(|e| PriceError::ParseError(format!("Failed to parse CoinGecko response: {}", e)))?;

        gecko_response.prices
            .get(&coin_id)
            .cloned()
            .ok_or_else(|| PriceError::SymbolNotFound(symbol.to_string()))
    }
}

#[async_trait]
impl PriceProvider for CryptoProvider {
    fn name(&self) -> &str {
        "coingecko"
    }

    fn supports(&self, _symbol: &str, venue: &str, asset_type: &str) -> bool {
        asset_type == "crypto" &&
        matches!(venue.to_uppercase().as_str(),
            "COINBASE" | "BINANCE" | "CRYPTO" | "USD" | "AUTO" | ""
        )
    }

    async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "CoinGecko doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let price_data = self.fetch_price(symbol).await?;

        let timestamp = if let Some(updated_at) = price_data.last_updated_at {
            chrono::DateTime::from_timestamp(updated_at, 0)
                .unwrap_or_else(|| Utc::now())
        } else {
            Utc::now()
        };

        let metadata = HashMap::new();

        Ok(Price {
            symbol: symbol.to_string(),
            price: price_data.usd,
            probability: None,
            timestamp,
            source: self.name().to_string(),
            market_type: asset_type.to_string(),
            metadata,
        })
    }

    async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "CoinGecko doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        // For crypto, we can provide basic info
        let name = match symbol.to_uppercase().as_str() {
            "BTC" => "Bitcoin",
            "ETH" => "Ethereum",
            "SOL" => "Solana",
            "DOGE" => "Dogecoin",
            "ADA" => "Cardano",
            "DOT" => "Polkadot",
            "AVAX" => "Avalanche",
            "MATIC" => "Polygon",
            "LINK" => "Chainlink",
            "UNI" => "Uniswap",
            _ => symbol,
        };

        Ok(AssetInfo {
            symbol: symbol.to_string(),
            name: Some(name.to_string()),
            asset_type: asset_type.to_string(),
            venue: venue.to_string(),
            tick_size: Some(0.01), // Most crypto exchanges use 2 decimal places
            lot_size: Some(0.00001), // Most crypto can be bought in small fractions
        })
    }

    fn rate_limit(&self) -> Option<u32> {
        Some(50) // CoinGecko free tier allows ~50 requests per minute
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_provider_supports() {
        let provider = CryptoProvider::new();

        assert!(provider.supports("BTC", "COINBASE", "crypto"));
        assert!(provider.supports("ETH", "BINANCE", "crypto"));
        assert!(!provider.supports("AAPL", "NASDAQ", "stock"));
        assert!(!provider.supports("TRUMP-2024", "POLYMARKET", "prediction"));
    }

    #[test]
    fn test_symbol_normalization() {
        let provider = CryptoProvider::new();

        assert_eq!(provider.normalize_symbol("BTC"), "bitcoin");
        assert_eq!(provider.normalize_symbol("ETH"), "ethereum");
        assert_eq!(provider.normalize_symbol("SOL"), "solana");
        assert_eq!(provider.normalize_symbol("unknown"), "unknown");
    }

    #[tokio::test]
    #[ignore] // This test requires network access
    async fn test_get_price_btc() {
        let provider = CryptoProvider::new();
        let result = provider.get_price("BTC", "COINBASE", "crypto").await;

        match result {
            Ok(price) => {
                assert_eq!(price.symbol, "BTC");
                assert!(price.price > 0.0);
                assert_eq!(price.source, "coingecko");
                assert_eq!(price.market_type, "crypto");
            }
            Err(e) => panic!("Failed to get BTC price: {}", e),
        }
    }
}