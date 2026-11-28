//! Morpho Vault V1 [`VaultV1`] contract bindings and helpers.

use std::str::FromStr;

use alloy::{
    primitives::{Address, B256, Bytes, U256, aliases::U96},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};
use anyhow::Result;
use bonanca_api_lib::defi::morpho::{
    MorphoApi, user_data_query::UserDataQueryUserByAddressVaultPositions,
    vaults_v1_query::VaultsV1QueryVaultsItems,
};
use bonanca_wallets::wallets::evm::EvmWallet;

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    VaultV1,
    "src/evm/ABI/morpho_vault_v1.json"
}

/// Client for Morpho Vault V1 contracts and the Morpho GraphQL API.
pub struct MorphoVaultV1 {
    api: MorphoApi,
}

impl MorphoVaultV1 {
    /// Creates a new [`MorphoVaultV1`] client.
    pub fn new() -> Self {
        let api = MorphoApi::new();

        Self { api }
    }

    /// Returns the vault positions of `user` on `chain_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the Morpho API request fails.
    pub async fn get_user_data(
        &self,
        user: &str,
        chain_id: i64,
    ) -> Result<Vec<UserDataQueryUserByAddressVaultPositions>> {
        Ok(self.api.query_user_data(user, chain_id).await?.vault_positions)
    }

    /// Returns the vaults holding `token_symbol` on `chain_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the Morpho API request fails.
    pub async fn get_token_vaults(
        &self,
        token_symbol: &str,
        chain_id: i64,
    ) -> Result<Vec<VaultsV1QueryVaultsItems>> {
        self.api.query_vaults_v1(token_symbol, chain_id).await
    }

    /// Supplies `amount` of the vault's underlying asset on behalf of the wallet.
    ///
    /// See [`MorphoVaultV1::deposit`] for the raw ABI method.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address, if the amount cannot be
    /// parsed, or if the transaction fails.
    pub async fn supply(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);
        let token = vault.asset().call().await?;
        let amnt = wallet.parse_token(amount, &token.to_string()).await?;

        let sig = vault.deposit(amnt, wallet.pubkey).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Withdraws `amount` of the vault's underlying asset to the wallet.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address, if the amount cannot be
    /// parsed, or if the transaction fails.
    pub async fn withdraw(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);
        let token = vault.asset().call().await?;
        let amnt = wallet.parse_token(amount, &token.to_string()).await?;

