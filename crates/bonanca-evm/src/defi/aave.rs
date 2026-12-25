//! Aave V3 [`PoolV3`] contract bindings and helpers.

use std::str::FromStr;

use alloy::{
    primitives::{Address, B256, Bytes, U256, aliases::U40},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};

use crate::{errors::EvmErrors, wallet::EvmWallet};

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    PoolV3,
    "src/ABI/aave_pool.json"
}

use PoolV3::PoolV3Instance;

/// Client for the Aave V3 `Pool` contract on a single chain.
pub struct AaveV3<'a> {
    pool: PoolV3Instance<&'a DynProvider>,
    wallet: &'a EvmWallet,
}

impl<'a> AaveV3<'a> {
    /// Creates an [`AaveV3`] instance for `pool` address and `wallet`.
    ///
    /// # Errors
    ///
    /// Returns an error if `pool` is not a valid address.
    pub fn new(pool: &str, wallet: &'a EvmWallet) -> Result<Self, EvmErrors> {
        let pool = Address::from_str(pool)?;
        let pool = PoolV3::new(pool, &wallet.client);

        Ok(Self { pool, wallet })
    }

    /// Returns the legacy reserve data of every reserve listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pools(&self) -> Result<Vec<DataTypes::ReserveDataLegacy>, EvmErrors> {
        let reserves = self.pool.getReservesList().call().await?;

        let mut reserve_data: Vec<DataTypes::ReserveDataLegacy> = Vec::new();

        for reserve_address in reserves.iter() {
            let data = self.pool.getReserveData(*reserve_address).call().await?;

            reserve_data.push(data);
        }

