//! HTTP and GraphQL API clients used across the Bonanca workspace.
//!
//! This crate wraps external REST and GraphQL endpoints for:
//!
//! - [`block_explorer`]: On-chain transaction history lookups (Etherscan V2).
//! - [`defi`]: Decentralized exchange aggregators and lending protocols (Aave V3, `CoW` Protocol,
//!   Jupiter, Kamino, Morpho, and 0x).
//! - [`price_feeds`]: Token price and market data providers (`CoinMarketCap`, `CoinGecko`,
//!   `DefiLlama`, and `DexScreener`).
//!
//! # Errors
//!
//! Fallible operations return [`Result`], which is a [`std::result::Result`] whose error type is
//! [`ApiErrors`]. It covers failed HTTP requests (including response decoding) and unsupported
//! chain IDs. The enum is `#[non_exhaustive]`, so external matches should include a wildcard arm.

use thiserror::Error;

/// Errors produced by the API clients.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ApiErrors {
    /// An HTTP request failed while being sent, or its response body could not be decoded. The
    /// [`reqwest::Error`] is the source.
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    /// No deployment is known for the requested chain ID.
    #[error("unsupported chain ID: {0}")]
    UnsupportedChainId(u64),
}

/// Result type returned by the API clients.
pub type Result<T> = std::result::Result<T, ApiErrors>;

/// Block explorer API clients.
pub mod block_explorer;
/// DeFi protocol API clients.
pub mod defi;
/// Price feed and market data API clients.
pub mod price_feeds;
