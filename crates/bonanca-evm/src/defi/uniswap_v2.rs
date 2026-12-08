//! Uniswap V2 [`UniswapV2Factory`] and [`UniswapV2Router02`] contract bindings and helpers.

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
    UniswapV2Factory,
    "src/ABI/uniswap/factory_v2.json"
}

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    UniswapV2Router02,
    "src/ABI/uniswap/router_v2.json"
}

use UniswapV2Factory::UniswapV2FactoryInstance;
use UniswapV2Router02::UniswapV2Router02Instance;

/// Client for Uniswap V2 factory and router contracts on a single chain.
pub struct UniswapV2<'a> {
    factory: UniswapV2FactoryInstance<&'a DynProvider>,
    router: UniswapV2Router02Instance<&'a DynProvider>,
    wallet: &'a EvmWallet,
}

impl<'a> UniswapV2<'a> {
    /// Creates a [`UniswapV2`] instance pointing at `factory` and `router`.
    ///
    /// # Errors
    ///
    /// Returns an error if `factory` or `router` is not a valid address.
    pub fn new(factory: &str, router: &str, wallet: &'a EvmWallet) -> Result<Self, EvmErrors> {
        let factory = UniswapV2Factory::new(Address::from_str(factory)?, &wallet.client);
        let router = UniswapV2Router02::new(Address::from_str(router)?, &wallet.client);

        Ok(Self { factory, router, wallet })
    }

    /// Returns the address of the pair for `token_a` and `token_b`.
    ///
    /// Returns the zero address if no pair exists.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pair(&self, token_a: Address, token_b: Address) -> Result<Address, EvmErrors> {
        let pair = self.factory.getPair(token_a, token_b).call().await?;

        Ok(pair)
    }

    /// Returns the `index`-th pair created by the factory.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn all_pairs(&self, index: U256) -> Result<Address, EvmErrors> {
        let pair = self.factory.allPairs(index).call().await?;

        Ok(pair)
    }

    /// Returns the total number of pairs created by the factory.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn all_pairs_length(&self) -> Result<U256, EvmErrors> {
        let length = self.factory.allPairsLength().call().await?;

        Ok(length)
    }

    /// Creates a pair for `token_a` and `token_b`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn create_pair(
        &self,
        token_a: Address,
        token_b: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.factory.createPair(token_a, token_b).send().await?.get_receipt().await?;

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
    ) -> Result<Vec<U256>, EvmErrors> {
        let amounts = self.router.getAmountsOut(amount_in, path.to_vec()).call().await?;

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
    ) -> Result<Vec<U256>, EvmErrors> {
        let amounts = self.router.getAmountsIn(amount_out, path.to_vec()).call().await?;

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
        amount_in: U256,
        amount_out_min: U256,
        path: &[Address],
        deadline: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .router
            .swapExactTokensForTokens(
                amount_in,
                amount_out_min,
                path.to_vec(),
                self.wallet.pubkey,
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
        amount_out: U256,
        amount_in_max: U256,
        path: &[Address],
        deadline: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .router
            .swapTokensForExactTokens(
                amount_out,
                amount_in_max,
                path.to_vec(),
                self.wallet.pubkey,
                deadline,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }
}
