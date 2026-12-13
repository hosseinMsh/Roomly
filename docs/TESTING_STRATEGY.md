# Testing Strategy

## 1. Testing Pyramid

| Layer | Language / Stack | Tooling | Mandatory Gates |
| :--- | :--- | :--- | :--- |
| Static Analysis & Formatting | Rust / Go / TS | `cargo fmt --check`, `cargo clippy -- -D warnings`, `gofmt`, `go vet`, `tsc --noEmit`, `eslint` | Required before every commit |
| Unit & Property Tests | Rust / Go / TS | `cargo test`, `proptest`, `go test -race`, `vitest` | Required on every code change |
| Integration Tests | Rust + DB/Redis/NATS | `sqlx` integration tests, API Gateway end-to-end HTTP/WS tests | Run against ephemeral test state / local infra |
| Browser E2E Tests | Frontend + API + SFU | Playwright (pre-join UI, chat WebSocket, room join, RTL toggle) | Run after frontend/API integration |
| Media & Load Benchmarks | Go / LiveKit CLI / k6 | Real WebRTC RTP publishers/subscribers + signaling scripts | Run progressively at 10, 50, 100, 500, 1,000 participants |

## 2. Critical Invariants Tested Automatically

1. **Security & Auth**: Argon2id hash verification, expired JWT rejection, refresh token reuse triggering full family revocation, cross-tenant room access denial, room-scoped LiveKit token claims.
2. **Room & Permissions**: Invalid lifecycle transitions (`ended -> live`) rejected; students cannot publish audio/video until teacher promotes or approves hand-raise.
3. **Chat Reliability**: Monotonic `seq` ordering under concurrent senders, room isolation, reconnection replay (`after_seq`) returning exact missed messages.
4. **Scheduler Capacity**: Overloaded or draining Media Nodes are never selected; headroom margin prevents over-allocation; node failure triggers healthy fallback on new room creation.
5. **Real Media vs. Synthetic Signaling**: Signaling load tests and real RTP media benchmarks are tracked separately and never conflated.
