#!/usr/bin/env python3
"""
Roomly Control-Plane Signaling & Chat Load Benchmark.

IMPORTANT: This script benchmarks HTTP signaling (register/login/join/chat)
against roomly-server. It does NOT generate real WebRTC RTP/SRTP audio/video
packets; use benchmarks/media_load.sh with livekit-cli for Media Plane capacity.
"""
import argparse
import asyncio
import json
import statistics
import time
import urllib.error
import urllib.request
import uuid


def http_json(url: str, method: str = "GET", body: dict | None = None, token: str | None = None):
    data = json.dumps(body).encode("utf-8") if body is not None else None
    headers = {"Content-Type": "application/json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    t0 = time.perf_counter()
    with urllib.request.urlopen(req, timeout=15) as resp:
        raw = resp.read()
        elapsed_ms = (time.perf_counter() - t0) * 1000.0
        return json.loads(raw) if raw else {}, elapsed_ms


async def run_benchmark(
    base_url: str,
    rooms: int,
    users_per_room: int,
    media_api_url: str,
    skip_node_register: bool,
):
    loop = asyncio.get_running_loop()

    if not skip_node_register:
        await loop.run_in_executor(
            None,
            http_json,
            f"{base_url}/api/v1/internal/scheduler/nodes/register",
            "POST",
            {
                "node_id": "bench-media-1",
                "region": "local",
                "ws_url": "ws://localhost:7880",
                "api_url": media_api_url,
                "nic_capacity_bps": 10_000_000_000,
                "memory_total_bytes": 64_000_000_000,
                "cpu_cores": 32,
            },
            None,
        )

    # Register host + fetch org
    host_email = f"bench-host-{uuid.uuid4().hex[:8]}@roomly.test"
    host_auth, _ = await loop.run_in_executor(
        None,
        http_json,
        f"{base_url}/api/v1/auth/register",
        "POST",
        {
            "email": host_email,
            "password": "BenchPassword123!",
            "display_name": "Benchmark Host",
            "locale": "en",
        },
        None,
    )
    host_jwt = host_auth["access_token"]
    orgs, _ = await loop.run_in_executor(
        None, http_json, f"{base_url}/api/v1/organizations", "GET", None, host_jwt
    )
    org_id = orgs[0]["org_id"]

    room_ids = []
    for r in range(rooms):
        room, _ = await loop.run_in_executor(
            None,
            http_json,
            f"{base_url}/api/v1/organizations/{org_id}/rooms",
            "POST",
            {"title": f"Bench Room {r + 1}", "mode": "large_classroom", "max_participants": 1000},
            host_jwt,
        )
        rid = room["room_id"]
        await loop.run_in_executor(
            None, http_json, f"{base_url}/api/v1/rooms/{rid}/start", "POST", {}, host_jwt
        )
        room_ids.append(rid)

    join_latencies: list[float] = []
    chat_latencies: list[float] = []
    errors = 0

    async def simulate_user(rid: str, idx: int):
        nonlocal errors
        try:
            email = f"bench-{rid[:6]}-{idx}-{uuid.uuid4().hex[:6]}@roomly.test"
            auth, _ = await loop.run_in_executor(
                None,
                http_json,
                f"{base_url}/api/v1/auth/register",
                "POST",
                {
                    "email": email,
                    "password": "UserPassword123!",
                    "display_name": f"User {idx}",
                    "locale": "en",
                },
                None,
            )
            uid = auth["user"]["user_id"]
            ujwt = auth["access_token"]
            await loop.run_in_executor(
                None,
                http_json,
                f"{base_url}/api/v1/organizations/{org_id}/members",
                "POST",
                {"user_id": uid, "role": "member"},
                host_jwt,
            )
            _, join_ms = await loop.run_in_executor(
                None, http_json, f"{base_url}/api/v1/rooms/{rid}/join", "POST", {}, ujwt
            )
            join_latencies.append(join_ms)
            _, chat_ms = await loop.run_in_executor(
                None,
                http_json,
                f"{base_url}/api/v1/rooms/{rid}/messages",
                "POST",
                {"content": f"Benchmark ping from {idx}"},
                ujwt,
            )
            chat_latencies.append(chat_ms)
        except Exception as exc:
            errors += 1
            print(f"User error: {exc}")

    t_start = time.perf_counter()
    tasks = [simulate_user(rid, idx) for rid in room_ids for idx in range(users_per_room)]
    await asyncio.gather(*tasks)
    total_secs = time.perf_counter() - t_start

    def pct(values: list[float], p: float) -> float:
        if not values:
            return 0.0
        s = sorted(values)
        k = min(len(s) - 1, max(0, int(len(s) * p)))
        return s[k]

    summary = {
        "rooms": rooms,
        "users_per_room": users_per_room,
        "total_users": rooms * users_per_room,
        "total_duration_secs": round(total_secs, 3),
        "errors": errors,
        "join_p50_ms": round(statistics.median(join_latencies) if join_latencies else 0.0, 2),
        "join_p95_ms": round(pct(join_latencies, 0.95), 2),
        "chat_p50_ms": round(statistics.median(chat_latencies) if chat_latencies else 0.0, 2),
        "chat_p95_ms": round(pct(chat_latencies, 0.95), 2),
    }
    print(json.dumps(summary, indent=2))
    return 1 if errors > 0 else 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://127.0.0.1:8080")
    parser.add_argument("--rooms", type=int, default=3)
    parser.add_argument("--users-per-room", type=int, default=10)
    parser.add_argument("--media-api-url", default="http://localhost:7880")
    parser.add_argument("--skip-node-register", action="store_true")
    args = parser.parse_args()
    raise SystemExit(
        asyncio.run(
            run_benchmark(
                args.url,
                args.rooms,
                args.users_per_room,
                args.media_api_url,
                args.skip_node_register,
            )
        )
    )
