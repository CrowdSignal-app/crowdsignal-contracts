# CrowdSignal — Contracts

Soroban escrow contract for **CrowdSignal**, built with Rust + the
Soroban SDK, targeting Stellar Testnet.

> **Status:** Milestone 3 escrow contract (20 unit tests) deployed and
> initialized on Stellar Testnet in Milestone 7.
>
> - Contract ID: `CDP5TLT7KDQX74OM2KFPR2DLCP3QK2ASPK6O4P4GZISPGTAOM27YYFF5`
> - Token: native XLM SAC `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
> - Manifest: `deployments/testnet.json` (hashes, ledgers, deployer, verification)
> - Explorer: https://stellar.expert/explorer/testnet/contract/CDP5TLT7KDQX74OM2KFPR2DLCP3QK2ASPK6O4P4GZISPGTAOM27YYFF5
>
> **Unaudited Testnet deployment — not production-ready.**

## Prerequisites

- Rust 1.93.0 + `wasm32v1-none` target (installed)
- Stellar CLI 30.1.0 (installed; required by `soroban-sdk` 30.1.0)

## Commands

```bash
cargo test
stellar contract build
```

Build output: `target/wasm32v1-none/release/crowdsignal_escrow.wasm`.

## Interface

`initialize(token)`, `create_request(requester, request_id, reward_amount,
expires_at, metadata_hash)`, `release_reward(request_id, contributor)`,
`refund_expired(request_id)`, `get_request(request_id)`.

See `../crowdsignal-docs/docs/SMART_CONTRACT.md` for storage, state machine,
canonical metadata hashing, authorization, TTL policy, events, build/test/deploy
instructions, and security limitations.

## Ground rules (from the spec)

- Contract states: `FUNDED`, `PAID`, `REFUNDED` (`PAID`/`REFUNDED` terminal).
- Requester authorization on protected operations.
- Checked arithmetic; atomic token transfer + state change.
- No admin drain function; no private data on-chain.
- Testnet only — not audited, not production-ready.
