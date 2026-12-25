pub mod keyvault {
    pub use bonanca_keyvault::{HdWalletLoad, HdWalletView, keyvault::KeyVault};
}

#[cfg(feature = "evm")]
pub mod evm {
    pub use bonanca_evm::{defi, errors::EvmErrors, wallet::EvmWallet};
}

#[cfg(feature = "solana")]
pub mod solana {
    pub use bonanca_solana::{defi, errors::SolErrors, wallet::SolWallet};
}

#[cfg(feature = "oracle")]
pub mod oracle {
    pub use bonanca_oracle::prices::{
        CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener,
    };
}
