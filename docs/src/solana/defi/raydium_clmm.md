# Raydium CLMM

`RaydiumClmm` wraps the Raydium CLMM (concentrated liquidity AMM) program
using Anchor bindings generated from the program IDL. It exposes instruction
wrappers for swaps, positions, limit orders, rewards, fees, and pool
administration, plus typed account readers.

```rust,ignore
use bonanca::solana::defi::raydium_clmm::{RaydiumClmm, accounts, args};
use bonanca::solana::SolWallet;
```

Program ID:

```text
CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK
```

## Constructor

```rust,ignore
RaydiumClmm::new(wallet: &'a SolWallet) -> RaydiumClmm<'a>
RaydiumClmm::program_id(&self) -> Pubkey
```

- `new` borrows the wallet for the lifetime of the client. The constructor is
  infallible.
- `program_id` returns the Raydium CLMM program ID (`ID` is also re-exported
  from the module).

```rust,ignore
let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let clmm = RaydiumClmm::new(&wallet);
println!("CLMM program: {}", clmm.program_id());
```

## Re-exported types

The module re-exports:

- `ID`: the Raydium CLMM program ID.
- `accounts`: generated instruction account structs (one per instruction).
- `args`: generated instruction argument structs (one per instruction).
- `CollectFeeOn`, `CreateCustomizableParams`, `InitializeRewardParam`:
  instruction helper types from the IDL.
- Account state types:
  `AmmConfig`, `DynamicFeeConfig`, `LimitOrderNonce`, `LimitOrderState`,
  `ObservationState`, `OperationState`, `PersonalPositionState`, `PoolState`,
  `ProtocolPositionState`, `SupportMintAssociated`, `TickArrayBitmapExtension`,
  and `TickArrayState`.

Generated account structs derive `Default`, `Copy`, and `Clone`; each field is
a `Pubkey` (or `Option<Pubkey>` for optional accounts). Generated arg structs
also derive `Default` where the IDL permits it.

## Instruction methods

Every instruction method has the signature:

```rust,ignore
async fn method_name(
    &self,
    accounts: accounts::MethodName,
    args: args::MethodName,
) -> Result<SolTxnReceipt, SolErrors>
```

The method builds a single instruction with the Raydium program ID, signs it
with the wallet's keypair, sends and confirms it, and returns a
`SolTxnReceipt`. It requires a loaded wallet and returns
`SolErrors::MissingSigner` for a view-only wallet. Transaction-signing and
RPC-send failures are returned as `SolErrors`.

Only the wallet keypair signs the transaction. Instructions that require
additional signers (for example `open_position`, where `position_nft_mint` is
a signer in the IDL) will fail unless that signer is the wallet itself; such
flows require building and signing the transaction at a lower level.

### Swaps

| Method | Description |
| --- | --- |
| `swap(&self, accounts::Swap, args::Swap)` | Swaps tokens in a CLMM pool. Args include raw `amount`, `other_amount_threshold`, `sqrt_price_limit_x64`, and `is_base_input`. |
| `swap_v2(&self, accounts::SwapV2, args::SwapV2)` | Swap variant with Token-2022 transfer-fee support. |
| `swap_router_base_in(&self, accounts::SwapRouterBaseIn, args::SwapRouterBaseIn)` | Router base-input swap. |

### Positions and liquidity

| Method | Description |
| --- | --- |
| `open_position(&self, accounts::OpenPosition, args::OpenPosition)` | Opens a new position NFT. Args include `tick_lower_index`, `tick_upper_index`, tick-array start indexes, `liquidity`, and `amount_0_max` / `amount_1_max`. |
| `open_position_v2(&self, accounts::OpenPositionV2, args::OpenPositionV2)` | Opens a position with Token-2022 support. |
| `open_position_with_token22_nft(&self, accounts::OpenPositionWithToken22Nft, args::OpenPositionWithToken22Nft)` | Opens a position with a Token-2022 NFT. |
| `close_position(&self, accounts::ClosePosition, args::ClosePosition)` | Closes a position NFT after liquidity and fees have been removed. |
| `increase_liquidity(&self, accounts::IncreaseLiquidity, args::IncreaseLiquidity)` | Adds liquidity to an existing position (`liquidity`, `amount_0_max`, `amount_1_max`). |
| `increase_liquidity_v2(&self, accounts::IncreaseLiquidityV2, args::IncreaseLiquidityV2)` | Adds liquidity with Token-2022 transfer-fee support. |
| `decrease_liquidity(&self, accounts::DecreaseLiquidity, args::DecreaseLiquidity)` | Removes liquidity from a position (`liquidity`, `amount_0_min`, `amount_1_min`). |
| `decrease_liquidity_v2(&self, accounts::DecreaseLiquidityV2, args::DecreaseLiquidityV2)` | Removes liquidity with Token-2022 transfer-fee support. |
| `close_protocol_position(&self, accounts::CloseProtocolPosition, args::CloseProtocolPosition)` | Closes a protocol position account. |
| `create_pool(&self, accounts::CreatePool, args::CreatePool)` | Creates a concentrated liquidity pool. |
| `create_customizable_pool(&self, accounts::CreateCustomizablePool, args::CreateCustomizablePool)` | Creates a pool with customizable parameters. |
| `create_support_mint_associated(&self, accounts::CreateSupportMintAssociated, args::CreateSupportMintAssociated)` | Creates a support-mint-associated account. |

