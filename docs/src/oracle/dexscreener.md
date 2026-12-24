# DexScreener

`DexScreener` is an async client for the DexScreener API. It looks up market
data for a specific pair, searches pairs by query, or lists all pairs for a
token on a chain.

```rust,ignore
use bonanca::oracle::DexScreener;
```

Base URL: `https://api.dexscreener.com`. No API key is required.

## Constructor

```rust,ignore
DexScreener::new() -> DexScreener
```

The constructor is infallible. API and missing-data errors surface from the
async methods.

```rust,ignore
let dex = DexScreener::new();
```

## Methods

All methods are `async` and return `Result<_, OracleErrors>`.

| Method | Returns | Endpoint | Description |
| --- | --- | --- | --- |
| `get_pair_data(&self, chain: &str, pair: &str)` | `DexScreenerPairData` | `/latest/dex/pairs/{chain}/{pair}` | Fetches market data for a liquidity pair. |
| `get_pairs_from_query(&self, query: &str)` | `Vec<DexScreenerPairData>` | `/latest/dex/search?q={query}` | Searches pairs by symbol, name, or address. |
| `get_token_pairs(&self, chain: &str, token: &str)` | `Vec<DexScreenerPairData>` | `/token-pairs/v1/{chain}/{token}` | Lists all liquidity pairs for `token` on `chain`. |

### Arguments and error behavior

- `chain` is a DexScreener chain slug such as `"solana"`, `"ethereum"`, or
  `"base"`.
- `pair` is the on-chain pool/pair address.
- `token` is the on-chain token address.
- `query` is a search string (symbol, token name, or address).
- `get_pair_data` returns `OracleErrors::MissingData("pair not found: {chain}/{pair}")`
  when the response has no `pair`.
- `get_pairs_from_query` returns
  `OracleErrors::MissingData("no pairs found for: {query}")` when the response
  has no `pairs` field (as opposed to an empty `pairs` list).
- `get_token_pairs` returns the `Vec` directly and does not convert an empty
  list into `MissingData`.
- HTTP request and decoding failures are returned as
  `OracleErrors::ApiRequest`.

### `DexScreenerPairData`

`DexScreenerPairData` comes from `bonanca-api-lib` and is not re-exported by
`bonanca::oracle`. Key fields:

| Field | Type | Meaning |
| --- | --- | --- |
| `chain_id` | `String` | Chain identifier. |
| `dex_id` | `String` | DEX identifier (for example `"uniswap"` or `"raydium"`). |
| `url` | `String` | Canonical DexScreener page URL for the pair. |
| `pair_address` | `String` | On-chain pair/pool address. |
| `labels` | `Option<Vec<String>>` | Optional pool labels/fee-tier tags. |
| `base_token`, `quote_token` | `Token` | Token metadata (`address`, `name`, `symbol`). |
| `price_native` | `f64` | Base token price in quote token units. |
| `price_usd` | `f64` | Base token price in USD. |
| `txns` | `Txns` | Buy/sell counts for `m5`, `h1`, `h6`, `h24`. |
| `volume` | `Volume` | USD volume for `m5`, `h1`, `h6`, `h24`. |
| `price_change` | `PriceChange` | Percentage price change for `m5`, `h1`, `h6`, `h24`. |
| `liquidity` | `Option<Liquidity>` | USD/base/quote liquidity, if reported. |
| `fdv` | `f64` | Fully diluted valuation in USD. |
| `market_cap` | `f64` | Market capitalization in USD. |
| `pair_created_at` | `Option<u64>` | Pair creation time in Unix milliseconds. |
| `info` | `Option<Info>` | Optional links/social metadata. |
| `boosts` | `Option<Boosts>` | Optional boost metadata. |

## Examples

### Fetch a pair and print prices

```rust,ignore
use bonanca::oracle::DexScreener;

let dex = DexScreener::new();

let pair = dex
    .get_pair_data(
        "ethereum",
        "0x0000000000000000000000000000000000000000", // replace with pair address
    )
    .await?;

println!(
    "{}: {} / {} price_usd={} liquidity_usd={:?}",
    pair.dex_id,
    pair.base_token.symbol,
    pair.quote_token.symbol,
    pair.price_usd,
    pair.liquidity.as_ref().map(|l| l.usd)
);
```

### Search and list token pairs

```rust,ignore
use bonanca::oracle::DexScreener;

let dex = DexScreener::new();

let matches = dex.get_pairs_from_query("SOL/USDC").await?;
println!("found {} matching pairs", matches.len());

let pairs = dex
    .get_token_pairs(
        "solana",
        "So11111111111111111111111111111111111111112", // WSOL mint
    )
    .await?;

for pair in &pairs {
    println!(
        "{} {}: price_usd={} liquidity={:?}",
        pair.dex_id,
        pair.pair_address,
        pair.price_usd,
        pair.liquidity.as_ref().map(|l| l.usd)
    );
}
```

### Handle missing pair data

```rust,ignore
use bonanca::oracle::DexScreener;
use bonanca_oracle::OracleErrors;

let dex = DexScreener::new();

match dex.get_pair_data("ethereum", "0x0000000000000000000000000000000000000000").await {
    Ok(pair) => println!("price = ${}", pair.price_usd),
    Err(OracleErrors::MissingData(msg)) => eprintln!("pair not found: {msg}"),
    Err(OracleErrors::ApiRequest { source }) => eprintln!("request failed: {source}"),
    Err(other) => eprintln!("oracle error: {other}"),
}
```

## Notes and pitfalls

- `get_pair_data` and `get_pairs_from_query` turn an absent `pair`/`pairs`
  field into `OracleErrors::MissingData`, but `get_token_pairs` returns an
  empty vector when there are no pairs.
- Pair data is market data reported by DexScreener; verify `chain_id`,
  `pair_address`, and token addresses before using it in trading logic.
- Liquidity, `info`, `boosts`, labels, and some time-window fields are
  optional. Handle `None` rather than assuming they exist.
- The client does not take a wallet, send transactions, or require an API key.
- Network access to `https://api.dexscreener.com` is required.
- No caching, retries, or timeout configuration is exposed.
