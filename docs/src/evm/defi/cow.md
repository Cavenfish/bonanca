# CoW Protocol

`CoW` wraps the CoW Protocol Order Book API. It supports market quotes,
market orders, limit orders, and order queries. Orders are signed with
EIP-712 using the wallet's local signer.

```rust,ignore
use bonanca::evm::defi::cow::CoW;
```

## Constructor

```rust,ignore
CoW::new(chain: &str) -> Result<CoW, EvmErrors>
```

Accepted chain strings are case-sensitive:

```text
"mainnet", "bnb", "xdai", "polygon", "lens", "base",
"arbitrum_one", "avalanche", "linea"
```

- `chain` is used directly in the Order Book base URL
  (`https://api.cow.fi/{chain}`) and to select the EIP-712 chain ID.
- Unsupported strings return `EvmErrors::GeneralError("Unsupported chain ID")`.
- Note the Arbitrum value is `"arbitrum_one"` (underscore).

## Methods

All methods are `async` and return `Result<_, EvmErrors>`.

| Method | Returns | Description |
| --- | --- | --- |
| `get_order_info(&self, uid: &str)` | `CowSwapPlacedOrder` | Fetches a single placed order by UID. |
| `get_user_orders(&self, user: &str, limit: Option<u16>)` | `Vec<CowSwapPlacedOrder>` | Fetches orders for `user`; `None` defaults to limit `10`. |
| `get_market_quote(&self, wallet: &EvmWallet, sell: &str, buy: &str, amount: f64)` | `CowSwapOrder` | Quotes a market sell order for `amount` human units of `sell`. |
| `post_market_order(&self, wallet: &EvmWallet, quote: CowSwapOrder)` | `String` | Signs and submits a quote; returns the order UID. |
| `limit_order(&self, wallet: &EvmWallet, sell: &str, buy: &str, sell_amount: f64, buy_amount: f64, lifetime: Duration)` | `String` | Places a limit order with explicit sell/buy amounts; returns UID. |
| `limit_order_by_price(&self, wallet: &EvmWallet, sell: &str, buy: &str, amount: f64, price: f64, lifetime: Duration)` | `String` | Places a limit order for `amount` of `sell` at `price` (`buy` per `sell`); returns UID. |

### Returned types

The API types come from `bonanca-api-lib`:

- `CowSwapOrder`: quote response with `quote: CowQuote`, `from`,
  `expiration`, `id`, `verified`, and `protocol_fee_bps`.
- `CowSwapPlacedOrder`: placed order record with fields such as `uid`,
  `owner`, `status`, `class`, `executed_buy_amount`,
  `executed_sell_amount`, `sell_token`, `buy_token`, `receiver`,
  `sell_amount`, `buy_amount`, `valid_to`, `kind`, and `signature`.
- `Duration` is `std::time::Duration`; `lifetime` is added to the current Unix
  timestamp to compute `validTo`.

## Example: market order

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::cow::CoW;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://polygon-rpc.example.com",
)?;

let cow = CoW::new("polygon")?;
let weth = "0x7ceB23fD6bC0adD59E27f9EA9d0231e0f01cc726";
let usdc = "0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359";

let quote = cow.get_market_quote(&wallet, weth, usdc, 0.1).await?;
let uid = cow.post_market_order(&wallet, quote).await?;

let info = cow.get_order_info(&uid).await?;
println!("status={} uid={}", info.status, info.uid);

let orders = cow.get_user_orders(&wallet.get_pubkey()?, Some(10)).await?;
println!("found {} orders", orders.len());
```

## Example: limit order

```rust,ignore
use std::time::Duration;

use bonanca::evm::EvmWallet;
use bonanca::evm::defi::cow::CoW;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://polygon-rpc.example.com",
)?;

let cow = CoW::new("polygon")?;
let weth = "0x7ceB23fD6bC0adD59E27f9EA9d0231e0f01cc726";
let usdc = "0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359";

// Sell 0.1 WETH for at least 200 USDC, valid for one hour.
let uid = cow
    .limit_order(&wallet, weth, usdc, 0.1, 200.0, Duration::from_secs(3600))
    .await?;

// Sell 0.1 WETH at a target price of 2000 USDC per WETH.
let uid_by_price = cow
    .limit_order_by_price(&wallet, weth, usdc, 0.1, 2000.0, Duration::from_secs(3600))
    .await?;
```

## Notes and pitfalls

- `post_market_order`, `limit_order`, and `limit_order_by_price` call
  `wallet.sign_hash`, so they require a loaded wallet. A view-only wallet
  returns `EvmErrors::MissingSigner`.
- The quote's `fee_amount` is forced to zero after fetching from the API.
- `limit_order` treats `buy_amount` as the minimum buy amount for
  `partially_fillable = true` orders.
- `limit_order_by_price` converts `amount / price` into buy-token units using
  the buy token's decimals. `price` is interpreted as buy-token units per
  sell-token unit.
- CoW orders are off-chain orders; the wallet signs an EIP-712 digest, and the
  order is submitted to CoW's order book rather than sent as a transaction.
- Existing CoW token allowances may still be required for the CoW settlement
  contract before the order can fill.
