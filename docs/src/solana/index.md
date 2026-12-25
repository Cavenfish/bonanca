# Solana

The optional `solana` feature enables the Solana wallet and DeFi integrations
in `bonanca`. It pulls in the Solana RPC client, `solana-sdk`, and generated
Anchor bindings for the supported on-chain programs.

## Enable the feature

```toml
[dependencies]
bonanca = { version = "0.1.0", features = ["solana"] }
```

Or from the command line:

```bash
cargo add bonanca --features solana
```

## Imports and module map

With the `solana` feature enabled, the public API is exposed under
`bonanca::solana`:

| Path | Contents |
| --- | --- |
| `bonanca::solana::SolWallet` | Solana wallet with view-only and signing modes. |
| `bonanca::solana::SolErrors` | Error type returned by Solana operations. |
| `bonanca::solana::defi` | Solana DeFi protocol clients. |
| `bonanca::solana::defi::jupiter::Jupiter` | Jupiter Swap, Price, Trigger, and Lend client. |
| `bonanca::solana::defi::raydium_clmm::RaydiumClmm` | Raydium CLMM program client. |
| `bonanca::solana::defi::raydium_cpmm::RaydiumCpmm` | Raydium CPMM program client. |

For example:

```rust,ignore
use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::defi::raydium_cpmm::{RaydiumCpmm, accounts, args};
use bonanca::solana::{SolErrors, SolWallet};
```

The `bonanca::solana` facade re-exports `defi`, `SolErrors`, and `SolWallet`.
It does **not** expose a `bonanca::solana::wallet` module. In particular,
`SolTxnReceipt` lives in `bonanca_solana::wallet::SolTxnReceipt`; you can use
the returned receipt through type inference, or add `bonanca-solana` as a
direct dependency if you need to name the type. The `HdWalletView` /
`HdWalletLoad` traits and `KeyVault` are re-exported by the `bonanca` facade
under `bonanca::keyvault`. The Jupiter API response types live in
`bonanca-api-lib` and are not re-exported by `bonanca`; add `bonanca-api-lib`
as a direct dependency if you need to name them.

## Quick start

Create a read-only wallet from a base58 public key and an RPC URL:

```rust,ignore
use bonanca::solana::SolWallet;

let wallet = SolWallet::view(
    "11111111111111111111111111111111", // replace with a real public key
    "https://api.mainnet-beta.solana.com",
)?;

let sol_balance = wallet.balance().await?;
```

Create a signing wallet from 32 bytes of Ed25519 secret key material:

```rust,ignore
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
```

Prefer a `KeyVault` over raw key bytes. For wallets stored in an encrypted
`KeyVault`, see the [Solana Wallet](./wallet.md#keyvault-constructors) page
for the `HdWalletView` and `HdWalletLoad` constructors.

## Units and decimals

Solana amounts have two representations in this API:

- **Human units** (`f64`): what a user types, such as `1.5` SOL or `10.0`
  USDC.
- **Raw units** (`u64`): the integer amount on-chain, such as lamports for SOL
  or base units for an SPL token.

The method names are easy to confuse. In `bonanca`:

| Method | Converts | Direction |
| --- | --- | --- |
| `SolWallet::format_native(f64) -> u64` | SOL to lamports | human -> raw |
| `SolWallet::parse_native(u64) -> f64` | lamports to SOL | raw -> human |
| `SolWallet::format_token(f64, mint) -> u64` (async) | token amount to raw units | human -> raw |
| `SolWallet::parse_token(u64, mint) -> f64` (async) | raw units to token amount | raw -> human |

So in this crate `format_*` converts **human to raw**, and `parse_*` converts
**raw to human** — the opposite of what the names suggest.

`format_native` and `parse_native` are synchronous and always use 9 decimals
(lamports). `format_token` and `parse_token` are `async` because they read the
decimals from the wallet's token account for that mint. They require the
wallet to already have a token account for the mint and return
`SolErrors::TokenAccountNotFound` otherwise. Conversions truncate fractional
raw units when converting to `u64`.

## View-only versus signing wallets

| Capability | View-only wallet | Loaded wallet |
| --- | --- | --- |
| Read SOL and token balances | Yes | Yes |
| Derive an ATA address with `get_ata` | Yes | Yes |
| Read token decimals through `format_token` / `parse_token` | Yes, if the ATA exists | Yes, if the ATA exists |
| `create_token_account` / `close_token_account` | No, returns `SolErrors::MissingSigner` | Yes |
| SOL/token transfers, burn, `close` | No, returns `SolErrors::MissingSigner` | Yes |
| `sign_and_send` and Jupiter/Raydium transactions | No, returns `SolErrors::MissingSigner` | Yes |

See [Solana Wallet](./wallet.md) for constructors, fields, and the full method
reference.

## Errors

All Solana operations return `Result<T, SolErrors>`. `SolErrors` is
`#[non_exhaustive]`, so external matches should include a wildcard arm.

| Variant | Meaning |
| --- | --- |
| `GeneralError(String)` | Miscellaneous error; also used by Raydium clients when an account cannot be deserialized. |
| `Api(ApiErrors)` | An upstream HTTP API request failed (for example Jupiter). |
| `ClientError(solana_client::client_error::ClientError)` | Solana RPC or client error. |
| `SignerError(solana_sdk::signer::SignerError)` | Signing error when building a transaction. |
| `KeyVault(KeyVaultErrors)` | Error loading, decrypting, or deriving from a `KeyVault`. |
| `MissingPublicKey(String)` | No public key was recorded in a `KeyVault` for the path. |
| `InvalidPublicKey(ParsePubkeyError)` | A base58 public key or mint address is malformed. |
| `InvalidPrivateKey` | Private key bytes could not be parsed into a signing key. |
| `MissingSigner` | A signing operation was attempted on a view-only wallet. |
| `InvalidRpcUrl(String)` | RPC endpoint URL could not be parsed. |
| `ParseFloat(ParseFloatError)` | Numeric string parsing into `f64` failed. |
| `ParseInt(ParseIntError)` | Integer string parsing failed. |
| `TokenAccountNotFound(String)` | The expected token account (or a malformed token/mint string) was not found. |
| `MissingTransactionMeta` | The confirmed transaction had no metadata when building a receipt. |

Not every variant is currently produced by every operation. In particular,
token and recipient lookups that use the internal string-to-pubkey helper
report a malformed address as `TokenAccountNotFound`, while methods that call
`Pubkey::from_str` directly return `InvalidPublicKey`.

## Operational notes

- Transactions are sent with `send_and_confirm_transaction`, which waits for
  confirmation. The wrappers do not expose compute-budget or priority-fee
  configuration.
- SPL token operations use the wallet's associated token account (ATA) for a
  mint. Create it with `SolWallet::create_token_account` before transferring
  or formatting token amounts.
- Token transfers and burns look up token accounts by owner and mint. The
  recipient of `transfer_token` must already have a token account for that
  mint.
- `SolWallet::close` sweeps SOL to an address but keeps `0.000005` SOL back
  for the fee.
- Some Jupiter transaction methods call `.unwrap()` internally on signing or
  transaction decoding; see [Jupiter](./defi/jupiter.md#notes-and-pitfalls)
  before relying on them in production.
- `KeyVault` derivation for Solana uses the path
  `m/44'/501'/{child}'/0'`. See
  [Solana Wallet](./wallet.md#keyvault-constructors).

## DeFi integrations

Start with the [Solana DeFi overview](./defi/index.md) for a comparison of the
three exported protocol clients and the common patterns they share.
