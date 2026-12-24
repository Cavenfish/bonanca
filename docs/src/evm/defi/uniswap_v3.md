# Uniswap V3

`UniswapV3` wraps a Uniswap V3 SwapRouter and NonfungiblePositionManager on
one chain. It supports exact-input / exact-output single-hop and multi-hop
swaps, plus position NFT management.

```rust,ignore
use bonanca::evm::defi::uniswap_v3::UniswapV3;
```

## Constructor

```rust,ignore
UniswapV3::new(
    router: &str,
    position_manager: &str,
    wallet: &'a EvmWallet,
) -> Result<UniswapV3<'a>, EvmErrors>
```

- `router`: Uniswap V3 SwapRouter address.
- `position_manager`: Uniswap V3 NonfungiblePositionManager address.
- `wallet`: borrowed for the lifetime of the client; its provider is used for
  all calls and transactions.
- Returns `EvmErrors::InvalidAddress` if either address is malformed.

Ethereum mainnet example:

```text
SwapRouter:                0xE592427A0AEce92De3Edee1F18E0157C05861564
NonfungiblePositionManager: 0xC36442b4a4522E871399CD717aBDD847Ab11FE88
```

Addresses vary by chain. Verify the deployment you are targeting.

## Methods

All methods are `async` and return `Result<_, EvmErrors>`. Swap and liquidity
amounts are **raw token units** (`U256`). Use `EvmWallet::parse_token` and
`EvmWallet::format_token` to convert.

### Swaps

| Method | Returns | Description |
| --- | --- | --- |
| `exact_input_single(&self, params: ISwapRouter::ExactInputSingleParams)` | `TransactionReceipt` | Single-hop swap for exact `params.amountIn`, with at least `params.amountOutMinimum`. |
| `exact_input(&self, params: ISwapRouter::ExactInputParams)` | `TransactionReceipt` | Multi-hop swap for exact `params.amountIn` along packed `params.path`. |
| `exact_output_single(&self, params: ISwapRouter::ExactOutputSingleParams)` | `TransactionReceipt` | Single-hop swap for exact `params.amountOut`, spending at most `params.amountInMaximum`. |
| `exact_output(&self, params: ISwapRouter::ExactOutputParams)` | `TransactionReceipt` | Multi-hop swap for exact `params.amountOut` along `params.path`. |

### Positions

| Method | Returns | Description |
| --- | --- | --- |
| `mint(&self, params: INonfungiblePositionManager::MintParams)` | `TransactionReceipt` | Mints a new position NFT. Requires token approvals. |
| `increase_liquidity(&self, params: INonfungiblePositionManager::IncreaseLiquidityParams)` | `TransactionReceipt` | Adds liquidity to an existing position. Requires token approvals. |
| `decrease_liquidity(&self, params: INonfungiblePositionManager::DecreaseLiquidityParams)` | `TransactionReceipt` | Removes liquidity from a position. Collect owed tokens separately with `collect`. |
| `collect(&self, params: INonfungiblePositionManager::CollectParams)` | `TransactionReceipt` | Collects owed tokens to `params.recipient`. |
| `burn(&self, token_id: U256)` | `TransactionReceipt` | Burns an empty position NFT. |
| `positions(&self, token_id: U256)` | `UniswapV3NonfungiblePositionManager::positionsReturn` | Reads position data. |
| `balance_of(&self, owner: Address)` | `U256` | Number of position NFTs held by `owner`. |
| `owner_of(&self, token_id: U256)` | `Address` | Owner of position NFT `token_id`. |

All transaction methods require a loaded wallet. The `ISwapRouter` and
`INonfungiblePositionManager` parameter structs are generated contract
bindings in `bonanca::evm::defi::uniswap_v3` and match the Uniswap V3 ABI
field names (for example `tokenIn`, `tokenOut`, `fee`, `recipient`,
`deadline`, `amountIn`, `amountOutMinimum`, `sqrtPriceLimitX96`).

## Example: exact-input single-hop swap

```rust,ignore
use alloy_primitives::{Address, U256, aliases::{U24, U160}};
use bonanca::evm::EvmWallet;
use bonanca::evm::defi::uniswap_v3::{ISwapRouter, UniswapV3};

let wallet = EvmWallet::load(
    [/* 32 private key bytes */],
    "https://eth-mainnet.example.com",
)?;

let router = "0xE592427A0AEce92De3Edee1F18E0157C05861564";
let position_manager = "0xC36442b4a4522E871399CD717aBDD847Ab11FE88";
let uniswap = UniswapV3::new(router, position_manager, &wallet)?;

let weth: Address = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".parse()?;
let usdc: Address = "0xA0b86991c6218b36c1d19D445a3459C338EDeF78".parse()?;

let amount_in = wallet.parse_token(1.0, &weth.to_string()).await?;
wallet.approve_token_spending(&weth.to_string(), router, 1.0).await?;

let receipt = uniswap
    .exact_input_single(ISwapRouter::ExactInputSingleParams {
        tokenIn: weth,
        tokenOut: usdc,
        fee: U24::from(3000), // 0.3% pool tier
        recipient: wallet.pubkey,
        deadline: U256::from(1_900_000_000u64),
        amountIn: amount_in,
        amountOutMinimum: U256::ZERO, // set a real slippage bound
        sqrtPriceLimitX96: U160::ZERO, // no price limit
    })
    .await?;

println!("swap tx: {:?}", receipt.transaction_hash);
```

## Notes and pitfalls

- Requires ERC-20 approval to the router before swaps and to the position
  manager before minting or increasing liquidity.
- Pool fee tiers are `uint24` values such as `500` (0.05%), `3000` (0.3%),
  and `10000` (1%).
- Set `deadline` to a real Unix timestamp; transactions revert after it.
- Protect swaps with `amountOutMinimum` / `amountInMaximum`, and liquidity
  changes with `amount0Min` / `amount1Min`. Zero values disable slippage
  protection.
- Liquidity positions are ERC-721 NFTs. To let another account manage them,
  approve that operator on the position manager directly.
- `decrease_liquidity` only removes liquidity; call `collect` to transfer the
  owed tokens.
