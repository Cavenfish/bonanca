//! Uniswap V3 [`UniswapV3Router`] and [`UniswapV3NonfungiblePositionManager`] contract bindings
//! and helpers.

use alloy::{
    primitives::{Address, U256},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};
use anyhow::Result;
use bonanca_wallets::wallets::evm::EvmWallet;

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV3Router,
    "src/evm/ABI/uniswap/router_v3.json"
}

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV3NonfungiblePositionManager,
    "src/evm/ABI/uniswap/nonfungible_position_manager_v3.json"
}

/// Client for Uniswap V3 swap router and nonfungible position manager contracts on a single
/// chain.
pub struct UniswapV3 {
    /// Address of the Uniswap V3 `SwapRouter` contract.
    pub router: Address,
    /// Address of the Uniswap V3 `NonfungiblePositionManager` contract.
    pub position_manager: Address,
}

impl UniswapV3 {
    /// Creates a [`UniswapV3`] instance pointing at `router` and `position_manager`.
    pub fn new(router: Address, position_manager: Address) -> Self {
        Self { router, position_manager }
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
        wallet: &EvmWallet,
        params: ISwapRouter::ExactInputSingleParams,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV3Router::new(self.router, &wallet.client);

        let sig = router.exactInputSingle(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: ISwapRouter::ExactInputParams,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV3Router::new(self.router, &wallet.client);

        let sig = router.exactInput(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: ISwapRouter::ExactOutputSingleParams,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV3Router::new(self.router, &wallet.client);

        let sig = router.exactOutputSingle(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: ISwapRouter::ExactOutputParams,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV3Router::new(self.router, &wallet.client);

        let sig = router.exactOutput(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: INonfungiblePositionManager::MintParams,
    ) -> Result<TransactionReceipt> {
        let manager =
            UniswapV3NonfungiblePositionManager::new(self.position_manager, &wallet.client);

        let sig = manager.mint(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: INonfungiblePositionManager::IncreaseLiquidityParams,
    ) -> Result<TransactionReceipt> {
        let manager =
            UniswapV3NonfungiblePositionManager::new(self.position_manager, &wallet.client);

        let sig = manager.increaseLiquidity(params).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        params: INonfungiblePositionManager::DecreaseLiquidityParams,
    ) -> Result<TransactionReceipt> {
        let manager =
            UniswapV3NonfungiblePositionManager::new(self.position_manager, &wallet.client);

        let sig = manager.decreaseLiquidity(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Collects owed tokens of a position to `params.recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn collect(
        &self,
        wallet: &EvmWallet,
        params: INonfungiblePositionManager::CollectParams,
    ) -> Result<TransactionReceipt> {
        let manager =
            UniswapV3NonfungiblePositionManager::new(self.position_manager, &wallet.client);

        let sig = manager.collect(params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Burns an empty position NFT.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn burn(&self, wallet: &EvmWallet, token_id: U256) -> Result<TransactionReceipt> {
        let manager =
            UniswapV3NonfungiblePositionManager::new(self.position_manager, &wallet.client);

        let sig = manager.burn(token_id).send().await?.get_receipt().await?;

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
        client: &DynProvider,
    ) -> Result<UniswapV3NonfungiblePositionManager::positionsReturn> {
        let manager = UniswapV3NonfungiblePositionManager::new(self.position_manager, client);

        let position = manager.positions(token_id).call().await?;

        Ok(position)
    }

    /// Returns the number of position NFTs held by `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn balance_of(&self, owner: Address, client: &DynProvider) -> Result<U256> {
        let manager = UniswapV3NonfungiblePositionManager::new(self.position_manager, client);

        let balance = manager.balanceOf(owner).call().await?;

        Ok(balance)
    }

    /// Returns the owner of `token_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn owner_of(&self, token_id: U256, client: &DynProvider) -> Result<Address> {
        let manager = UniswapV3NonfungiblePositionManager::new(self.position_manager, client);

        let owner = manager.ownerOf(token_id).call().await?;

        Ok(owner)
    }
}
