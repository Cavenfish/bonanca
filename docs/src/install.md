# Installation

```bash
cargo add bonanca
```

Chain and oracle integrations are enabled through optional features:

```bash
cargo add bonanca --features evm,solana,oracle
```

- `evm` enables the EVM wallet and DeFi integrations.
- `solana` enables the Solana wallet and DeFi integrations.
- `oracle` enables the price feed clients.
