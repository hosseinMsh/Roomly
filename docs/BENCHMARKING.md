# Benchmarking Methodology

## 1. Ground Rules

- **Zero Unverified Claims**: No capacity number is reported as supported unless backed by a reproducible benchmark run in `benchmarks/` with recorded hardware specs, software versions, packet loss, jitter, and CPU/RAM telemetry.
- **Separate Signaling from Media**: HTTP/WS join storms test the Control Plane; LiveKit RTP load generators (`livekit-cli load-test` or Pion WebRTC bots) test the Media Plane.

## 2. Benchmark Scenarios

| Scenario ID | Mode | Publishers | Subscribers | Duration | Pass Criteria |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BM-01` | Interactive Meeting | 10 (cam+mic) | 10 | 10 min | p95 RTT < 100ms, loss < 0.5%, CPU < 60% |
| `BM-02` | Interactive Meeting | 50 (10 active cam, 40 mic) | 50 | 15 min | p95 RTT < 150ms, loss < 1.0%, CPU < 75% |
| `BM-03` | Large Classroom | 2 (teacher cam+screen) | 100 / 250 | 20 min | Audio loss < 0.5%, NIC egress < 80% link |
| `BM-04` | Webinar | 2 presenters | 500 / 1,000 | 20 min | Loss < 1.0%, join time p95 < 2.5s |
| `BM-05` | Multi-Room Packing | 20–100 concurrent rooms | 10–25 per room | 20 min | Scheduler distributes cleanly; zero node overload |
| `BM-06` | Chaos & Degraded Net | Mixed | 5% loss / 80ms jitter / node kill | 10 min | Clients reconnect < 5s; draining preserves live rooms |

## 3. Recording Results
Every benchmark execution writes a structured report under `benchmarks/results/<date>-<scenario>.md` capturing CPU, RAM, NIC Mbps, packet loss, jitter, and hardware details.
