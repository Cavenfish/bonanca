//! Morpho Vault V1 [`VaultV1`] contract bindings and helpers.

use std::str::FromStr;

use alloy::{
    primitives::{Address, B256, Bytes, U256, aliases::U96},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};

use crate::{errors::EvmErrors, wallet::EvmWallet};

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    VaultV1,
    "src/ABI/morpho_vault_v1.json"
}

use VaultV1::VaultV1Instance;

/// Client for a Morpho Vault V1 contract.
pub struct MorphoVaultV1<'a> {
    vault: VaultV1Instance<&'a DynProvider>,
    wallet: &'a EvmWallet,
}

impl<'a> MorphoVaultV1<'a> {
    /// Creates a new [`MorphoVaultV1`] client.
    pub fn new(vault: &str, wallet: &'a EvmWallet) -> Result<Self, EvmErrors> {
        let vault = Address::from_str(vault)?;
        let vault = VaultV1::new(vault, &wallet.client);

        Ok(Self { vault, wallet })
    }

    /// Supplies `amount` of the vault's underlying asset on behalf of the wallet.
    ///
    /// See [`MorphoVaultV1::deposit`] for the raw ABI method.
    ///
    /// # Errors
    ///
    /// Returns an error if the amount cannot be parsed or if the transaction fails.
    pub async fn supply(&self, amount: f64) -> Result<TransactionReceipt, EvmErrors> {
        let token = self.vault.asset().call().await?;
        let amnt = self.wallet.parse_token(amount, &token.to_string()).await?;

        let sig = self.vault.deposit(amnt, self.wallet.pubkey).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Withdraws `amount` of the vault's underlying asset to the wallet.
    ///
    /// # Errors
    ///
    /// Returns an error if the amount cannot be parsed or if the transaction fails.
    pub async fn withdraw(&self, amount: f64) -> Result<TransactionReceipt, EvmErrors> {
        let token = self.vault.asset().call().await?;
        let amnt = self.wallet.parse_token(amount, &token.to_string()).await?;

        let sig = self
            .vault
            .withdraw(amnt, self.wallet.pubkey, self.wallet.pubkey)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Returns the number of decimals the vault adds on top of the underlying asset's decimals.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn decimals_offset(&self) -> Result<u8, EvmErrors> {
        Ok(self.vault.DECIMALS_OFFSET().call().await?)
    }

    /// Returns the EIP-712 domain separator of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn domain_separator(&self) -> Result<B256, EvmErrors> {
        Ok(self.vault.DOMAIN_SEPARATOR().call().await?)
    }