### Limit orders

| Method | Description |
| --- | --- |
| `open_limit_order(&self, accounts::OpenLimitOrder, args::OpenLimitOrder)` | Opens a limit order. |
| `increase_limit_order(&self, accounts::IncreaseLimitOrder, args::IncreaseLimitOrder)` | Increases the amount of a limit order. |
| `decrease_limit_order(&self, accounts::DecreaseLimitOrder, args::DecreaseLimitOrder)` | Decreases the amount of a limit order. |
| `settle_limit_order(&self, accounts::SettleLimitOrder, args::SettleLimitOrder)` | Settles a filled limit order. |
| `close_limit_order(&self, accounts::CloseLimitOrder, args::CloseLimitOrder)` | Closes a fully unfilled limit order. |

### Rewards and fees

| Method | Description |
| --- | --- |
| `initialize_reward(&self, accounts::InitializeReward, args::InitializeReward)` | Initializes a reward token for a pool. |
| `set_reward_params(&self, accounts::SetRewardParams, args::SetRewardParams)` | Updates reward emissions parameters. |
| `update_reward_infos(&self, accounts::UpdateRewardInfos, args::UpdateRewardInfos)` | Updates reward growth info for a pool. |
| `collect_remaining_rewards(&self, accounts::CollectRemainingRewards, args::CollectRemainingRewards)` | Collects remaining reward tokens for a reward index. |
| `collect_fund_fee(&self, accounts::CollectFundFee, args::CollectFundFee)` | Collects fund fees from a pool. |
| `collect_protocol_fee(&self, accounts::CollectProtocolFee, args::CollectProtocolFee)` | Collects protocol fees from a pool. |
| `transfer_reward_owner(&self, accounts::TransferRewardOwner, args::TransferRewardOwner)` | Transfers ownership of a reward. |

### Configuration and administration

| Method | Description |
| --- | --- |
| `create_amm_config(&self, accounts::CreateAmmConfig, args::CreateAmmConfig)` | Creates an AMM config. |
| `update_amm_config(&self, accounts::UpdateAmmConfig, args::UpdateAmmConfig)` | Updates an AMM config parameter. |
| `create_dynamic_fee_config(&self, accounts::CreateDynamicFeeConfig, args::CreateDynamicFeeConfig)` | Creates a dynamic fee config. |
| `update_dynamic_fee_config(&self, accounts::UpdateDynamicFeeConfig, args::UpdateDynamicFeeConfig)` | Updates a dynamic fee config. |
| `create_operation_account(&self, accounts::CreateOperationAccount, args::CreateOperationAccount)` | Creates the program operation account. |
| `update_operation_account(&self, accounts::UpdateOperationAccount, args::UpdateOperationAccount)` | Updates the operation account. |
| `update_pool_status(&self, accounts::UpdatePoolStatus, args::UpdatePoolStatus)` | Enables or disables a pool. |

## Read methods

All read methods are `async`, take an account address as a base58 `&str`, and
return `Result<StateType, SolErrors>`.

| Method | Returns | Description |
| --- | --- | --- |
| `get_amm_config(&self, address: &str)` | `AmmConfig` | Fetches the AMM config account. |
| `get_dynamic_fee_config(&self, address: &str)` | `DynamicFeeConfig` | Fetches the dynamic fee config account. |
| `get_limit_order_nonce(&self, address: &str)` | `LimitOrderNonce` | Fetches the limit order nonce account. |
| `get_limit_order(&self, address: &str)` | `LimitOrderState` | Fetches the limit order state account. |
| `get_observation_state(&self, address: &str)` | `ObservationState` | Fetches the observation state account. |
| `get_operation_state(&self, address: &str)` | `OperationState` | Fetches the operation state account. |
| `get_personal_position(&self, address: &str)` | `PersonalPositionState` | Fetches a personal position account. |
| `get_pool_state(&self, address: &str)` | `PoolState` | Fetches the pool state account. |
| `get_protocol_position(&self, address: &str)` | `ProtocolPositionState` | Fetches a protocol position account. |
| `get_support_mint_associated(&self, address: &str)` | `SupportMintAssociated` | Fetches a support-mint-associated account. |
| `get_tick_array_bitmap_extension(&self, address: &str)` | `TickArrayBitmapExtension` | Fetches the tick-array bitmap extension account. |
| `get_tick_array_state(&self, address: &str)` | `TickArrayState` | Fetches a tick array state account. |

