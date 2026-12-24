//! Raydium CLMM (Concentrated Liquidity Market Maker) program bindings and helpers.

#![allow(unexpected_cfgs)]
// Anchor generates instruction helpers with many account arguments.
#![allow(clippy::too_many_arguments)]

use std::str::FromStr;

use anchor_lang::{self, AccountDeserialize, InstructionData, ToAccountMetas, declare_program};
use solana_client::rpc_response::transaction::Transaction;
use solana_sdk::{instruction::Instruction, pubkey::Pubkey};

use crate::{
    errors::SolErrors,
    wallet::{SolTxnReceipt, SolWallet},
};

declare_program!(raydium_clmm);

pub use raydium_clmm::{
    ID,
    accounts::{
        AmmConfig, DynamicFeeConfig, LimitOrderNonce, LimitOrderState, ObservationState,
        OperationState, PersonalPositionState, PoolState, ProtocolPositionState,
        SupportMintAssociated, TickArrayBitmapExtension, TickArrayState,
    },
    client::{accounts, args},
    types::{CollectFeeOn, CreateCustomizableParams, InitializeRewardParam},
};

/// Client for the Raydium CLMM program.
pub struct RaydiumClmm<'a> {
    wallet: &'a SolWallet,
}

impl<'a> RaydiumClmm<'a> {
    /// Creates a new [`RaydiumClmm`] client for `wallet`.
    #[must_use]
    pub fn new(wallet: &'a SolWallet) -> Self {
        Self { wallet }
    }

    /// Returns the Raydium CLMM program ID.
    #[must_use]
    pub fn program_id(&self) -> Pubkey {
        raydium_clmm::ID
    }

    async fn send(
        &self,
        accounts: impl ToAccountMetas,
        data: impl InstructionData,
    ) -> Result<SolTxnReceipt, SolErrors> {
        let instruction = Instruction {
            program_id: raydium_clmm::ID,
            accounts: accounts.to_account_metas(None),
            data: data.data(),
        };

        let keypair = self.wallet.key_pair.as_ref().ok_or(SolErrors::MissingSigner)?;
        let blockhash = self.wallet.client.get_latest_blockhash().await?;
        let mut transaction =
            Transaction::new_with_payer(&[instruction], Some(&self.wallet.pubkey));
        transaction.try_sign(&[keypair], blockhash)?;

        let sig = self.wallet.client.send_and_confirm_transaction(&transaction).await?;

        SolTxnReceipt::new(sig, &self.wallet.client).await
    }

    async fn get_account<T: AccountDeserialize>(&self, address: &str) -> Result<T, SolErrors> {
        let pubkey = Pubkey::from_str(address)?;
        let account = self.wallet.client.get_account(&pubkey).await?;
        let mut data: &[u8] = &account.data;

        T::try_deserialize(&mut data)
            .map_err(|err| SolErrors::GeneralError(format!("failed to deserialize account: {err}")))
    }

