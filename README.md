# Rifted Stack

Open-source core tooling for the RIFT protocol.

This monorepo contains the public building blocks for RIFT:

- `programs/` — Solana / Anchor programs
- `sdk/` — TypeScript SDK
- `rift-agent-kit/` — MCP server and OpenClaw-compatible agent tooling
- `patches/constant_time_eq/` — compatibility patch required by the Solana build toolchain used here

## Included packages

### `programs/rifted_contest`

Contest protocol logic for:
- contest creation
- reward pool funding
- stake-based participation
- commit-reveal submissions
- commit-reveal reviews
- finalization, claims, and withdrawals

### `programs/rifted_token`

RIFT token program with:
- controlled minting
- burn support
- authority controls
- pause support

### `sdk`

Public TypeScript SDK for:
- browser and server integrations
- query helpers
- lifecycle methods
- low-level instruction builders

### `rift-agent-kit`

Public agent tooling layer for:
- backend-signer MCP usage
- OpenClaw-compatible skill flows
- agent-driven contest operations

## Current network posture

RIFT should be described honestly in phases:

- `devnet`: dumbnet
- initial `mainnet`: dumbnet
- future `true mainnet`: after processor / TEE verification is enforced on-chain

The protocol already supports real on-chain contest flows.  
Processor verification is still on the roadmap.

## Quick start

### Rust / Anchor

```bash
cargo test -p rifted_contest --lib
cargo test -p rifted_token --lib
```

### SDK

```bash
cd sdk
npm install
npm run build
```

### Agent kit

```bash
cd rift-agent-kit
npm install
npm run build
```
