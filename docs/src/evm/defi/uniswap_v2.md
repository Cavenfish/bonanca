# Uniswap V2

`UniswapV2` wraps a Uniswap V2 factory and router (`Router02`) contract pair on
one chain. It supports pair lookups, swap quotes, and exact-input /
exact-output token swaps.

```rust,ignore
use bonanca::evm::defi::uniswap_v2::UniswapV2;
```

## Constructor

```rust,ignore
UniswapV2::new(
    factory: &str,
    router: &str,
    wallet: &'a EvmWallet,
) -> Result<UniswapV2<'a>, EvmErrors>
```

- `factory`: Uniswap V2 factory address.
- `router`: Uniswap V2 Router02 address.
- `wallet`: borrowed for the lifetime of the client; its provider is used for
  all calls and transactions.
- Returns `EvmErrors::InvalidAddress` if either address is malformed.

Ethereum mainnet example:

```text
Factory: 0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f
Router:  0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D
```

Addresses vary by chain. Verify the deployment you are targeting.

## Methods

All methods are `async` and return `Result<_, EvmErrors>`. Amounts are **raw
token units** (`U256`). Use `EvmWallet::parse_token` and
`EvmWallet::format_token` to convert.

### Factory and quote methods

| Method | Returns | Description |
| --- | --- | --- |
| `get_pair(&self, token_a: Address, token_b: Address)` | `Address` | Pair address for the two tokens; zero address if no pair exists. |
| `all_pairs(&self, index: U256)` | `Address` | The `index`-th pair created by the factory. |
| `all_pairs_length(&self)` | `U256` | Total number of pairs. |
| `get_amounts_out(&self, amount_in: U256, path: &[Address])` | `Vec<U256>` | Output amounts along `path` for exact input; last entry is the final output. |
| `get_amounts_in(&self, amount_out: U256, path: &[Address])` | `Vec<U256>` | Input amounts along `path` needed for exact output; first entry is the required input. |

### Transaction methods

These require a loaded wallet and return `TransactionReceipt`.

| Method | Description |
| --- | --- |
| `create_pair(&self, token_a: Address, token_b: Address)` | Creates a new pair. |
| `swap_exact_tokens_for_tokens(&self, amount_in: U256, amount_out_min: U256, path: &[Address], deadline: U256)` | Swaps exact `amount_in` of `path[0]` for at least `amount_out_min` of `path.last()`. Output goes to the wallet. |
| `swap_tokens_for_exact_tokens(&self, amount_out: U256, amount_in_max: U256, path: &[Address], deadline: U256)` | Swaps at most `amount_in_max` of `path[0]` for exact `amount_out` of `path.last()`. Output goes to the wallet. |

## Example: quote and swap exact input

```rust,ignore
use alloy_primitives::{Address, U256};
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::uniswap_v2::UniswapV2;

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;

let factory = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";
let router = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";
let uniswap = UniswapV2::new(factory, router, &wallet)?;

let weth: Address = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".parse()?;
let usdc: Address = "0xA0b86991c6218b36c1d19D445a3459C338EDeF78".parse()?;
let path = [weth, usdc];

let pair = uniswap.get_pair(weth, usdc).await?;
println!("pair={pair}");

let amount_in = wallet.parse_token(1.0, &weth.to_string()).await?;
let amounts = uniswap.get_amounts_out(amount_in, &path).await?;
let expected_out = *amounts.last().unwrap();

// Require at least 99% of the quoted output.
let amount_out_min = expected_out * U256::from(99) / U256::from(100);
let deadline = U256::from(1_900_000_000u64); // replace with a real Unix timestamp

// The router pulls path[0] from the wallet, so approve it first.
wallet.approve_token_spending(&weth.to_string(), router, 1.0).await?;

let receipt = uniswap
    .swap_exact_tokens_for_tokens(amount_in, amount_out_min, &path, deadline)
    .await?;
println!("swap tx: {:?}", receipt.transaction_hash);
```

## Notes and pitfalls

- Requires ERC-20 approval of `path[0]` to the router before swapping.
- Set `deadline` to a real Unix timestamp; transactions revert after it.
- Protect swaps with a non-zero `amount_out_min` / `amount_in_max` slippage
  bound. `U256::ZERO` disables slippage protection.
- `create_pair` is a permissionless factory call and does not need token
  approval.
- `get_pair` returns `Address::ZERO` when no pair exists; do not call swap
  methods on that route.
