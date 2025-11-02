/**
 * Hyperliquid API Client
 * Based on the official Hyperliquid Python SDK patterns
 */

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

const MAINNET_API_URL: &str = "https://api.hyperliquid.xyz/info";

#[derive(Debug, Error)]
pub enum HyperliquidError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("API error: {0}")]
    Api(String),
    #[error("Parse error: {0}")]
    Parse(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub coin: String,
    pub szi: f64, // Position size (positive=long, negative=short)
    pub entry_px: f64,
    pub position_value: f64,
    pub unrealized_pnl: f64,
    pub liquidation_px: Option<f64>,
    pub margin_used: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AssetPosition {
    pub position: Position,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarginSummary {
    pub account_value: f64,
    pub total_margin_used: f64,
    pub total_ntl_pos: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserStateResponse {
    #[serde(rename = "assetPositions")]
    pub asset_positions: Vec<AssetPosition>,
    #[serde(rename = "marginSummary")]
    pub margin_summary: MarginSummary,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeFill {
    pub coin: String, // May be asset index like "@107"
    pub px: f64,
    pub sz: f64,
    pub side: String, // "B" = buy, "A" = sell
    pub time: i64, // Timestamp in milliseconds
    #[serde(rename = "startPosition")]
    pub start_position: f64,
    pub dir: String, // "Open Long", "Close Short", etc.
    #[serde(rename = "closedPnl")]
    pub closed_pnl: Option<f64>,
    pub oid: Option<i64>,
    pub hash: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UniverseAsset {
    pub name: String,
    pub max_leverage: Option<i64>,
    pub only_isolated: Option<bool>,
    pub sz_decimals: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MetaResponse {
    pub universe: Vec<UniverseAsset>,
}

pub struct HyperliquidClient {
    client: reqwest::Client,
    api_url: String,
    asset_name_cache: Option<HashMap<String, String>>,
    max_retries: usize,
    retry_delay: u64,
}

impl HyperliquidClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            api_url: MAINNET_API_URL.to_string(),
            asset_name_cache: None,
            max_retries: 3,
            retry_delay: 5,
        }
    }

    /// Get user state (positions and margin info)
    pub async fn get_user_state(&mut self, wallet_address: &str) -> Result<UserStateResponse, HyperliquidError> {
        let payload = serde_json::json!({
            "type": "clearinghouseState",
            "user": wallet_address
        });

        let response: serde_json::Value = self.post_request("", payload).await?;
        
        // Hyperliquid API may return data nested or flat
        let state_data = if let Some(data) = response.get("data") {
            data.clone()
        } else {
            response
        };

        // Try direct parsing first
        match serde_json::from_value::<UserStateResponse>(state_data.clone()) {
            Ok(state) => Ok(state),
            Err(_) => {
                // Try parsing with different structure (API might use different field names)
                // Fallback: construct from raw JSON
                let asset_positions = state_data
                    .get("assetPositions")
                    .or_else(|| state_data.get("asset_positions"))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();

                let margin_summary = state_data
                    .get("marginSummary")
                    .or_else(|| state_data.get("margin_summary"))
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_else(|| MarginSummary {
                        account_value: 0.0,
                        total_margin_used: 0.0,
                        total_ntl_pos: 0.0,
                    });

                Ok(UserStateResponse {
                    asset_positions: asset_positions
                        .into_iter()
                        .filter_map(|pos| {
                            // Handle both wrapped and unwrapped position structures
                            if let Some(position_obj) = pos.get("position") {
                                serde_json::from_value(position_obj.clone()).ok()
                                    .map(|pos: Position| AssetPosition { position: pos })
                            } else {
                                serde_json::from_value(pos).ok()
                            }
                        })
                        .collect(),
                    margin_summary,
                })
            }
        }
    }

    /// Get user fills (trade history) for last 24 hours
    pub async fn get_user_fills_24h(&self, wallet_address: &str) -> Result<Vec<TradeFill>, HyperliquidError> {
        use std::time::{SystemTime, UNIX_EPOCH};
        
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        
        let start_time = now - (24 * 60 * 60 * 1000); // 24 hours ago

        let payload = serde_json::json!({
            "type": "userFills",
            "user": wallet_address,
            "startTime": start_time
        });

        let response: serde_json::Value = self.post_request("", payload).await?;
        
        // Handle different response formats
        let fills = if response.is_array() {
            serde_json::from_value(response)
                .map_err(|e| HyperliquidError::Parse(e))?
        } else {
            // Try nested structure
            response
                .get("data")
                .and_then(|d| d.as_array())
                .map(|arr| {
                    serde_json::from_value(serde_json::Value::Array(arr.clone()))
                        .unwrap_or_default()
                })
                .unwrap_or_default()
        };

        Ok(fills)
    }

    /// Get meta information (asset universe)
    pub async fn get_meta(&mut self) -> Result<MetaResponse, HyperliquidError> {
        let payload = serde_json::json!({
            "type": "meta"
        });

        let response: serde_json::Value = self.post_request("", payload).await?;
        let meta = serde_json::from_value(response)
            .map_err(|e| HyperliquidError::Parse(e))?;

        Ok(meta)
    }

    /// Get asset name mapping (resolves "@107" -> "BTC")
    pub async fn get_asset_name_mapping(&mut self) -> Result<HashMap<String, String>, HyperliquidError> {
        if let Some(ref cache) = self.asset_name_cache {
            return Ok(cache.clone());
        }

        let meta = self.get_meta().await?;
        let mut mapping = HashMap::new();

        for (i, asset) in meta.universe.iter().enumerate() {
            let index = format!("@{}", i);
            mapping.insert(index, asset.name.clone());
            mapping.insert(asset.name.clone(), asset.name.clone()); // Also map name to itself
        }

        self.asset_name_cache = Some(mapping.clone());
        Ok(mapping)
    }

    /// Resolve asset name from ID
    pub async fn resolve_asset_name(&mut self, asset_id: &str) -> Result<String, HyperliquidError> {
        let mapping = self.get_asset_name_mapping().await?;
        Ok(mapping
            .get(asset_id)
            .cloned()
            .unwrap_or_else(|| asset_id.to_string()))
    }

    /// Internal POST request with retry logic
    async fn post_request(&self, endpoint: &str, payload: serde_json::Value) -> Result<serde_json::Value, HyperliquidError> {
        let url = if endpoint.is_empty() {
            self.api_url.clone()
        } else {
            format!("{}/{}", self.api_url, endpoint)
        };

        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            match self.client
                .post(&url)
                .json(&payload)
                .timeout(std::time::Duration::from_secs(30))
                .send()
                .await
            {
                Ok(response) => {
                    if response.status().is_success() {
                        let json: serde_json::Value = response.json().await?;
                        return Ok(json);
                    } else {
                        let status = response.status();
                        let text = response.text().await.unwrap_or_default();
                        last_error = Some(HyperliquidError::Api(format!(
                            "HTTP {}: {}",
                            status, text
                        )));
                    }
                }
                Err(e) => {
                    last_error = Some(HyperliquidError::Network(e));
                }
            }

            // Exponential backoff
            if attempt < self.max_retries {
                let wait_time = self.retry_delay * (2_u64.pow(attempt as u32));
                tokio::time::sleep(std::time::Duration::from_secs(wait_time)).await;
            }
        }

        Err(last_error.unwrap_or_else(|| HyperliquidError::Api("Request failed".to_string())))
    }
}

impl Default for HyperliquidClient {
    fn default() -> Self {
        Self::new()
    }
}

