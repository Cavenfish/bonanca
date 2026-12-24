# Morpho Vault V1

`MorphoVaultV1` is a client for a single Morpho Vault V1 (ERC-4626 vault)
contract. It includes human-friendly `supply` and `withdraw` helpers plus raw
wrappers for vault reads, user operations, transfers, and administration.

```rust,ignore
use bonanca::evm::defi::morpho::MorphoVaultV1;
```

## Constructor

```rust,ignore
MorphoVaultV1::new(vault: &str, wallet: &'a EvmWallet) -> Result<MorphoVaultV1<'a>, EvmErrors>
```

- `vault`: Morpho Vault V1 contract address. Vault addresses are chain-specific.
- `wallet`: borrowed for the lifetime of the client; its provider is used for
  contract calls.
- Returns `EvmErrors::InvalidAddress` if `vault` is malformed.

## High-level helpers

| Method | Returns | Description |
| --- | --- | --- |
| `supply(&self, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Reads the vault's `asset()`, scales `amount` by the underlying token's decimals, and deposits on behalf of the wallet. Requires underlying token approval to the vault. |
| `withdraw(&self, amount: f64)` (async) | `Result<TransactionReceipt, EvmErrors>` | Reads the vault's `asset()`, scales `amount` by the underlying token's decimals, and withdraws to the wallet. |

## Example: supply and withdraw

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::morpho::MorphoVaultV1;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;

let vault_address = "0x0000000000000000000000000000000000000000";
let morpho = MorphoVaultV1::new(vault_address, &wallet)?;

// Approve the underlying asset to the vault before supplying.
let asset = morpho.asset().await?;
wallet.approve_token_spending(&asset.to_string(), vault_address, 100.0).await?;

let receipt = morpho.supply(100.0).await?;
println!("deposit tx: {:?}", receipt.transaction_hash);

let receipt = morpho.withdraw(25.0).await?;
println!("withdraw tx: {:?}", receipt.transaction_hash);
```

## Read methods

All read methods are `async` and return `Result<T, EvmErrors>`. Contract and
transport failures are wrapped in `EvmErrors`.

### Vault state

| Method | Returns |
| --- | --- |
| `asset(&self)` | `Address` — underlying ERC-20 asset. |
| `name(&self)` | `String` |
| `symbol(&self)` | `String` |
| `decimals(&self)` | `u8` — vault share decimals. |
| `decimals_offset(&self)` | `u8` — extra decimals added on top of the asset's decimals. |
| `total_assets(&self)` | `U256` |
| `last_total_assets(&self)` | `U256` |
| `total_supply(&self)` | `U256` |
| `lost_assets(&self)` | `U256` |
| `balance_of(&self, account: Address)` | `U256` — vault share balance. |
| `allowance(&self, owner: Address, spender: Address)` | `U256` |
| `convert_to_assets(&self, shares: U256)` | `U256` |
| `convert_to_shares(&self, assets: U256)` | `U256` |
| `preview_deposit(&self, assets: U256)` | `U256` |
| `preview_mint(&self, shares: U256)` | `U256` |
| `preview_redeem(&self, shares: U256)` | `U256` |
| `preview_withdraw(&self, assets: U256)` | `U256` |
| `max_deposit(&self, address: Address)` | `U256` |
| `max_mint(&self, address: Address)` | `U256` |
| `max_redeem(&self, owner: Address)` | `U256` |
| `max_withdraw(&self, owner: Address)` | `U256` |
| `nonces(&self, owner: Address)` | `U256` — EIP-2612 permit nonce. |

### Roles, governance, and configuration

| Method | Returns |
| --- | --- |
| `owner(&self)` | `Address` |
| `pending_owner(&self)` | `Address` |
| `curator(&self)` | `Address` |
| `guardian(&self)` | `Address` |
| `fee_recipient(&self)` | `Address` |
| `skim_recipient(&self)` | `Address` |
| `morpho(&self)` | `Address` — Morpho Blue contract address. |
| `fee(&self)` | `U96` — performance fee in WAD. |
| `timelock(&self)` | `U256` |
| `is_allocator(&self, address: Address)` | `bool` |
| `domain_separator(&self)` | `B256` |
| `eip712_domain(&self)` | `VaultV1::eip712DomainReturn` |
| `config(&self, id: B256)` | `VaultV1::configReturn` |
| `pending_cap(&self, id: B256)` | `VaultV1::pendingCapReturn` |
| `pending_guardian(&self)` | `VaultV1::pendingGuardianReturn` |
| `pending_timelock(&self)` | `VaultV1::pendingTimelockReturn` |
| `supply_queue(&self, index: U256)` | `B256` — market id at index. |
| `supply_queue_length(&self)` | `U256` |
| `withdraw_queue(&self, index: U256)` | `B256` — market id at index. |
| `withdraw_queue_length(&self)` | `U256` |

