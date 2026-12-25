# EVM Wallet

`bonanca::evm::EvmWallet` is the EVM wallet used by every EVM DeFi client. A
wallet always holds an RPC provider and an address. A **loaded** wallet also
holds a local signer; a **view-only** wallet does not.

## Fields

```rust,ignore
pub struct EvmWallet {
    pub signer: Option<LocalSigner<SigningKey>>,
    pub client: DynProvider,
    pub pubkey: Address,
}
```

- `pubkey`: the wallet's public Ethereum address.
- `client`: the Alloy provider used for RPC calls and sending transactions.
- `signer`: `Some(...)` for a loaded wallet, `None` for a view-only wallet.

## Constructors

### Inherent constructors

```rust,ignore
EvmWallet::view(pubkey: &str, rpc: &str) -> Result<EvmWallet, EvmErrors>
EvmWallet::load(pkey: [u8; 32], rpc: &str) -> Result<EvmWallet, EvmErrors>
```

- `EvmWallet::view`: creates a view-only wallet from a hex address.
- `EvmWallet::load`: creates a signing wallet from raw 32-byte private key
  material. The provider is configured with that signer.

```rust,ignore
use bonanca::evm::EvmWallet;

let watcher = EvmWallet::view(
    "0x0000000000000000000000000000000000000000",
    "https://eth-mainnet.example.com",
)?;

let signer = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;
```

Prefer a `KeyVault` over raw private key bytes. Never hardcode private keys.

### KeyVault constructors

`EvmWallet` implements the keyvault HD wallet traits:

```rust,ignore
HdWalletView<T, u32, EvmErrors>  // view(keyvault, rpc, child)
HdWalletView<T, &str, EvmErrors> // view(keyvault, rpc, path)
HdWalletLoad<T, u32, EvmErrors>  // load(keyvault, rpc, child, password)
HdWalletLoad<T, &str, EvmErrors> // load(keyvault, rpc, path, password)
```

`T` is any `AsRef<Path>`, such as `&str`, `String`, or `&Path`.

The derivations use:

```text
m/44'/60'/{child}'/0/0
```

- `child` is placed in the third, hardened path component.
- The path string variant accepts any secp256k1 path, such as
  `"m/44'/60'/0'/0/0"`.

Behavior differences:

- **View constructor**: only loads the vault JSON and reads `chain_keys`.
  It does **not** decrypt the seed. If the path is missing from
  `chain_keys`, the call fails with
  `EvmErrors::KeyVault(KeyVaultErrors::MissingPublicKey)`.
- **Load constructor**: loads and decrypts the vault with `password`,
  derives the child key, and attaches a signer. If `chain_keys` does not
  already contain the path, it adds `pubkey` and writes the vault file back
  to disk.

The HD wallet traits and `KeyVault` are re-exported by the `bonanca` facade
under `bonanca::keyvault`, so no extra dependency is needed to call these
constructors:

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::keyvault::HdWalletLoad;

let wallet: EvmWallet = HdWalletLoad::load(
    "vault.json",                    // keyvault file path
    "https://eth-mainnet.example.com",
    0u32,                            // child account
    "vault password",
)?;
```

Useful trait paths:

```rust,ignore
use bonanca::keyvault::{HdWalletLoad, HdWalletView};

let watcher = <EvmWallet as HdWalletView<&str, u32, _>>::view(
    "vault.json",
    "https://eth-mainnet.example.com",
    0,
)?;

