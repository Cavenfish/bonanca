# CoinMarketCap

`CoinMarketCap` is an async client for the CoinMarketCap Pro price-conversion
API. It converts an amount of a token identified by ticker symbol into USD.

```rust,ignore
use bonanca::oracle::CoinMarketCap;
```

Base URL and authentication:

- Base URL: `https://pro-api.coinmarketcap.com`
- API key header: `X-CMC_PRO_API_KEY`
- `api_key` is a CoinMarketCap **Pro** API key.

## Constructor

```rust,ignore
CoinMarketCap::new(api_key: String) -> CoinMarketCap
```

The constructor is infallible. API, decoding, and missing-data errors surface
from the async method.

```rust,ignore
let cmc = CoinMarketCap::new("your_coinmarketcap_api_key".to_string());
```

## Methods

| Method | Returns | Description |
| --- | --- | --- |
| `get_token_price(&self, symbol: &str, amount: f64)` (async) | `Result<f64, OracleErrors>` | Converts `amount` units of ticker `symbol` to USD using CoinMarketCap's v2 price-conversion endpoint. |

### Amount handling

The wrapper sends:

```text
GET /v2/tools/price-conversion?symbol={symbol}&amount={amount}&convert=USD
```

CoinMarketCap performs the conversion, so the returned `f64` is already the USD
value for `amount` units of `symbol`. Do not multiply by `amount` a second
time. For a unit price, pass `amount = 1.0`.

### Returned error behavior

- HTTP request or JSON decoding failures are returned as
  `OracleErrors::ApiRequest`.
- If the response contains no data entries, the method returns
  `OracleErrors::MissingData("no quote data for symbol {symbol}")`.
- If the first entry has no USD price (`quote.usd.price` is `None`), the method
  returns `OracleErrors::MissingData("no USD price for symbol {symbol}")`.
- The wrapper returns the **first** entry in `data`; symbols that map to
  multiple assets are not disambiguated.

## Examples

### Get the USD value of a token amount

```rust,ignore
use bonanca::oracle::CoinMarketCap;

let cmc = CoinMarketCap::new("your_coinmarketcap_api_key".to_string());

// Unit price.
let btc_unit = cmc.get_token_price("BTC", 1.0).await?;

// Converted value for 0.25 BTC.
let btc_value = cmc.get_token_price("BTC", 0.25).await?;

println!("1 BTC = ${btc_unit}");
println!("0.25 BTC = ${btc_value}");
```

### Handle missing data

```rust,ignore
use bonanca::oracle::CoinMarketCap;
use bonanca_oracle::OracleErrors;

let cmc = CoinMarketCap::new("your_coinmarketcap_api_key".to_string());

match cmc.get_token_price("BTC", 1.0).await {
    Ok(value) => println!("value = ${value}"),
    Err(OracleErrors::MissingData(msg)) => eprintln!("missing quote: {msg}"),
    Err(OracleErrors::ApiRequest { source }) => eprintln!("request failed: {source}"),
    Err(other) => eprintln!("oracle error: {other}"),
}
```

## Notes and pitfalls

- `symbol` is a ticker symbol such as `"BTC"` or `"ETH"`, not a CoinGecko ID
  or contract address.
- The API key is required on every request; a Pro API key may incur credits
  per request.
- The wrapper does not inspect CoinMarketCap's `status.error_code` field. An
  API error payload that still decodes as a `CmcPriceQuote` (with empty `data`
  or a missing `price`) reports `OracleErrors::MissingData`; payloads that do
  not match the expected response shape fail deserialization and report
  `OracleErrors::ApiRequest`.
- Network access to `https://pro-api.coinmarketcap.com` is required.
- No caching, retries, or timeout configuration is exposed.
