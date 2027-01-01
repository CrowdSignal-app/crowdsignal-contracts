# CrowdSignal — Smart Contracts

[![CI](https://github.com/CrowdSignal-app/crowdsignal-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/CrowdSignal-app/crowdsignal-contracts/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)

Soroban escrow contract for **CrowdSignal**, built with Rust + the Soroban SDK, targeting Stellar Testnet.

---

## Status

> **Milestone 10 complete**: Security audit verified, 20/20 tests passing.

| Component | Status |
|-----------|--------|
| **Smart Contract** | ✅ Deployed to Testnet |
| **Unit Tests** | ✅ 20/20 passing |
| **Build** | ✅ WASM compatible |
| **Authorization** | ✅ Requester-only operations |

---

## Repository Links

| Repository | Description | URL |
|------------|-------------|-----|
| **Frontend** | Next.js React application | https://github.com/CrowdSignal-app/crowdsignal-frontend |
| **Backend** | Supabase schema, migrations, RLS policies | https://github.com/CrowdSignal-app/crowdsignal-backend |
| **Contracts** | Soroban Rust escrow contract | https://github.com/CrowdSignal-app/crowdsignal-contracts |
| **Docs** | Documentation, security model, architecture | https://github.com/CrowdSignal-app/crowdsignal-docs |

---

## Deployment Details

**Contract ID:** `CDP5TLT7KDQX74OM2KFPR2DLCP3QK2ASPK6O4P4GZISPGTAOM27YYFF5`  
**Network:** Stellar Testnet  
**Native XLM Token (SAC):** `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`  

**Explorers:**
- [Contract Explorer](https://stellar.expert/explorer/testnet/contract/CDP5TLT7KDQX74OM2KFPR2DLCP3QK2ASPK6O4P4GZISPGTAOM27YYFF5)
- [Deploy Transaction](https://stellar.expert/explorer/testnet/tx/09f4ec23c1cae2f315faae553c32d9d1d5153e75c30f87f10bfb3ee6d6bf35fc)
- [Initialize Transaction](https://stellar.expert/explorer/testnet/tx/d9a1c98da3370b51a19b0d869da6bc15f429dc7a423ca2a7a3a10ee16f4fbb29)

---

## Build & Test

```bash
# Prerequisites
# - Rust 1.93.0 + wasm32v1-none target
# - Stellar CLI 30.1.0

cargo test                  # Run 20 unit tests
stellar contract build      # Build WASM
```

---

## Public Interface

| Method | Description |
|--------|-------------|
| `initialize(token)` | Set the XLM token contract address |
| `create_request(...)` | Create a new request and transfer tokens |
| `release_reward(...)` | Requester releases reward to contributor |
| `refund_expired(...)` | Requester refunds after expiry |
| `get_request(...)` | Query request state and metadata |

See [`../crowdsignal-docs/docs/SMART_CONTRACT.md`](../crowdsignal-docs/docs/SMART_CONTRACT.md) for full specification.

---

## Security Model

- **States:** `FUNDED`, `PAID`, `REFUNDED` (terminal)
- **Authorization:** Requester-only on protected operations
- **Arithmetic:** Checked arithmetic throughout
- **Atomicity:** Token transfer + state change in single invocation
- **No Admin Drain:** No emergency withdrawal functions
- **No Private Data:** Photos, coordinates, text stored off-chain

⚠️ **Unaudited Testnet deployment — not production-ready.**

---

## License

MIT — See [LICENSE](./LICENSE) for details.