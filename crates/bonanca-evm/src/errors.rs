//! EVM Errors
//!
//! This crate provides an error enum for all possible errors related to EVM chains
use std::num::ParseFloatError;

use alloy::{
    contract::Error as ContractError, hex::FromHexError, providers::PendingTransactionError,
    signers::Error as SignerError, transports::TransportError,
};
use alloy_primitives::{AddressError, utils::UnitsError};
use bonanca_keyvault::KeyVaultErrors;
use thiserror::Error;

/// EVM Errors
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum EvmErrors {
    /// KeyVault-related errors arising during vault loading, decryption,
    /// or HD child key derivation.
    #[error("KeyVaultError: {0}")]
    KeyVault(#[from] KeyVaultErrors),

    /// No public key was recorded in the keyvault for the requested derivation path.
    #[error("no public key found in keyvault for derivation path: {0}")]
    MissingPublicKey(String),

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

    /// An EVM address string is invalid or malformed.
    #[error("invalid EVM address: {0}")]
    InvalidAddress(#[from] AddressError),

    /// Parsing or formatting token or native currency units failed.
    #[error("unit conversion error: {0}")]
    Units(#[from] UnitsError),

    /// An error occurred during transport or RPC communication with the EVM node.
    #[error("EVM transport error: {0}")]
    Transport(#[from] TransportError),

    /// An error occurred while interacting with an EVM smart contract.
    #[error("contract interaction error: {0}")]
    Contract(#[from] ContractError),

    /// An error occurred while waiting for an EVM transaction receipt or confirmation.
    #[error("pending transaction error: {0}")]
    PendingTransaction(#[from] PendingTransactionError),

    /// An error occurred while signing an EVM hash or transaction.
    #[error("EVM signing error: {0}")]
    Signer(#[from] SignerError),
}

impl From<FromHexError> for EvmErrors {
    fn from(err: FromHexError) -> Self {
        Self::InvalidAddress(AddressError::Hex(err))
    }
}
