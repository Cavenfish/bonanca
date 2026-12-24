# Solana DeFi

The `solana` feature provides clients for an aggregator/API-based protocol
(Jupiter) and two on-chain Anchor-bound Raydium programs (CLMM and CPMM). Every
client:

- uses a `SolWallet` for RPC access and signing;
- returns `Result<T, SolErrors>` (unless a method has an internal panic, noted
  on the Jupiter page);
- requires a **loaded** wallet for operations that send transactions, not a
  view-only wallet.

## Clients at a glance

| Protocol | Module path | Constructor | API key | Write operations require |
| --- | --- | --- | --- | --- |
| Jupiter | `bonanca::solana::defi::jupiter::Jupiter` | `Jupiter::new(api_key)` | Yes | Loaded wallet; token accounts as needed for amount conversion |
| Raydium CLMM | `bonanca::solana::defi::raydium_clmm::RaydiumClmm` | `RaydiumClmm::new(&wallet)` | No | Loaded wallet; generated account/arg structs |
| Raydium CPMM | `bonanca::solana::defi::raydium_cpmm::RaydiumCpmm` | `RaydiumCpmm::new(&wallet)` | No | Loaded wallet; generated account/arg structs |

Jupiter's methods that only query prices or lending markets do not need a
wallet. Raydium clients borrow the wallet and use its RPC client for reads and
its keypair for instruction sends.

The repository contains a `kamino` source module, but it is not currently
declared in `bonanca_solana::defi`, so `bonanca::solana::defi::kamino` is not
publicly reachable in this release.

## Shared conventions

### Amount units

- **Jupiter high-level methods** take `amount: f64` in human-readable token
  units (for example `1.0` SOL or `100.0` USDC) and convert using
  `SolWallet::format_token`. That conversion reads decimals from the wallet's
  token account, so the wallet must already have an ATA for the sell/input
  token (and, for limit orders, for the buy token as well).
- **Raydium instruction wrappers** take raw on-chain units in the generated
  `args::*` structs (`u64`, `u128`, `i32`, etc.). Convert human amounts first
  with `SolWallet::format_token` or compute from the mint's decimals.
- Returned quote/state structs often carry amounts as strings or raw integers.
  Check the field documentation before displaying or reusing them.

### Addresses and generated Anchor types

Raydium read helpers accept account addresses as base58 `&str`. Raydium
instruction wrappers accept generated `accounts::InstructionName` and
`args::InstructionName` structs from Anchor's `declare_program!`:

```rust,ignore
use bonanca::solana::defi::raydium_cpmm::{RaydiumCpmm, accounts, args};

let cpmm = RaydiumCpmm::new(&wallet);
let swap = accounts::SwapBaseInput { /* all account pubkeys */ };
let swap_args = args::SwapBaseInput {
    amount_in: 1_000_000,      // raw input units
    minimum_amount_out: 0,     // set a real slippage bound
};
let receipt = cpmm.swap_base_input(swap, swap_args).await?;
```

Generated account structs derive `Default`, `Copy`, and `Clone`, and every
field is a `Pubkey` (or `Option<Pubkey>` for optional accounts). Spreading
`..Default::default()` fills omitted accounts with `Pubkey::default()` (the
system program ID), which is invalid for most real instructions; fill every
required account explicitly. The generated `args` structs also derive
`Default` for simple argument sets, but setting fields explicitly documents
units and slippage bounds.

Both Raydium modules re-export `ID`, the generated `accounts` and `args`
modules, the program's state account types, and a few helper types. See the
individual protocol pages for the complete list.

### Signing and errors

- Raydium instruction wrappers check for a local keypair and return
  `SolErrors::MissingSigner` on a view-only wallet. They sign with only the
  wallet keypair, so instructions that require extra signers (for example a
  freshly generated NFT mint account) cannot be completed through the wrapper
  alone.
- Raydium read helpers parse the address with `Pubkey::from_str`
  (`SolErrors::InvalidPublicKey` on malformed input), fetch the account over
  RPC (`SolErrors::ClientError`), and deserialize it. Deserialization failures
  are returned as `SolErrors::GeneralError`.
- Jupiter transaction methods decode base64/bincode transactions and call
  `wallet.sign_and_send(...).unwrap()` internally. A signing/send failure
  panics instead of returning `Err`; see [Jupiter](./jupiter.md#notes-and-pitfalls).

### Wallet prerequisites

- Create the wallet's ATA with `SolWallet::create_token_account` before token
  transfers, burns, or conversions that require it.
- Transfers require enough SOL for transaction fees and rent-exempt token
  accounts.
- Use a loaded wallet for any operation that sends a transaction; view-only
  wallets work for balance reads, account reads, and quotes.

## Protocol guides

- [Jupiter](./jupiter.md)
- [Raydium CLMM](./raydium_clmm.md)
- [Raydium CPMM](./raydium_cpmm.md)
