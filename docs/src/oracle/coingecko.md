# CoinGecko

`CoinGecko` is an async client for the CoinGecko v3 API. It provides unit-price
lookups by CoinGecko coin ID and OHLC candle data.

```rust,ignore
use bonanca::oracle::{CoinGecko, CoinGeckoDays};
```

Base URL and authentication:

- Base URL: `https://api.coingecko.com/api/v3`
- API key header: `x-cg-demo-api-key`
- `api_key` is the CoinGecko **demo** API key.

## Constructor

```rust,ignore
CoinGecko::new(api_key: String) -> CoinGecko
```

The constructor is infallible. API and network errors surface from the async
methods.

```rust,ignore
let gecko = CoinGecko::new("your_coingecko_demo_api_key".to_string());
```

## Methods

Both methods are `async` and return `Result<_, OracleErrors>`.

| Method | Returns | Description |
| --- | --- | --- |
| `get_token_price(&self, id: &str, amount: f64)` | `f64` | Fetches the USD unit price for CoinGecko coin `id` at precision `"4"` and returns `price * amount`. |
| `get_ohlc_by_id(&self, currency: &str, id: &str, days: CoinGeckoDays, precision: &str)` | `Vec<TokenOhlcData>` | Fetches OHLC candles for coin `id` in `currency` over `days` with decimal `precision`. |

- `id` is a CoinGecko coin **ID** (for example `"bitcoin"`, `"ethereum"`, or
  `"solana"`), not a ticker symbol or contract address.
- `get_token_price` always requests `vs_currencies=usd` and precision `"4"`.
- `currency` is a CoinGecko currency code such as `"usd"` or `"eur"`.
- `precision` is passed to CoinGecko as a string (for example `"2"` or `"4"`).
- API errors and response-decoding failures are wrapped in
  `OracleErrors::ApiRequest`.

### `CoinGeckoDays`

| Variant | Days sent to API |
| --- | --- |
| `CoinGeckoDays::Day` | `"1"` |
| `CoinGeckoDays::Week` | `"7"` |
| `CoinGeckoDays::TwoWeeks` | `"14"` |
| `CoinGeckoDays::Month` | `"30"` |
| `CoinGeckoDays::ThreeMonths` | `"90"` |
| `CoinGeckoDays::HalfYear` | `"180"` |
| `CoinGeckoDays::Year` | `"365"` |

### `TokenOhlcData`

`TokenOhlcData` comes from `bonanca-api-lib` and is not re-exported by
`bonanca::oracle`. It has four `f64` fields:

| Field | Meaning |
| --- | --- |
| `open` | Opening price for the candle interval. |
| `high` | Highest price during the interval. |
| `low` | Lowest price during the interval. |
| `close` | Closing price for the interval. |

The wrapper returns only these four OHLC values; the timestamp from each
CoinGecko candle array is not included in `TokenOhlcData`.

## Examples

### Get a token price

```rust,ignore
use bonanca::oracle::CoinGecko;

let gecko = CoinGecko::new("your_coingecko_demo_api_key".to_string());

let btc_unit_price = gecko.get_token_price("bitcoin", 1.0).await?;
let btc_value = gecko.get_token_price("bitcoin", 0.5).await?;

println!("1 BTC = ${btc_unit_price}");
println!("0.5 BTC = ${btc_value}");
```

### Get OHLC candles

```rust,ignore
use bonanca::oracle::{CoinGecko, CoinGeckoDays};

let gecko = CoinGecko::new("your_coingecko_demo_api_key".to_string());

let candles = gecko
    .get_ohlc_by_id("usd", "ethereum", CoinGeckoDays::Week, "2")
    .await?;

for candle in &candles {
    println!(
        "open={} high={} low={} close={}",
        candle.open, candle.high, candle.low, candle.close
    );
}
```

## Notes and pitfalls

- **Panics on unexpected payloads.** The underlying CoinGecko API client
  extracts `resp[id][currency]`, `resp[id]["{currency}_market_cap"]`, and OHLC
  values using `.unwrap()`. An unknown coin `id`, unsupported currency, API
  error payload, or malformed OHLC row will **panic** instead of returning
  `OracleErrors::ApiRequest`. Validate inputs and test error handling for your
  coin IDs/currencies.
- `get_token_price` forces `currency = "usd"` and `precision = "4"`; you cannot
  request another currency or precision through this method.
- `get_ohlc_by_id` drops candle timestamps and returns only `open`/`high`/
  `low`/`close`.
- The client performs no caching or retries and respects no rate limit beyond
  what the API enforces; CoinGecko demo keys have request quotas.
- Network access to `https://api.coingecko.com` is required.
