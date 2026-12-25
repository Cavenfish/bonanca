# Solana Wallet

`bonanca::solana::SolWallet` is the Solana wallet used by every Solana DeFi
client. A wallet always holds an RPC client and a public key. A **loaded**
wallet also holds a local keypair; a **view-only** wallet does not.

## Fields

```rust,ignore
pub struct SolWallet {
    pub key_pair: Option<Keypair>,
    pub client: RpcClient,
    pub pubkey: Pubkey,
}
```

- `pubkey`: the wallet's Solana public key.
- `client`: the async Solana RPC client (`solana_client::nonblocking::rpc_client::RpcClient`)
  used for every RPC call and transaction.
- `key_pair`: `Some(...)` for a loaded wallet, `None` for a view-only wallet.

## Constructors

### Inherent constructors

```rust,ignore
SolWallet::view(pubkey: &str, rpc: &str) -> Result<SolWallet, SolErrors>
SolWallet::load(pkey: [u8; 32], rpc: &str) -> Result<SolWallet, SolErrors>
```

- `SolWallet::view`: creates a view-only wallet from a base58 public key.
- `SolWallet::load`: creates a signing wallet from 32 bytes of Ed25519 secret
  key material. `pkey` is a 32-byte secret key (seed), not a 64-byte keypair.
  It derives the matching public key and configures `key_pair`.

```rust,ignore
use bonanca::solana::SolWallet;

let watcher = SolWallet::view(
    "11111111111111111111111111111111", // replace with a real public key
    "https://api.mainnet-beta.solana.com",
)?;

let signer = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
```

Prefer a `KeyVault` over raw secret key bytes. Never hardcode private keys.

### KeyVault constructors

`SolWallet` implements the keyvault HD wallet traits:

```rust,ignore
HdWalletView<T, u32, SolErrors>  // view(keyvault, rpc, child)
HdWalletView<T, &str, SolErrors> // view(keyvault, rpc, path)
HdWalletLoad<T, u32, SolErrors>  // load(keyvault, rpc, child, password)
HdWalletLoad<T, &str, SolErrors> // load(keyvault, rpc, path, password)
```

`T` is any `AsRef<Path>`, such as `&str`, `String`, or `&Path`.

The index-based derivations use:

```text
m/44'/501'/{child}'/0'
```

- `child` is placed in the third, hardened path component.
- The path string variant accepts an Ed25519 derivation path, such as
  `"m/44'/501'/0'/0'"`.

Behavior differences:

- **View constructor**: only loads the vault JSON and reads `chain_keys`. It
  does **not** decrypt the seed. If the path is missing from `chain_keys`,
  the call fails with `SolErrors::KeyVault(KeyVaultErrors::MissingPublicKey)`.
- **Load constructor**: loads and decrypts the vault with `password`,
  derives the child keypair, and attaches it as the signer. If `chain_keys`
  does not already contain the path, it adds the derived public key and
  writes the vault file back to disk.

The HD wallet traits and `KeyVault` are re-exported by the `bonanca` facade
under `bonanca::keyvault`, so no extra dependency is needed to call these
constructors:

```rust,ignore
use bonanca::keyvault::HdWalletLoad;
use bonanca::solana::SolWallet;

let wallet: SolWallet = HdWalletLoad::load(
    "vault.json",                        // keyvault file path
    "https://api.mainnet-beta.solana.com",
    0u32,                                // child account
    "vault password",
)?;
```

Useful trait paths:

```rust,ignore
use bonanca::keyvault::{HdWalletLoad, HdWalletView};

let watcher = <SolWallet as HdWalletView<&str, u32, _>>::view(
    "vault.json",
    "https://api.mainnet-beta.solana.com",
    0,
)?;

let signer = <SolWallet as HdWalletLoad<&str, &str, _>>::load(
    "vault.json",
    "https://api.mainnet-beta.solana.com",
    "m/44'/501'/0'/0'",
    "vault password",
)?;
```

`KeyVaultErrors`, `HDkeys`, and the lower-level `bonanca_keyvault` modules
are not re-exported by `bonanca`; add `bonanca-keyvault` as a direct
dependency if you need to name those types or use them directly.

## Reference: wallet methods

