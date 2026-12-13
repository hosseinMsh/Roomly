# ADR-0002: Rust for Control-Plane Services

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
The Control Plane processes high-concurrency WebSocket chat connections, cryptographic operations (Argon2id, JWT), capacity scheduling, and strict multi-tenant authorization with low tail latency and minimal RAM footprint.

## Decision
Implement Control-Plane services in **Rust (stable)** using `tokio`, `axum`, `tonic`, `sqlx`, `serde`, `tracing`, and `opentelemetry` inside a modular Cargo workspace.

## Alternatives Considered
- **Go for everything**: Fast compilation and great concurrency, but garbage collection pauses and weaker compile-time null/enum/ownership guarantees around state machines and authorization invariants.
- **Node.js / TypeScript**: Higher memory per WebSocket connection and weaker CPU efficiency under heavy concurrency/crypto workloads.

## Consequences
- Predictable sub-millisecond tail latency and low memory footprint per service replica.
- Compile-time verification of domain state transitions and SQL queries.
- Slower incremental compile times mitigated via workspace crate granularity.
