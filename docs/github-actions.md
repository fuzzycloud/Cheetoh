# GitHub Actions

Two workflows keep the application and its documentation reproducible. See [all workflow runs](https://github.com/fuzzycloud/Cheetoh/actions).

## Application checks

The [CI workflow](https://github.com/fuzzycloud/Cheetoh/actions/workflows/ci.yaml) runs on pull requests and pushes to `main` or `master`:

- Rust formatting and strict Clippy checks, using the verified Rust 1.98.0 toolchain.
- The test suite with Postgres and Redis services. Local tests default to SQLite.
- A clean Node 24 install and CSS compilation, followed by a check that the committed CSS matches.

The [getting started page](../README.md) has the equivalent local commands. Test configuration recreates its database; never run the suite against a database containing real data.

## Documentation publishing

The [Documentation workflow](https://github.com/fuzzycloud/Cheetoh/actions/workflows/docs.yaml) builds the site and checks its local links and fragment targets on every pull request and push to `main`. Only the default-branch build is uploaded and deployed to GitHub Pages. Pull requests have read-only repository permissions and cannot publish.

The deployment job uses the `github-pages` environment and the Pages/OIDC permissions required by GitHub. It publishes only the generated `site/` directory, never the application, configuration, or database files.

The public address is [fuzzycloud.github.io/Cheetoh](https://fuzzycloud.github.io/Cheetoh/). In repository **Settings → Pages**, the publishing source must be **GitHub Actions**. The first deployment happens after this workflow reaches `main`.

## Edit and preview

From the repository root:

```sh
npm ci
npm run build:docs
python3 -m http.server 8080 --directory .
```

To preview the project URL locally, create a symlink before starting the server:

```sh
ln -s site Cheetoh
```

Open `http://localhost:8080/Cheetoh/`. Remove the preview symlink with `rm Cheetoh` when finished. The generated directory and preview symlink are ignored by Git.

The build reads `docs/index.md` for the project homepage, `README.md` for the getting-started guide, and the selected pages in `docs/` directly. Update those files rather than generated HTML. The page list, section outlines, and link rewriting live in `scripts/build-docs.mjs`; styling lives in `docs/site.css`, and local artwork in `docs/images/`. New pages must be added to the page list. Repository-only documents remain on GitHub.
