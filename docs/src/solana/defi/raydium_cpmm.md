# Raydium CPMM

`RaydiumCpmm` wraps the Raydium CPMM (constant product AMM) program using
Anchor bindings generated from the program IDL. It exposes instruction
wrappers for swaps, deposits/withdrawals, pool creation, fee collection, and
administration, plus typed account readers.

```rust,ignore
use bonanca::solana::defi::raydium_cpmm::{RaydiumCpmm, accounts, args};
use bonanca::solana::SolWallet;
```

Program ID:

```text
CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C
```

## Constructor

```rust,ignore
RaydiumCpmm::new(wallet: &'a SolWallet) -> RaydiumCpmm<'a>
RaydiumCpmm::program_id(&self) -> Pubkey
```

- `new` borrows the wallet for the lifetime of the client. The constructor is
  infallible.
- `program_id` returns the Raydium CPMM program ID (`ID` is also re-exported
  from the module).

```rust,ignore
let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let cpmm = RaydiumCpmm::new(&wallet);
println!("CPMM program: {}", cpmm.program_id());
```

## Re-exported types

The module re-exports:

- `ID`: the Raydium CPMM program ID.
- `accounts`: generated instruction account structs (one per instruction).
- `args`: generated instruction argument structs (one per instruction).
- `CreatorFeeOn`, `Observation`: helper types from the IDL.
- Account state types: `AmmConfig`, `ObservationState`, `Permission`, and
  `PoolState`.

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
additional signers cannot complete through the wrapper unless the extra signer
is the wallet itself.

### Swaps

| Method | Description |
| --- | --- |
| `swap_base_input(&self, accounts::SwapBaseInput, args::SwapBaseInput)` | Swaps with a fixed input amount. Args: `amount_in`, `minimum_amount_out` (raw units). |
| `swap_base_output(&self, accounts::SwapBaseOutput, args::SwapBaseOutput)` | Swaps with a fixed output amount. Args include `max_amount_in` and `amount_out` (raw units). |

### Liquidity and pools

| Method | Description |
| --- | --- |
| `initialize(&self, accounts::Initialize, args::Initialize)` | Creates a pool for a token pair with initial amounts and open time. |
| `initialize_with_permission(&self, accounts::InitializeWithPermission, args::InitializeWithPermission)` | Creates a pool with a permission account. |
| `deposit(&self, accounts::Deposit, args::Deposit)` | Deposits tokens into a pool and mints LP tokens. Args: `lp_token_amount`, `maximum_token_0_amount`, `maximum_token_1_amount`. |
| `withdraw(&self, accounts::Withdraw, args::Withdraw)` | Burns LP tokens and withdraws tokens from a pool. Args: `lp_token_amount`, `minimum_token_0_amount`, `minimum_token_1_amount`. |

### Fees and permissions

| Method | Description |
| --- | --- |
| `collect_creator_fee(&self, accounts::CollectCreatorFee, args::CollectCreatorFee)` | Collects the creator fee. |
| `collect_fund_fee(&self, accounts::CollectFundFee, args::CollectFundFee)` | Collects fund fees accrued to a pool. |
| `collect_protocol_fee(&self, accounts::CollectProtocolFee, args::CollectProtocolFee)` | Collects protocol fees accrued to a pool. |
| `create_permission_pda(&self, accounts::CreatePermissionPda, args::CreatePermissionPda)` | Creates a permission account. |
| `close_permission_pda(&self, accounts::ClosePermissionPda, args::ClosePermissionPda)` | Closes a permission account. |

### Configuration and administration

| Method | Description |
| --- | --- |
| `create_amm_config(&self, accounts::CreateAmmConfig, args::CreateAmmConfig)` | Creates a new AMM configuration. |
| `update_amm_config(&self, accounts::UpdateAmmConfig, args::UpdateAmmConfig)` | Updates parameters on an AMM configuration. |
| `update_pool_status(&self, accounts::UpdatePoolStatus, args::UpdatePoolStatus)` | Updates the status of a pool. |

## Read methods

All read methods are `async`, take an account address as a base58 `&str`, and
return `Result<StateType, SolErrors>`.