## Transaction methods

All transaction methods are `async`, return
`Result<TransactionReceipt, EvmErrors>`, and require a loaded wallet.

### Vault user operations

| Method | Description |
| --- | --- |
| `deposit(&self, assets: U256, receiver: Address)` | Deposits raw `assets` and mints shares to `receiver`. |
| `mint(&self, shares: U256, receiver: Address)` | Mints exact `shares` to `receiver` by depositing the required assets. |
| `redeem(&self, shares: U256, receiver: Address, owner: Address)` | Redeems raw `shares` from `owner` and sends assets to `receiver`. |
| `approve(&self, spender: Address, value: U256)` | Approves `spender` for `value` vault shares. |
| `permit(&self, owner: Address, spender: Address, value: U256, deadline: U256, permit_v: u8, permit_r: B256, permit_s: B256)` | Sets EIP-2612 share allowance. |
| `transfer(&self, to: Address, value: U256)` | Transfers vault shares. |
| `transfer_from(&self, from: Address, to: Address, value: U256)` | Transfers vault shares using allowance. |
| `multicall(&self, data: Vec<Bytes>)` | Executes multiple vault calls in one transaction. |

### Administrative and role-management methods

These generally require owner/curator/guardian privileges on-chain.

| Method | Description |
| --- | --- |
| `accept_cap(&self, market_params: VaultV1::MarketParams)` | Accepts pending supply cap. |
| `accept_guardian(&self)` | Accepts pending guardian. |
| `accept_ownership(&self)` | Accepts ownership. |
| `accept_timelock(&self)` | Accepts pending timelock. |
| `reallocate(&self, allocations: Vec<VaultV1::MarketAllocation>)` | Reallocates vault assets across markets. |
| `renounce_ownership(&self)` | Renounces ownership. |
| `revoke_pending_cap(&self, id: B256)` | Revokes pending supply cap. |
| `revoke_pending_guardian(&self)` | Revokes pending guardian. |
| `revoke_pending_market_removal(&self, id: B256)` | Revokes pending market removal. |
| `revoke_pending_timelock(&self)` | Revokes pending timelock. |
| `set_curator(&self, new_curator: Address)` | Sets curator. |
| `set_fee(&self, new_fee: U256)` | Sets performance fee. |
| `set_fee_recipient(&self, new_fee_recipient: Address)` | Sets fee recipient. |
| `set_is_allocator(&self, new_allocator: Address, new_is_allocator: bool)` | Grants/revokes allocator role. |
| `set_name(&self, new_name: String)` | Sets vault name. |
| `set_skim_recipient(&self, new_skim_recipient: Address)` | Sets skim recipient. |
| `set_supply_queue(&self, new_supply_queue: Vec<B256>)` | Sets supply queue. |
| `set_symbol(&self, new_symbol: String)` | Sets vault symbol. |
| `skim(&self, token: Address)` | Skims excess token to the skim recipient. |
| `submit_cap(&self, market_params: VaultV1::MarketParams, new_supply_cap: U256)` | Submits new supply cap. |
| `submit_guardian(&self, new_guardian: Address)` | Submits pending guardian. |
| `submit_market_removal(&self, market_params: VaultV1::MarketParams)` | Submits market removal. |
| `submit_timelock(&self, new_timelock: U256)` | Submits pending timelock. |
| `transfer_ownership(&self, new_owner: Address)` | Transfers ownership. |
| `update_withdraw_queue(&self, indexes: Vec<U256>)` | Updates withdraw queue. |

## Notes and pitfalls

- `supply` pulls the underlying asset from the wallet; approve the vault for
  that asset before calling it.
- `supply` and `withdraw` fetch `asset()` and token decimals on every call.
- There is no raw-units `withdraw(assets, receiver, owner)` helper; use
  `redeem` with share units or the high-level `withdraw(f64)`.
- Vault risk parameters, liquidity, and fees vary by vault and chain. Check
  `asset`, `total_assets`, `max_deposit`, and `max_withdraw` before depositing.
