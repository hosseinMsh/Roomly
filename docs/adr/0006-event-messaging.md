# ADR-0006: Internal Communication (gRPC + NATS JetStream)

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
Control-plane services need strongly typed synchronous calls (e.g., `Room` requesting placement from `Scheduler` or token minting from `MediaControl`) as well as reliable asynchronous fan-out (room lifecycle events, chat distribution across WebSocket replicas, notifications, analytics).

## Decision
- Use **gRPC (`tonic` / Protobuf v3)** defined in `proto/roomly/*.proto` for synchronous internal RPC.
- Use **NATS JetStream** for durable asynchronous domain events and horizontally scaled WebSocket chat delivery.

## Alternatives Considered
- **Internal REST/JSON**: Higher serialization overhead, weaker schema evolution guarantees.
- **Apache Kafka**: Heavy JVM/ZooKeeper/KRaft operational footprint compared to NATS JetStream's tiny static binary and sub-millisecond subject routing.

## Consequences
- Contract-first internal APIs checked at compile time in both Rust and Go.
- Decoupled event consumers with transactional outbox reliability.
