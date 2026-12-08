# Blog and Comments Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** Complete GitHub milestone 1 as a usable, tested Loco blog and comments application.

**Architecture:** One Loco service renders Tera pages and processes ordinary forms. SeaORM models enforce validation and associations; signed browser sessions and Loco token CSRF protect author actions and guest comments. The existing JSON auth API remains available.

**Tech Stack:** Rust 1.94+, Loco 1.4, SeaORM 2, SQLite/Postgres, Tera 2, Tailwind 4, daisyUI 5.

**Spec:** `docs/product.md`; GitHub issues #35–#41.

## Global Constraints

- Keep the existing 19 authentication tests passing.
- No JavaScript requirement for reading, signing in, editing, or commenting.
- Default article visibility private; accepted values public/private/archived.
- Required article title, body minimum 10 characters; bounded text fields.
- Guest comments collect display name/body, never email; bounded rate limiting.
- Enforce author ownership and nested comment article identity on every mutation.
- Do not merge or deploy. Deliver a single branch/PR; builds run sequentially with four jobs.

## Review Focus

- A second author must never read or mutate another author's nonpublic content.
- Forged, missing, stale and cross-origin CSRF tokens must fail without writing data.
- Invalid forms must preserve input and safely escape script-like content.
- Nested comment IDs must not permit moderation across article boundaries.
- Pagination, rate-limit storage and large form bodies must have bounded behavior.

## Task 1: Domain and persistence (#36)

**Files:** create `migration/src/m20261208_000002_blog.rs`, `src/models/articles.rs`, `src/models/comments.rs`, `src/models/_entities/articles.rs`, `src/models/_entities/comments.rs`, `tests/models/blog.rs`; modify migration/model module files and app truncate/seed hooks.

**Interfaces:** articles/comments expose SeaORM `Model`, `ActiveModel`, `Entity`; articles have `author_id`, comments have `article_id`; shared validation recognizes exactly public/private/archived. FK delete restricts user deletion and cascades article deletion to comments.

- [x] Write/run `blog_domain` tests for validation, default visibility, public filtering, invalid status, foreign keys, and cascade deletion; expect missing model failure before implementation.
- [x] Implement migrations/entities/validation and reproducible demo fixtures without modifying existing auth fixtures.
- [x] Run all domain and existing tests; expect all green.

## Task 2: Browser auth and security (#37)

**Files:** create `src/controllers/session.rs`, `tests/requests/blog.rs`; modify `Cargo.toml`, configs, controller registration and templates.

**Interfaces:** Session user_id stores existing user PID; POST /sign-in renews session; POST /sign-out clears it. CSRF token mode exempts only the existing /api/auth/ bearer/JSON endpoints.

- [x] Write/run browser tests for anonymous management redirect, sign-in/out, invalid password, missing/invalid/cross-origin CSRF; expect absent route failures.
- [x] Enable Loco auth_session and built-in forgery protection; render auth forms with csrf_field.
- [x] Run request suite and existing API auth tests; expect green.

## Task 3: Articles and comments (#38/#39)

**Files:** create `src/controllers/articles.rs`, `src/controllers/comments.rs`, `src/views/blog.rs`, `src/initializers/comment_limits.rs`; extend `tests/requests/blog.rs`.

**Interfaces:** GET / is public index; /articles/{id} public detail; /manage is author list; /manage/articles/new, /manage/articles/{id}/edit and POST create/update/delete; nested POST comment create/status/delete routes verify article_id. Rate limiter is bounded per-process and keyed using the direct client, not untrusted forwarding headers.

- [x] Write/run `blog_lifecycle`, `author_isolation`, `guest_comments`, `comment_moderation`, `comment_throttling` and `invalid_forms` tests; expect absent behavior failures.
- [x] Implement handlers with owner-scoped queries, not-found for private public routes, pagination, meaningful form errors and safe escaped content.
- [x] Add a server-rendered confirmation step before article deletion.
- [x] Run full suite; expect green.

## Task 4: UI and visual verification (#40)

**Files:** create `assets/views/blog/` templates, `assets/styles/app.css`, root asset package manifest/lock, compiled `assets/static/app.css`; update routes/docs.

**Interfaces:** Shared Tera layout, article form and comment list; daisyUI components and semantic theme tokens, no external runtime CDN requirement.

- [x] Test root renders the real blog and translated template renders in both locales.
- [x] Implement responsive reading layout, author workspace and forms. Use a cool-white/navy editorial workspace with blue actions; sans-serif interface and readable reading width. Avoid decorative cards and fabricated metrics.
- [x] Compile assets; inspect desktop/mobile screenshots and run the browser lifecycle with JavaScript disabled.

## Task 5: Reproducible run and benchmark (#41)

**Files:** update `README.md`, docs and CI; create benchmark script under `scripts/` and record baseline in `docs/performance.md`.

- [x] Verify fresh database migration, seed and normal build.
- [x] Run format, strict Clippy, all tests and assets build sequentially.
- [x] Benchmark the DB-backed public article route; record machine, dataset, warmup, duration, concurrency, errors, throughput and latency percentiles, and process resident memory. Report unoptimized development results honestly if release profiling cannot be completed.
- [x] Obtain a fresh code review, fix important findings with regression tests, and verify the full suite.
- Delivery: Commit once, push feature branch, open one PR linking milestone issues. Close #35 separately only with evidence of its already-pushed upgrade. Do not merge or close the milestone before merge.

## Completion checklist

- [x] Every milestone acceptance criterion implemented or explicitly reported as a limitation.
- [x] Format, Clippy, test, build, assets and manifest checks pass.
- [x] Browser critical path and desktop/mobile layout verified.
- [x] Documentation and measured performance baseline included.
- [x] Fresh review complete. Open the delivery PR after committing this plan.
