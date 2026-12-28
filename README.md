# CrowdSignal — Contracts

Soroban escrow contract for **CrowdSignal**, built with Rust + the
Soroban SDK, targeting Stellar Testnet.

> **Status:** Milestone 2 scaffold — placeholder crate only. The full
> escrow contract and tests are built in Milestone 3.

## Prerequisites

- Rust 1.93.0 + `wasm32v1-none` target (installed)
- Stellar CLI 30.1.0 (installed; required by `soroban-sdk` 30.1.0)

## Commands (available from Milestone 3)

```bash
cargo test
cargo build --target wasm32-unknown-unknown --release
stellar contract build
```

## Ground rules (from the spec)

- Contract states: `FUNDED`, `PAID`, `REFUNDED` (`PAID`/`REFUNDED` terminal).
- Requester authorization on protected operations.
- Checked arithmetic; atomic token transfer + state change.
- No admin drain function; no private data on-chain.
- Testnet only — not audited, not production-ready.
