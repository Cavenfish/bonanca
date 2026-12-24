//! EVM Errors
//!
//! This crate provides an error enum for all possible errors related to EVM chains
use std::num::ParseFloatError;

use bonanca_api_lib::ApiErrors;
use bonanca_keyvault::KeyVaultErrors;
use solana_sdk::pubkey::ParsePubkeyError;
use thiserror::Error;

/// EVM Errors
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum SolErrors {
    /// General EVM errors that arise as one-offs
    #[error("{0}")]
    GeneralError(String),

    /// API-related errors arising during API calls
    #[error("ApiError: {0}")]
    Api(#[from] ApiErrors),

    /// Solana client errors
    #[error("SolanaClientError: {0}")]
    ClientError(#[from] solana_client::client_error::ClientError),

    /// Solana client errors
    #[error("SolanaSignerError: {0}")]
    SignerError(#[from] solana_sdk::signer::SignerError),

    /// KeyVault-related errors arising during vault loading, decryption,
    /// or HD child key derivation.
    #[error("KeyVaultError: {0}")]
    KeyVault(#[from] KeyVaultErrors),

    /// No public key was recorded in the keyvault for the requested derivation path.
    #[error("no public key found in keyvault for derivation path: {0}")]
    MissingPublicKey(String),

    /// Invalid public key
    #[error("invalid public key: {0}")]
    InvalidPublicKey(#[from] ParsePubkeyError),

    /// The provided private key bytes are invalid or cannot be parsed into a signing key.
    #[error("invalid private key")]
    InvalidPrivateKey,

    /// An operation requiring a transaction signature or private key was attempted
    /// on a wallet loaded in view-only mode.
    #[error("wallet is in view-only mode: operation requires a private key / signer")]
    MissingSigner,

    /// The provided RPC endpoint URL could not be parsed.
    #[error("invalid RPC URL: {0}")]
    InvalidRpcUrl(String),

    /// Parsing a numeric string into a floating-point value failed.
    #[error("failed to parse floating-point number: {0}")]
    ParseFloat(#[from] ParseFloatError),

    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

    #[error("token account, {0}, not found")]
    TokenAccountNotFound(String),

    #[error("missing transaction metadata")]
    MissingTransactionMeta,
}