    /// Returns the Morpho Blue contract address the vault allocates to.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn morpho(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.MORPHO().call().await?)
    }

    /// Returns the amount `spender` is allowed to spend on behalf of `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn allowance(&self, owner: Address, spender: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.allowance(owner, spender).call().await?)
    }

    /// Returns the address of the vault's underlying asset.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn asset(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.asset().call().await?)
    }

    /// Returns the vault share balance of `account`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn balance_of(&self, account: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.balanceOf(account).call().await?)
    }

    /// Returns the supply cap configuration for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn config(&self, id: B256) -> Result<VaultV1::configReturn, EvmErrors> {
        Ok(self.vault.config(id).call().await?)
    }

    /// Converts `shares` to the equivalent amount of underlying assets.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn convert_to_assets(&self, shares: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.convertToAssets(shares).call().await?)
    }

    /// Converts `assets` to the equivalent amount of vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn convert_to_shares(&self, assets: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.convertToShares(assets).call().await?)
    }

    /// Returns the vault curator address.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn curator(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.curator().call().await?)
    }

    /// Returns the vault share decimals.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn decimals(&self) -> Result<u8, EvmErrors> {
        Ok(self.vault.decimals().call().await?)
    }

    /// Returns the EIP-712 domain of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn eip712_domain(&self) -> Result<VaultV1::eip712DomainReturn, EvmErrors> {
        Ok(self.vault.eip712Domain().call().await?)
    }

    /// Returns the vault performance fee, in WAD.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn fee(&self) -> Result<U96, EvmErrors> {
        Ok(self.vault.fee().call().await?)
    }

    /// Returns the address that receives vault fees.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn fee_recipient(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.feeRecipient().call().await?)
    }

    /// Returns the vault guardian address.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn guardian(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.guardian().call().await?)
    }

    /// Returns whether `address` is an allocator of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn is_allocator(&self, address: Address) -> Result<bool, EvmErrors> {
        Ok(self.vault.isAllocator(address).call().await?)
    }

    /// Returns the total assets of the vault at the last update.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn last_total_assets(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.lastTotalAssets().call().await?)
    }

    /// Returns the assets lost by the vault since the last update.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn lost_assets(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.lostAssets().call().await?)
    }

    /// Returns the maximum amount of assets `address` can deposit.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn max_deposit(&self, address: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.maxDeposit(address).call().await?)
    }

    /// Returns the maximum amount of shares `address` can mint.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn max_mint(&self, address: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.maxMint(address).call().await?)
    }

    /// Returns the maximum amount of shares `owner` can redeem.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn max_redeem(&self, owner: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.maxRedeem(owner).call().await?)
    }

    /// Returns the maximum amount of assets `owner` can withdraw.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn max_withdraw(&self, owner: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.maxWithdraw(owner).call().await?)
    }

    /// Returns the vault name.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn name(&self) -> Result<String, EvmErrors> {
        Ok(self.vault.name().call().await?)
    }

    /// Returns the EIP-2612 permit nonce of `owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn nonces(&self, owner: Address) -> Result<U256, EvmErrors> {
        Ok(self.vault.nonces(owner).call().await?)
    }

    /// Returns the vault owner address.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn owner(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.owner().call().await?)
    }

    /// Returns the pending supply cap for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn pending_cap(&self, id: B256) -> Result<VaultV1::pendingCapReturn, EvmErrors> {
        Ok(self.vault.pendingCap(id).call().await?)
    }

    /// Returns the pending guardian and the timestamp at which it becomes valid.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn pending_guardian(&self) -> Result<VaultV1::pendingGuardianReturn, EvmErrors> {
        Ok(self.vault.pendingGuardian().call().await?)
    }

    /// Returns the pending owner address.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn pending_owner(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.pendingOwner().call().await?)
    }

    /// Returns the pending timelock and the timestamp at which it becomes valid.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn pending_timelock(&self) -> Result<VaultV1::pendingTimelockReturn, EvmErrors> {
        Ok(self.vault.pendingTimelock().call().await?)
    }

    /// Returns the amount of shares minted for `assets` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn preview_deposit(&self, assets: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.previewDeposit(assets).call().await?)
    }

    /// Returns the amount of assets needed to mint `shares` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn preview_mint(&self, shares: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.previewMint(shares).call().await?)
    }

    /// Returns the amount of assets received for redeeming `shares` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn preview_redeem(&self, shares: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.previewRedeem(shares).call().await?)
    }

    /// Returns the amount of shares burned to withdraw `assets` at the current rate.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn preview_withdraw(&self, assets: U256) -> Result<U256, EvmErrors> {
        Ok(self.vault.previewWithdraw(assets).call().await?)
    }

    /// Returns the address that receives skimmed tokens.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn skim_recipient(&self) -> Result<Address, EvmErrors> {
        Ok(self.vault.skimRecipient().call().await?)
    }

    /// Returns the market id at `index` in the supply queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn supply_queue(&self, index: U256) -> Result<B256, EvmErrors> {
        Ok(self.vault.supplyQueue(index).call().await?)
    }

    /// Returns the number of markets in the supply queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn supply_queue_length(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.supplyQueueLength().call().await?)
    }

    /// Returns the vault symbol.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn symbol(&self) -> Result<String, EvmErrors> {
        Ok(self.vault.symbol().call().await?)
    }

    /// Returns the vault timelock, in seconds.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn timelock(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.timelock().call().await?)
    }

    /// Returns the total amount of underlying assets managed by the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn total_assets(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.totalAssets().call().await?)
    }

    /// Returns the total supply of vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn total_supply(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.totalSupply().call().await?)
    }

    /// Returns the market id at `index` in the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn withdraw_queue(&self, index: U256) -> Result<B256, EvmErrors> {
        Ok(self.vault.withdrawQueue(index).call().await?)
    }

    /// Returns the number of markets in the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn withdraw_queue_length(&self) -> Result<U256, EvmErrors> {
        Ok(self.vault.withdrawQueueLength().call().await?)
    }

    /// Accepts the pending supply cap for `market_params`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn accept_cap(
        &self,
        market_params: VaultV1::MarketParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.acceptCap(market_params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn accept_guardian(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.acceptGuardian().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts ownership of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn accept_ownership(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.acceptOwnership().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Accepts the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn accept_timelock(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.acceptTimelock().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Approves `spender` to spend `value` vault shares.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn approve(
        &self,
        spender: Address,
        value: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.approve(spender, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Deposits `assets` and mints shares to `receiver`.
    ///
    /// See [`MorphoVaultV1::supply`] for the decimal-amount variant.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn deposit(
        &self,
        assets: U256,
        receiver: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.deposit(assets, receiver).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Mints `shares` to `receiver` by depositing the required assets.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn mint(
        &self,
        shares: U256,
        receiver: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.mint(shares, receiver).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Executes multiple calls to the vault in a single transaction.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn multicall(&self, data: Vec<Bytes>) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.multicall(data).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the EIP-2612 allowance of `spender` over `owner`'s shares.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn permit(
        &self,
        owner: Address,
        spender: Address,
        value: U256,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .vault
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
    /// Returns an error if the transaction fails.
    pub async fn reallocate(
        &self,
        allocations: Vec<VaultV1::MarketAllocation>,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.reallocate(allocations).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Redeems `shares` from `owner` and sends the assets to `receiver`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn redeem(
        &self,
        shares: U256,
        receiver: Address,
        owner: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.redeem(shares, receiver, owner).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Renounces ownership of the vault.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn renounce_ownership(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.renounceOwnership().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending supply cap for the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn revoke_pending_cap(&self, id: B256) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.revokePendingCap(id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn revoke_pending_guardian(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.revokePendingGuardian().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending removal of the market `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn revoke_pending_market_removal(
        &self,
        id: B256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.revokePendingMarketRemoval(id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn revoke_pending_timelock(&self) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.revokePendingTimelock().send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault curator to `new_curator`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_curator(&self, new_curator: Address) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setCurator(new_curator).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault performance fee to `new_fee`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_fee(&self, new_fee: U256) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setFee(new_fee).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the fee recipient to `new_fee_recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_fee_recipient(
        &self,
        new_fee_recipient: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setFeeRecipient(new_fee_recipient).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Grants or revokes the allocator role for `new_allocator`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_is_allocator(
        &self,
        new_allocator: Address,
        new_is_allocator: bool,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .vault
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
    /// Returns an error if the transaction fails.
    pub async fn set_name(&self, new_name: String) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setName(new_name).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the skim recipient to `new_skim_recipient`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_skim_recipient(
        &self,
        new_skim_recipient: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.vault.setSkimRecipient(new_skim_recipient).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the supply queue to `new_supply_queue`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_supply_queue(
        &self,
        new_supply_queue: Vec<B256>,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setSupplyQueue(new_supply_queue).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the vault symbol to `new_symbol`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_symbol(&self, new_symbol: String) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.setSymbol(new_symbol).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Skims excess `token` held by the vault to the skim recipient.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn skim(&self, token: Address) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.skim(token).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits a new supply cap for `market_params`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn submit_cap(
        &self,
        market_params: VaultV1::MarketParams,
        new_supply_cap: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.vault.submitCap(market_params, new_supply_cap).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits `new_guardian` as the pending guardian.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn submit_guardian(
        &self,
        new_guardian: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.submitGuardian(new_guardian).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits the removal of `market_params` from the withdraw queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn submit_market_removal(
        &self,
        market_params: VaultV1::MarketParams,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.submitMarketRemoval(market_params).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Submits `new_timelock` as the pending timelock.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn submit_timelock(
        &self,
        new_timelock: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.submitTimelock(new_timelock).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers `value` vault shares to `to`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn transfer(
        &self,
        to: Address,
        value: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.transfer(to, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers `value` vault shares from `from` to `to`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn transfer_from(
        &self,
        from: Address,
        to: Address,
        value: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.transferFrom(from, to, value).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Transfers ownership of the vault to `new_owner`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn transfer_ownership(
        &self,
        new_owner: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.transferOwnership(new_owner).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Updates the withdraw queue to the markets at `indexes`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn update_withdraw_queue(
        &self,
        indexes: Vec<U256>,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.vault.updateWithdrawQueue(indexes).send().await?.get_receipt().await?;

        Ok(sig)
    }
}