    /// Closes a fully unfilled limit order.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn close_limit_order(
        &self,
        accounts: accounts::CloseLimitOrder,
        args: args::CloseLimitOrder,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Closes a position NFT after its liquidity and fees have been removed.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn close_position(
        &self,
        accounts: accounts::ClosePosition,
        args: args::ClosePosition,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Closes a protocol position account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn close_protocol_position(
        &self,
        accounts: accounts::CloseProtocolPosition,
        args: args::CloseProtocolPosition,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Collects fund fees from a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn collect_fund_fee(
        &self,
        accounts: accounts::CollectFundFee,
        args: args::CollectFundFee,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Collects protocol fees from a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn collect_protocol_fee(
        &self,
        accounts: accounts::CollectProtocolFee,
        args: args::CollectProtocolFee,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Collects remaining reward tokens for a reward index.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn collect_remaining_rewards(
        &self,
        accounts: accounts::CollectRemainingRewards,
        args: args::CollectRemainingRewards,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates an AMM config.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_amm_config(
        &self,
        accounts: accounts::CreateAmmConfig,
        args: args::CreateAmmConfig,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a customizable pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_customizable_pool(
        &self,
        accounts: accounts::CreateCustomizablePool,
        args: args::CreateCustomizablePool,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a dynamic fee config.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_dynamic_fee_config(
        &self,
        accounts: accounts::CreateDynamicFeeConfig,
        args: args::CreateDynamicFeeConfig,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates the program operation account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_operation_account(
        &self,
        accounts: accounts::CreateOperationAccount,
        args: args::CreateOperationAccount,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a new concentrated liquidity pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_pool(
        &self,
        accounts: accounts::CreatePool,
        args: args::CreatePool,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a support mint associated account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_support_mint_associated(
        &self,
        accounts: accounts::CreateSupportMintAssociated,
        args: args::CreateSupportMintAssociated,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Decreases the amount of a limit order.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn decrease_limit_order(
        &self,
        accounts: accounts::DecreaseLimitOrder,
        args: args::DecreaseLimitOrder,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Removes liquidity from a position.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn decrease_liquidity(
        &self,
        accounts: accounts::DecreaseLiquidity,
        args: args::DecreaseLiquidity,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Removes liquidity from a position using Token-2022 transfer-fee support.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn decrease_liquidity_v2(
        &self,
        accounts: accounts::DecreaseLiquidityV2,
        args: args::DecreaseLiquidityV2,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Increases the amount of a limit order.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn increase_limit_order(
        &self,
        accounts: accounts::IncreaseLimitOrder,
        args: args::IncreaseLimitOrder,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Adds liquidity to a position.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn increase_liquidity(
        &self,
        accounts: accounts::IncreaseLiquidity,
        args: args::IncreaseLiquidity,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Adds liquidity to a position using Token-2022 transfer-fee support.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn increase_liquidity_v2(
        &self,
        accounts: accounts::IncreaseLiquidityV2,
        args: args::IncreaseLiquidityV2,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Initializes a reward token for a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn initialize_reward(
        &self,
        accounts: accounts::InitializeReward,
        args: args::InitializeReward,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Opens a limit order.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn open_limit_order(
        &self,
        accounts: accounts::OpenLimitOrder,
        args: args::OpenLimitOrder,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Opens a new position with an NFT.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn open_position(
        &self,
        accounts: accounts::OpenPosition,
        args: args::OpenPosition,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Opens a new position with Token-2022 support.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn open_position_v2(
        &self,
        accounts: accounts::OpenPositionV2,
        args: args::OpenPositionV2,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Opens a new position with a Token-2022 NFT.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn open_position_with_token22_nft(
        &self,
        accounts: accounts::OpenPositionWithToken22Nft,
        args: args::OpenPositionWithToken22Nft,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates reward emissions parameters.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn set_reward_params(
        &self,
        accounts: accounts::SetRewardParams,
        args: args::SetRewardParams,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Settles a filled limit order.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn settle_limit_order(
        &self,
        accounts: accounts::SettleLimitOrder,
        args: args::SettleLimitOrder,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Swaps tokens in a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn swap(
        &self,
        accounts: accounts::Swap,
        args: args::Swap,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Swaps tokens using the router base-in instruction.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn swap_router_base_in(
        &self,
        accounts: accounts::SwapRouterBaseIn,
        args: args::SwapRouterBaseIn,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Swaps tokens in a pool using Token-2022 transfer-fee support.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn swap_v2(
        &self,
        accounts: accounts::SwapV2,
        args: args::SwapV2,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Transfers ownership of a reward.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn transfer_reward_owner(
        &self,
        accounts: accounts::TransferRewardOwner,
        args: args::TransferRewardOwner,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates an AMM config parameter.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn update_amm_config(
        &self,
        accounts: accounts::UpdateAmmConfig,
        args: args::UpdateAmmConfig,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates a dynamic fee config.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn update_dynamic_fee_config(
        &self,
        accounts: accounts::UpdateDynamicFeeConfig,
        args: args::UpdateDynamicFeeConfig,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates the operation account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn update_operation_account(
        &self,
        accounts: accounts::UpdateOperationAccount,
        args: args::UpdateOperationAccount,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Enables or disables a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn update_pool_status(
        &self,
        accounts: accounts::UpdatePoolStatus,
        args: args::UpdatePoolStatus,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates reward growth info for a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn update_reward_infos(
        &self,
        accounts: accounts::UpdateRewardInfos,
        args: args::UpdateRewardInfos,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Fetches the AMM config account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_amm_config(&self, address: &str) -> Result<AmmConfig, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the dynamic fee config account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_dynamic_fee_config(
        &self,
        address: &str,
    ) -> Result<DynamicFeeConfig, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the limit order nonce account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_limit_order_nonce(&self, address: &str) -> Result<LimitOrderNonce, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the limit order state account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_limit_order(&self, address: &str) -> Result<LimitOrderState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the observation state account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_observation_state(
        &self,
        address: &str,
    ) -> Result<ObservationState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the operation state account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_operation_state(&self, address: &str) -> Result<OperationState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the personal position account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_personal_position(
        &self,
        address: &str,
    ) -> Result<PersonalPositionState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the pool state account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_pool_state(&self, address: &str) -> Result<PoolState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the protocol position account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_protocol_position(
        &self,
        address: &str,
    ) -> Result<ProtocolPositionState, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the support mint associated account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_support_mint_associated(
        &self,
        address: &str,
    ) -> Result<SupportMintAssociated, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the tick array bitmap extension account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_tick_array_bitmap_extension(
        &self,
        address: &str,
    ) -> Result<TickArrayBitmapExtension, SolErrors> {
        self.get_account(address).await
    }

    /// Fetches the tick array state account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_tick_array_state(&self, address: &str) -> Result<TickArrayState, SolErrors> {
        self.get_account(address).await
    }
}