All methods are on `SolWallet`. `async` methods must be awaited. Amounts shown
as `f64` are human-readable token units; amounts shown as `u64` are raw
on-chain units (lamports or token base units).

### Address, time, and decimal conversion

| Method | Requires signer | Description |
| --- | --- | --- |
| `get_pubkey(&self) -> Result<String, SolErrors>` | No | Returns the public key as a base58 string. |
| `get_timestamp(&self) -> Result<i64, SolErrors>` (async) | No | Returns the Unix block time of the current slot. |
| `format_native(&self, amount: f64) -> Result<u64, SolErrors>` | No | Converts SOL (`f64`) to lamports (`u64`), truncating fractional lamports. |
| `parse_native(&self, amount: u64) -> Result<f64, SolErrors>` | No | Converts lamports (`u64`) to SOL (`f64`). |
| `format_token(&self, amount: f64, token: &str) -> Result<u64, SolErrors>` (async) | No | Converts a human token amount to raw units using the decimals from this wallet's token account. |
| `parse_token(&self, amount: u64, token: &str) -> Result<f64, SolErrors>` (async) | No | Converts raw token units to a human amount using the decimals from this wallet's token account. |

Remember that `format_*` means **human -> raw** and `parse_*` means
**raw -> human** in this crate. `format_token` and `parse_token` require an
existing token account for `token`; they return `SolErrors::TokenAccountNotFound`
when the wallet has no token account for that mint.

### Token accounts

`token`/`mint` arguments are base58 mint addresses.

| Method | Requires signer | Description |
| --- | --- | --- |
| `get_ata(&self, mint: &str) -> Result<Pubkey, SolErrors>` (async) | No | Derives the associated token account address for the wallet and mint without creating it. Uses the mint account's owner as the token program. |
| `create_token_account(&self, mint: &str) -> Result<Pubkey, SolErrors>` (async) | Yes | Creates the wallet's associated token account for `mint` and returns its address. |
| `close_token_account(&self, mint_str: &str) -> Result<(), SolErrors>` (async) | Yes | Closes the wallet's token account for `mint_str` and refunds its rent to the wallet. The token balance must be zero. |

### Balances and transfers

| Method | Requires signer | Description |
| --- | --- | --- |
| `balance(&self) -> Result<f64, SolErrors>` (async) | No | Native SOL balance in SOL (`f64`). |
| `token_balance(&self, mint: &str) -> Result<f64, SolErrors>` (async) | No | SPL token balance in human units. Returns `TokenAccountNotFound` if the wallet has no token account for `mint`; a missing RPC UI amount falls back to `0.0`. |
| `transfer(&self, to: &str, amount: f64) -> Result<SolTxnReceipt, SolErrors>` (async) | Yes | Transfers `amount` SOL to `to` and returns the confirmed transaction receipt. |
| `transfer_token(&self, mint: &str, amount: f64, to: &str) -> Result<SolTxnReceipt, SolErrors>` (async) | Yes | Transfers `amount` of SPL token `mint` to `to`. `to` must already have a token account for `mint`. |
| `transfer_all_tokens(&self, mint: &str, to: &str) -> Result<(), SolErrors>` (async) | Yes | Transfers the wallet's entire balance of `mint` to `to` (if non-zero), then closes the wallet's token account for `mint`. |
| `close(&self, to: &str) -> Result<(), SolErrors>` (async) | Yes | Sweeps nearly all SOL to `to`, keeping `0.000005` SOL back for the transaction fee. |
| `burn_token(&self, mint: &str, amount: f64) -> Result<SolTxnReceipt, SolErrors>` (async) | Yes | Burns `amount` of SPL token `mint` from the wallet's token account and returns the confirmed receipt. |

### Raw transactions

| Method | Requires signer | Description |
| --- | --- | --- |
| `sign_and_send(&self, txn: VersionedTransaction) -> Result<SolTxnReceipt, SolErrors>` (async) | Yes | Signs an externally built versioned transaction, replaces the first (fee-payer) signature slot, refreshes the recent blockhash, sends it, and returns the confirmed receipt. |

`sign_and_send` signs the serialized message with the wallet's keypair and
updates the recent blockhash. It assumes the wallet is the only signer and
replaces signature slot `0`; transactions that require additional signers or
pre-built signer signatures must be handled by the caller.

