# Contributing

This repository is governed by `adr`. What the code does is a decision the owner answered.

1. Read `adrdom/state/brief.md`, then run `adr show`.
2. A change that follows a current decision: open a pull request with a test that carries `adr: <id>`.
3. A behaviour no decision covers: write the question in the shape the brief gives and open an issue with it. A pull request for it is closed as a finding.
4. Before pushing: `cargo test --all-features && adr check`.

Commit messages: imperative, present tense, prefixed `feat`, `fix`, `refactor`, `test`, `docs`, `chore` or `infra`.

## The page of `adr serve`

The page is in `ui/`: React and Mantine, built into `assets/page/`, which the binary holds. Building `adr` takes no Node; changing the page does.

1. `cd ui && npm ci`
2. Change `ui/src`. A status, a move, a finding or a change is computed in Rust (`src/commands/serve/page.rs`) and only drawn here; its types are written by `ADR_WRITE_TYPES=1 cargo test the_page_types`.
3. `npm run check && npm run build`, and commit `assets/page` with the change: CI builds it again and fails when it differs.

What Mantine has is not written again, and `ui/src` holds no style: `npm run check` holds both.
