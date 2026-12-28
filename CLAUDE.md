# CrowdSignal — Contracts (CLAUDE.md)

Working notes for Claude Code in this repository.

## Scope

Soroban escrow contract `contracts/crowdsignal-escrow`:
- storage: request_id, requester, reward_amount (stroops), expires_at,
  metadata_hash, status, contributor (after payout)
- interface: `initialize`, `create_request`, `release_reward`,
  `refund_expired`, `get_request`

## Rules

- States: `FUNDED`, `PAID`, `REFUNDED`; `PAID`/`REFUNDED` terminal.
- Checked arithmetic; atomic token transfer + state change.
- No admin drain; no private data on-chain.
- Never claim audited/production-ready.
- Milestones are approval-gated.

## Milestone status

- Milestone 2: crate scaffold.
- Milestone 3: contract implementation + tests.
