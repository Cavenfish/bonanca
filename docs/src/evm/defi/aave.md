# Aave V3

`AaveV3` is a client for the Aave V3 `Pool` contract. It provides high-level
helpers for supply, borrow, repay, withdraw, and account queries, plus raw
wrappers for most pool configuration and administration methods.

```rust,ignore
use bonanca::evm::defi::aave::AaveV3;
use bonanca::evm::EvmWallet;
```

## Constructor

```rust,ignore
AaveV3::new(pool: &str, wallet: &'a EvmWallet) -> Result<AaveV3<'a>, EvmErrors>
```

- `pool`: the Aave V3 Pool contract address for your chain.
- `wallet`: borrowed for the lifetime of the client; its provider is used for
  every call.
- Returns `EvmErrors::InvalidAddress` if `pool` is malformed.

Common Aave V3 Pool addresses:

| Chain | Pool address |
| --- | --- |
| Ethereum | `0x87870Bca3F3fD6335C3F4ce8392D69350B4fA4E2` |
| Polygon | `0x794a61358D6845594F94dc1DB02A252b5b4814aD` |
| Arbitrum | `0x794a61358D6845594F94dc1DB02A252b5b4814aD` |
| Optimism | `0x794a61358D6845594F94dc1DB02A252b5b4814aD` |
| Avalanche | `0x794a61358D6845594F94dc1DB02A252b5b4814aD` |
| Base | `0xA238Dd80C259a72e81d7e4664a9801593F98d1c5` |

Always verify the address for the chain and Aave deployment you are using.

## High-level helpers

These methods take string addresses and human-readable token amounts. The
`token`/`asset` is the underlying ERC-20 address.

