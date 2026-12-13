FROM golang:1.23-alpine AS builder
WORKDIR /src
COPY go.mod ./
COPY cmd ./cmd
COPY internal ./internal
RUN CGO_ENABLED=0 GOOS=linux go build -o /out/roomly-media-agent ./cmd/media-agent

FROM alpine:3.20
RUN adduser -D -u 10001 roomly
USER roomly
COPY --from=builder /out/roomly-media-agent /usr/local/bin/roomly-media-agent
EXPOSE 9100
ENTRYPOINT ["/usr/local/bin/roomly-media-agent"]
