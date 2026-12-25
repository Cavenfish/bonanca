# 0x

`ZeroX` wraps the 0x Swap API v2. It fetches firm swap quotes, checks for
allowance/balance issues, and submits the quoted transaction through an
`EvmWallet`.

```rust,ignore
use bonanca::evm::defi::zerox::ZeroX;
```

## Constructor

```rust,ignore
ZeroX::new(api_key: String, chain_id: u16) -> ZeroX
```

- `api_key`: 0x API key, sent in the `0x-api-key` header.
- `chain_id`: target EVM chain ID. Common values: `1` Ethereum, `137`
  Polygon, `42161` Arbitrum, `10` Optimism, `8453` Base, `56` BNB Chain,
  `43114` Avalanche, `59144` Linea. The type is `u16`, so chain IDs above
  `65535` cannot be represented.
- The constructor is infallible; API errors surface from the async methods.

## Methods

All methods are `async` and return `Result<_, EvmErrors>`.

| Method | Returns | Description |
| --- | --- | --- |
| `check_swap(&self, wallet: &EvmWallet, sell: &str, buy: &str, amount: f64)` | `Issues` | Requests a quote and returns only its detected issues. |
| `get_swap_quote(&self, wallet: &EvmWallet, sell: &str, buy: &str, amount: f64)` | `ZeroXSwapQuote` | Fetches a firm quote including a ready-to-submit transaction. |
| `swap(&self, wallet: &EvmWallet, quote: ZeroXSwapQuote)` | `TransactionReceipt` | Signs and sends the transaction embedded in `quote`. |
| `quick_swap(&self, wallet: &EvmWallet, sell: &str, buy: &str, amount: f64)` | `TransactionReceipt` | Fetches a quote and submits it in one call. |

`amount` is in human-readable units of `sell`; it is converted to raw token
units with `wallet.parse_token` before querying 0x. `sell` and `buy` are token
contract addresses.

### Quote and issue fields

The returned `ZeroXSwapQuote` (from `bonanca-api-lib`) includes:

- `buy_amount` / `min_buy_amount`: expected and minimum output in raw units.
- `sell_amount`: input amount in raw units.
- `allowance_target`: address that needs allowance to spend `sell_token`.
- `liquidity_available`: whether sufficient liquidity exists.
- `issues`: `allowance: Option<Allowance>`, `balance: Option<Balance>`,
  `simulation_incomplete`, and `invalid_sources_passed`.
- `transaction`: `to`, `data`, `gas`, `gas_price`, and `value`.
- `fees`, `route`, `token_metadata`, `total_network_fee`, and `zid`.

## Example: check issues, approve, then swap

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::zerox::ZeroX;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://polygon-rpc.example.com",
)?;

let zerox = ZeroX::new("your_0x_api_key".to_string(), 137);
let weth = "0x7ceB23fD6bC0adD59E27f9EA9d0231e0f01cc726";
let usdc = "0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359";

let issues = zerox.check_swap(&wallet, weth, usdc, 0.1).await?;
if let Some(allowance) = &issues.allowance {
    println!("approve {} for spender {}", allowance.actual, allowance.spender);
    wallet
        .approve_token_spending(weth, &allowance.spender, 0.1)
        .await?;
}
if let Some(balance) = &issues.balance {
    println!("balance {} < expected {}", balance.actual, balance.expected);
    return Err("insufficient balance".into());
}

let quote = zerox.get_swap_quote(&wallet, weth, usdc, 0.1).await?;
println!("min buy: {}", quote.min_buy_amount);

let receipt = zerox.swap(&wallet, quote).await?;
println!("swap tx: {:?}", receipt.transaction_hash);
```

## Notes and pitfalls

- `swap` and `quick_swap` **panic** if the quote has an allowance or balance
  issue, and `swap`/`quick_swap` unwrap the send result. Check
  `check_swap`/`get_swap_quote` first and approve the `allowance_target`
  before calling them.
- These methods consume the quote (a fresh quote is needed after approval
  and before submitting, because 0x quotes are short-lived).
- `swap` and `quick_swap` call `EvmWallet::sign_and_send` and then `.unwrap()`
  the result, so they require a loaded wallet; a view-only wallet (or any
  signing/send failure) **panics** rather than returning
  `EvmErrors::MissingSigner` or another error.
- 0x quotes include gas estimates but validity is short; request and submit
  promptly.
- Requires a 0x API key and network access to `https://api.0x.org`.
