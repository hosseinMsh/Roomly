# Roomly

**Roomly** is a distributed, low-latency, bandwidth-efficient video conferencing, online classroom, and webinar platform engineered with a **Rust Control Plane** and a **Go / LiveKit Media Plane**.

## Architecture Highlights

- **Strict Plane Separation**: Business logic, auth, rooms, chat, and scheduling live in Rust (`backend/`); real-time WebRTC ICE/DTLS/SRTP media routing lives in Go/LiveKit (`media/`). WebRTC media never traverses the HTTP API Gateway.
- **Three Media Modes**: Interactive Meeting, Large Classroom (raise-hand speaker promotion), and Webinar (selective subscription, Dynacast, simulcast/SVC, cascaded SFU scale-out path).
- **Capacity-Aware Scheduling**: Media Nodes report real CPU, RAM, NIC ingress/egress, packet loss, jitter, and active track metrics to a benchmark-profile-driven Rust Scheduler supporting safe node draining.
- **Persistent Room Chat**: Monotonic per-room sequence persistence in PostgreSQL + NATS JetStream fan-out + WebSocket reconnection replay.
- **Direct-to-S3 Storage & Recording**: Presigned S3 uploads/downloads and LiveKit Egress recordings without proxying binaries through API servers.
- **Multi-Tenant & Localization-Ready**: Organization isolation, responsive mobile-first React/TypeScript UI with English (LTR) and Persian (`fa`, RTL) support.

## Quick Links

- [Documentation Index](docs/README.md)
- [System Architecture](docs/SYSTEM_ARCHITECTURE.md)
- [Architecture Decision Records](docs/adr/README.md)
- [Roadmap](docs/ROADMAP.md)
- [Project Status](docs/PROJECT_STATUS.md)
- [Development Guide](docs/DEVELOPMENT_GUIDE.md)
- [Task Tracker (`TODO.md`)](TODO.md)
