# Oracle

The optional `oracle` feature enables clients for cryptocurrency price feeds
and DEX trading pair data. It wraps the price-feed APIs from
`bonanca-api-lib` behind small per-provider clients.

## Enable the feature

```toml
[dependencies]
bonanca = { version = "0.1.0", features = ["oracle"] }
```

Or from the command line:

```bash
cargo add bonanca --features oracle
```

## Imports and module map

With the `oracle` feature enabled, the public API is exposed under
`bonanca::oracle`:

| Path | Contents |
| --- | --- |
| `bonanca::oracle::CoinGecko` | CoinGecko price and OHLC client. |
| `bonanca::oracle::CoinGeckoDays` | Time-window enum for CoinGecko OHLC queries. |
| `bonanca::oracle::CoinMarketCap` | CoinMarketCap Pro price-conversion client. |
| `bonanca::oracle::DefiLlama` | DefiLlama current-price client. |
| `bonanca::oracle::DexScreener` | DexScreener pair lookup and search client. |

For example:

```rust,ignore
use bonanca::oracle::{CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener};
```

The `bonanca::oracle` facade re-exports the five items above. It does **not**
re-export `OracleErrors`. Return types such as `TokenOhlcData` and
`DexScreenerPairData` also live in `bonanca-api-lib` and are not re-exported.
Use type inference for returned values, or add `bonanca-oracle` /
`bonanca-api-lib` as direct dependencies if you need to name those types.

## Clients at a glance

| Provider | Module path | Constructor | API key | Base URL |
| --- | --- | --- | --- | --- |
| CoinGecko | `bonanca::oracle::CoinGecko` | `CoinGecko::new(api_key)` | Yes (demo key) | `https://api.coingecko.com/api/v3` |
| CoinMarketCap | `bonanca::oracle::CoinMarketCap` | `CoinMarketCap::new(api_key)` | Yes (Pro key) | `https://pro-api.coinmarketcap.com` |
| DefiLlama | `bonanca::oracle::DefiLlama` | `DefiLlama::new()` | No | `https://coins.llama.fi` |
| DexScreener | `bonanca::oracle::DexScreener` | `DexScreener::new()` | No | `https://api.dexscreener.com` |

Constructors are infallible. Network requests and response decoding happen in
the async methods. None of the clients take a wallet or send transactions.

## Quick start

```rust,ignore
use bonanca::oracle::{CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener};

// Unit price of 1 BTC in USD (CoinGecko id).
let gecko = CoinGecko::new("your_coingecko_demo_api_key".to_string());
let btc_price = gecko.get_token_price("bitcoin", 1.0).await?;
println!("1 BTC = ${btc_price}");

// Value of 2 ETH in USD (CoinGecko id, amount multiplier).
let eth_value = gecko.get_token_price("ethereum", 2.0).await?;
println!("2 ETH = ${eth_value}");

// CoinGecko daily candles.
let candles = gecko
    .get_ohlc_by_id("usd", "bitcoin", CoinGeckoDays::Day, "2")
    .await?;
for candle in &candles {
    println!("O={} H={} L={} C={}", candle.open, candle.high, candle.low, candle.close);
}

// CoinMarketCap conversion by ticker symbol.
let cmc = CoinMarketCap::new("your_coinmarketcap_api_key".to_string());
let btc_value = cmc.get_token_price("BTC", 1.0).await?;
println!("1 BTC = ${btc_value}");

// DefiLlama price by chain and token address.
let llama = DefiLlama::new();
let price = llama
    .get_token_price("0x0000000000000000000000000000000000000000", 1.0, "ethereum")
    .await?;
println!("price = ${price}");

// DexScreener pair data by chain and pair address.
let dex = DexScreener::new();
let pair = dex
    .get_pair_data("ethereum", "0x0000000000000000000000000000000000000000")
    .await?;
println!("{} {} / {}", pair.dex_id, pair.base_token.symbol, pair.quote_token.symbol);
```

## Amount conventions

The price methods all return a USD value, but they handle `amount` differently:

| Provider / method | How `amount` is used |
| --- | --- |
| `CoinGecko::get_token_price(id, amount)` | Fetches the unit USD price (precision `"4"`) and returns `price * amount`. |
| `CoinMarketCap::get_token_price(symbol, amount)` | Sends `amount` to CoinMarketCap's price-conversion endpoint; the returned USD value already includes `amount`. |
| `DefiLlama::get_token_price(token, amount, chain)` | Fetches the unit USD price and returns `price * amount`. |
| `DexScreener` methods | Do not take an amount; pair data contains unit prices, volumes, and liquidity. |

All methods are `async` and return `Result<_, OracleErrors>`.

## Errors

Oracle operations return `Result<T, OracleErrors>`. `OracleErrors` is
`#[non_exhaustive]`, so external matches should include a wildcard arm.

| Variant | Meaning |
| --- | --- |
| `OracleErrors::ApiRequest { source }` | The upstream HTTP request failed or the response could not be decoded. `source` is a boxed `std::error::Error + Send + Sync`. |
| `OracleErrors::MissingData(String)` | The response contained no quote, no USD price, or no matching pair. |

`OracleErrors` is defined in `bonanca-oracle` and is not re-exported by
`bonanca::oracle`. If you need to match on it or name it in a signature, add
`bonanca-oracle` as a direct dependency:

```rust,ignore
use bonanca_oracle::OracleErrors;

match result {
    Ok(value) => println!("{value}"),
    Err(OracleErrors::MissingData(msg)) => eprintln!("no data: {msg}"),
    Err(OracleErrors::ApiRequest { source }) => eprintln!("request failed: {source}"),
    Err(other) => eprintln!("oracle error: {other}"),
}
```

## Operational notes

- All clients perform live HTTP requests and require outbound network access.
- CoinGecko and CoinMarketCap require API keys; DefiLlama and DexScreener do
  not.
- The clients do not expose caching, retries, timeouts, or rate-limit
  handling. Respect each provider's rate limits in your caller.
- CoinGecko's underlying API wrapper uses `.unwrap()` while extracting JSON
  fields. Unknown coin IDs, unsupported currencies, or API error payloads can
  **panic** instead of returning `Err`. See [CoinGecko](./coingecko.md) for
  details.
- Provider identifiers differ: CoinGecko uses coin **IDs** such as `"bitcoin"`,
  CoinMarketCap uses ticker **symbols** such as `"BTC"`, and DefiLlama uses
  chain plus token address (or DefiLlama coin identifier). DexScreener uses
  chain slugs plus pair/token addresses.

## Provider guides

- [CoinGecko](./coingecko.md)
- [CoinMarketCap](./coinmarketcap.md)
- [DefiLlama](./defillama.md)
- [DexScreener](./dexscreener.md)
