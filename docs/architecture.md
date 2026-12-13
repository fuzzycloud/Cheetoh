---
governs:
  paths: ["src/**", "migration/**", "tests/**", "assets/**", "frontend/**", "Cargo.toml", ".github/**", "scripts/**", "package.json", "package-lock.json", "docs/site.css", "docs/index.md", "docs/images/**", "docs/github-actions.md", "docs/colophon.md"]
  shapes: [placement, build-constraints]
  verify: source
---
# Architecture

## Placement

| Responsibility | Location | Evidence |
| --- | --- | --- |
| Application lifecycle and routes | `src/app.rs`, `src/controllers/` | `src/app.rs` |
| Models and generated entities | `src/models/`, `src/models/_entities/` | `src/models/users.rs` |
| Database migrations | `migration/src/` | `migration/src/lib.rs` |
| HTML templates and static assets | `assets/views/`, `assets/static/` | `src/initializers/view_engine.rs`, `config/development.yaml` |
| Background work, mail, CLI tasks | `src/workers/`, `src/mailers/`, `src/tasks/` | `src/app.rs` |
| Integration tests | `tests/models/`, `tests/requests/` | `tests/mod.rs` |
| Compiled UI styles | `assets/styles/`, root `package.json`, `assets/static/app.css` | `package.json`, milestone #40 |
| Existing optional React starter | `frontend/` | `frontend/package.json` |
| Dependencies | `Cargo.toml`, `migration/Cargo.toml`, `frontend/package.json` | named manifests |
| Static documentation | Existing Markdown, `scripts/build-docs.mjs`, `docs/site.css`; generated `site/` is ignored | `package.json`, `.github/workflows/docs.yaml` |

## Gate commands

Derived from `.github/workflows/ci.yaml`, with build parallelism capped for this machine. CI pins Rust 1.98.0, the verified toolchain, to avoid calendar-driven nursery lint failures; the package MSRV remains 1.94:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-features -j 4 -- -D warnings -W clippy::pedantic -W clippy::nursery -W rust-2018-idioms`
- `cargo test --locked --all-features -j 4`
- `cargo build --locked -j 4`
- `npm ci && npm run build:css` and verify `assets/static/app.css` is unchanged (asset CI job).
- `npm run build:docs` builds eight static documentation pages and checks published links/anchors (documentation workflow).

## Build constraints

- **Pre-commit hook compiles:** no
- **Cold build cost:** not recorded
- **Concurrent builds safe:** no

No `.git/hooks/pre-commit` exists at inspection. Builds are serialized and capped at four jobs per the cross-project machine constraint. One delivery commit is preferred.

## Traps

- Shared Fluent resources must stay outside the scanned locale directory (`src/initializers/view_engine.rs`).
- Test config recreates the database (`config/test.yaml`); never point tests at a real development or production database.
- The public blog uses Tera, not the React splash (`src/initializers/view_engine.rs`, milestone #40).
- Authentication JSON APIs remain independent of browser cookie authentication (`src/controllers/auth.rs`).
- Product behavior is governed by `docs/product.md` and GitHub milestone 1; placement follows the table above.

- Tailwind scans only `assets/views/` via `source(none)` plus an explicit source. Unrelated local files must not change generated CSS (`assets/styles/app.css`).
- The docs homepage is `docs/index.md`; the setup guide renders `README.md` at `/Cheetoh/getting-started/`. The static builder generates section outlines and adjacent-page navigation from the same page list (`scripts/build-docs.mjs`). The original cheetah illustration is a checked-in asset under `docs/images/`, served locally without external image requests.
