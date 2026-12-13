# Cheetoh

A small, working blog and comments application built with Loco. It follows the classic [Rails blog tutorial](https://guides.rubyonrails.org/v7.1/getting_started.html): models, migrations, resourceful controllers, reusable views, validation, associations, and protected editing, expressed in Rust.

[Documentation](https://fuzzycloud.github.io/Cheetoh/) · [GitHub Actions](https://github.com/fuzzycloud/Cheetoh/actions) · [Colophon](docs/colophon.md)

Authors can write private drafts, publish, archive, edit, delete, and moderate comments. Readers can browse public articles and leave comments. The interface works without JavaScript.

## Run locally

Requires Rust 1.94 or newer. SQLite is the default; no database service is needed. Run commands from the repository root so config, templates, and static files can be found.

```sh
cargo build --locked -j 4
cargo run --locked -- db migrate
cargo run --locked -- task demo
cargo run --locked -- start
```

Open [localhost:5150](http://localhost:5150). Sign in with `writer@example.com` / `write-something-good`. The demo task is development/test only, can be rerun without duplicating its sample records, and never resets an existing account's password. It creates one published article, one private draft, one archived article, and a sample comment.

The build includes compiled CSS. Node is needed only when editing styles/templates:

```sh
npm ci
npm run build:css
# While editing templates:
npm run watch:css
```

Use `DATABASE_URL` to choose a different SQLite file or Postgres database. For example:

```sh
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' cargo run --locked -- db migrate
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' cargo run --locked -- task demo
DATABASE_URL='sqlite:///tmp/cheetoh-demo.sqlite?mode=rwc' cargo run --locked -- start
```

## Application structure

- `src/models/` and `migration/`: articles, comments, users and relational constraints.
- `src/controllers/`: public pages, author management, browser sessions, and existing JSON authentication endpoints.
- `assets/views/blog/`: Tera layouts, reusable forms, article pages, and moderation.
- `assets/styles/app.css`: Tailwind 4/daisyUI 5 source; `assets/static/app.css` is the compiled asset.
- `src/tasks/demo.rs`: opt-in local demo data.
- `docs/architecture.md`, `docs/decisions.md`, `docs/MANIFEST.md`: implementation rules and decisions.
- `frontend/`: original optional React starter; it is not required to build or run this application.

## Browser routes

| Route | Behavior |
| --- | --- |
| `GET /` | Published articles, newest first, 10/page |
| `GET /articles/{id}` | Public article and paginated public comments |
| `GET/POST /sign-in`, `POST /sign-out` | Browser authentication |
| `GET /manage` | Current author's writing, including drafts and archives |
| `GET /manage/articles/new`, `POST /manage/articles` | Create an article |
| `GET /manage/articles/{id}/edit`, `POST /manage/articles/{id}` | Edit and change visibility |
| `GET/POST /manage/articles/{id}/delete` | Confirm and delete an article and its comments |
| `POST /articles/{id}/comments` | Guest comment on a public article |
| `GET /manage/articles/{id}/comments` | Author's comment moderation workspace |
| `POST /articles/{id}/comments/{comment_id}/status` | Author changes comment visibility |
| `POST /articles/{id}/comments/{comment_id}/delete` | Author deletes a comment |

Article visibility is `private` (default), `public`, or `archived`. Public routes return 404 for nonpublic articles even to their authors; use the management workspace to edit them. User deletion is restricted while they own articles. Deleting an article cascades to its comments.

## Security and operational limits

Browser sessions are signed, HttpOnly/SameSite cookies backed by the database, with an eight-hour lifetime. Sign-out revokes the server session. Loco authenticity tokens and origin checks protect all browser mutations, including sign-in and guest comments. The existing `/api/auth/` JSON endpoints retain their separate JWT behavior and are exempt from browser token checks.

Public pages and author pages use `Cache-Control: no-store` because they contain authenticity tokens. Content is escaped plain text; no raw HTML or Markdown rendering is enabled. Article titles are 1–200 characters, article bodies 10–100,000, commenter names 1–80, and comment bodies 1–2,000. HTTP form payloads are capped at 2 MB (including URL-encoding overhead).

Guest comments are limited to five valid attempts per minute per direct client IP. The per-process map holds at most 4,096 active IPs and refuses new clients when full; invalid CSRF requests cannot consume comment quota. Forwarding headers are ignored. Behind a reverse proxy, clients share the proxy's quota: configure an upstream client-aware rate limiter before an internet deployment. Multi-instance distributed limits, spam filtering, and an operational moderation queue are not included.

Development secrets and the demo account are local conveniences. Before any production use, supply a production config with random `SESSION_SECRET`/JWT secrets, HTTPS, a real database/backup policy, and mail configuration if using email auth. The demo task refuses production. This milestone does not deploy anything or claim production hardening is complete.

## Checks

Never run tests with a real database URL: `config/test.yaml` recreates and truncates its database.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-features -j 4 -- -D warnings -W clippy::pedantic -W clippy::nursery -W rust-2018-idioms
cargo test --locked --all-features -j 4
cargo build --locked -j 4
npm ci
npm run build:css
git diff --exit-code -- assets/static/app.css
```

Tests cover the existing auth API, real SQLite migrations and constraints, draft/publish/comment/moderation/deletion flows, author isolation, nested comment identity, CSRF rejection, stored HTML escaping, invalid forms, pagination, throttling, repeatable demo setup, and translated templates.

The normal test suite uses SQLite; CI also runs the integration tests on Postgres. Browser validation used Chromium with JavaScript disabled at desktop and mobile sizes. See the PR for verification evidence.

## Performance

See [the measured baseline and methodology](docs/performance.md). To repeat a diagnostic after starting the server:

```sh
python3 scripts/benchmark.py http://localhost:5150/articles/1 --pid <application-pid> --concurrency 8 --warmup 2 --duration 10
```

This measures DB-backed rendering, with no application page cache. It records latency percentiles, successful requests/sec, errors, and idle/loaded application RSS. The Python client runs on the same host and may limit throughput; this is a reproducible baseline, not a maximum-capacity result or a Ghost comparison.
