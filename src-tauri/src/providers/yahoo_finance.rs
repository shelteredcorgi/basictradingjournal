use async_trait::async_trait;
use chrono::Utc;
use serde::Deserialize;
use std::collections::HashMap;

use crate::price_engine::{PriceProvider, Price, AssetInfo, PriceError};

#[derive(Debug, Deserialize)]
struct YahooQuoteResponse {
    #[serde(rename = "quoteResponse")]
    quote_response: QuoteResponse,
}

#[derive(Debug, Deserialize)]
struct QuoteResponse {
    result: Vec<YahooQuote>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YahooQuote {
    symbol: String,
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: Option<f64>,
    #[serde(rename = "regularMarketTime")]
    regular_market_time: Option<i64>,
    #[serde(rename = "longName")]
    long_name: Option<String>,
    #[serde(rename = "shortName")]
    short_name: Option<String>,
    #[serde(rename = "quoteType")]
    quote_type: Option<String>,
    exchange: Option<String>,
    #[serde(rename = "marketState")]
    market_state: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YahooSearchResponse {
    quotes: Vec<YahooSearchQuote>,
}

#[derive(Debug, Deserialize)]
struct YahooSearchQuote {
    symbol: String,
    #[serde(rename = "longname")]
    longname: Option<String>,
    #[serde(rename = "shortname")]
    shortname: Option<String>,
    #[serde(rename = "quoteType")]
    quote_type: Option<String>,
    exchange: Option<String>,
}

pub struct YahooFinanceProvider {
    client: reqwest::Client,
}

impl YahooFinanceProvider {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    fn normalize_symbol(&self, symbol: &str) -> String {
        // Yahoo Finance specific symbol normalization
        let symbol = symbol.to_uppercase();

        // Handle common crypto symbols
        match symbol.as_str() {
            "BTC" => "BTC-USD".to_string(),
            "ETH" => "ETH-USD".to_string(),
            "SOL" => "SOL-USD".to_string(),
            "DOGE" => "DOGE-USD".to_string(),
            _ => {
                // If it doesn't contain a dash and looks like crypto, add -USD
                if !symbol.contains('-') && (symbol.len() <= 5) && !symbol.chars().any(|c| c.is_ascii_digit()) {
                    // Check if it might be a crypto by looking at common patterns
                    if symbol.len() >= 2 && symbol.len() <= 5 {
                        format!("{}-USD", symbol)
                    } else {
                        symbol
                    }
                } else {
                    symbol
                }
            }
        }
    }

    async fn fetch_quote(&self, symbol: &str) -> Result<YahooQuote, PriceError> {
        let normalized_symbol = self.normalize_symbol(symbol);
        let url = format!(
            "https://query1.finance.yahoo.com/v7/finance/quote?symbols={}",
            normalized_symbol
        );

        let response = self.client
            .get(&url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(PriceError::ProviderError(format!(
                "Yahoo Finance API returned status: {}",
                response.status()
            )));
        }

        let yahoo_response: YahooQuoteResponse = response
            .json()
            .await
            .map_err(|e| PriceError::ParseError(format!("Failed to parse Yahoo response: {}", e)))?;

        if let Some(error) = yahoo_response.quote_response.error {
            return Err(PriceError::ProviderError(format!("Yahoo Finance error: {}", error)));
        }

        yahoo_response.quote_response.result
            .into_iter()
            .next()
            .ok_or_else(|| PriceError::SymbolNotFound(symbol.to_string()))
    }
}

#[async_trait]
impl PriceProvider for YahooFinanceProvider {
    fn name(&self) -> &str {
        "yahoo_finance"
    }

    fn supports(&self, _symbol: &str, venue: &str, asset_type: &str) -> bool {
        // Yahoo Finance supports stocks and crypto, but not prediction markets
        matches!(asset_type, "stock" | "crypto") &&
        // Support major venues/exchanges
        matches!(venue.to_uppercase().as_str(),
            "NASDAQ" | "NYSE" | "COINBASE" | "BINANCE" | "CRYPTO" | "USD" | "AUTO" | ""
        )
    }

    async fn get_price(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<Price, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Yahoo Finance doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let quote = self.fetch_quote(symbol).await?;

        let price = quote.regular_market_price
            .ok_or_else(|| PriceError::ParseError("No price data available".to_string()))?;

        let timestamp = if let Some(market_time) = quote.regular_market_time {
            chrono::DateTime::from_timestamp(market_time, 0)
                .unwrap_or_else(|| Utc::now())
        } else {
            Utc::now()
        };

        let mut metadata = HashMap::new();
        if let Some(market_state) = quote.market_state {
            metadata.insert("market_state".to_string(), market_state);
        }
        if let Some(exchange) = quote.exchange {
            metadata.insert("exchange".to_string(), exchange);
        }
        if let Some(quote_type) = quote.quote_type {
            metadata.insert("quote_type".to_string(), quote_type);
        }

        Ok(Price {
            symbol: symbol.to_string(),
            price,
            probability: None, // Not applicable for traditional assets
            timestamp,
            source: self.name().to_string(),
            market_type: asset_type.to_string(),
            metadata,
        })
    }

    async fn get_asset_info(&self, symbol: &str, venue: &str, asset_type: &str) -> Result<AssetInfo, PriceError> {
        if !self.supports(symbol, venue, asset_type) {
            return Err(PriceError::ProviderError(format!(
                "Yahoo Finance doesn't support {}/{}/{}",
                symbol, venue, asset_type
            )));
        }

        let quote = self.fetch_quote(symbol).await?;

        let name = quote.long_name
            .or(quote.short_name)
            .unwrap_or_else(|| symbol.to_string());

        let actual_venue = quote.exchange
            .unwrap_or_else(|| venue.to_string());

        // Determine tick size based on asset type and price
        let tick_size = if asset_type == "crypto" {
            Some(0.01) // Most crypto has 2 decimal places on Yahoo
        } else {
            Some(0.01) // Most stocks trade in cents
        };

        Ok(AssetInfo {
            symbol: symbol.to_string(),
            name: Some(name),
            asset_type: asset_type.to_string(),
            venue: actual_venue,
            tick_size,
            lot_size: Some(1.0),
        })
    }

    fn rate_limit(&self) -> Option<u32> {
        Some(60) // Conservative rate limit for Yahoo Finance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_yahoo_provider_supports() {
        let provider = YahooFinanceProvider::new();

        assert!(provider.supports("AAPL", "NASDAQ", "stock"));
        assert!(provider.supports("BTC", "COINBASE", "crypto"));
        assert!(!provider.supports("TRUMP-2024", "POLYMARKET", "prediction"));
    }

    #[tokio::test]
    async fn test_symbol_normalization() {
        let provider = YahooFinanceProvider::new();

        assert_eq!(provider.normalize_symbol("BTC"), "BTC-USD");
        assert_eq!(provider.normalize_symbol("ETH"), "ETH-USD");
        assert_eq!(provider.normalize_symbol("AAPL"), "AAPL");
        assert_eq!(provider.normalize_symbol("BTC-USD"), "BTC-USD");
    }

    #[tokio::test]
    #[ignore] // This test requires network access
    async fn test_get_price_aapl() {
        let provider = YahooFinanceProvider::new();
        let result = provider.get_price("AAPL", "NASDAQ", "stock").await;

        match result {
            Ok(price) => {
                assert_eq!(price.symbol, "AAPL");
                assert!(price.price > 0.0);
                assert_eq!(price.source, "yahoo_finance");
                assert_eq!(price.market_type, "stock");
            }
            Err(e) => panic!("Failed to get AAPL price: {}", e),
        }
    }
}