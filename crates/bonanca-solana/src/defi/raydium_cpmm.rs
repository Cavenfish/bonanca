//! Raydium CPMM (Constant Product Market Maker) program bindings and helpers.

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

declare_program!(raydium_cpmm);

pub use raydium_cpmm::{
    ID,
    accounts::{AmmConfig, ObservationState, Permission, PoolState},
    client::{accounts, args},
    types::{CreatorFeeOn, Observation},
};

/// Client for the Raydium CPMM program.
pub struct RaydiumCpmm<'a> {
    wallet: &'a SolWallet,
}

impl<'a> RaydiumCpmm<'a> {
    /// Creates a new [`RaydiumCpmm`] client for `wallet`.
    pub fn new(wallet: &'a SolWallet) -> Self {
        Self { wallet }
    }

    /// Returns the Raydium CPMM program ID.
    pub fn program_id(&self) -> Pubkey {
        raydium_cpmm::ID
    }

    async fn send(
        &self,
        accounts: impl ToAccountMetas,
        data: impl InstructionData,
    ) -> Result<SolTxnReceipt, SolErrors> {
        let instruction = Instruction {
            program_id: raydium_cpmm::ID,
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

    /// Closes a permission account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn close_permission_pda(
        &self,
        accounts: accounts::ClosePermissionPda,
        args: args::ClosePermissionPda,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Collects the creator fee.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn collect_creator_fee(
        &self,
        accounts: accounts::CollectCreatorFee,
        args: args::CollectCreatorFee,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Collects the fund fee accrued to a pool.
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

    /// Collects the protocol fee accrued to a pool.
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

    /// Creates a new AMM configuration.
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

    /// Creates a permission account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn create_permission_pda(
        &self,
        accounts: accounts::CreatePermissionPda,
        args: args::CreatePermissionPda,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Deposits tokens into a pool and mints LP tokens.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn deposit(
        &self,
        accounts: accounts::Deposit,
        args: args::Deposit,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a pool for the given token pair and initial price.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn initialize(
        &self,
        accounts: accounts::Initialize,
        args: args::Initialize,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Creates a pool with a permission account.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn initialize_with_permission(
        &self,
        accounts: accounts::InitializeWithPermission,
        args: args::InitializeWithPermission,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Swaps tokens with a fixed input amount.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn swap_base_input(
        &self,
        accounts: accounts::SwapBaseInput,
        args: args::SwapBaseInput,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Swaps tokens with a fixed output amount.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn swap_base_output(
        &self,
        accounts: accounts::SwapBaseOutput,
        args: args::SwapBaseOutput,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Updates parameters on an AMM configuration.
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

    /// Updates the status of a pool.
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

    /// Burns LP tokens and withdraws tokens from a pool.
    ///
    /// # Errors
    ///
    /// Returns an error if the wallet has no signer or if the transaction fails.
    pub async fn withdraw(
        &self,
        accounts: accounts::Withdraw,
        args: args::Withdraw,
    ) -> Result<SolTxnReceipt, SolErrors> {
        self.send(accounts, args).await
    }

    /// Fetches the AMM configuration account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_amm_config(&self, address: &str) -> Result<AmmConfig, SolErrors> {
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

    /// Fetches the permission account at `address`.
    ///
    /// # Errors
    ///
    /// Returns an error if `address` is invalid, the account cannot be fetched, or its data cannot
    /// be deserialized.
    pub async fn get_permission(&self, address: &str) -> Result<Permission, SolErrors> {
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
}
