//! Clients for cryptocurrency price feeds.
//!
//! [`prices`] wraps the price feed APIs exposed by `bonanca-api-lib` behind
//! small per-provider clients.
//!
//! # Errors
//!
//! Fallible operations return [`OracleErrors`]: upstream request or decoding
//! failures carry the underlying error as a source, and empty responses produce
//! a dedicated missing-data variant. The enum is `#[non_exhaustive]`, so
//! external matches should include a wildcard arm.

pub mod prices;

use thiserror::Error;

/// Errors produced while querying a price feed through [`prices`].
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum OracleErrors {
    /// An upstream price feed request failed, or its response could not be
    /// decoded. The underlying error is the source.
    #[error("price feed request failed")]
    ApiRequest {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    /// A price feed response did not contain the requested quote or pair data.
    #[error("missing price data: {0}")]
    MissingData(String),
}