        Ok(reserve_data)
    }

    /// Returns the aggregate account data of `user` in human-readable units.
    ///
    /// # Errors
    ///
    /// Returns an error if `user` is not a valid address or if the contract call fails.
    pub async fn get_user_data(&self, user: &str) -> Result<AaveV3UserData, EvmErrors> {
        let addy = Address::from_str(user)?;

        let data = self.pool.getUserAccountData(addy).call().await?;

        Ok(AaveV3UserData::new(data))
    }

    /// Returns the legacy reserve data of the reserve backing `token`.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address or if the contract call fails.
    pub async fn get_reserve_data(
        &self,
        token: &str,
    ) -> Result<DataTypes::ReserveDataLegacy, EvmErrors> {
        let asset = Address::from_str(token)?;

        let token_pool = self.pool.getReserveData(asset).call().await?;

        Ok(token_pool)
    }

    /// Supplies `amount` of `token` on behalf of the wallet.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn supply(&self, token: &str, amount: f64) -> Result<TransactionReceipt, EvmErrors> {
        let asset = Address::from_str(token)?;
        let amnt = self.wallet.parse_token(amount, token).await?;

        let sig = self
            .pool
            .supply(asset, amnt, self.wallet.pubkey, 0)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Borrows `amount` of `token` against the wallet's collateral at the variable rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn borrow(&self, token: &str, amount: f64) -> Result<TransactionReceipt, EvmErrors> {
        let asset = Address::from_str(token)?;
        let variable_interest_rate = U256::from(2);
        let amnt = self.wallet.parse_token(amount, token).await?;

        let sig = self
            .pool
            .borrow(asset, amnt, variable_interest_rate, 0, self.wallet.pubkey)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Repays `amount` of `token` at the variable rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn repay(&self, token: &str, amount: f64) -> Result<TransactionReceipt, EvmErrors> {
        let asset = Address::from_str(token)?;
        let variable_interest_rate = U256::from(2);
        let amnt = self.wallet.parse_token(amount, token).await?;

        let sig = self
            .pool
            .repay(asset, amnt, variable_interest_rate, self.wallet.pubkey)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Withdraws `amount` of `token` to the wallet.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn withdraw(
        &self,
        token: &str,
        amount: f64,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let asset = Address::from_str(token)?;
        let amnt = self.wallet.parse_token(amount, token).await?;

        let sig =
            self.pool.withdraw(asset, amnt, self.wallet.pubkey).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Returns the address of the borrow logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_borrow_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getBorrowLogic().call().await?)
    }

    /// Returns the raw reserve configuration bitmap for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_configuration(
        &self,
        asset: Address,
    ) -> Result<DataTypes::ReserveConfigurationMap, EvmErrors> {
        Ok(self.pool.getConfiguration(asset).call().await?)
    }

    /// Returns the borrowable bitmap of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_borrowable_bitmap(&self, id: u8) -> Result<u128, EvmErrors> {
        Ok(self.pool.getEModeCategoryBorrowableBitmap(id).call().await?)
    }

    /// Returns the collateral bitmap of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_collateral_bitmap(&self, id: u8) -> Result<u128, EvmErrors> {
        Ok(self.pool.getEModeCategoryCollateralBitmap(id).call().await?)
    }

    /// Returns the collateral configuration of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_collateral_config(
        &self,
        id: u8,
    ) -> Result<DataTypes::CollateralConfig, EvmErrors> {
        Ok(self.pool.getEModeCategoryCollateralConfig(id).call().await?)
    }

    /// Returns the data of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_data(
        &self,
        id: u8,
    ) -> Result<DataTypes::EModeCategoryLegacy, EvmErrors> {
        Ok(self.pool.getEModeCategoryData(id).call().await?)
    }

    /// Returns the label of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_label(&self, id: u8) -> Result<String, EvmErrors> {
        Ok(self.pool.getEModeCategoryLabel(id).call().await?)
    }

    /// Returns the address of the eMode logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getEModeLogic().call().await?)
    }

    /// Returns the address of the flash loan logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_flash_loan_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getFlashLoanLogic().call().await?)
    }

    /// Returns the timestamp until which liquidations of `asset` are disabled.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_liquidation_grace_period(&self, asset: Address) -> Result<U40, EvmErrors> {
        Ok(self.pool.getLiquidationGracePeriod(asset).call().await?)
    }

    /// Returns the address of the liquidation logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_liquidation_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getLiquidationLogic().call().await?)
    }

    /// Returns the address of the pool logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pool_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getPoolLogic().call().await?)
    }

    /// Returns the aToken contract address for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_a_token(&self, asset: Address) -> Result<Address, EvmErrors> {
        Ok(self.pool.getReserveAToken(asset).call().await?)
    }

    /// Returns the reserve address registered under `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_address_by_id(&self, id: u16) -> Result<Address, EvmErrors> {
        Ok(self.pool.getReserveAddressById(id).call().await?)
    }

    /// Returns the current deficit of `asset`, in token units.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_deficit(&self, asset: Address) -> Result<U256, EvmErrors> {
        Ok(self.pool.getReserveDeficit(asset).call().await?)
    }

    /// Returns the normalized income (liquidity index) of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_normalized_income(&self, asset: Address) -> Result<U256, EvmErrors> {
        Ok(self.pool.getReserveNormalizedIncome(asset).call().await?)
    }

    /// Returns the normalized variable debt of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_normalized_variable_debt(
        &self,
        asset: Address,
    ) -> Result<U256, EvmErrors> {
        Ok(self.pool.getReserveNormalizedVariableDebt(asset).call().await?)
    }

    /// Returns the variable debt token contract address for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_variable_debt_token(
        &self,
        asset: Address,
    ) -> Result<Address, EvmErrors> {
        Ok(self.pool.getReserveVariableDebtToken(asset).call().await?)
    }

    /// Returns the number of reserves listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserves_count(&self) -> Result<U256, EvmErrors> {
        Ok(self.pool.getReservesCount().call().await?)
    }

    /// Returns the addresses of every reserve listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserves_list(&self) -> Result<Vec<Address>, EvmErrors> {
        Ok(self.pool.getReservesList().call().await?)
    }

    /// Returns the address of the supply logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_supply_logic(&self) -> Result<Address, EvmErrors> {
        Ok(self.pool.getSupplyLogic().call().await?)
    }

    /// Returns the raw user configuration bitmap for `user`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_user_configuration(
        &self,
        user: Address,
    ) -> Result<DataTypes::UserConfigurationMap, EvmErrors> {
        Ok(self.pool.getUserConfiguration(user).call().await?)
    }

    /// Returns the eMode category id the user is currently in.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_user_emode(&self, user: Address) -> Result<U256, EvmErrors> {
        Ok(self.pool.getUserEMode(user).call().await?)
    }

    /// Returns the virtual underlying balance of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_virtual_underlying_balance(&self, asset: Address) -> Result<u128, EvmErrors> {
        Ok(self.pool.getVirtualUnderlyingBalance(asset).call().await?)
    }

    /// Returns whether `position_manager` is approved to manage `user`'s position.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn is_approved_position_manager(
        &self,
        user: Address,
        position_manager: Address,
    ) -> Result<bool, EvmErrors> {
        Ok(self.pool.isApprovedPositionManager(user, position_manager).call().await?)
    }

    /// Approves or revokes `position_manager` to manage the caller's position.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn approve_position_manager(
        &self,
        position_manager: Address,
        approve: bool,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .approvePositionManager(position_manager, approve)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Configures the eMode category `id`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn configure_emode_category(
        &self,
        id: u8,
        config: DataTypes::EModeCategoryBaseConfiguration,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.configureEModeCategory(id, config).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the borrowable bitmap of the eMode category `id`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn configure_emode_category_borrowable_bitmap(
        &self,
        id: u8,
        borrowable_bitmap: u128,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .configureEModeCategoryBorrowableBitmap(id, borrowable_bitmap)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Sets the collateral bitmap of the eMode category `id`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn configure_emode_category_collateral_bitmap(
        &self,
        id: u8,
        collateral_bitmap: u128,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .configureEModeCategoryCollateralBitmap(id, collateral_bitmap)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Supplies `amount` of `asset` on behalf of `on_behalf_of`.
    ///
    /// This is an alias of [`AaveV3::supply`] that takes raw token units.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn deposit(
        &self,
        asset: Address,
        amount: U256,
        on_behalf_of: Address,
        referral_code: u16,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .deposit(asset, amount, on_behalf_of, referral_code)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Removes `asset` from the pool.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn drop_reserve(&self, asset: Address) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.dropReserve(asset).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Burns aTokens to eliminate `amount` of `asset` deficit.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn eliminate_reserve_deficit(
        &self,
        asset: Address,
        amount: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.pool.eliminateReserveDeficit(asset, amount).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Finalizes an aToken transfer.
    ///
    /// Only callable by the pool's aToken contracts.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn finalize_transfer(
        &self,
        asset: Address,
        from: Address,
        to: Address,
        scaled_amount: U256,
        scaled_balance_from_before: U256,
        scaled_balance_to_before: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .finalizeTransfer(
                asset,
                from,
                to,
                scaled_amount,
                scaled_balance_from_before,
                scaled_balance_to_before,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Executes a multi-asset flash loan against `receiver_address`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn flash_loan(
        &self,
        receiver_address: Address,
        assets: Vec<Address>,
        amounts: Vec<U256>,
        interest_rate_modes: Vec<U256>,
        on_behalf_of: Address,
        params: Bytes,
        referral_code: u16,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .flashLoan(
                receiver_address,
                assets,
                amounts,
                interest_rate_modes,
                on_behalf_of,
                params,
                referral_code,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Executes a single-asset flash loan against `receiver_address`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn flash_loan_simple(
        &self,
        receiver_address: Address,
        asset: Address,
        amount: U256,
        params: Bytes,
        referral_code: u16,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .flashLoanSimple(receiver_address, asset, amount, params, referral_code)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Initializes `asset` as a reserve with the given aToken and variable debt token.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn init_reserve(
        &self,
        asset: Address,
        a_token_address: Address,
        variable_debt_address: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .initReserve(asset, a_token_address, variable_debt_address)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Liquidates `borrower`'s `collateral_asset` to repay `debt_asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn liquidation_call(
        &self,
        collateral_asset: Address,
        debt_asset: Address,
        borrower: Address,
        debt_to_cover: U256,
        receive_a_token: bool,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .liquidationCall(collateral_asset, debt_asset, borrower, debt_to_cover, receive_a_token)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Mints accrued treasury shares for `assets`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn mint_to_treasury(
        &self,
        assets: Vec<Address>,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.mintToTreasury(assets).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the caller's position manager role for `user`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn renounce_position_manager_role(
        &self,
        user: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.renouncePositionManagerRole(user).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Repays `amount` of `asset` using the caller's aTokens.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn repay_with_atokens(
        &self,
        asset: Address,
        amount: U256,
        interest_rate_mode: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .repayWithATokens(asset, amount, interest_rate_mode)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Repays `amount` of `asset` on behalf of `on_behalf_of` using an EIP-2612 permit.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn repay_with_permit(
        &self,
        asset: Address,
        amount: U256,
        interest_rate_mode: U256,
        on_behalf_of: Address,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .repayWithPermit(
                asset,
                amount,
                interest_rate_mode,
                on_behalf_of,
                deadline,
                permit_v,
                permit_r,
                permit_s,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Transfers `amount` of `token` held by the pool to `to`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn rescue_tokens(
        &self,
        token: Address,
        to: Address,
        amount: U256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.rescueTokens(token, to, amount).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Resets the isolation mode debt of `asset` to zero.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn reset_isolation_mode_total_debt(
        &self,
        asset: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.resetIsolationModeTotalDebt(asset).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the raw reserve configuration bitmap for `asset`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_configuration(
        &self,
        asset: Address,
        configuration: DataTypes::ReserveConfigurationMap,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.pool.setConfiguration(asset, configuration).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the liquidation grace period of `asset` until `until`.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_liquidation_grace_period(
        &self,
        asset: Address,
        until: U40,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.pool.setLiquidationGracePeriod(asset, until).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the caller's eMode category to `category_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_emode(&self, category_id: u8) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.setUserEMode(category_id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the eMode category of `on_behalf_of` to `category_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_emode_on_behalf_of(
        &self,
        category_id: u8,
        on_behalf_of: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .setUserEModeOnBehalfOf(category_id, on_behalf_of)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Enables or disables `asset` as collateral for the caller.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_use_reserve_as_collateral(
        &self,
        asset: Address,
        use_as_collateral: bool,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .setUserUseReserveAsCollateral(asset, use_as_collateral)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Enables or disables `asset` as collateral for `on_behalf_of`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_use_reserve_as_collateral_on_behalf_of(
        &self,
        asset: Address,
        use_as_collateral: bool,
        on_behalf_of: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .setUserUseReserveAsCollateralOnBehalfOf(asset, use_as_collateral, on_behalf_of)
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Supplies `amount` of `asset` on behalf of `on_behalf_of` using an EIP-2612 permit.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    #[allow(clippy::too_many_arguments)]
    pub async fn supply_with_permit(
        &self,
        asset: Address,
        amount: U256,
        on_behalf_of: Address,
        referral_code: u16,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self
            .pool
            .supplyWithPermit(
                asset,
                amount,
                on_behalf_of,
                referral_code,
                deadline,
                permit_v,
                permit_r,
                permit_s,
            )
            .send()
            .await?
            .get_receipt()
            .await?;

        Ok(sig)
    }

    /// Syncs the indexes state of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn sync_indexes_state(
        &self,
        asset: Address,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.syncIndexesState(asset).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Syncs the interest rates state of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn sync_rates_state(&self, asset: Address) -> Result<TransactionReceipt, EvmErrors> {
        let sig = self.pool.syncRatesState(asset).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Updates the total flash loan premium.
    ///
    /// Requires pool admin privileges.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn update_flashloan_premium(
        &self,
        flashloan_premium: u128,
    ) -> Result<TransactionReceipt, EvmErrors> {
        let sig =
            self.pool.updateFlashloanPremium(flashloan_premium).send().await?.get_receipt().await?;

        Ok(sig)
    }
}

/// Aggregate account data of an Aave V3 user, scaled to human-readable units.
#[derive(Debug)]
pub struct AaveV3UserData {
    /// Total collateral value in USD.
    pub total_collateral: f64,
    /// Total debt value in USD.
    pub total_debt: f64,
    /// Loan-to-value ratio as a decimal fraction.
    pub ltv: f64,
    /// Health factor of the position; below `1.0` the position can be liquidated.
    pub health_factor: f64,
    /// Liquidation threshold as a decimal fraction.
    pub liquidation_threshold: f64,
    /// Available borrows in USD.
    pub available_borrows: f64,
}

impl AaveV3UserData {
    /// Parses the raw `getUserAccountData` return value into human-readable units.
    fn new(data: PoolV3::getUserAccountDataReturn) -> Self {
        // Base currency is USD with 8 decimals
        Self {
            total_collateral: f64::from(data.totalCollateralBase) / 1e8,
            total_debt: f64::from(data.totalDebtBase) / 1e8,
            ltv: f64::from(data.ltv) / 1e4,
            health_factor: f64::from(data.healthFactor) / 1e18,
            liquidation_threshold: f64::from(data.currentLiquidationThreshold) / 1e4,
            available_borrows: f64::from(data.availableBorrowsBase) / 1e8,
        }
    }
}
