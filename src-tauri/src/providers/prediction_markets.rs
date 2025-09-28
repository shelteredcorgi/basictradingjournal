use async_trait::async_trait;
use chrono::Utc;
use serde::Deserialize;
use std::collections::HashMap;

use crate::price_engine::{PriceProvider, Price, AssetInfo, PriceError};

// Polymarket Provider
#[derive(Debug, Deserialize)]
struct PolymarketMarket {
    id: String,
    question: String,
    #[serde(rename = "outcomePrices")]
    outcome_prices: Vec<String>,
    outcomes: Vec<String>,
    #[serde(rename = "endDate")]
    end_date: Option<String>,
    #[serde(rename = "marketSlug")]
    market_slug: Option<String>,
}

pub struct PolymarketProvider {
    client: reqwest::Client,
}

impl PolymarketProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent("trading-journal/1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    async fn fetch_market(&self, market_id: &str) -> Result<PolymarketMarket, PriceError> {
        // Note: This is a simplified implementation
        // In practice, you'd need to use Polymarket's actual API endpoints
        let url = format!("https://gamma-api.polymarket.com/markets/{}", market_id);

        let response = self.client
            .get(&url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(PriceError::ProviderError(format!(
                "Polymarket API returned status: {}",
                response.status()
            )));
        }

        let market: PolymarketMarket = response
            .json()
            .await
            .map_err(|e| PriceError::ParseError(format!("Failed to parse Polymarket response: {}", e)))?;

        Ok(market)
    }
}

#[async_trait]
impl PriceProvider for PolymarketProvider {
    fn name(&self) -> &str {
        "polymarket"
    }

    fn supports(&self, _symbol: &str, venue: &str, asset_type: &str) -> bool {
        asset_type == "prediction" && venue.to_uppercase() == "POLYMARKET"
    }

    async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Polymarket doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let market = self.fetch_market(symbol).await?;

        // For simplicity, we'll take the first outcome price as the "Yes" probability
        let probability = if !market.outcome_prices.is_empty() {
            market.outcome_prices[0]
                .parse::<f64>()
                .map_err(|e| PriceError::ParseError(format!("Invalid price format: {}", e)))?
        } else {
            return Err(PriceError::ParseError("No outcome prices available".to_string()));
        };

        let mut metadata = HashMap::new();
        metadata.insert("question".to_string(), market.question.clone());
        metadata.insert("market_id".to_string(), market.id.clone());
        if let Some(end_date) = market.end_date {
            metadata.insert("end_date".to_string(), end_date);
        }
        if let Some(slug) = market.market_slug {
            metadata.insert("market_slug".to_string(), slug);
        }

        Ok(Price {
            symbol: symbol.to_string(),
            price: probability, // Price represents the probability
            probability: Some(probability),
            timestamp: Utc::now(),
            source: self.name().to_string(),
            market_type: asset_type.to_string(),
            metadata,
        })
    }

    async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Polymarket doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let market = self.fetch_market(symbol).await?;

        Ok(AssetInfo {
            symbol: symbol.to_string(),
            name: Some(market.question),
            asset_type: asset_type.to_string(),
            venue: venue.to_string(),
            tick_size: Some(0.01), // Polymarket uses cent precision
            lot_size: Some(1.0),
        })
    }

    fn rate_limit(&self) -> Option<u32> {
        Some(100) // Conservative estimate for Polymarket API
    }
}

// Kalshi Provider
#[derive(Debug, Deserialize)]
struct KalshiMarket {
    ticker: String,
    title: String,
    #[serde(rename = "yes_bid")]
    yes_bid: Option<f64>,
    #[serde(rename = "yes_ask")]
    yes_ask: Option<f64>,
    #[serde(rename = "last_price")]
    last_price: Option<f64>,
    #[serde(rename = "close_time")]
    close_time: Option<String>,
    status: Option<String>,
}

pub struct KalshiProvider {
    client: reqwest::Client,
}

impl KalshiProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent("trading-journal/1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    async fn fetch_market(&self, ticker: &str) -> Result<KalshiMarket, PriceError> {
        // Note: This is a simplified implementation
        // You would need to use Kalshi's actual API endpoints and authentication
        let url = format!("https://trading-api.kalshi.com/trade-api/v2/markets/{}", ticker);

        let response = self.client
            .get(&url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(PriceError::ProviderError(format!(
                "Kalshi API returned status: {}",
                response.status()
            )));
        }

        let market: KalshiMarket = response
            .json()
            .await
            .map_err(|e| PriceError::ParseError(format!("Failed to parse Kalshi response: {}", e)))?;

        Ok(market)
    }
}

#[async_trait]
impl PriceProvider for KalshiProvider {
    fn name(&self) -> &str {
        "kalshi"
    }

    fn supports(&self, _symbol: &str, venue: &str, asset_type: &str) -> bool {
        asset_type == "prediction" && venue.to_uppercase() == "KALSHI"
    }

    async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Kalshi doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let market = self.fetch_market(symbol).await?;

        // Use last price, or midpoint of bid/ask if available
        let price = if let Some(last) = market.last_price {
            last
        } else if let (Some(bid), Some(ask)) = (market.yes_bid, market.yes_ask) {
            (bid + ask) / 2.0
        } else {
            return Err(PriceError::ParseError("No price data available".to_string()));
        };

        // Convert cents to probability (Kalshi prices are in cents)
        let probability = price / 100.0;

        let mut metadata = HashMap::new();
        metadata.insert("title".to_string(), market.title.clone());
        metadata.insert("ticker".to_string(), market.ticker.clone());
        if let Some(close_time) = market.close_time {
            metadata.insert("close_time".to_string(), close_time);
        }
        if let Some(status) = market.status {
            metadata.insert("status".to_string(), status);
        }
        if let Some(bid) = market.yes_bid {
            metadata.insert("yes_bid".to_string(), bid.to_string());
        }
        if let Some(ask) = market.yes_ask {
            metadata.insert("yes_ask".to_string(), ask.to_string());
        }

        Ok(Price {
            symbol: symbol.to_string(),
            price: probability,
            probability: Some(probability),
            timestamp: Utc::now(),
            source: self.name().to_string(),
            market_type: asset_type.to_string(),
            metadata,
        })
    }

    async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Kalshi doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let market = self.fetch_market(symbol).await?;

        Ok(AssetInfo {
            symbol: symbol.to_string(),
            name: Some(market.title),
            asset_type: asset_type.to_string(),
            venue: venue.to_string(),
            tick_size: Some(0.01), // Kalshi uses cent precision
            lot_size: Some(1.0),
        })
    }

    fn rate_limit(&self) -> Option<u32> {
        Some(100) // Conservative estimate for Kalshi API
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polymarket_provider_supports() {
        let provider = PolymarketProvider::new();

        assert!(provider.supports("TRUMP-2024", "POLYMARKET", "prediction"));
        assert!(!provider.supports("AAPL", "NASDAQ", "stock"));
        assert!(!provider.supports("BTC", "COINBASE", "crypto"));
    }

    #[test]
    fn test_kalshi_provider_supports() {
        let provider = KalshiProvider::new();

        assert!(provider.supports("INXD-24DEC31", "KALSHI", "prediction"));
        assert!(!provider.supports("AAPL", "NASDAQ", "stock"));
        assert!(!provider.supports("BTC", "COINBASE", "crypto"));
    }
}