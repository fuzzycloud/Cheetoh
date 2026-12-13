---
governs:
  paths: []
  shapes: [decisions]
  verify: source
---
# Decisions

## 2026-12-08 — Keep Loco

- **Context:** This is a showcase and learning experiment; Rust is the user's daily driver.
- **Decision:** Keep Loco and upgrade to 1.4, already delivered in commit `28f960d`.
- **Rejected:** Replacing the backend with TypeScript for a hypothetical plugin ecosystem.

## 2026-12-08 — One service and server-rendered forms

- **Context:** Milestone #40 specifies Tera and the second brain prefers Tera for small Rust full-stack surfaces.
- **Decision:** Use Loco's Tera views, signed sessions and token CSRF, with compiled Tailwind/daisyUI assets. Do not require JavaScript for core flows.
- **Rejected:** Rebuilding the React starter as a second application.

## 2026-12-08 — Plans are tracked

- **Context:** The public milestone already describes all planned work; neither existing tracked plans nor an ignore rule were found.
- **Decision:** Track the implementation plan; it introduces no confidential or unannounced product scope.
- **Rejected:** not recorded

## 2026-12-08 — Database sessions and bounded guest writes

- **Context:** Authors need logout that revokes browser access; guests can comment without an account.
- **Decision:** Use Loco database-backed sessions and token CSRF. Limit comments to five per direct-IP minute in a bounded 4,096-entry per-process map. Public comments paginate at 50, moderation at 20.
- **Rejected:** Stateless author sessions that remain valid after logout; trusting arbitrary forwarding headers; unbounded comment rendering.

## 2026-12-08 — Benchmark scope

- **Context:** The project prioritizes memory and throughput, but no equivalent Ghost deployment is available.
- **Decision:** Record reproducible DB-backed local measurements and distinguish development builds, load-generator limits and required runtime processes. Do not claim superiority without an equivalent comparison.
- **Rejected:** Treating a framework's synthetic benchmark as the CMS's performance.

## 2026-12-08 — Respect Loco's authenticity-token lifecycle

- **Context:** Loco deliberately keeps a browser's signed CSRF cookie across sign-in/sign-out; session identity changes do not make that cookie stale.
- **Decision:** Use Loco's documented lifecycle. A stale token means one no longer paired with its valid signed cookie (expired, missing or replaced); an integration test proves that a replaced-cookie token cannot write. Database sessions independently revoke authentication on sign-out.
- **Rejected:** A custom identity-bound token mechanism outside the framework's documented API.

## 2026-12-08 — Atomic public comments and Unicode-aware forms

- **Context:** Fresh review found a publication-check/insert race and URL-encoding overhead exceeding the form cap for valid CJK text.
- **Decision:** Insert guest comments conditionally on public article visibility in one parameterized SQL statement. Permit bounded 2 MB form payloads for the 100,000-character article limit, validate Unicode whitespace in models, and preserve other fields when inputs are omitted.
- **Rejected:** An application-only pre-insert visibility check; a byte cap smaller than valid advertised content.

## 2026-12-13 — Static documentation on GitHub Pages

- **Context:** The user requested GitHub documentation, Actions, and a colophon following Chabarkhi's example.
- **Decision:** Render the existing Markdown with a build-time Marked dependency and a shared static HTML/CSS layout. Publish through GitHub Actions after merging to `main`, with read-only build checks on pull requests. Keep the colophon editorial and credit Fuzzy Cloud and Kunjan Dalal. No browser JavaScript, remote fonts, analytics, or third-party assets.
- **Rejected:** A separate documentation framework and duplicated copies of the existing guides for a seven-page site.

## 2026-12-13 — Give the docs a project identity

- **Context:** The user found the first documentation design too plain and explained that Cheetoh's name refers to speed, explicitly inviting original imagery.
- **Decision:** Add a dedicated homepage with a generated running-cheetah illustration, measured performance with visible caveats, publishing flow, and quick start. Give reading pages persistent navigation, heading-derived outlines, and adjacent-page links. Keep the static build and system fonts; imagery is checked in and served locally.
- **Rejected:** Treating the README as the landing page or introducing a client framework solely for visual design.
