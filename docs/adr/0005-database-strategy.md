# ADR-0005: Database Strategy (PostgreSQL + Redis)

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
Roomly requires ACID transactions for user credentials, refresh token rotation, room states, scheduler allocation logs, and ordered persistent chat messages, plus sub-millisecond counters for rate limits and ephemeral node presence.

## Decision
- **PostgreSQL 16** is the single authoritative system of record for all persistent state, organized into strict schema-per-service boundaries (`identity`, `users`, `orgs`, `rooms`, `scheduler`, `chat`, `storage`, `notifications`, `analytics`).
- **Redis 7** is used strictly for ephemeral, reconstructible state: rate limiting, short-lived session revocation cache, LiveKit coordination, and transient presence hints.

## Alternatives Considered
- **Redis Pub/Sub alone for chat**: Loses messages on disconnect/restart and breaks sequence guarantees.
- **Separate physical DB servers per microservice from day 1**: High operational overhead in local dev and early production; logical schemas enforce ownership while allowing physical split later with zero SQL rewrites.

## Consequences
- Guaranteed ordering and durability for chat and token rotation.
- Zero cross-schema SQL joins permitted; services remain ready for physical database extraction when scale demands.