## `SolTxnReceipt`

Transacting methods return a `SolTxnReceipt`, defined in
`bonanca_solana::wallet::SolTxnReceipt` (not re-exported by
`bonanca::solana`):

| Field | Type | Meaning |
| --- | --- | --- |
| `hash` | `String` | Base58 transaction signature. |
| `slot` | `u64` | Slot in which the transaction was confirmed. |
| `block_time` | `Option<i64>` | Unix block time of the confirmation slot, if reported. |
| `gas_used` | `f64` | Transaction fee in SOL (computed from the lamport fee). |
| `pre_balances` | `Vec<f64>` | Account balances in SOL before the transaction. |
| `post_balances` | `Vec<f64>` | Account balances in SOL after the transaction. |
| `pre_token_balances` | `Option<Vec<UiTransactionTokenBalance>>` | SPL token balances before the transaction. |
| `post_token_balances` | `Option<Vec<UiTransactionTokenBalance>>` | SPL token balances after the transaction. |
| `loaded_addresses` | `OptionSerializer<UiLoadedAddresses>` | Address lookup table addresses loaded by the transaction. |

`SolTxnReceipt::new(sig: Signature, client: &RpcClient)` (async) fetches the
confirmed transaction and builds a receipt. It returns
`SolErrors::MissingTransactionMeta` if the transaction has no metadata.

## Examples

### Read balances

```rust,ignore
use bonanca::solana::SolWallet;

let wallet = SolWallet::view(
    "11111111111111111111111111111111", // replace with a real public key
    "https://api.mainnet-beta.solana.com",
)?;

let sol = wallet.balance().await?;
let usdc_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
let usdc = wallet.token_balance(usdc_mint).await?;

println!("SOL: {sol}, USDC: {usdc}");
```

### Create a token account, transfer tokens, and close it

```rust,ignore
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;

let usdc_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
let recipient = "11111111111111111111111111111111"; // replace with real address

// Create the wallet's ATA before any token operation that needs it.
let ata = wallet.create_token_account(usdc_mint).await?;
println!("ATA: {ata}");

// Convert 2.5 human USDC units to raw token units (6 decimals).
let raw_amount = wallet.format_token(2.5, usdc_mint).await?;
println!("raw amount: {raw_amount}");

// Transfer 2.5 USDC. The recipient must already have a USDC token account.
let receipt = wallet.transfer_token(usdc_mint, 2.5, recipient).await?;
println!("tx signature: {}", receipt.hash);

// After the balance reaches zero, close the token account to reclaim rent.
wallet.close_token_account(usdc_mint).await?;
```

### Transfer SOL

```rust,ignore
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;

let recipient = "11111111111111111111111111111111"; // replace with real address

let receipt = wallet.transfer(recipient, 0.05).await?;
println!("signature={} slot={} fee_sol={}", receipt.hash, receipt.slot, receipt.gas_used);
```

## Notes and pitfalls

- `format_token` and `parse_token` read decimals from the wallet's token
  account, not from the mint header. If the wallet has not created an ATA for
  the mint yet, these methods fail with `TokenAccountNotFound`.
- `format_native` and `format_token` cast the scaled `f64` to `u64`, which
  truncates fractional base units. Avoid `f64` for very large raw amounts where
  precision matters.
- `transfer_token` and `transfer_all_tokens` require the recipient to already
  have a token account for the mint. Use the recipient's ATA or create their
  token account first.
- `close_token_account` requires a zero token balance; transfer or burn all
  tokens first. `transfer_all_tokens` handles that sequence for one mint.
- `close` hardcodes a `0.000005` SOL fee reserve. Ensure the balance is large
  enough for that reserve plus the actual network fee.
- `get_timestamp` asks the RPC for the current slot and its block time; that
  call fails if the cluster does not report a block time for the slot.
- `token_balance` returns `TokenAccountNotFound` when the wallet has no token
  account for the mint, even though the source doc comment describes a `0.0`
  fallback.
- A `view` wallet returns `SolErrors::MissingSigner` from all signing methods.
- Invalid base58 token/recipient arguments may surface as
  `TokenAccountNotFound` rather than `InvalidPublicKey`, depending on which
  internal parsing helper the method uses.