| Method | Returns | Description |
| --- | --- | --- |
| `get_amm_config(&self, address: &str)` | `AmmConfig` | Fetches the AMM config account. |
| `get_observation_state(&self, address: &str)` | `ObservationState` | Fetches the observation state account. |
| `get_permission(&self, address: &str)` | `Permission` | Fetches the permission account. |
| `get_pool_state(&self, address: &str)` | `PoolState` | Fetches the pool state account. |

Read helpers parse `address` with `Pubkey::from_str` (malformed addresses
return `SolErrors::InvalidPublicKey`), fetch the account over RPC, and
deserialize it. Deserialization failures return `SolErrors::GeneralError`.

## Examples

### Read a pool state

```rust,ignore
use bonanca::solana::defi::raydium_cpmm::RaydiumCpmm;
use bonanca::solana::SolWallet;

let wallet = SolWallet::view(
    "11111111111111111111111111111111", // replace with a real public key
    "https://api.mainnet-beta.solana.com",
)?;
let cpmm = RaydiumCpmm::new(&wallet);

let pool = cpmm
    .get_pool_state("11111111111111111111111111111111") // replace with pool address
    .await?;
println!(
    "mint0={} mint1={} lp_supply={} status={}",
    pool.token_0_mint, pool.token_1_mint, pool.lp_supply, pool.status
);
```

### Swap with a fixed input amount

```rust,ignore
use std::str::FromStr;

use bonanca::solana::defi::raydium_cpmm::{accounts, args, RaydiumCpmm};
use bonanca::solana::SolWallet;
use solana_sdk::pubkey::Pubkey;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let cpmm = RaydiumCpmm::new(&wallet);

let swap_accounts = accounts::SwapBaseInput {
    payer: wallet.pubkey,
    authority: Pubkey::from_str("POOL_VAULT_AUTHORITY")?,
    amm_config: Pubkey::from_str("AMM_CONFIG_ADDRESS")?,
    pool_state: Pubkey::from_str("POOL_STATE_ADDRESS")?,
    input_token_account: Pubkey::from_str("INPUT_TOKEN_ACCOUNT")?,
    output_token_account: Pubkey::from_str("OUTPUT_TOKEN_ACCOUNT")?,
    input_vault: Pubkey::from_str("INPUT_VAULT")?,
    output_vault: Pubkey::from_str("OUTPUT_VAULT")?,
    input_token_program: Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")?,
    output_token_program: Pubkey::from_str("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")?,
    input_token_mint: Pubkey::from_str("INPUT_MINT")?,
    output_token_mint: Pubkey::from_str("OUTPUT_MINT")?,
    observation_state: Pubkey::from_str("OBSERVATION_STATE")?,
};

let swap_args = args::SwapBaseInput {
    amount_in: 1_000_000,      // raw input units
    minimum_amount_out: 0,     // set a real slippage bound
};

let receipt = cpmm.swap_base_input(swap_accounts, swap_args).await?;
println!("swap signature: {}", receipt.hash);
```

Constructing generated account structs requires `Pubkey` values. If you use
`solana_sdk::pubkey::Pubkey` in your code, add `solana-sdk` as a direct
dependency at a version compatible with the bindings (the workspace uses
`solana-sdk = "5.0.0"`).

## Notes and pitfalls

- All instruction wrappers are single-instruction transactions signed only by
  the wallet keypair. Instructions requiring extra signers or a non-wallet
  authority cannot be completed through the wrapper.
- Amounts in `args::*` are raw on-chain units. Use
  `SolWallet::format_token` / `parse_token` (or the mint's decimals) to convert
  human amounts.
- Slippage bounds (`minimum_amount_out`, `maximum_token_0_amount`, etc.) are
  caller-supplied. Zero bounds disable protection.
- Pool accounts (`amm_config`, `pool_state`, vaults, mints, observation
  state, and the `authority` PDA) must match the pool and swap direction.
  Read `PoolState` first to verify mints, vaults, observation key, and
  programs.
- `initialize` requires `token_0_mint` to sort below `token_1_mint` by public
  key; the pool's derived `authority`, vaults, LP mint, and observation state
  must match the program's PDAs.
- `get_*` helpers deserialize with the program's account type and return
  `SolErrors::GeneralError` if the address points to a different account.
- Transacting methods require a loaded wallet; view-only wallets return
  `SolErrors::MissingSigner`.
- Re-exported `accounts` and `args` structs are generated from the bundled IDL.
  Treat their field names and units as the program's ABI.
