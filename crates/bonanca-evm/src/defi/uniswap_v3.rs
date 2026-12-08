//! Uniswap V3 [`UniswapV3Router`] and [`UniswapV3NonfungiblePositionManager`] contract bindings
//! and helpers.

use std::str::FromStr;

use alloy::{
    primitives::{Address, U256},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};

use crate::{errors::EvmErrors, wallet::EvmWallet};

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV3Router,
    "src/ABI/uniswap/router_v3.json"
}

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV3NonfungiblePositionManager,
    "src/ABI/uniswap/nonfungible_position_manager_v3.json"
}

use UniswapV3NonfungiblePositionManager::UniswapV3NonfungiblePositionManagerInstance;
use UniswapV3Router::UniswapV3RouterInstance;

/// Client for Uniswap V3 swap router and nonfungible position manager contracts on a single
/// chain.
pub struct UniswapV3<'a> {
    router: UniswapV3RouterInstance<&'a DynProvider>,
    position_manager: UniswapV3NonfungiblePositionManagerInstance<&'a DynProvider>,
}

impl<'a> UniswapV3<'a> {
    /// Creates a [`UniswapV3`] instance pointing at `router` and `position_manager`.
    ///
    /// # Errors
    ///
    /// Returns an error if `router` or `position_manager` is not a valid address.
    pub fn new(
        router: &str,
        position_manager: &str,
        wallet: &'a EvmWallet,
    ) -> Result<Self, EvmErrors> {
        let router = UniswapV3Router::new(Address::from_str(router)?, &wallet.client);
        let position_manager = UniswapV3NonfungiblePositionManager::new(
            Address::from_str(position_manager)?,
            &wallet.client,
        );

        Ok(Self { router, position_manager })
    }

    /// Swaps an exact `params.amountIn` of `params.tokenIn` for at least
    /// `params.amountOutMinimum` of `params.tokenOut`.
    ///
    /// `params.recipient` receives the output. `params.deadline` is a Unix timestamp after which
    /// the transaction reverts. Requires prior token approval for `params.amountIn` of
    /// `params.tokenIn`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn exact_input_single(
        &self,
        params: ISwapRouter::ExactInputSingleParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.router.exactInputSingle(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Swaps an exact `params.amountIn` along `params.path` for at least `params.amountOutMinimum`
    /// of the output token.
    ///
    /// `params.recipient` receives the output. `params.deadline` is a Unix timestamp after which
    /// the transaction reverts. Requires prior token approval for `params.amountIn` of the input
    /// token.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn exact_input(
        &self,
        params: ISwapRouter::ExactInputParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.router.exactInput(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Swaps at most `params.amountInMaximum` of `params.tokenIn` for an exact `params.amountOut`
    /// of `params.tokenOut`.
    ///
    /// `params.recipient` receives the output. `params.deadline` is a Unix timestamp after which
    /// the transaction reverts. Requires prior token approval for `params.amountInMaximum` of
    /// `params.tokenIn`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn exact_output_single(
        &self,
        params: ISwapRouter::ExactOutputSingleParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.router.exactOutputSingle(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Swaps at most `params.amountInMaximum` along `params.path` for an exact `params.amountOut`
    /// of the output token.
    ///
    /// `params.recipient` receives the output. `params.deadline` is a Unix timestamp after which
    /// the transaction reverts. Requires prior token approval for `params.amountInMaximum` of the
    /// input token.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn exact_output(
        &self,
        params: ISwapRouter::ExactOutputParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.router.exactOutput(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Mints a new position NFT with `params` liquidity bounds and amounts.
    ///
    /// `params.recipient` receives the NFT. `params.deadline` is a Unix timestamp after which
    /// the transaction reverts. Requires prior token approval for `params.amount0Desired` and
    /// `params.amount1Desired`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn mint(
        &self,
        params: INonfungiblePositionManager::MintParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.position_manager.mint(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Adds liquidity to an existing position.
    ///
    /// `params.deadline` is a Unix timestamp after which the transaction reverts. Requires prior
    /// token approval for `params.amount0Desired` and `params.amount1Desired`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn increase_liquidity(
        &self,
        params: INonfungiblePositionManager::IncreaseLiquidityParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.position_manager.increaseLiquidity(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Removes `params.liquidity` from a position; owed tokens are collected with `collect`.
    ///
    /// `params.deadline` is a Unix timestamp after which the transaction reverts.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn decrease_liquidity(
        &self,
        params: INonfungiblePositionManager::DecreaseLiquidityParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.position_manager.decreaseLiquidity(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Collects owed tokens of a position to `params.recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn collect(
        &self,
        params: INonfungiblePositionManager::CollectParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.position_manager.collect(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Burns an empty position NFT.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn burn(&self, token_id: U256) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.position_manager.burn(token_id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Returns the position data of `token_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn positions(
        &self,
        token_id: U256,
    ) -> Result<UniswapV3NonfungiblePositionManager::positionsReturn, EvmErrors> {
        let position = self.position_manager.positions(token_id).call().await?;

        Ok(position)
    }

    /// Returns the number of position NFTs held by `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn balance_of(&self, owner: Address) -> Result<U256, EvmErrors> {
        let balance = self.position_manager.balanceOf(owner).call().await?;

        Ok(balance)
    }

    /// Returns the owner of `token_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn owner_of(&self, token_id: U256) -> Result<Address, EvmErrors> {
        let owner = self.position_manager.ownerOf(token_id).call().await?;

        Ok(owner)
    }
}