        let sig =
            vault.withdraw(amnt, wallet.pubkey, wallet.pubkey).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Returns the number of decimals the vault adds on top of the underlying asset's decimals.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn decimals_offset(&self, vault_address: &str, client: &DynProvider) -> Result<u8> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.DECIMALS_OFFSET().call().await?)
    }

    /// Returns the EIP-712 domain separator of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn domain_separator(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<B256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.DOMAIN_SEPARATOR().call().await?)
    }

    /// Returns the Morpho Blue contract address the vault allocates to.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn morpho(&self, vault_address: &str, client: &DynProvider) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.MORPHO().call().await?)
    }

    /// Returns the amount `spender` is allowed to spend on behalf of `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn allowance(
        &self,
        vault_address: &str,
        owner: Address,
        spender: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.allowance(owner, spender).call().await?)
    }

    /// Returns the address of the vault's underlying asset.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn asset(&self, vault_address: &str, client: &DynProvider) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.asset().call().await?)
    }

    /// Returns the vault share balance of `account`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn balance_of(
        &self,
        vault_address: &str,
        account: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.balanceOf(account).call().await?)
    }

    /// Returns the supply cap configuration for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn config(
        &self,
        vault_address: &str,
        id: B256,
        client: &DynProvider,
    ) -> Result<VaultV1::configReturn> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.config(id).call().await?)
    }

    /// Converts `shares` to the equivalent amount of underlying assets.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn convert_to_assets(
        &self,
        vault_address: &str,
        shares: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.convertToAssets(shares).call().await?)
    }

    /// Converts `assets` to the equivalent amount of vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn convert_to_shares(
        &self,
        vault_address: &str,
        assets: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.convertToShares(assets).call().await?)
    }

    /// Returns the vault curator address.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn curator(&self, vault_address: &str, client: &DynProvider) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.curator().call().await?)
    }

    /// Returns the vault share decimals.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn decimals(&self, vault_address: &str, client: &DynProvider) -> Result<u8> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.decimals().call().await?)
    }

    /// Returns the EIP-712 domain of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn eip712_domain(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<VaultV1::eip712DomainReturn> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.eip712Domain().call().await?)
    }

    /// Returns the vault performance fee, in WAD.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn fee(&self, vault_address: &str, client: &DynProvider) -> Result<U96> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.fee().call().await?)
    }

    /// Returns the address that receives vault fees.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn fee_recipient(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.feeRecipient().call().await?)
    }

    /// Returns the vault guardian address.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn guardian(&self, vault_address: &str, client: &DynProvider) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.guardian().call().await?)
    }

    /// Returns whether `address` is an allocator of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn is_allocator(
        &self,
        vault_address: &str,
        address: Address,
        client: &DynProvider,
    ) -> Result<bool> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.isAllocator(address).call().await?)
    }

    /// Returns the total assets of the vault at the last update.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn last_total_assets(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.lastTotalAssets().call().await?)
    }

    /// Returns the assets lost by the vault since the last update.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn lost_assets(&self, vault_address: &str, client: &DynProvider) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.lostAssets().call().await?)
    }

    /// Returns the maximum amount of assets `address` can deposit.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn max_deposit(
        &self,
        vault_address: &str,
        address: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.maxDeposit(address).call().await?)
    }

    /// Returns the maximum amount of shares `address` can mint.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn max_mint(
        &self,
        vault_address: &str,
        address: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.maxMint(address).call().await?)
    }

    /// Returns the maximum amount of shares `owner` can redeem.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn max_redeem(
        &self,
        vault_address: &str,
        owner: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.maxRedeem(owner).call().await?)
    }

    /// Returns the maximum amount of assets `owner` can withdraw.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn max_withdraw(
        &self,
        vault_address: &str,
        owner: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.maxWithdraw(owner).call().await?)
    }

    /// Returns the vault name.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn name(&self, vault_address: &str, client: &DynProvider) -> Result<String> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.name().call().await?)
    }

    /// Returns the EIP-2612 permit nonce of `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn nonces(
        &self,
        vault_address: &str,
        owner: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.nonces(owner).call().await?)
    }

    /// Returns the vault owner address.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn owner(&self, vault_address: &str, client: &DynProvider) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.owner().call().await?)
    }

    /// Returns the pending supply cap for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn pending_cap(
        &self,
        vault_address: &str,
        id: B256,
        client: &DynProvider,
    ) -> Result<VaultV1::pendingCapReturn> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.pendingCap(id).call().await?)
    }

    /// Returns the pending guardian and the timestamp at which it becomes valid.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn pending_guardian(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<VaultV1::pendingGuardianReturn> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.pendingGuardian().call().await?)
    }

    /// Returns the pending owner address.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn pending_owner(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.pendingOwner().call().await?)
    }

    /// Returns the pending timelock and the timestamp at which it becomes valid.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn pending_timelock(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<VaultV1::pendingTimelockReturn> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.pendingTimelock().call().await?)
    }

    /// Returns the amount of shares minted for `assets` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn preview_deposit(
        &self,
        vault_address: &str,
        assets: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.previewDeposit(assets).call().await?)
    }

    /// Returns the amount of assets needed to mint `shares` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn preview_mint(
        &self,
        vault_address: &str,
        shares: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.previewMint(shares).call().await?)
    }

    /// Returns the amount of assets received for redeeming `shares` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn preview_redeem(
        &self,
        vault_address: &str,
        shares: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.previewRedeem(shares).call().await?)
    }

    /// Returns the amount of shares burned to withdraw `assets` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn preview_withdraw(
        &self,
        vault_address: &str,
        assets: U256,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.previewWithdraw(assets).call().await?)
    }

    /// Returns the address that receives skimmed tokens.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn skim_recipient(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<Address> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.skimRecipient().call().await?)
    }

    /// Returns the market id at `index` in the supply queue.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn supply_queue(
        &self,
        vault_address: &str,
        index: U256,
        client: &DynProvider,
    ) -> Result<B256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.supplyQueue(index).call().await?)
    }

    /// Returns the number of markets in the supply queue.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn supply_queue_length(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.supplyQueueLength().call().await?)
    }

    /// Returns the vault symbol.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn symbol(&self, vault_address: &str, client: &DynProvider) -> Result<String> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.symbol().call().await?)
    }

    /// Returns the vault timelock, in seconds.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn timelock(&self, vault_address: &str, client: &DynProvider) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.timelock().call().await?)
    }

    /// Returns the total amount of underlying assets managed by the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn total_assets(&self, vault_address: &str, client: &DynProvider) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.totalAssets().call().await?)
    }

    /// Returns the total supply of vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn total_supply(&self, vault_address: &str, client: &DynProvider) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.totalSupply().call().await?)
    }

    /// Returns the market id at `index` in the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn withdraw_queue(
        &self,
        vault_address: &str,
        index: U256,
        client: &DynProvider,
    ) -> Result<B256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.withdrawQueue(index).call().await?)
    }

    /// Returns the number of markets in the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the contract call fails.
    pub async fn withdraw_queue_length(
        &self,
        vault_address: &str,
        client: &DynProvider,
    ) -> Result<U256> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, client);

        Ok(vault.withdrawQueueLength().call().await?)
    }

    /// Accepts the pending supply cap for `market_params`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn accept_cap(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        market_params: VaultV1::MarketParams,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.acceptCap(market_params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn accept_guardian(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.acceptGuardian().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts ownership of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn accept_ownership(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.acceptOwnership().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn accept_timelock(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.acceptTimelock().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Approves `spender` to spend `value` vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn approve(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        spender: Address,
        value: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.approve(spender, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Deposits `assets` and mints shares to `receiver`.
    ///
    /// See [`MorphoVaultV1::supply`] for the decimal-amount variant.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn deposit(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        assets: U256,
        receiver: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.deposit(assets, receiver).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Mints `shares` to `receiver` by depositing the required assets.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn mint(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        shares: U256,
        receiver: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.mint(shares, receiver).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Executes multiple calls to the vault in a single transaction.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn multicall(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        data: Vec<Bytes>,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.multicall(data).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the EIP-2612 allowance of `spender` over `owner`'s shares.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn permit(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        owner: Address,
        spender: Address,
        value: U256,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault
            .permit(owner, spender, value, deadline, permit_v, permit_r, permit_s)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Reallocates the vault's assets across markets.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn reallocate(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        allocations: Vec<VaultV1::MarketAllocation>,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.reallocate(allocations).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Redeems `shares` from `owner` and sends the assets to `receiver`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn redeem(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        shares: U256,
        receiver: Address,
        owner: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.redeem(shares, receiver, owner).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Renounces ownership of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn renounce_ownership(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.renounceOwnership().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending supply cap for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn revoke_pending_cap(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        id: B256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.revokePendingCap(id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn revoke_pending_guardian(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.revokePendingGuardian().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending removal of the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn revoke_pending_market_removal(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        id: B256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.revokePendingMarketRemoval(id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn revoke_pending_timelock(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.revokePendingTimelock().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault curator to `new_curator`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_curator(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_curator: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setCurator(new_curator).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault performance fee to `new_fee`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_fee(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_fee: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setFee(new_fee).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the fee recipient to `new_fee_recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_fee_recipient(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_fee_recipient: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setFeeRecipient(new_fee_recipient).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Grants or revokes the allocator role for `new_allocator`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_is_allocator(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_allocator: Address,
        new_is_allocator: bool,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault
            .setIsAllocator(new_allocator, new_is_allocator)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Sets the vault name to `new_name`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_name(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_name: String,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setName(new_name).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the skim recipient to `new_skim_recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_skim_recipient(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_skim_recipient: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setSkimRecipient(new_skim_recipient).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the supply queue to `new_supply_queue`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_supply_queue(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_supply_queue: Vec<B256>,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setSupplyQueue(new_supply_queue).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault symbol to `new_symbol`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn set_symbol(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_symbol: String,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.setSymbol(new_symbol).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Skims excess `token` held by the vault to the skim recipient.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn skim(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        token: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.skim(token).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits a new supply cap for `market_params`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn submit_cap(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        market_params: VaultV1::MarketParams,
        new_supply_cap: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig =
            vault.submitCap(market_params, new_supply_cap).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits `new_guardian` as the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn submit_guardian(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_guardian: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.submitGuardian(new_guardian).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits the removal of `market_params` from the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn submit_market_removal(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        market_params: VaultV1::MarketParams,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.submitMarketRemoval(market_params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits `new_timelock` as the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn submit_timelock(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_timelock: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.submitTimelock(new_timelock).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers `value` vault shares to `to`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn transfer(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        to: Address,
        value: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.transfer(to, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers `value` vault shares from `from` to `to`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn transfer_from(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        from: Address,
        to: Address,
        value: U256,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.transferFrom(from, to, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers ownership of the vault to `new_owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn transfer_ownership(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        new_owner: Address,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.transferOwnership(new_owner).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Updates the withdraw queue to the markets at `indexes`.
    ///
    /// # Errors
    ///
    /// Returns an error if `vault_address` is not a valid address or if the transaction fails.
    pub async fn update_withdraw_queue(
        &self,
        wallet: &EvmWallet,
        vault_address: &str,
        indexes: Vec<U256>,
    ) -> Result<TransactionReceipt> {
        let addy = Address::from_str(vault_address)?;
        let vault = VaultV1::new(addy, &wallet.client);

        let sig = vault.updateWithdrawQueue(indexes).send().await?.get_receipt().await?;

        Ok(sig)
    }
}
