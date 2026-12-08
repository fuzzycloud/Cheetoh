# Performance baseline

Measured on 2026-12-08 against the final release binary after browser smoke testing. This is a reproducible local diagnostic, not a saturation benchmark or evidence of being faster than Ghost.

| Metric | Result |
| --- | ---: |
| Successful requests | 46,770 |
| Successful requests/second | 4,676.27 |
| Errors | 0 |
| Median latency | 1.51 ms |
| p95 latency | 3.40 ms |
| p99 latency | 5.15 ms |
| Idle RSS after browser smoke | 44.86 MiB |
| Peak loaded RSS (50 ms sampling) | 47.42 MiB |

Raw results and machine details: [performance-baseline.json](performance-baseline.json).

## What was measured

- `GET http://localhost:5150/articles/1`: complete HTML rendering, author lookup, bounded public-comment query and CSRF cookie creation. No application HTML cache, CDN or reverse proxy. Plain HTTP with persistent connections.
- Seeded SQLite dataset: three articles, one public; one sample comment on the public article. One SQLite connection, the default development configuration.
- Rust 1.98.0; `cargo build --locked --release -j 4`. Development configuration/logging remains enabled; the executable is optimized release, with no development template watcher.
- Intel Core i7-12700K, 20 logical CPUs, 31,840,628 KiB system RAM; Linux x86_64. One required application process including embedded SQLite. No separate database/cache process.
- Eight concurrent closed-loop clients, two-second warmup, ten-second measured run. Python stdlib load generator and server on the same machine. The browser had completed and closed before measurement; no build ran concurrently.
- RSS samples cover the application process only. Browser/load-generator memory is excluded because these are test clients, not runtime services. RSS includes allocator-retained memory after the earlier browser flow; this is not cold-start memory. OS filesystem/page-cache memory is not represented by application RSS.

## Repeat

From a clean local database:

```sh
cargo build --locked --release -j 4
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' target/release/cheetoh-cli db migrate
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' target/release/cheetoh-cli task demo
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' target/release/cheetoh-cli start
```

In another terminal, find the application's PID (not the shell/cargo wrapper) and run:

```sh
python3 scripts/benchmark.py http://localhost:5150/articles/1 --pid <application-pid> --concurrency 8 --warmup 2 --duration 10
```

The recorded run used PID 182166. PID values change each launch. The script needs Linux `/proc` for RSS and exits nonzero on HTTP/connection errors. Start with a fresh database if you need the same sample article ID and dataset.

## Limits

The same-host Python client may limit throughput, and the small dataset does not model a large publication. Closed-loop results do not show overload or queueing behavior under a fixed arrival rate. SQLite/Postgres, TLS, logging, large discussions and production proxy settings can change the result. There is no cached-page measurement because this application does not implement a page cache. A Ghost comparison would need the same data, rendering, machine, caching and latency/error criteria.
