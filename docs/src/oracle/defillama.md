# DefiLlama

`DefiLlama` is an async client for the DefiLlama Coins API. It returns the USD
price of a token identified by chain and token address (or DefiLlama coin
identifier).

```rust,ignore
use bonanca::oracle::DefiLlama;
```

Base URL: `https://coins.llama.fi`. No API key is required.

## Constructor

```rust,ignore
DefiLlama::new() -> DefiLlama
```

The constructor is infallible. API and missing-data errors surface from the
async method.

```rust,ignore
let llama = DefiLlama::new();
```

## Methods

| Method | Returns | Description |
| --- | --- | --- |
| `get_token_price(&self, token: &str, amount: f64, chain: &str)` (async) | `Result<f64, OracleErrors>` | Fetches the current USD price for `token` on `chain` and returns `price * amount`. |

The request URL is:

```text
GET /prices/current/{chain}:{token}
```

Note the argument order: **`token` comes before `amount`, and `chain` comes
last**.

- `token` is the token address or DefiLlama coin identifier.
- `chain` is the DefiLlama chain slug (for example `"ethereum"`, `"solana"`,
  `"base"`). Use the chain identifier expected by DefiLlama's `/prices/current`
  endpoint.
- `amount` is a multiplier applied locally to the returned unit price. Pass
  `1.0` for the unit price.
- If the response has no coin entries, the method returns
  `OracleErrors::MissingData("no price for token {token} on {chain}")`.
- The wrapper takes the first value in the response map without checking the
  key, so request one token per call.
- HTTP request and decoding failures are returned as
  `OracleErrors::ApiRequest`.

## Example

```rust,ignore
use bonanca::oracle::DefiLlama;

let llama = DefiLlama::new();

let token = "0x0000000000000000000000000000000000000000"; // replace with token address
let unit_price = llama.get_token_price(token, 1.0, "ethereum").await?;
let value = llama.get_token_price(token, 2.5, "ethereum").await?;

println!("unit price = ${unit_price}");
println!("2.5 tokens = ${value}");
```

## Notes and pitfalls

- Argument order is `(token, amount, chain)`, not `(chain, token, amount)`.
- The method multiplies by `amount` locally. Unlike CoinMarketCap, the API
  request does not include `amount`.
- `chain` and `token` must match the key format expected by DefiLlama; a
  malformed or unsupported chain/token combination usually yields an empty
  `coins` map and therefore `OracleErrors::MissingData`.
- Only the price is returned; metadata such as `decimals`, `symbol`,
  `timestamp`, and `confidence` from the underlying API type is not exposed.
- Network access to `https://coins.llama.fi` is required.
- No caching, retries, or timeout configuration is exposed.