Read helpers parse `address` with `Pubkey::from_str` (malformed addresses
return `SolErrors::InvalidPublicKey`), fetch the account over RPC, and
deserialize it. Deserialization failures return `SolErrors::GeneralError`.

## Examples

### Read a pool state

```rust,ignore
use bonanca::solana::defi::raydium_clmm::RaydiumClmm;
use bonanca::solana::SolWallet;

let wallet = SolWallet::view(
    "11111111111111111111111111111111", // replace with a real public key
    "https://api.mainnet-beta.solana.com",
)?;
let clmm = RaydiumClmm::new(&wallet);

let pool = clmm
    .get_pool_state("11111111111111111111111111111111") // replace with pool address
    .await?;
println!(
    "tick={} liquidity={} mint0={} mint1={}",
    pool.tick_current, pool.liquidity, pool.token_mint_0, pool.token_mint_1
);
```

### Swap with generated accounts and args

```rust,ignore
use std::str::FromStr;

use bonanca::solana::defi::raydium_clmm::{accounts, args, RaydiumClmm};
use bonanca::solana::SolWallet;
use solana_sdk::pubkey::Pubkey;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let clmm = RaydiumClmm::new(&wallet);

let swap_accounts = accounts::Swap {
    payer: wallet.pubkey,
    amm_config: Pubkey::from_str("AMM_CONFIG_ADDRESS")?,
    pool_state: Pubkey::from_str("POOL_STATE_ADDRESS")?,
    input_token_account: Pubkey::from_str("INPUT_TOKEN_ACCOUNT")?,
    output_token_account: Pubkey::from_str("OUTPUT_TOKEN_ACCOUNT")?,
    input_vault: Pubkey::from_str("INPUT_VAULT")?,
    output_vault: Pubkey::from_str("OUTPUT_VAULT")?,
    observation_state: Pubkey::from_str("OBSERVATION_STATE")?,
    token_program: Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")?,
    tick_array: Pubkey::from_str("TICK_ARRAY")?,
};

let swap_args = args::Swap {
    amount: 1_000_000,            // raw input units
    other_amount_threshold: 0,    // set a real slippage bound
    sqrt_price_limit_x64: 0,      // no price limit
    is_base_input: true,
};

let receipt = clmm.swap(swap_accounts, swap_args).await?;
println!("swap signature: {}", receipt.hash);
```

Constructing generated account structs requires `Pubkey` values. If you use
`solana_sdk::pubkey::Pubkey` in your code, add `solana-sdk` as a direct
dependency at a version compatible with the bindings (the workspace uses
`solana-sdk = "5.0.0"`).

## Notes and pitfalls

- All instruction wrappers are single-instruction transactions signed only by
  the wallet keypair. Extra signer accounts (such as a new NFT mint in
  `open_position`) cannot be signed, and instructions requiring a non-wallet
  authority will fail on-chain.
- Amounts and thresholds in `args::*` are raw on-chain integers. Use
  `SolWallet::format_token` / `parse_token` (or the mint's decimals) to
  convert from human amounts.
- Slippage bounds (`other_amount_threshold`, `amount_0_min`, `amount_1_min`,
  etc.) are caller-supplied. Zero or missing bounds disable protection.
- Set `sqrt_price_limit_x64` to `0` for no explicit price limit, or provide a
  valid in-range limit computed from the pool's current price/tick.
- Pool, vault, tick-array, and observation addresses must match the pool and
  direction you are swapping. Read `PoolState` first to obtain token mints,
  vaults, config, and observation key.
- `get_*` helpers deserialize with the program's account type and return
  `SolErrors::GeneralError` if the address points to a different account.
- Transacting methods require a loaded wallet; view-only wallets return
  `SolErrors::MissingSigner`.
- Re-exported `accounts` and `args` structs are generated from the bundled IDL.
  Treat their field names and units as the program's ABI.
