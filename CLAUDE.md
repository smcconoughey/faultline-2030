# Working on Faultline 2030

- `main` is the only long-lived branch. Branch from `main`, open pull requests against `main`, merge into `main`. `rust-rewrite` was folded into `main` on 2026-12-19 and is blocked from being recreated; do not push to it or target it.
- Every push to `main` builds the desktop app and publishes it to the `desktop-latest` release (what the in-game updater installs). The game is desktop only; the old browser version is no longer built or published.
- Branches are deleted automatically once their pull request merges.
- `src/` stays because the desktop game's catalog, maps and models are exported from it: after editing it run `node tools/export-rust-catalog.mjs` (data, maps) or `node tools/export-rust-assets.mjs` (models, map assets) and commit the result.
- Tests and pull-request builds are opt-in: add the `run-tests` label to a pull request (or start the rust workflow by hand) to run them. Nothing runs on a pull request without it, and merges to `main` only build and publish.
