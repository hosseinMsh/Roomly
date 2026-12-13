FROM rust:1.85-bookworm AS builder
WORKDIR /app
COPY proto ./proto
COPY backend ./backend
WORKDIR /app/backend
RUN cargo build --release --bin roomly-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd -m -u 10001 roomly
USER roomly
COPY --from=builder /app/backend/target/release/roomly-server /usr/local/bin/roomly-server
EXPOSE 8080 9090
ENTRYPOINT ["/usr/local/bin/roomly-server"]
