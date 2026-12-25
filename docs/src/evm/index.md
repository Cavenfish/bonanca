# EVM

The optional `evm` feature enables the EVM wallet and DeFi integrations in
`bonanca`. It pulls in Alloy for RPC access, signing, and contract bindings.

## Enable the feature

```toml
[dependencies]
bonanca = { version = "0.1.0", features = ["evm"] }
```

Or from the command line:

```bash
cargo add bonanca --features evm
```

## Imports and module map

With the `evm` feature enabled, the public API is exposed under
`bonanca::evm`:

| Path | Contents |
| --- | --- |
| `bonanca::evm::EvmWallet` | EVM wallet with view-only and signing modes. |
| `bonanca::evm::EvmErrors` | Error type returned by EVM operations. |
| `bonanca::evm::defi` | DeFi protocol clients. |
| `bonanca::evm::defi::aave::AaveV3` | Aave V3 Pool client. |
| `bonanca::evm::defi::cow::CoW` | CoW Protocol order client. |
| `bonanca::evm::defi::morpho::MorphoVaultV1` | Morpho Vault V1 client. |
| `bonanca::evm::defi::uniswap_v2::UniswapV2` | Uniswap V2 factory and router client. |
| `bonanca::evm::defi::uniswap_v3::UniswapV3` | Uniswap V3 router and position manager client. |
| `bonanca::evm::defi::zerox::ZeroX` | 0x swap API client. |

For example:

```rust,ignore
use bonanca::evm::defi::aave::AaveV3;
use bonanca::evm::{EvmErrors, EvmWallet};
```

The root `bonanca::keyvault` module is always available (independently of
feature flags) and re-exports `KeyVault`, `HdWalletLoad`, and `HdWalletView`.

## Quick start

Create a read-only wallet from an address and RPC URL:

```rust,ignore
use bonanca::evm::EvmWallet;

let wallet = EvmWallet::view(
    "0x0000000000000000000000000000000000000000",
    "https://eth-mainnet.example.com",
)?;

let eth_balance = wallet.balance().await?;
```

Create a signing wallet from a 32-byte private key:

```rust,ignore
use bonanca::evm::EvmWallet;

let wallet = EvmWallet::load([0u8; 32], "https://eth-mainnet.example.com")?;
```

For wallets stored in an encrypted `KeyVault`, see the
[EVM Wallet](./wallet.md) page for the `HdWalletView` and `HdWalletLoad`
constructors.

## Units and decimals

EVM token amounts have two representations in this API:

- **Human units** (`f64`): what a user types, such as `1.5` ETH.
- **Raw units** (`U256`): the integer amount on-chain, such as wei.

The method names are easy to confuse. In `bonanca`:

| Method | Converts | Direction |
| --- | --- | --- |
| `EvmWallet::parse_native(f64) -> U256` | ETH to wei | human -> raw |
| `EvmWallet::format_native(U256) -> f64` | wei to ETH | raw -> human |
| `EvmWallet::parse_token(f64, token) -> U256` | token amount to raw units | human -> raw |
| `EvmWallet::format_token(U256, token) -> f64` | raw units to token amount | raw -> human |

`parse_token` and `format_token` are `async` because they read the token's
decimals from the chain. `parse_native` and `format_native` are synchronous
and always use 18 decimals.

## View-only versus signing wallets

| Capability | View-only wallet | Loaded wallet |
| --- | --- | --- |
| Read balances, allowances, token metadata | Yes | Yes |
| Read-only contract calls | Yes | Yes |
| `sign_hash` / `sign_and_send` | No, returns `EvmErrors::MissingSigner` | Yes |
| Transfers and approvals | No, returns `EvmErrors::MissingSigner` | Yes |
| DeFi transactions | No, provider cannot sign | Yes |

See [EVM Wallet](./wallet.md) for constructors, fields, and the full method
reference.

## Errors

All EVM operations return `Result<T, EvmErrors>`. `EvmErrors` is
`#[non_exhaustive]`, so external matches should include a wildcard arm.

Important variants:

| Variant | Meaning |
| --- | --- |
| `MissingSigner` | A signing operation was attempted on a view-only wallet. |
| `MissingPublicKey(String)` | No public key is recorded in a `KeyVault` for the path. |
| `KeyVault(KeyVaultErrors)` | Error loading, decrypting, or deriving from a `KeyVault`. |
| `InvalidPrivateKey` | Private key bytes could not be parsed into a signer. |
| `InvalidRpcUrl(String)` | RPC URL could not be parsed. |
| `InvalidAddress(AddressError)` | An EVM address string is malformed. |
| `Api(ApiErrors)` | An upstream HTTP/GraphQL API request failed. |
| `Transport(TransportError)` | RPC transport error. |
| `Contract(ContractError)` | Smart contract call or deployment error. |
| `PendingTransaction(PendingTransactionError)` | Waiting for a transaction receipt failed. |
| `Signer(SignerError)` | Signing hash or transaction error. |
| `Units(UnitsError)` | Parsing or formatting evm units failed. |
| `ParseFloat(ParseFloatError)` | Numeric string parsing failed. |
| `ParseInt(ParseIntError)` | Integer parsing failed. |
| `ParseRuint(ParseRuintError)` | Alloy `Uint` parsing failed. |
| `GeneralError(String)` | Miscellaneous error, such as an unsupported CoW chain. |

## Operational notes

- Transactions are sent through the wallet's Alloy provider. Use
  `EvmWallet::load` (or a KeyVault load constructor) whenever a method needs
  to sign.
- ERC-20 operations that pull tokens from the wallet require an approval to
  the relevant spender first. Use `EvmWallet::approve_token_spending`.
- Contract addresses vary by chain. The examples in these pages show
  well-known deployments, but always verify addresses for the chain you use.
- `KeyVault` derivation for EVM uses the path
  `m/44'/60'/{child}'/0/0`. See [EVM Wallet](./wallet.md#keyvault-constructors).

## DeFi integrations

Start with the [DeFi overview](./defi/index.md) for a comparison of the six
protocol clients and the common patterns they share.
