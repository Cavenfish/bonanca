//! Uniswap V2 [`UniswapV2Factory`] and [`UniswapV2Router02`] contract bindings and helpers.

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
    UniswapV2Factory,
    "src/evm/ABI/uniswap/factory_v2.json"
}

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV2Router02,
    "src/evm/ABI/uniswap/router_v2.json"
}

/// Client for Uniswap V2 factory and router contracts on a single chain.
pub struct UniswapV2 {
    /// Address of the Uniswap V2 `UniswapV2Factory` contract.
    pub factory: Address,
    /// Address of the Uniswap V2 `UniswapV2Router02` contract.
    pub router: Address,
}

impl UniswapV2 {
    /// Creates a [`UniswapV2`] instance pointing at `factory` and `router`.
    pub fn new(factory: Address, router: Address) -> Self {
        Self { factory, router }
    }

    /// Returns the address of the pair for `token_a` and `token_b`.
    ///
    /// Returns the zero address if no pair exists.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pair(
        &self,
        token_a: Address,
        token_b: Address,
        client: &DynProvider,
    ) -> Result<Address> {
        let factory = UniswapV2Factory::new(self.factory, client);

        let pair = factory.getPair(token_a, token_b).call().await?;

        Ok(pair)
    }

    /// Returns the `index`-th pair created by the factory.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn all_pairs(&self, index: U256, client: &DynProvider) -> Result<Address> {
        let factory = UniswapV2Factory::new(self.factory, client);

        let pair = factory.allPairs(index).call().await?;

        Ok(pair)
    }

    /// Returns the total number of pairs created by the factory.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn all_pairs_length(&self, client: &DynProvider) -> Result<U256> {
        let factory = UniswapV2Factory::new(self.factory, client);

        let length = factory.allPairsLength().call().await?;

        Ok(length)
    }

    /// Creates a pair for `token_a` and `token_b`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn create_pair(
        &self,
        wallet: &EvmWallet,
        token_a: Address,
        token_b: Address,
    ) -> Result<TransactionReceipt> {
        let factory = UniswapV2Factory::new(self.factory, &wallet.client);

        let sig = factory.createPair(token_a, token_b).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Returns the amounts in `path` order when swapping `amount_in` of `path[0]`.
    ///
    /// The last amount is the output for `path.last()`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_amounts_out(
        &self,
        amount_in: U256,
        path: &[Address],
        client: &DynProvider,
    ) -> Result<Vec<U256>> {
        let router = UniswapV2Router02::new(self.router, client);

        let amounts = router.getAmountsOut(amount_in, path.to_vec()).call().await?;

        Ok(amounts)
    }

    /// Returns the amounts in `path` order needed to receive `amount_out` of `path.last()`.
    ///
    /// The first amount is the required input for `path[0]`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_amounts_in(
        &self,
        amount_out: U256,
        path: &[Address],
        client: &DynProvider,
    ) -> Result<Vec<U256>> {
        let router = UniswapV2Router02::new(self.router, client);

        let amounts = router.getAmountsIn(amount_out, path.to_vec()).call().await?;

        Ok(amounts)
    }

    /// Swaps an exact `amount_in` of `path[0]` for at least `amount_out_min` of `path.last()`.
    ///
    /// The output is sent to the wallet. `deadline` is a Unix timestamp after which the
    /// transaction reverts. Requires prior token approval for `amount_in` of `path[0]`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn swap_exact_tokens_for_tokens(
        &self,
        wallet: &EvmWallet,
        amount_in: U256,
        amount_out_min: U256,
        path: &[Address],
        deadline: U256,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV2Router02::new(self.router, &wallet.client);

        let sig = router
            .swapExactTokensForTokens(
                amount_in,
                amount_out_min,
                path.to_vec(),
                wallet.pubkey,
                deadline,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Swaps at most `amount_in_max` of `path[0]` for an exact `amount_out` of `path.last()`.
    ///
    /// The output is sent to the wallet. `deadline` is a Unix timestamp after which the
    /// transaction reverts. Requires prior token approval for `amount_in_max` of `path[0]`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn swap_tokens_for_exact_tokens(
        &self,
        wallet: &EvmWallet,
        amount_out: U256,
        amount_in_max: U256,
        path: &[Address],
        deadline: U256,
    ) -> Result<TransactionReceipt> {
        let router = UniswapV2Router02::new(self.router, &wallet.client);

        let sig = router
            .swapTokensForExactTokens(
                amount_out,
                amount_in_max,
                path.to_vec(),
                wallet.pubkey,
                deadline,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }
}