let signer = <EvmWallet as HdWalletLoad<&str, &str, _>>::load(
    "vault.json",
    "https://eth-mainnet.example.com",
    "m/44'/60'/0'/0/0",
    "vault password",
)?;
```

`KeyVaultErrors`, `HDkeys`, and the lower-level `bonanca_keyvault` modules
are not re-exported by `bonanca`; add `bonanca-keyvault` as a direct
dependency if you need to name those types or use them directly.

## Reference: wallet methods

All methods are on `EvmWallet`. `async` methods must be awaited. Amounts shown
as `f64` are human-readable token units; amounts shown as `U256` are raw
on-chain units.

### Address, signing, and raw transactions

| Method | Requires signer | Description |
| --- | --- | --- |
| `get_pubkey(&self) -> Result<String, EvmErrors>` | No | Returns the address as a string. |
| `parse_native(&self, amount: f64) -> Result<U256, EvmErrors>` | No | Converts ETH (`f64`) to wei (`U256`). |
| `format_native(&self, amount: U256) -> Result<f64, EvmErrors>` | No | Converts wei (`U256`) to ETH (`f64`). |
| `parse_token(&self, amount: f64, token: &str) -> Result<U256, EvmErrors>` (async) | No | Converts human token amount to raw units using on-chain decimals. |
| `format_token(&self, amount: U256, token: &str) -> Result<f64, EvmErrors>` (async) | No | Converts raw token units to human amount using on-chain decimals. |
| `sign_hash(&self, hash: &FixedBytes<32>) -> Result<Signature, EvmErrors>` (async) | Yes | Signs a 32-byte hash with the local signer. |
| `sign_and_send(&self, txn: TransactionRequest) -> Result<TransactionReceipt, EvmErrors>` (async) | Yes | Sends a transaction through the signing provider and waits for its receipt. |

### Balances and transfers

| Method | Requires signer | Description |
| --- | --- | --- |
| `balance(&self) -> Result<f64, EvmErrors>` (async) | No | Native gas token balance in human units (for example ETH). |
| `token_balance(&self, token: &str) -> Result<f64, EvmErrors>` (async) | No | ERC-20 balance in human units using the token's decimals. |
| `transfer(&self, to: &str, amount: f64) -> Result<TransactionReceipt, EvmErrors>` (async) | Yes | Transfers native gas token to `to`. |
| `transfer_token(&self, token: &str, amount: f64, to: &str) -> Result<TransactionReceipt, EvmErrors>` (async) | Yes | Transfers an ERC-20 token to `to`. |
| `transfer_all_tokens(&self, token: &str, to: &str) -> Result<(), EvmErrors>` (async) | Yes | Transfers the full ERC-20 balance; no-op when the balance is zero. |
| `close(&self, to: &str) -> Result<(), EvmErrors>` (async) | Yes | Sweeps the native balance to `to`, keeping back the estimated gas fee plus a 2% buffer. |

### ERC-20 approvals

| Method | Requires signer | Description |
| --- | --- | --- |
| `approve_token_spending(&self, token: &str, spender: &str, amount: f64) -> Result<(), EvmErrors>` (async) | Yes | Approves `spender` for `amount` of `token`, scaling by the token's decimals. Waits for confirmation. |
| `get_token_allowance(&self, token: &str, spender: &str) -> Result<f64, EvmErrors>` (async) | No | Returns the current allowance in human token units. |

## Examples

### Read balances

```rust,ignore
use bonanca::evm::EvmWallet;

let wallet = EvmWallet::view(
    "0x0000000000000000000000000000000000000000",
    "https://eth-mainnet.example.com",
)?;

let eth = wallet.balance().await?;
let usdc = wallet
    .token_balance("0xA0b86991c6218b36c1d19D4454a3459C338EDeF78")
    .await?;

println!("ETH: {eth}, USDC: {usdc}");
```

### Approve, transfer, and swap raw amounts

```rust,ignore
use bonanca::evm::EvmWallet;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;

let usdc = "0xA0b86991c6218b36c1d19D445a3459C338EDeF78";
let recipient = "0x0000000000000000000000000000000000000000";
let router = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

// Convert 2.5 human USDC units to raw token units.
let raw_amount = wallet.parse_token(2.5, usdc).await?;
println!("raw amount: {raw_amount}");

// Approve the router to spend 2.5 USDC.
wallet.approve_token_spending(usdc, router, 2.5).await?;

// Transfer 1.0 USDC to another address.
let receipt = wallet.transfer_token(usdc, 1.0, recipient).await?;
println!("tx hash: {:?}", receipt.transaction_hash);
```

### Sign and send a custom transaction

```rust,ignore
use alloy::rpc::types::TransactionRequest;
use bonanca::evm::EvmWallet;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;

let txn = TransactionRequest::default()
    .with_to("0x0000000000000000000000000000000000000000".parse()?)
    .with_value(wallet.parse_native(0.01)?);

let receipt = wallet.sign_and_send(txn).await?;
```

## Error behavior

- Methods marked "Requires signer" return `EvmErrors::MissingSigner` when
  called on a view-only wallet.
- KeyVault errors are wrapped in `EvmErrors::KeyVault(KeyVaultErrors)`.
- Invalid addresses, RPC URLs, units, and signatures return the corresponding
  `EvmErrors` variant listed in the [EVM index](./index.md#errors).
