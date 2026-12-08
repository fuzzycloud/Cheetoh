#!/usr/bin/env python3
"""Closed-loop local HTTP diagnostic; reports client limitations explicitly."""
import argparse
import concurrent.futures
import http.client
import json
import math
import os
import platform
import threading
import time
import urllib.parse
from pathlib import Path


def percentile(samples, fraction):
    return samples[max(0, math.ceil(len(samples) * fraction) - 1)] if samples else None


def rss_kib(pid):
    try:
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
    except (OSError, ValueError):
        return None
    return None


def run(url, concurrency, seconds):
    target = urllib.parse.urlsplit(url)
    if target.scheme not in ("http", "https") or not target.hostname:
        raise ValueError("Use an http(s) URL")
    deadline = time.perf_counter() + seconds
    path = urllib.parse.urlunsplit(("", "", target.path or "/", target.query, ""))

    def worker(_):
        client_type = http.client.HTTPSConnection if target.scheme == "https" else http.client.HTTPConnection
        client = client_type(target.hostname, target.port, timeout=5)
        latencies, errors, count = [], 0, 0
        try:
            while time.perf_counter() < deadline and count < 1_000_000:
                start = time.perf_counter()
                try:
                    client.request("GET", path)
                    response = client.getresponse()
                    response.read()
                    if response.status != 200:
                        errors += 1
                    else:
                        latencies.append((time.perf_counter() - start) * 1000)
                except (OSError, http.client.HTTPException):
                    errors += 1
                    client.close()
                count += 1
        finally:
            client.close()
        return latencies, errors

    start = time.perf_counter()
    with concurrent.futures.ThreadPoolExecutor(max_workers=concurrency) as pool:
        results = list(pool.map(worker, range(concurrency)))
    elapsed = time.perf_counter() - start
    samples = sorted(value for timings, _ in results for value in timings)
    errors = sum(errors for _, errors in results)
    return {"elapsed_seconds": round(elapsed, 3), "successful_requests": len(samples), "errors": errors,
            "successful_requests_per_second": round(len(samples) / elapsed, 2),
            "latency_ms": {"p50": percentile(samples, .50), "p95": percentile(samples, .95), "p99": percentile(samples, .99)}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    parser.add_argument("--pid", type=int, required=True, help="Application PID; includes its embedded SQLite engine")
    parser.add_argument("--concurrency", type=int, default=8)
    parser.add_argument("--duration", type=float, default=10)
    parser.add_argument("--warmup", type=float, default=2)
    args = parser.parse_args()
    if not 1 <= args.concurrency <= 128 or not 0 < args.duration <= 300 or not 0 < args.warmup <= 60:
        parser.error("concurrency 1..128, duration 0..300, warmup 0..60 required")
    idle = rss_kib(args.pid)
    if idle is None:
        parser.error("Cannot read the application RSS from /proc; verify --pid")
    memory, stop = [], threading.Event()
    def sample_memory():
        while not stop.wait(.05):
            value = rss_kib(args.pid)
            if value is not None:
                memory.append(value)
    run(args.url, args.concurrency, args.warmup)
    thread = threading.Thread(target=sample_memory, daemon=True)
    thread.start()
    try:
        result = run(args.url, args.concurrency, args.duration)
    finally:
        stop.set()
        thread.join()
    result.update({"url": args.url, "concurrency": args.concurrency, "duration_seconds": args.duration,
                   "warmup_seconds": args.warmup, "idle_rss_kib": idle,
                   "loaded_peak_rss_kib": max(memory) if memory else rss_kib(args.pid),
                   "platform": platform.platform(), "logical_cpus": os.cpu_count(),
                   "client": "Python stdlib threaded persistent HTTP; same host, closed-loop, may be client-limited"})
    print(json.dumps(result, indent=2))
    if result["errors"]:
        raise SystemExit(1)

if __name__ == "__main__":
    main()