| Method | Returns | Notes |
| --- | --- | --- |
| `get_pools(&self)` (async) | `Result<Vec<DataTypes::ReserveDataLegacy>, EvmErrors>` | Fetches reserve data for every reserve in the pool. Makes one RPC call per reserve. |
| `get_user_data(&self, user: &str)` (async) | `Result<AaveV3UserData, EvmErrors>` | Reads aggregate account data scaled to human-readable values. |
| `get_reserve_data(&self, token: &str)` (async) | `Result<DataTypes::ReserveDataLegacy, EvmErrors>` | Legacy reserve data for one asset. |
| `supply(&self, token: &str, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Supplies underlying `token` on behalf of the wallet. Requires approval. |
| `borrow(&self, token: &str, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Borrows at variable rate (`interestRateMode = 2`). |
| `repay(&self, token: &str, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Repays variable-rate debt on behalf of the wallet. Requires approval. |
| `withdraw(&self, token: &str, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Withdraws supplied `token` to the wallet. |

### `AaveV3UserData`

Returned by `get_user_data`, with values already divided by their on-chain
scaling factors:

| Field | Meaning |
| --- | --- |
| `total_collateral: f64` | Total collateral value in USD. |
| `total_debt: f64` | Total debt value in USD. |
| `ltv: f64` | Loan-to-value ratio as a decimal fraction (for example `0.8`). |
| `health_factor: f64` | Position health; below `1.0` the position can be liquidated. |
| `liquidation_threshold: f64` | Liquidation threshold as a decimal fraction. |
| `available_borrows: f64` | Remaining borrow capacity in USD. |

## Example: supply, read account data, withdraw

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::aave::AaveV3;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://polygon-rpc.example.com",
)?;

let aave = AaveV3::new("0x794a61358D6845594F94dc1DB02A252b5b4814aD", &wallet)?;
let usdc = "0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359";

// Supply requires an approval to the Pool address.
wallet.approve_token_spending(usdc, "0x794a61358D6845594F94dc1DB02A252b5b4814aD", 100.0).await?;
let receipt = aave.supply(usdc, 100.0).await?;

let user = aave.get_user_data(&wallet.get_pubkey()?).await?;
println!(
    "collateral={} debt={} health={} borrowable={}",
    user.total_collateral, user.total_debt, user.health_factor, user.available_borrows
);

let receipt = aave.withdraw(usdc, 50.0).await?;
```

## Read methods

These methods take raw `Address` arguments where an asset or user is needed.
Their return types are generated contract types from `PoolV3` / `DataTypes`.

| Method | Returns |
| --- | --- |
| `get_borrow_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_configuration(&self, asset: Address)` | `Result<DataTypes::ReserveConfigurationMap, EvmErrors>` |
| `get_emode_category_borrowable_bitmap(&self, id: u8)` | `Result<u128, EvmErrors>` |
| `get_emode_category_collateral_bitmap(&self, id: u8)` | `Result<u128, EvmErrors>` |
| `get_emode_category_collateral_config(&self, id: u8)` | `Result<DataTypes::CollateralConfig, EvmErrors>` |
| `get_emode_category_data(&self, id: u8)` | `Result<DataTypes::EModeCategoryLegacy, EvmErrors>` |
| `get_emode_category_label(&self, id: u8)` | `Result<String, EvmErrors>` |
| `get_emode_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_flash_loan_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_liquidation_grace_period(&self, asset: Address)` | `Result<U40, EvmErrors>` |
| `get_liquidation_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_pool_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_reserve_a_token(&self, asset: Address)` | `Result<Address, EvmErrors>` |
| `get_reserve_address_by_id(&self, id: u16)` | `Result<Address, EvmErrors>` |
| `get_reserve_deficit(&self, asset: Address)` | `Result<U256, EvmErrors>` |
| `get_reserve_normalized_income(&self, asset: Address)` | `Result<U256, EvmErrors>` |
| `get_reserve_normalized_variable_debt(&self, asset: Address)` | `Result<U256, EvmErrors>` |
| `get_reserve_variable_debt_token(&self, asset: Address)` | `Result<Address, EvmErrors>` |
| `get_reserves_count(&self)` | `Result<U256, EvmErrors>` |
| `get_reserves_list(&self)` | `Result<Vec<Address>, EvmErrors>` |
| `get_supply_logic(&self)` | `Result<Address, EvmErrors>` |
| `get_user_configuration(&self, user: Address)` | `Result<DataTypes::UserConfigurationMap, EvmErrors>` |
| `get_user_emode(&self, user: Address)` | `Result<U256, EvmErrors>` |
| `get_virtual_underlying_balance(&self, asset: Address)` | `Result<u128, EvmErrors>` |
| `is_approved_position_manager(&self, user: Address, position_manager: Address)` | `Result<bool, EvmErrors>` |

All of the above are `async`. They return `EvmErrors::Contract` or transport
errors when the RPC call fails.

## Transaction methods

All transaction methods are `async` and return
`Result<TransactionReceipt, EvmErrors>`. Amounts are raw `U256` values unless
noted. They require a loaded wallet.

### Common user operations

| Method | Description |
| --- | --- |
| `deposit(&self, asset: Address, amount: U256, on_behalf_of: Address, referral_code: u16)` | Raw-units alias of `Pool.deposit` (supply). |
| `repay_with_atokens(&self, asset: Address, amount: U256, interest_rate_mode: U256)` | Repays using the caller's aTokens. |
| `repay_with_permit(&self, asset: Address, amount: U256, interest_rate_mode: U256, on_behalf_of: Address, deadline: U256, permit_v: u8, permit_r: B256, permit_s: B256)` | Repays using an EIP-2612 permit. |
| `supply_with_permit(&self, asset: Address, amount: U256, on_behalf_of: Address, referral_code: u16, deadline: U256, permit_v: u8, permit_r: B256, permit_s: B256)` | Supplies using an EIP-2612 permit. |
| `set_user_use_reserve_as_collateral(&self, asset: Address, use_as_collateral: bool)` | Enables or disables an asset as collateral for the caller. |
| `set_user_use_reserve_as_collateral_on_behalf_of(&self, asset: Address, use_as_collateral: bool, on_behalf_of: Address)` | Collateral toggle on behalf of another user. |
| `set_user_emode(&self, category_id: u8)` | Sets the caller's eMode category. |
| `set_user_emode_on_behalf_of(&self, category_id: u8, on_behalf_of: Address)` | Sets eMode for another user. |
| `approve_position_manager(&self, position_manager: Address, approve: bool)` | Approves or revokes a position manager for the caller. |
| `renounce_position_manager_role(&self, user: Address)` | Revokes the caller's position manager role for `user`. |

### Flash loans and liquidations

| Method | Description |
| --- | --- |
| `flash_loan(&self, receiver_address: Address, assets: Vec<Address>, amounts: Vec<U256>, interest_rate_modes: Vec<U256>, on_behalf_of: Address, params: Bytes, referral_code: u16)` | Multi-asset flash loan. |
| `flash_loan_simple(&self, receiver_address: Address, asset: Address, amount: U256, params: Bytes, referral_code: u16)` | Single-asset flash loan. |
| `liquidation_call(&self, collateral_asset: Address, debt_asset: Address, borrower: Address, debt_to_cover: U256, receive_a_token: bool)` | Liquidates a borrower's collateral to repay debt. |

### Pool administration and configuration

Most of these require pool admin privileges on-chain.

| Method | Description |
| --- | --- |
| `configure_emode_category(&self, id: u8, config: DataTypes::EModeCategoryBaseConfiguration)` | Configures an eMode category. |
| `configure_emode_category_borrowable_bitmap(&self, id: u8, borrowable_bitmap: u128)` | Sets eMode borrowable bitmap. |
| `configure_emode_category_collateral_bitmap(&self, id: u8, collateral_bitmap: u128)` | Sets eMode collateral bitmap. |
| `drop_reserve(&self, asset: Address)` | Removes an asset from the pool. |
| `eliminate_reserve_deficit(&self, asset: Address, amount: U256)` | Burns aTokens to cover a reserve deficit. |
| `finalize_transfer(&self, asset: Address, from: Address, to: Address, scaled_amount: U256, scaled_balance_from_before: U256, scaled_balance_to_before: U256)` | Finalizes an aToken transfer; callable only by aToken contracts. |
| `init_reserve(&self, asset: Address, a_token_address: Address, variable_debt_address: Address)` | Initializes a reserve. |
| `mint_to_treasury(&self, assets: Vec<Address>)` | Mints accrued treasury shares. |
| `rescue_tokens(&self, token: Address, to: Address, amount: U256)` | Transfers tokens held by the pool. |
| `reset_isolation_mode_total_debt(&self, asset: Address)` | Resets isolation-mode total debt. |
| `set_configuration(&self, asset: Address, configuration: DataTypes::ReserveConfigurationMap)` | Sets reserve configuration bitmap. |
| `set_liquidation_grace_period(&self, asset: Address, until: U40)` | Sets liquidation grace period. |
| `sync_indexes_state(&self, asset: Address)` | Syncs interest indexes. |
| `sync_rates_state(&self, asset: Address)` | Syncs interest rates. |
| `update_flashloan_premium(&self, flashloan_premium: u128)` | Updates total flash-loan premium. |

## Notes and pitfalls

- `borrow` and `repay` hardcode variable-rate mode (`2`). Stable-rate borrowing
  is not exposed through the high-level helpers.
- `supply` and `repay` pull tokens via `transferFrom`; approve the Pool address
  first with `EvmWallet::approve_token_spending`.
- Monitor `health_factor` before and after borrowing. A value below `1.0`
  means the position is eligible for liquidation.
- `get_pools` iterates over every reserve and performs one RPC call per
  reserve, which can be slow or rate-limited on public RPCs.
