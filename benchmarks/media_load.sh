#!/usr/bin/env bash
set -euo pipefail

# Progressive Real-Media SFU Load Benchmark using livekit-cli.
# Requires livekit-server and livekit-cli installed against a target Media Node.
# Never conflates synthetic signaling with real RTP media traffic.

LK_URL="${LIVEKIT_WS_URL:-ws://localhost:7880}"
LK_KEY="${LIVEKIT_API_KEY:-devkey}"
LK_SECRET="${LIVEKIT_API_SECRET:-devsecret_change_me_at_least_32_characters}"
ROOM_NAME="${ROOM_NAME:-bench-room-1}"
PUBLISHERS="${PUBLISHERS:-2}"
SUBSCRIBERS="${SUBSCRIBERS:-50}"
DURATION="${DURATION:-60s}"

if ! command -v livekit-cli >/dev/null 2>&1; then
  echo "livekit-cli not installed; install from https://github.com/livekit/livekit-cli to run real RTP media benchmarks." >&2
  exit 1
fi

echo "Running real RTP media load test: url=${LK_URL} room=${ROOM_NAME} publishers=${PUBLISHERS} subscribers=${SUBSCRIBERS} duration=${DURATION}"
livekit-cli load-test \
  --url "${LK_URL}" \
  --api-key "${LK_KEY}" \
  --api-secret "${LK_SECRET}" \
  --room "${ROOM_NAME}" \
  --video-publishers "${PUBLISHERS}" \
  --subscribers "${SUBSCRIBERS}" \
  --duration "${DURATION}" \
  --simulcast
