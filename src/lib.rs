pub mod keyvault {
    pub use bonanca_keyvault::keyvault::KeyVault;
}

pub mod wallets {
    pub use bonanca_wallets::{
        HdWalletLoad, HdWalletView, WalletLoad, WalletView,
        wallets::{evm::EvmWallet, solana::SolWallet},
    };
}

#[cfg(feature = "defi")]
pub mod defi {
    pub use bonanca_defi::{
        evm::{
            aave::AaveV3,
            cow::CoW,
            morpho::MorphoVaultV1,
            uniswap_v2::UniswapV2,
            uniswap_v3::{INonfungiblePositionManager, ISwapRouter, UniswapV3},
            zerox::ZeroX,
        },
        solana::{jupiter::Jupiter, kamino::Kamino},
    };
}

#[cfg(feature = "oracle")]
pub mod oracle {
    pub use bonanca_oracle::prices::{
        CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener,
    };
}
