# LLM Context — Using Bonança

This page is for AI agents **writing application code that uses Bonança as a
library dependency**.

Hard rules when generating code:

1. **Check the exact signature before choosing amount types.** `f64` means
   human units on the high-level helpers; `U256`/`u64` means raw on-chain
   units on the contract-style methods. Mixing them up is the most common bug.
2. **Never hardcode, print, or log** private keys, seeds, vault passwords, or
   API keys. Take them from the caller's secret store/environment and pass
   them in. Prefer `KeyVault` over raw key bytes.
3. **Pick the right wallet mode.** Read-only calls work on a view-only wallet;
   anything that signs needs a loaded wallet (see below).
4. **Do prerequisites first:** EVM ERC-20 approval before a contract pulls
   tokens; Solana associated token account (ATA) before token operations.
5. **Verify every address** including contract, pool, and token address for the target
   chain/cluster. Addresses in examples (e.g. USDC, Aave pools, Uniswap
   routers) are chain-specific — never copy them blindly.
6. **Set real slippage bounds and deadlines.** Zero/`U256::ZERO` disables
   protection on swaps.
7. **Don't invent API surface.** There is no generic swap abstraction, no
   caching/retry/timeout options on the API clients, no slippage parameter on
   Jupiter, and no stable-rate Aave borrow helper. Each protocol is a separate
   client with its own constructor (below).
8. Some calls **panic instead of returning `Err`** (Jupiter transactions, 0x
   swaps, CoinGecko price lookups). Validate their preconditions first — do
   not rely on `?` to catch those failures.

## Add the dependency

```bash
cargo add bonanca
cargo add bonanca --features evm,solana,oracle   # add only what you use
```

| Feature  | Enables                                                                              | Without it                |
| -------- | ------------------------------------------------------------------------------------ | ------------------------- |
| _(none)_ | `bonanca::keyvault` (`KeyVault`, `HdWalletView`, `HdWalletLoad`) — always available  | —                         |
| `evm`    | `bonanca::evm::{EvmWallet, EvmErrors}` and `bonanca::evm::defi::*`                   | EVM types don't exist     |
| `solana` | `bonanca::solana::{SolWallet, SolErrors}` and `bonanca::solana::defi::*`             | Solana types don't exist  |
| `oracle` | `bonanca::oracle::{CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener}` | Price clients don't exist |

None of the features are on by default. Almost every method is `async` and
returns `Result<T, EvmErrors | SolErrors | OracleErrors | KeyVaultErrors>`;
constructors on the wallets and `KeyVault` are synchronous.

```rust,ignore
use bonanca::keyvault::{HdWalletLoad, HdWalletView, KeyVault};

use bonanca::evm::{EvmErrors, EvmWallet};
use bonanca::evm::defi::{
    aave::AaveV3, cow::CoW, morpho::MorphoVaultV1,
    uniswap_v2::UniswapV2, uniswap_v3::UniswapV3, zerox::ZeroX,
};

use bonanca::solana::{SolErrors, SolWallet};
use bonanca::solana::defi::{
    jupiter::Jupiter, raydium_clmm::RaydiumClmm, raydium_cpmm::RaydiumCpmm,
};

use bonanca::oracle::{CoinGecko, CoinGeckoDays, CoinMarketCap, DefiLlama, DexScreener};
```

Some return/error types are **not re-exported** by the `bonanca` facade; use
type inference for them, or add the corresponding crate (`bonanca-keyvault`,
`bonanca-evm`, `bonanca-solana`, `bonanca-oracle`, `bonanca-api-lib`) as a
direct dependency if you must name the type: `KeyVaultErrors`/`HDkeys`,
`OracleErrors`/`TokenOhlcData`/`DexScreenerPairData`, `SolTxnReceipt`, and the
CoW/0x/Jupiter API response types fall in this group.

## Mental model: one wallet per chain, two modes

