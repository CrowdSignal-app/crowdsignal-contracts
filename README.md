# CrowdSignal — Contracts

Soroban escrow contract for **CrowdSignal**, built with Rust + the
Soroban SDK, targeting Stellar Testnet.

> **Status:** Milestone 3 complete — escrow contract and 20 unit tests
> implemented. Testnet deployment is Milestone 7; no contract ID is deployed
> yet.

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
