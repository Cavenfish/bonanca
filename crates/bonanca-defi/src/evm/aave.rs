//! Aave V3 [`PoolV3`] contract bindings and helpers.

use std::str::FromStr;

use alloy::{
    primitives::{Address, B256, Bytes, U256, aliases::U40},
    providers::DynProvider,
    rpc::types::TransactionReceipt,
    sol,
};
use anyhow::Result;
use bonanca_api_lib::defi::aave::AaveV3Api;
use bonanca_wallets::wallets::evm::EvmWallet;

sol! {
    #[allow(missing_docs)]
    #[sol(rpc)]
    PoolV3,
    "src/evm/ABI/aave_pool.json"
}

/// Client for the Aave V3 `Pool` contract on a single chain.
pub struct AaveV3 {
    /// Address of the Aave V3 `Pool` contract.
    pub pool: Address,
}

impl AaveV3 {
    /// Creates an [`AaveV3`] instance for `chain_id`.
    ///
    /// # Panics
    ///
    /// Panics if `chain_id` does not correspond to a supported Aave V3 deployment.
    pub fn new(chain_id: u64) -> Self {
        let api = AaveV3Api::new();
        let pool = api.get_pool_address(chain_id).unwrap();

        Self { pool }
    }

    /// Returns the legacy reserve data of every reserve listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pools(
        &self,
        client: &DynProvider,
    ) -> Result<Vec<DataTypes::ReserveDataLegacy>> {
        let pool = PoolV3::new(self.pool, client);

        let reserves = pool.getReservesList().call().await?;

        let mut reserve_data: Vec<DataTypes::ReserveDataLegacy> = Vec::new();

        for reserve_address in reserves.iter() {
            let data = pool.getReserveData(*reserve_address).call().await?;

            reserve_data.push(data);
        }

        Ok(reserve_data)
    }

    /// Returns the aggregate account data of `user` in human-readable units.
    ///
    /// # Errors
    ///
    /// Returns an error if `user` is not a valid address or if the contract call fails.
    pub async fn get_user_data(&self, user: &str, client: &DynProvider) -> Result<AaveV3UserData> {
        let pool = PoolV3::new(self.pool, client);
        let addy = Address::from_str(user)?;

        let data = pool.getUserAccountData(addy).call().await?;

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
        client: &DynProvider,
    ) -> Result<DataTypes::ReserveDataLegacy> {
        let pool = PoolV3::new(self.pool, client);
        let asset = Address::from_str(token)?;

        let token_pool = pool.getReserveData(asset).call().await?;

        Ok(token_pool)
    }

    /// Supplies `amount` of `token` on behalf of the wallet.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn supply(
        &self,
        wallet: &EvmWallet,
        token: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let poolv3 = PoolV3::new(self.pool, &wallet.client);
        let asset = Address::from_str(token)?;
        let amnt = wallet.parse_token(amount, token).await?;

        let sig = poolv3.supply(asset, amnt, wallet.pubkey, 0).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Borrows `amount` of `token` against the wallet's collateral at the variable rate.
    ///
    /// # Errors
    ///
    /// Returns an error if `token` is not a valid address, if the amount cannot be parsed, or if
    /// the transaction fails.
    pub async fn borrow(
        &self,
        wallet: &EvmWallet,
        token: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let poolv3 = PoolV3::new(self.pool, &wallet.client);
        let asset = Address::from_str(token)?;
        let variable_interest_rate = U256::from(2);
        let amnt = wallet.parse_token(amount, token).await?;

        let sig = poolv3
            .borrow(asset, amnt, variable_interest_rate, 0, wallet.pubkey)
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
    pub async fn repay(
        &self,
        wallet: &EvmWallet,
        token: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let poolv3 = PoolV3::new(self.pool, &wallet.client);
        let asset = Address::from_str(token)?;
        let variable_interest_rate = U256::from(2);
        let amnt = wallet.parse_token(amount, token).await?;

        let sig = poolv3
            .repay(asset, amnt, variable_interest_rate, wallet.pubkey)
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
        wallet: &EvmWallet,
        token: &str,
        amount: f64,
    ) -> Result<TransactionReceipt> {
        let poolv3 = PoolV3::new(self.pool, &wallet.client);
        let asset = Address::from_str(token)?;
        let amnt = wallet.parse_token(amount, token).await?;

        let sig = poolv3.withdraw(asset, amnt, wallet.pubkey).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Returns the address of the borrow logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_borrow_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getBorrowLogic().call().await?)
    }

    /// Returns the raw reserve configuration bitmap for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_configuration(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<DataTypes::ReserveConfigurationMap> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getConfiguration(asset).call().await?)
    }

    /// Returns the borrowable bitmap of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_borrowable_bitmap(
        &self,
        id: u8,
        client: &DynProvider,
    ) -> Result<u128> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeCategoryBorrowableBitmap(id).call().await?)
    }

    /// Returns the collateral bitmap of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_collateral_bitmap(
        &self,
        id: u8,
        client: &DynProvider,
    ) -> Result<u128> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeCategoryCollateralBitmap(id).call().await?)
    }

    /// Returns the collateral configuration of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_collateral_config(
        &self,
        id: u8,
        client: &DynProvider,
    ) -> Result<DataTypes::CollateralConfig> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeCategoryCollateralConfig(id).call().await?)
    }

    /// Returns the data of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_data(
        &self,
        id: u8,
        client: &DynProvider,
    ) -> Result<DataTypes::EModeCategoryLegacy> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeCategoryData(id).call().await?)
    }

    /// Returns the label of the eMode category `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_category_label(&self, id: u8, client: &DynProvider) -> Result<String> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeCategoryLabel(id).call().await?)
    }

    /// Returns the address of the eMode logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_emode_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getEModeLogic().call().await?)
    }

    /// Returns the address of the flash loan logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_flash_loan_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getFlashLoanLogic().call().await?)
    }

    /// Returns the timestamp until which liquidations of `asset` are disabled.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_liquidation_grace_period(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<U40> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getLiquidationGracePeriod(asset).call().await?)
    }

    /// Returns the address of the liquidation logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_liquidation_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getLiquidationLogic().call().await?)
    }

    /// Returns the address of the pool logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_pool_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getPoolLogic().call().await?)
    }

    /// Returns the aToken contract address for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_a_token(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveAToken(asset).call().await?)
    }

    /// Returns the reserve address registered under `id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_address_by_id(
        &self,
        id: u16,
        client: &DynProvider,
    ) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveAddressById(id).call().await?)
    }

    /// Returns the current deficit of `asset`, in token units.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_deficit(&self, asset: Address, client: &DynProvider) -> Result<U256> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveDeficit(asset).call().await?)
    }

    /// Returns the normalized income (liquidity index) of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_normalized_income(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveNormalizedIncome(asset).call().await?)
    }

    /// Returns the normalized variable debt of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_normalized_variable_debt(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<U256> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveNormalizedVariableDebt(asset).call().await?)
    }

    /// Returns the variable debt token contract address for `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserve_variable_debt_token(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReserveVariableDebtToken(asset).call().await?)
    }

    /// Returns the number of reserves listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserves_count(&self, client: &DynProvider) -> Result<U256> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReservesCount().call().await?)
    }

    /// Returns the addresses of every reserve listed in the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_reserves_list(&self, client: &DynProvider) -> Result<Vec<Address>> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getReservesList().call().await?)
    }

    /// Returns the address of the supply logic contract used by the pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_supply_logic(&self, client: &DynProvider) -> Result<Address> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getSupplyLogic().call().await?)
    }

    /// Returns the raw user configuration bitmap for `user`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_user_configuration(
        &self,
        user: Address,
        client: &DynProvider,
    ) -> Result<DataTypes::UserConfigurationMap> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getUserConfiguration(user).call().await?)
    }

    /// Returns the eMode category id the user is currently in.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_user_emode(&self, user: Address, client: &DynProvider) -> Result<U256> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getUserEMode(user).call().await?)
    }

    /// Returns the virtual underlying balance of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the contract call fails.
    pub async fn get_virtual_underlying_balance(
        &self,
        asset: Address,
        client: &DynProvider,
    ) -> Result<u128> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.getVirtualUnderlyingBalance(asset).call().await?)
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
        client: &DynProvider,
    ) -> Result<bool> {
        let pool = PoolV3::new(self.pool, client);

        Ok(pool.isApprovedPositionManager(user, position_manager).call().await?)
    }

    /// Approves or revokes `position_manager` to manage the caller's position.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn approve_position_manager(
        &self,
        wallet: &EvmWallet,
        position_manager: Address,
        approve: bool,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        id: u8,
        config: DataTypes::EModeCategoryBaseConfiguration,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.configureEModeCategory(id, config).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        id: u8,
        borrowable_bitmap: u128,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        id: u8,
        collateral_bitmap: u128,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        amount: U256,
        on_behalf_of: Address,
        referral_code: u16,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
    pub async fn drop_reserve(
        &self,
        wallet: &EvmWallet,
        asset: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.dropReserve(asset).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        asset: Address,
        amount: U256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.eliminateReserveDeficit(asset, amount).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        asset: Address,
        from: Address,
        to: Address,
        scaled_amount: U256,
        scaled_balance_from_before: U256,
        scaled_balance_to_before: U256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        receiver_address: Address,
        assets: Vec<Address>,
        amounts: Vec<U256>,
        interest_rate_modes: Vec<U256>,
        on_behalf_of: Address,
        params: Bytes,
        referral_code: u16,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        receiver_address: Address,
        asset: Address,
        amount: U256,
        params: Bytes,
        referral_code: u16,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        a_token_address: Address,
        variable_debt_address: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        collateral_asset: Address,
        debt_asset: Address,
        borrower: Address,
        debt_to_cover: U256,
        receive_a_token: bool,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        assets: Vec<Address>,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.mintToTreasury(assets).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Revokes the caller's position manager role for `user`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn renounce_position_manager_role(
        &self,
        wallet: &EvmWallet,
        user: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.renouncePositionManagerRole(user).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Repays `amount` of `asset` using the caller's aTokens.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn repay_with_atokens(
        &self,
        wallet: &EvmWallet,
        asset: Address,
        amount: U256,
        interest_rate_mode: U256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        amount: U256,
        interest_rate_mode: U256,
        on_behalf_of: Address,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        token: Address,
        to: Address,
        amount: U256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.rescueTokens(token, to, amount).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        asset: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.resetIsolationModeTotalDebt(asset).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        asset: Address,
        configuration: DataTypes::ReserveConfigurationMap,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.setConfiguration(asset, configuration).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        asset: Address,
        until: U40,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.setLiquidationGracePeriod(asset, until).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the caller's eMode category to `category_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_emode(
        &self,
        wallet: &EvmWallet,
        category_id: u8,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.setUserEMode(category_id).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Sets the eMode category of `on_behalf_of` to `category_id`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn set_user_emode_on_behalf_of(
        &self,
        wallet: &EvmWallet,
        category_id: u8,
        on_behalf_of: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        use_as_collateral: bool,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        use_as_collateral: bool,
        on_behalf_of: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
        amount: U256,
        on_behalf_of: Address,
        referral_code: u16,
        deadline: U256,
        permit_v: u8,
        permit_r: B256,
        permit_s: B256,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool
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
        wallet: &EvmWallet,
        asset: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.syncIndexesState(asset).send().await?.get_receipt().await?;

        Ok(sig)
    }

    /// Syncs the interest rates state of `asset`.
    ///
    /// # Errors
    ///
    /// Returns an error if the transaction fails.
    pub async fn sync_rates_state(
        &self,
        wallet: &EvmWallet,
        asset: Address,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig = pool.syncRatesState(asset).send().await?.get_receipt().await?;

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
        wallet: &EvmWallet,
        flashloan_premium: u128,
    ) -> Result<TransactionReceipt> {
        let pool = PoolV3::new(self.pool, &wallet.client);

        let sig =
            pool.updateFlashloanPremium(flashloan_premium).send().await?.get_receipt().await?;

        Ok(sig)
    }
}

/// Aggregate account data of an Aave V3 user, scaled to human-readable units.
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
