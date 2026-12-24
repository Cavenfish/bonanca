//! Per-provider clients for token prices and trading pair data.

use bonanca_api_lib::price_feeds::{
    cmc::CoinMarketCapApi,
    coin_gecko::{CoinGeckoApi, TokenOhlcData},
    defi_llama::DefiLlamaApi,
    dexscreener::{DexScreenerApi, DexScreenerPairData},
};

use crate::OracleErrors;

/// Wraps an upstream API error as the source of an [`OracleErrors::ApiRequest`].
fn api_error<E: Into<Box<dyn std::error::Error + Send + Sync>>>(source: E) -> OracleErrors {
    OracleErrors::ApiRequest { source: source.into() }
}

/// Time window for `CoinGecko` OHLC data.
pub enum CoinGeckoDays {
    /// One day.
    Day,
    /// One week.
    Week,
    /// Two weeks.
    TwoWeeks,
    /// One month.
    Month,
    /// Three months.
    ThreeMonths,
    /// Six months.
    HalfYear,
    /// One year.
    Year,
}

/// `CoinGecko` price feed client.
pub struct CoinGecko {
    api: CoinGeckoApi,
}

impl CoinGecko {
    /// Creates a client using the given `CoinGecko` API key.
    pub fn new(api_key: String) -> Self {
        let api = CoinGeckoApi::new(api_key);
        Self { api }
    }

    /// Returns the USD price of `amount` units of the token identified by `id`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `CoinGecko` request or response
    /// decoding fails.
    pub async fn get_token_price(&self, id: &str, amount: f64) -> Result<f64, OracleErrors> {
        let data = self.api.get_token_price("usd", id, "4").await.map_err(api_error)?;

        Ok(data.price * amount)
    }

    /// Returns OHLC data for `id` in `currency` over `days`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `CoinGecko` request or response
    /// decoding fails.
    pub async fn get_ohlc_by_id(
        &self,
        currency: &str,
        id: &str,
        days: CoinGeckoDays,
        precision: &str,
    ) -> Result<Vec<TokenOhlcData>, OracleErrors> {
        let gecko_days = match days {
            CoinGeckoDays::Day => "1",
            CoinGeckoDays::Week => "7",
            CoinGeckoDays::TwoWeeks => "14",
            CoinGeckoDays::Month => "30",
            CoinGeckoDays::ThreeMonths => "90",
            CoinGeckoDays::HalfYear => "180",
            CoinGeckoDays::Year => "365",
        };

        self.api.get_ohlc_by_id(currency, id, gecko_days, precision).await.map_err(api_error)
    }
}

/// `CoinMarketCap` price feed client.
pub struct CoinMarketCap {
    api: CoinMarketCapApi,
}

impl CoinMarketCap {
    /// Creates a client using the given `CoinMarketCap` API key.
    pub fn new(api_key: String) -> Self {
        let api = CoinMarketCapApi::new(api_key);
        Self { api }
    }

    /// Returns the USD price of `amount` units of the token with `symbol`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `CoinMarketCap` request or
    /// response decoding fails, or [`OracleErrors::MissingData`] if the response
    /// contains no quote or no USD price for `symbol`.
    pub async fn get_token_price(&self, symbol: &str, amount: f64) -> Result<f64, OracleErrors> {
        let quote = self.api.get_price_quote(symbol, amount).await.map_err(api_error)?;

        let data = quote.data.first().ok_or_else(|| {
            OracleErrors::MissingData(format!("no quote data for symbol {symbol}"))
        })?;

        let value = data.quote.usd.price.ok_or_else(|| {
            OracleErrors::MissingData(format!("no USD price for symbol {symbol}"))
        })?;

        Ok(value)
    }
}

/// `DefiLlama` price feed client.
pub struct DefiLlama {
    api: DefiLlamaApi,
}

impl DefiLlama {
    /// Creates a client for the `DefiLlama` price feed.
    pub fn new() -> Self {
        let api = DefiLlamaApi::new();
        Self { api }
    }

    /// Returns the USD price of `amount` units of `token` on `chain`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `DefiLlama` request or response
    /// decoding fails, or [`OracleErrors::MissingData`] if the response contains
    /// no price for `token` on `chain`.
    pub async fn get_token_price(
        &self,
        token: &str,
        amount: f64,
        chain: &str,
    ) -> Result<f64, OracleErrors> {
        let quote = self.api.get_price_quote(chain, token).await.map_err(api_error)?;
        let price = quote
            .coins
            .values()
            .next()
            .ok_or_else(|| {
                OracleErrors::MissingData(format!("no price for token {token} on {chain}"))
            })?
            .price;
        let value = price * amount;

        Ok(value)
    }
}

/// `DexScreener` trading pair client.
pub struct DexScreener {
    api: DexScreenerApi,
}

impl DexScreener {
    /// Creates a client for the `DexScreener` API.
    pub fn new() -> Self {
        let api = DexScreenerApi::new();
        Self { api }
    }

    /// Returns data for `pair` on `chain`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `DexScreener` request or
    /// response decoding fails, or [`OracleErrors::MissingData`] if no pair was
    /// returned.
    pub async fn get_pair_data(
        &self,
        chain: &str,
        pair: &str,
    ) -> Result<DexScreenerPairData, OracleErrors> {
        let resp = self.api.get_pair_data(chain, pair).await.map_err(api_error)?;

        resp.pair
            .ok_or_else(|| OracleErrors::MissingData(format!("pair not found: {chain}/{pair}")))
    }

    /// Returns pairs matching `query`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `DexScreener` request or
    /// response decoding fails, or [`OracleErrors::MissingData`] if no pairs
    /// were returned.
    pub async fn get_pairs_from_query(
        &self,
        query: &str,
    ) -> Result<Vec<DexScreenerPairData>, OracleErrors> {
        let resp = self.api.get_pairs_from_query(query).await.map_err(api_error)?;

        resp.pairs.ok_or_else(|| OracleErrors::MissingData(format!("no pairs found for: {query}")))
    }

    /// Returns trading pairs for `token` on `chain`.
    ///
    /// # Errors
    ///
    /// Returns [`OracleErrors::ApiRequest`] if the `DexScreener` request or
    /// response decoding fails.
    pub async fn get_token_pairs(
        &self,
        chain: &str,
        token: &str,
    ) -> Result<Vec<DexScreenerPairData>, OracleErrors> {
        self.api.get_token_pairs(chain, token).await.map_err(api_error)
    }
}
