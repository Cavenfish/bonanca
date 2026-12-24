# Jupiter

`Jupiter` wraps the Jupiter Swap, Price, Trigger (limit orders), and Lend
APIs at `https://api.jup.ag`. It provides price lookups, swaps, limit orders,
lending-market discovery, and deposit/withdraw operations.

```rust,ignore
use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::SolWallet;
```

## Constructor

```rust,ignore
Jupiter::new(api_key: String) -> Jupiter
```

- `api_key`: Jupiter API key, sent in the `x-api-key` header on every request.
- The constructor is infallible; API and network errors surface from the
  async methods.

```rust,ignore
let jupiter = Jupiter::new("your_jupiter_api_key".to_string());
```

## Methods

All methods are `async` and return `Result<_, SolErrors>`, except that
several transaction methods panic internally on unexpected decode/sign errors
(see [Notes and pitfalls](#notes-and-pitfalls)).

| Method | Returns | Description |
| --- | --- | --- |
| `get_token_price(&self, token: &str, amount: f64)` | `f64` | Fetches the USD price for `token` mint and multiplies by `amount`. |
| `get_swap_quote(&self, wallet: &SolWallet, sell: &str, buy: &str, amount: f64)` | `JupiterSwapQuote` | Requests a swap quote for `amount` human units of `sell` into `buy`. |
| `swap(&self, wallet: &SolWallet, quote: JupiterSwapQuote)` | `SolTxnReceipt` | Builds the swap transaction for `quote`, signs it with `wallet`, sends it, and returns the confirmed receipt. Consumes the quote. |
| `quick_swap(&self, wallet: &SolWallet, sell: &str, buy: &str, amount: f64)` | `SolTxnReceipt` | Fetches a quote and immediately executes the swap. |
| `limit_order(&self, wallet: &SolWallet, sell: &str, buy: &str, sell_amount: f64, buy_amount: f64, lifetime: Duration)` | `SolTxnReceipt` | Creates a Trigger limit order offering `sell_amount` of `sell` for at least `buy_amount` of `buy`, valid for `lifetime`. |
| `limit_order_by_price(&self, wallet: &SolWallet, sell: &str, buy: &str, amount: f64, price: f64, lifetime: Duration)` | `SolTxnReceipt` | Creates a limit order for `amount` of `sell` at `price` (`buy` per `sell`), valid for `lifetime`. |
| `get_lendable_tokens(&self)` | `Vec<JupiterLendMarket>` | Lists tokens/markets available in Jupiter Lend (Earn). |
| `deposit(&self, wallet: &SolWallet, token: &str, amount: f64)` | `SolTxnReceipt` | Deposits `amount` human units of `token` into Jupiter Lend. |
| `withdraw(&self, wallet: &SolWallet, token: &str, amount: f64)` | `SolTxnReceipt` | Withdraws `amount` human units of `token` from Jupiter Lend. |

### Amount handling

- `get_swap_quote`, `quick_swap`, `limit_order`, `limit_order_by_price`,
  `deposit`, and `withdraw` take **human units** (`f64`) and convert them to
  raw token units with `SolWallet::format_token`.
- `limit_order` converts both `sell_amount` and `buy_amount`; therefore the
  wallet must have a token account for **both** mints. `limit_order_by_price`
  computes the buy amount as `amount / price` in human units and also converts
  it with `format_token`, so the wallet needs a token account for the buy mint
  too.
- `get_token_price`'s `amount` is a plain multiplier in human units; the API
  returns USD price per whole token.

### Returned types

The API response types come from `bonanca-api-lib` and are not re-exported by
`bonanca::solana`. Use inference for fields, or add `bonanca-api-lib` as a
direct dependency and import them from `bonanca_api_lib::defi::jupiter`.

`JupiterSwapQuote` fields (amounts are strings in raw token units):

| Field | Type | Meaning |
| --- | --- | --- |
| `input_mint` | `String` | Input token mint. |
| `in_amount` | `String` | Exact input amount in input raw units. |
| `output_mint` | `String` | Output token mint. |
| `out_amount` | `String` | Expected output amount in output raw units. |
| `other_amount_threshold` | `String` | Minimum acceptable output after slippage. |
| `swap_mode` | `String` | Swap mode, for example `"ExactIn"` or `"ExactOut"`. |
| `slippage_bps` | `u32` | Slippage tolerance in basis points. |
| `platform_fee` | `Option<String>` | Platform fee details, if any. |
| `price_impact_pct` | `String` | Price impact as a stringified percentage. |
| `route_plan` | `Vec<RoutePlan>` | Route hops with swap info, percent, and bps. |
| `context_slot` | `u64` | Solana slot at which the quote was generated. |
| `time_taken` | `f64` | Quote generation time in seconds. |
| `swap_usd_value` | `String` | USD value of the swap. |
| `simpler_route_used` | `bool` | Whether a simpler route was used. |
| `use_incurred_slippage_for_quoting` | `Option<String>` | Incurred-slippage setting, if present. |
| `other_route_plans` | `Option<String>` | Other candidate routes, if present. |
| `loaded_longtail_token` | `bool` | Whether a long-tail token was loaded. |
| `instruction_version` | `Option<String>` | Instruction version, if present. |

`JupiterLendMarket` fields include `id`, `address`, `name`, `symbol`,
`decimals`, `asset_address`, `asset` (with token metadata and price),
`total_assets`, `total_supply`, `convert_to_shares`, `convert_to_assets`,
`rewards_rate`, `supply_rate`, `total_rate`, `rebalance_difference`,
`liquidity_supply_data`, and `rewards`. Numeric fields that describe raw
amounts or rates are string-encoded in the API response.

`SolTxnReceipt` is described on the
[Solana Wallet](../wallet.md#soltxnreceipt) page.

## Examples

### Quote and execute a swap

```rust,ignore
use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let jupiter = Jupiter::new("your_jupiter_api_key".to_string());

let sol_mint = "So11111111111111111111111111111111111111112";
let usdc_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

// The wallet needs a WSOL token account for `format_token`.
let quote = jupiter.get_swap_quote(&wallet, sol_mint, usdc_mint, 0.05).await?;
println!(
    "in={} out={} min_out={} impact={}%",
    quote.in_amount,
    quote.out_amount,
    quote.other_amount_threshold,
    quote.price_impact_pct
);

let receipt = jupiter.swap(&wallet, quote).await?;
println!("swap signature: {}", receipt.hash);
```

### Quick swap

```rust,ignore
use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let jupiter = Jupiter::new("your_jupiter_api_key".to_string());

let sell = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
let buy = "So11111111111111111111111111111111111111112";

let receipt = jupiter.quick_swap(&wallet, sell, buy, 10.0).await?;
println!("signature: {}", receipt.hash);
```

### Limit orders

```rust,ignore
use std::time::Duration;

use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let jupiter = Jupiter::new("your_jupiter_api_key".to_string());

let sol_mint = "So11111111111111111111111111111111111111112";
let usdc_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";

// Sell 0.05 SOL for at least 10 USDC, valid for one hour.
let receipt = jupiter
    .limit_order(&wallet, sol_mint, usdc_mint, 0.05, 10.0, Duration::from_secs(3600))
    .await?;
println!("limit order tx: {}", receipt.hash);

// Sell 0.05 SOL at 200 USD per SOL, valid for one hour.
let receipt_by_price = jupiter
    .limit_order_by_price(&wallet, sol_mint, usdc_mint, 0.05, 200.0, Duration::from_secs(3600))
    .await?;
println!("price limit order tx: {}", receipt_by_price.hash);
```

### Jupiter Lend

```rust,ignore
use bonanca::solana::defi::jupiter::Jupiter;
use bonanca::solana::SolWallet;

let wallet = SolWallet::load(
    [/* 32 secret key bytes */],
    "https://api.mainnet-beta.solana.com",
)?;
let jupiter = Jupiter::new("your_jupiter_api_key".to_string());

let markets = jupiter.get_lendable_tokens().await?;
for market in &markets {
    println!(
        "{} ({}): supply_rate={} total_assets={}",
        market.name, market.symbol, market.supply_rate, market.total_assets
    );
}

let usdc_mint = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
let receipt = jupiter.deposit(&wallet, usdc_mint, 100.0).await?;
println!("deposit signature: {}", receipt.hash);

let receipt = jupiter.withdraw(&wallet, usdc_mint, 50.0).await?;
println!("withdraw signature: {}", receipt.hash);
```

## Notes and pitfalls

- **Internal panics.** The transaction helpers (`swap`, `quick_swap`,
  `limit_order`, `limit_order_by_price`, `deposit`, `withdraw`) decode the
  base64 transaction with `.expect(...)` and bincode with `.unwrap()`, and
  then call `wallet.sign_and_send(txn).await.unwrap()`. A malformed API
  response, missing signer, or RPC send failure will panic rather than return
  `Err`. Ensure the wallet is loaded and validate/test your integration
  accordingly.
- **Price lookup panic.** `get_token_price` indexes the price map with
  `.unwrap()`, so an unknown/missing token response panics. Check mint
  addresses and API availability.
- **Token accounts required for conversions.** High-level amounts are converted
  with `SolWallet::format_token`, which reads decimals from the wallet's token
  account. Create the ATA first. Limit orders call `format_token` for both sell
  and buy amounts, so the wallet needs a token account for both mints.
- **Quotes expire.** Jupiter quotes are short-lived and `swap` consumes the
  quote. Fetch a fresh quote shortly before sending.
- **No client-side slippage parameter.** The wrapper exposes no slippage
  parameter; it uses the quote returned by the Jupiter API. Inspect
  `other_amount_threshold` and `price_impact_pct` before executing.
- **Limit order expiry.** `expired_at` is computed from
  `wallet.get_timestamp()` (current slot block time) plus
  `lifetime.as_secs()`. If the RPC cannot report the slot time, order creation
  fails.
- **Signing mode.** Every transaction method requires a loaded wallet. Use a
  view-only wallet only for `get_token_price` and `get_lendable_tokens`.
- **API key and rate limits.** The API key is required on every request; the
  client targets `https://api.jup.ag` and needs outbound network access.
- **Amount conventions.** High-level methods use human `f64` units; quote and
  market fields are strings in raw smallest units. Do not mix them.
