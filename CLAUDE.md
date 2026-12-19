# Working on Faultline 2030

- `main` is the only long-lived branch. Branch from `main`, open pull requests against `main`, merge into `main`. `rust-rewrite` was folded into `main` on 2026-12-19 and is blocked from being recreated; do not push to it or target it.
- Every push to `main` builds the desktop app and publishes it to the `desktop-latest` release (what the in-game updater installs), and deploys the browser version to GitHub Pages.
- Branches are deleted automatically once their pull request merges.
- After editing `src/*.js` or `art/`, run `node tools/build.mjs` and commit the rebuilt `index.html`; the Test workflow checks that it matches.
- Tests and pull-request builds are opt-in: add the `run-tests` label to a pull request (or start the Test / rust workflows by hand) to run them. Nothing runs on a pull request without it, and merges to `main` only build and publish.
