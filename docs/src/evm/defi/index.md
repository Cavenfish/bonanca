# EVM DeFi

The `evm` feature provides clients for lending protocols, order-book DEXs,
AMMs, and DEX aggregators. Every client:

- returns `Result<T, EvmErrors>`;
- talks to the chain through an `&EvmWallet` (or `&'a EvmWallet`) provider —
  either passed to the constructor or to each method (CoW's constructor takes
  only a chain name, and its methods take `&EvmWallet`);
- uses the wallet's signer for transactions, so write operations require a
  **loaded** wallet, not a view-only wallet.

## Clients at a glance

| Protocol | Module path | Constructor | API key | Write operations require |
| --- | --- | --- | --- | --- |
| Aave V3 | `bonanca::evm::defi::aave::AaveV3` | `AaveV3::new(pool, &wallet)?` | No | Loaded wallet + token approval where the pool pulls tokens |
| CoW Protocol | `bonanca::evm::defi::cow::CoW` | `CoW::new(chain)?` | No | Loaded wallet for signing orders |
| Morpho Vault V1 | `bonanca::evm::defi::morpho::MorphoVaultV1` | `MorphoVaultV1::new(vault, &wallet)?` | No | Loaded wallet + underlying token approval for deposits |
| Uniswap V2 | `bonanca::evm::defi::uniswap_v2::UniswapV2` | `UniswapV2::new(factory, router, &wallet)?` | No | Loaded wallet + router approval for swaps |
| Uniswap V3 | `bonanca::evm::defi::uniswap_v3::UniswapV3` | `UniswapV3::new(router, position_manager, &wallet)?` | No | Loaded wallet + approval for swaps/liquidity |
| 0x | `bonanca::evm::defi::zerox::ZeroX` | `ZeroX::new(api_key, chain_id)` | Yes | Loaded wallet + allowance to `allowance_target` |

## Shared conventions

### Address arguments

The helper wrappers have two styles:

- **High-level human-amount helpers** (for example `AaveV3::supply` and
  `MorphoVaultV1::supply`) take human-readable `f64` amounts and convert them
  internally; Aave's helpers additionally take token addresses as `&str` and
  parse them internally.
- **Raw contract-style methods** (for example `AaveV3::deposit` and nearly all
  `MorphoVaultV1`, `UniswapV2`, and `UniswapV3` methods) take Alloy
  `Address` / `U256` values directly.

```rust,ignore
let token: alloy_primitives::Address = "0xA0b8...".parse()?;
let raw_amount: alloy_primitives::U256 = wallet.parse_token(1.5, &token.to_string()).await?;
```

### Amount units

- Methods taking `amount: f64` / `sell_amount: f64` / `buy_amount: f64` treat
  the value as **human-readable token units** and convert using the token's
  on-chain decimals.
- Methods taking `U256` expect **raw token units** (the token's smallest
  unit, such as wei or 6-decimal USDC units).
- Use `EvmWallet::parse_token` and `EvmWallet::format_token` to convert
  between the two. Note that `parse_token` converts human -> raw and
  `format_token` converts raw -> human.

### Approvals

Contracts that pull tokens (Aave Pool, Morpho Vault, Uniswap routers, and 0x
allowance targets) require an ERC-20 approval first:

```rust,ignore
wallet
    .approve_token_spending(token_address, spender_address, amount_human_units)
    .await?;
```

Check the existing allowance with `wallet.get_token_allowance(token, spender)`.

### View-only wallets

Read methods work with view-only wallets. Transaction methods sent through a
view-only wallet's provider are not signed and will fail. Wallet methods that
check the local signer explicitly return `EvmErrors::MissingSigner`.

## Protocol guides

- [Aave V3](./aave.md)
- [CoW Protocol](./cow.md)
- [Morpho Vault V1](./morpho.md)
- [Uniswap V2](./uniswap_v2.md)
- [Uniswap V3](./uniswap_v3.md)
- [0x](./zerox.md)