Every DeFi client talks to the chain through an `EvmWallet`/`SolWallet`. A
wallet is either:

- **View-only** (`::view(address, rpc)`): reads balances and contract state,
  cannot sign. Signing calls return `MissingSigner`
  (`EvmErrors::MissingSigner` / `SolErrors::MissingSigner`) — except the
  panic-prone wrappers listed under [Errors and panics](#errors-and-panics).
- **Loaded** (`::load(...)`): holds a local signer/keypair and can send
  transactions. Required for transfers, approvals, and all DeFi writes.

Most EVM clients borrow the wallet at construction
(`AaveV3::new(pool, &wallet)?`); CoW and 0x take `&wallet` per method;
Jupiter's price/lend reads need no wallet, its transactions take `&wallet`
per method; Raydium clients borrow the wallet (`RaydiumCpmm::new(&wallet)`).

Fields agents commonly need: `wallet.pubkey` (address/`Pubkey`) and
`wallet.get_pubkey()?` (address as `String`).

## KeyVault: create once, derive wallets per chain

`KeyVault` encrypts the HD seed (AES-256-GCM + PBKDF2-HMAC-SHA256) in a JSON
file. Create and persist it once; store the returned mnemonic somewhere safe
— losing it means losing the wallet.

```rust,ignore
use bonanca::keyvault::KeyVault;
use std::path::Path;

// New random 24-word mnemonic; second value is the mnemonic to back up.
let (vault, mnemonic) = KeyVault::new("english", "vault password")?;
vault.write(Path::new("vault.json"))?;

// Or import an existing wallet:
let vault = KeyVault::from_mnemonic("word1 word2 ...", "vault password")?;
let vault = KeyVault::from_seed(seed_bytes_64, "vault password")?; // [u8; 64]

// Later sessions: load without decrypting, decrypt on demand.
let vault = KeyVault::load(Path::new("vault.json"))?;
let seed = vault.get_seed("vault password")?; // Zeroizing<[u8; 64]>
```

`KeyVault::new` language names (case-insensitive): `english`,
`simplified chinese`, `traditional chinese`, `french`, `italian`, `japanese`,
`korean`, `spanish`. A wrong password and tampered ciphertext both surface as
`KeyVaultErrors::DecryptionFailed` — they are indistinguishable by design.
See [KeyVault](./keyvault.md) for the file format and remaining methods
(`decrypt_vault`, `get_pubkey`, `add_pubkey`).

### Deriving chain wallets from a vault

Use the `HdWalletView`/`HdWalletLoad` traits. The inherent `EvmWallet::view` /
`::load` constructors take an address/raw key instead — fully-qualified trait
calls (or a type annotation) are needed to pick the trait, since the names
collide.

```rust,ignore
use bonanca::evm::EvmWallet;
use bonanca::keyvault::{HdWalletLoad, HdWalletView};
use bonanca::solana::SolWallet;

const RPC: &str = "https://eth-mainnet.example.com";

// EVM signing wallet, child index 0 → m/44'/60'/0'/0/0
let wallet: EvmWallet = HdWalletLoad::load("vault.json", RPC, 0u32, "vault password")?;
// View-only (no decryption; fails with MissingPublicKey if path not in vault):
let watcher = <EvmWallet as HdWalletView<&str, u32, _>>::view("vault.json", RPC, 0)?;
// Full path strings also work: "m/44'/60'/0'/0/0" (any secp256k1 path).

// Solana signing wallet, child index 0 → m/44'/501'/0'/0'
let wallet: SolWallet = HdWalletLoad::load("vault.json", SOL_RPC, 0u32, "vault password")?;
// Path-string form: "m/44'/501'/0'/0'" (any Ed25519 path).
```

Behavior: the view constructor only reads `chain_keys` from the vault JSON
(never decrypts). The load constructor decrypts, derives the key, and writes
the public key back into the vault file if the path was new — so the vault
file must be writable on first load of a path.

Raw-key constructors (prefer the vault; never embed these keys in source):

```rust,ignore
EvmWallet::view("0xYourAddress...", rpc)?;          // address string
EvmWallet::load([0u8; 32], rpc)?;                   // 32-byte private key
SolWallet::view("YourBase58Pubkey...", rpc)?;
SolWallet::load([0u8; 32], rpc)?;                   // 32-byte Ed25519 secret (seed)
```

## Amounts: human `f64` vs raw units (read this twice)

The `parse_*`/`format_*` names mean **opposite things** on EVM vs Solana:

| Wallet | Human → raw                                                    | Raw → human                                                      |
| ------ | -------------------------------------------------------------- | ---------------------------------------------------------------- |
| EVM    | `parse_native(f64) -> U256`, `parse_token(f64, token) -> U256` | `format_native(U256) -> f64`, `format_token(U256, token) -> f64` |
| Solana | `format_native(f64) -> u64`, `format_token(f64, mint) -> u64`  | `parse_native(u64) -> f64`, `parse_token(u64, mint) -> f64`      |

- EVM native conversion always uses 18 decimals; token conversion is `async`
  and reads the token's on-chain decimals.
- Solana native conversion always uses 9 decimals (lamports); token
  conversion is `async` and reads decimals from the wallet's **ATA** for that
  mint — it fails with `SolErrors::TokenAccountNotFound` until the ATA exists.
  Conversions truncate fractional raw units (`f64` math), so avoid them for
  very large amounts.
- High-level DeFi helpers take human `f64`; raw contract-style methods take
  `U256` (EVM) / raw integers (Solana) already converted. Check each
  signature below before passing an amount.

## EVM wallet essentials

```rust,ignore
let wallet = EvmWallet::view(addr, rpc)?;            // or trait ::load above
let eth: f64 = wallet.balance().await?;
let usdc: f64 = wallet.token_balance(USDC).await?;
let raw: U256 = wallet.parse_token(2.5, USDC).await?;
let human: f64 = wallet.format_token(raw, USDC).await?;
```

Loaded-wallet writes (all `async`, return `Result<_, EvmErrors>`):
`transfer(to, amount_f64)`, `transfer_token(token, amount_f64, to)`,
`transfer_all_tokens(token, to)`, `close(to)` (sweeps native balance minus
gas estimate + 2%), `sign_hash(&hash)`, and
`sign_and_send(alloy TransactionRequest) -> TransactionReceipt`
(`receipt.transaction_hash`).

Approvals — call before any contract that pulls tokens, and check the
existing allowance first:

```rust,ignore
wallet.get_token_allowance(token, spender).await?;                    // -> f64 (human)
wallet.approve_token_spending(token, spender, amount_f64).await?;     // waits for confirmation
```

Errors are `EvmErrors` (`#[non_exhaustive]` — always add a wildcard arm).
Key variants: `MissingSigner`, `KeyVault(KeyVaultErrors)`,
`InvalidAddress(..)`, `InvalidRpcUrl(..)`, transport/contract/API errors.
Full method reference: [EVM Wallet](./evm/wallet.md).

## EVM DeFi clients

Common shape: construct with chain-specific contract addresses + `&wallet`,
approve the spender, then call. Read calls work on view-only wallets;
writes need loaded wallets. Full references are linked per client — especially
for the raw wrappers, which mirror each contract's ABI one-to-one.

### Aave V3 — lending pool

```rust,ignore
let aave = AaveV3::new(pool_address, &wallet)?;
wallet.approve_token_spending(usdc, pool_address, 100.0).await?;
aave.supply(usdc, 100.0).await?;          // (token: &str, amount: f64)
aave.borrow(usdc, 50.0).await?;           // variable rate only (mode 2 hardcoded)
aave.repay(usdc, 50.0).await?;            // approve pool first
aave.withdraw(usdc, 50.0).await?;         // (token: &str, amount: f64)
let user = aave.get_user_data(&wallet.get_pubkey()?).await?;
// user: total_collateral/total_debt (USD f64), health_factor (<1.0 = liquidatable),
//       ltv, liquidation_threshold, available_borrows
```

Raw counterparts take `Address`/`U256` (e.g. `deposit(asset, amount,
on_behalf_of, referral_code)`, `flash_loan_simple`, `liquidation_call`, and
admin setters). `get_pools()` makes one RPC call per reserve — slow on public
RPCs. See [Aave V3](./evm/defi/aave.md).

### Morpho Vault V1 — ERC-4626 vault

```rust,ignore
let morpho = MorphoVaultV1::new(vault_address, &wallet)?;
let asset = morpho.asset().await?;                                     // underlying ERC-20
wallet.approve_token_spending(&asset.to_string(), vault_address, 100.0).await?;
morpho.supply(100.0).await?;    // human f64 of the underlying asset
morpho.withdraw(25.0).await?;   // human f64 of the underlying asset
// Raw ERC-4626: deposit(assets: U256, receiver), mint(shares, receiver),
// redeem(shares, receiver, owner), preview_*/convert_*/max_* reads.
```

Check `total_assets()`/`max_deposit()`/`max_withdraw()` before depositing.
See [Morpho Vault V1](./evm/defi/morpho.md).

### Uniswap V2 — factory + Router02 (all amounts raw)

```rust,ignore
let uniswap = UniswapV2::new(factory, router, &wallet)?;
let path = [weth, usdc];                                    // Vec/array of Address
let amount_in = wallet.parse_token(1.0, &weth.to_string()).await?;
let amounts = uniswap.get_amounts_out(amount_in, &path).await?;
let min_out = *amounts.last().unwrap() * U256::from(99) / U256::from(100);
wallet.approve_token_spending(&weth.to_string(), router, 1.0).await?;
uniswap.swap_exact_tokens_for_tokens(amount_in, min_out, &path, deadline_u256).await?;
// or swap_tokens_for_exact_tokens(amount_out, amount_in_max, &path, deadline)
```

`deadline` is a Unix timestamp as `U256`. `get_pair` returns `Address::ZERO`
when no pair exists — don't swap that route. See
[Uniswap V2](./evm/defi/uniswap_v2.md).

### Uniswap V3 — SwapRouter + position manager (all amounts raw)

Swaps and positions take generated params structs from
`bonanca::evm::defi::uniswap_v3::{ISwapRouter, INonfungiblePositionManager}`
with ABI field names and raw `U256` amounts:

```rust,ignore
let uniswap = UniswapV3::new(router, position_manager, &wallet)?;
wallet.approve_token_spending(token_in_str, router, 1.0).await?;
uniswap.exact_input_single(ISwapRouter::ExactInputSingleParams {
    tokenIn: weth, tokenOut: usdc, fee: U24::from(3000), // 500 / 3000 / 10000 tiers
    recipient: wallet.pubkey, deadline: U256::from(1_900_000_000u64),
    amountIn: amount_in_raw, amountOutMinimum: min_out_raw, sqrtPriceLimitX96: U160::ZERO,
}).await?;
```

Also `exact_input`/`exact_output`/`exact_output_single`, and position NFT
methods `mint`/`increase_liquidity`/`decrease_liquidity`/`collect`/`burn`
(approve the position manager for liquidity; `decrease_liquidity` does not
transfer tokens — call `collect`). See [Uniswap V3](./evm/defi/uniswap_v3.md).

### CoW Protocol — off-chain orders (wallet passed per method)

```rust,ignore
let cow = CoW::new("polygon")?;   // mainnet|bnb|xdai|polygon|lens|base|arbitrum_one|avalanche|linea
let quote = cow.get_market_quote(&wallet, weth, usdc, 0.1).await?;  // amount: human f64
let uid: String = cow.post_market_order(&wallet, quote).await?;     // signs EIP-712, posts order
cow.limit_order(&wallet, weth, usdc, 0.1, 200.0, Duration::from_secs(3600)).await?; // sell, min-buy
cow.get_order_info(&uid).await?;
```

No transaction is sent — the signed order goes to CoW's API, but settlement
may still need a token allowance to the CoW settlement contract. Loaded
wallet required for signing. See [CoW Protocol](./evm/defi/cow.md).

### 0x — Swap API aggregator (wallet passed per method)

```rust,ignore
let zerox = ZeroX::new("api_key".to_string(), 137);  // chain_id: u16 (1, 137, 42161, ...)
let issues = zerox.check_swap(&wallet, weth, usdc, 0.1).await?;       // amount: human f64
if let Some(a) = &issues.allowance {
    wallet.approve_token_spending(weth, &a.spender, 0.1).await?;
}
let quote = zerox.get_swap_quote(&wallet, weth, usdc, 0.1).await?;    // fresh quote after approving
let receipt = zerox.swap(&wallet, quote).await?;   // consumes quote; submits promptly
// or: zerox.quick_swap(&wallet, weth, usdc, 0.1).await?
```

`swap`/`quick_swap` **panic** on allowance/balance issues or send failure —
always `check_swap` and approve first (see panics below). Quotes are
short-lived and consumed by `swap`. See [0x](./evm/defi/zerox.md).

## Solana wallet essentials

```rust,ignore
let wallet = SolWallet::view(pubkey_b58, rpc)?;     // or vault trait load
let sol: f64 = wallet.balance().await?;
let usdc: f64 = wallet.token_balance(USDC_MINT).await?;
let raw: u64 = wallet.format_token(2.5, USDC_MINT).await?;   // needs ATA (below)
```

Token operations all go through the wallet's associated token account (ATA)
for a mint, and most fail until it exists:

```rust,ignore
wallet.create_token_account(mint).await?;   // loaded wallet; do this first
wallet.get_ata(mint).await?;                // derive address without creating
wallet.transfer_token(mint, 2.5, recipient).await?;  // recipient needs its own ATA
wallet.burn_token(mint, amount).await?;
wallet.close_token_account(mint).await?;    // balance must be zero
wallet.transfer(to, sol_amount_f64).await?;               // -> SolTxnReceipt
wallet.transfer_all_tokens(mint, to).await?;              // transfers all, then closes ATA
wallet.close(to).await?;                                  // keeps 0.000005 SOL for fees
wallet.sign_and_send(versioned_txn).await?;               // single-signer assumption (below)
```

`SolTxnReceipt` (use via inference; fields: `hash` signature string, `slot`,
`block_time`, `gas_used` in SOL, pre/post balances). `sign_and_send` replaces
signature slot 0 and refreshes the blockhash — transactions needing extra
signers are not supported by it. Errors are `SolErrors` (`#[non_exhaustive]`):
`MissingSigner`, `TokenAccountNotFound(..)`, `InvalidPublicKey(..)` (some
token paths report malformed input as `TokenAccountNotFound` instead),
`KeyVault(..)`, RPC/API errors. Full reference:
[Solana Wallet](./solana/wallet.md).

## Solana DeFi clients

### Jupiter — aggregator + limit orders + lend (API-key client)

```rust,ignore
let jupiter = Jupiter::new("api_key".to_string());
jupiter.get_token_price(mint, 1.0).await?;                       // USD price × amount (f64)
let quote = jupiter.get_swap_quote(&wallet, SOL_MINT, USDC_MINT, 0.05).await?;
let receipt = jupiter.swap(&wallet, quote).await?;               // consumes the quote
jupiter.quick_swap(&wallet, USDC_MINT, SOL_MINT, 10.0).await?;   // quote + execute in one call
jupiter.limit_order(&wallet, SOL, USDC, 0.05, 10.0, Duration::from_secs(3600)).await?;
jupiter.get_lendable_tokens().await?;
jupiter.deposit(&wallet, USDC_MINT, 100.0).await?;
jupiter.withdraw(&wallet, USDC_MINT, 50.0).await?;
```

All amounts are human `f64`, converted internally via `SolWallet::format_token`
— so the wallet needs an ATA for the sell mint, and for limit orders **both**
mints. Quote fields (`in_amount`, `out_amount`, `other_amount_threshold`,
`price_impact_pct`) are strings in **raw** units — don't feed them back as
human amounts. Inspect `other_amount_threshold` before swapping; there is no
client-side slippage parameter. See [Jupiter](./solana/defi/jupiter.md).

### Raydium CPMM/CLMM — on-chain programs (generated accounts + args)

Both clients follow one pattern; there are no human-amount helpers. Amounts
in `args::*` are raw integers, and every account in `accounts::*` is a
`Pubkey` you must fill explicitly (the structs derive `Default`, but spreading
`..Default::default()` fills `Pubkey::default()` — the system program — and
produces invalid instructions). Read pool state first to obtain vaults,
mints, and config addresses.

```rust,ignore
use bonanca::solana::defi::raydium_cpmm::{RaydiumCpmm, accounts, args};

let cpmm = RaydiumCpmm::new(&wallet);                    // infallible; borrows wallet
let pool = cpmm.get_pool_state(pool_address_b58).await?; // typed read (view wallet OK)
let receipt = cpmm.swap_base_input(
    accounts::SwapBaseInput { /* every Pubkey field set explicitly */ },
    args::SwapBaseInput { amount_in: 1_000_000, minimum_amount_out: /* real bound */ 0 },
).await?;
println!("signature: {}", receipt.hash);
```

Every instruction method has signature
`method(accounts::X, args::X) -> Result<SolTxnReceipt, SolErrors>` and reads
are `get_*(address: &str)`. CPMM covers swaps, deposits/withdraws, pool
creation, fees, admin. CLMM uses the same pattern (`args::Swap { amount,
other_amount_threshold, sqrt_price_limit_x64, is_base_input }`, positions,
limit orders, rewards) — field names differ per instruction, so read the
linked page for the instruction you need rather than guessing fields. Only
the wallet keypair signs: instructions requiring an extra signer (e.g. CLMM
`open_position`'s NFT mint) cannot complete through these wrappers.
Program IDs: CPMM `CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C`, CLMM
`CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK`. See
[Raydium CPMM](./solana/defi/raydium_cpmm.md) and
[Raydium CLMM](./solana/defi/raydium_clmm.md).

Note: there is no public Kamino client — `bonanca::solana::defi::kamino` is
not reachable. Don't generate code against it.

## Oracle clients (prices and DEX pairs, no wallet)

Constructors are infallible. Two need an API key; none expose caching,
retries, or timeouts — handle rate limits in your own code. All methods are
`async` and return USD `f64` values unless noted.

| Client          | Constructor            | Identifier                      | `get_token_price` amount semantics                            |
| --------------- | ---------------------- | ------------------------------- | ------------------------------------------------------------- |
| `CoinGecko`     | `new(api_key: String)` | Coin **ID** (`"bitcoin"`)       | unit price × `amount`                                         |
| `CoinMarketCap` | `new(api_key: String)` | ticker **symbol** (`"BTC"`)     | sent to conversion endpoint; result already includes `amount` |
| `DefiLlama`     | `new()`                | `(chain, token address)`        | unit price × `amount`                                         |
| `DexScreener`   | `new()`                | chain slug + pair/token address | no amount; returns pair data                                  |

```rust,ignore
let gecko = CoinGecko::new("demo_key".to_string());
let btc_value = gecko.get_token_price("bitcoin", 1.0).await?;
let candles = gecko.get_ohlc_by_id("usd", "bitcoin", CoinGeckoDays::Day, "2").await?;

let cmc = CoinMarketCap::new("pro_key".to_string());
let btc_value = cmc.get_token_price("BTC", 1.0).await?;

let llama = DefiLlama::new();
let value = llama.get_token_price(token_address, 1.0, "ethereum").await?; // (token, amount, chain)!

let dex = DexScreener::new();
let pair = dex.get_pair_data("ethereum", pair_address).await?;
let pairs = dex.get_pairs_from_query("WETH USDC").await?;
let pairs = dex.get_token_pairs("solana", token_mint).await?; // may be empty vec, not Err
```

Mind the argument orders — they differ per provider (DefiLlama is
`token, amount, chain`). Errors are `OracleErrors::MissingData(..)` /
`ApiRequest { source }` (add `bonanca-oracle` as a direct dependency to name
the type). Pages: [CoinGecko](./oracle/coingecko.md),
[CoinMarketCap](./oracle/coinmarketcap.md), [DefiLlama](./oracle/defillama.md),
[DexScreener](./oracle/dexscreener.md).

## Errors and panics

Match errors non-exhaustively and propagate with `?` in application code:

```rust,ignore
match wallet.balance().await {
    Ok(v) => v,
    Err(e) => return Err(e.into()), // EvmErrors/SolErrors are #[non_exhaustive]
}
```

Calls that **panic instead of returning `Err`** — validate inputs and wallet
mode _before_ calling, and don't expect `?` to handle failures:

- **Jupiter** `swap`, `quick_swap`, `limit_order`, `limit_order_by_price`,
  `deposit`, `withdraw`: unwrap/expect on transaction decode and on
  `sign_and_send`. `get_token_price` unwraps the price map — unknown mints
  panic.
- **0x** `swap`/`quick_swap`: panic on allowance/balance issues and on send
  failure. Always `check_swap`/`get_swap_quote` and approve first; use a
  loaded wallet.
- **CoinGecko** price/OHLC: the underlying client unwraps JSON fields —
  unknown coin IDs, unsupported currencies, or API error payloads can panic.

Everything else returns `Result`. The most actionable variants:
`MissingSigner` (used a view-only wallet for a write — load a signer),
`MissingPublicKey` (vault path unknown and view-load), `TokenAccountNotFound`
(create the Solana ATA first), `InvalidAddress`/`InvalidPublicKey` (bad
address string), `KeyVaultErrors::DecryptionFailed` (wrong password or
corrupt vault — indistinguishable).

## Going deeper

- [Installation](./install.md) · [KeyVault](./keyvault.md)
- EVM: [EVM overview](./evm/index.md) · [EVM wallet](./evm/wallet.md) ·
  [DeFi overview](./evm/defi/index.md) · [Aave V3](./evm/defi/aave.md) ·
  [CoW](./evm/defi/cow.md) · [Morpho](./evm/defi/morpho.md) ·
  [Uniswap V2](./evm/defi/uniswap_v2.md) · [Uniswap V3](./evm/defi/uniswap_v3.md) ·
  [0x](./evm/defi/zerox.md)
- Solana: [Solana overview](./solana/index.md) ·
  [Solana wallet](./solana/wallet.md) · [DeFi overview](./solana/defi/index.md) ·
  [Jupiter](./solana/defi/jupiter.md) · [Raydium CPMM](./solana/defi/raydium_cpmm.md) ·
  [Raydium CLMM](./solana/defi/raydium_clmm.md)
- Oracle: [overview](./oracle/index.md) · [CoinGecko](./oracle/coingecko.md) ·
  [CoinMarketCap](./oracle/coinmarketcap.md) · [DefiLlama](./oracle/defillama.md) ·
  [DexScreener](./oracle/dexscreener.md)

When a doc page and this page disagree, trust the page (and the linked
doc for that protocol's raw methods); this page is the map, not the territory.
