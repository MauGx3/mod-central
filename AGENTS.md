# Agent guide

Mod Central is a desktop app for Windows, Linux and macOS that lists installed games
and shows where to find mods for each one. See [README.md](README.md) for an overview
and local development setup.

## Precedence

This file governs the lean software house pilot. It supersedes the historical commit
and orchestrator rules in
[docs/superpowers/plans/2026-12-25-mod-central.md](docs/superpowers/plans/2026-12-25-mod-central.md).

## Pilot roles

- **Factorio**: coordinator; triages requests, owns [the ledger](docs/agent/ledger.md),
  batches human approvals, never writes production code.
- **Planner**: writes specs and self-contained, verified ticket briefs from `main`
  using [the ticket template](docs/agent/ticket-template.md).
- **Builder**: takes one ticket at a time on an isolated branch from `main`, reads the
  repo first, opens a draft PR with proof; stays within outcome, allowed files,
  constraints, and budget; parks with notes if blocked.
- **QA**: independently verifies tests, CI, and UI/screenshot proof against
  acceptance criteria (no proof, no merge).
- **Reviewer**: performs a fresh-context diff audit against allowed files,
  product invariants, security, and edge cases.

Tickets remain Factorio's briefs unless a ticket allows committing a copy to the repo.

## Repository map

- `src-tauri/src/`: Tauri and Rust backend, including launcher scanning, matching and commands.
  The Rust package manifest is [src-tauri/Cargo.toml](src-tauri/Cargo.toml).
- `src/`: React and TypeScript frontend, built with Vite.
- `catalogue/`: hand-picked game and mod links in [catalogue/games.json](catalogue/games.json).
- `scripts/`: catalogue validation, release version checks and their tests.
- [docs/superpowers/specs/2026-12-25-mod-central-design.md](docs/superpowers/specs/2026-12-25-mod-central-design.md):
  approved product design.
- [CONTRIBUTING.md](CONTRIBUTING.md): catalogue rules and contribution process.

## Product invariants

- Never host, mirror, download or install mods.
- No accounts and no telemetry.
- Open only validated HTTPS links, and only through `open_link`.
- Label search links clearly; never present a search link as a confirmed page.
- One broken launcher must never stop scanning the others.
- Do not use `unwrap` or `expect` on external data.
- Launcher scanning is read-only.
- Keep [src-tauri/src/model.rs](src-tauri/src/model.rs) and [src/types.ts](src/types.ts) in sync.
- Make test fixtures work across Windows, Linux and macOS.
- Write UI text in sentence case.

## Verification

Run these commands from the repository root in this order.
`npm run build` must run before any Cargo command because Rust reads `dist/`,
the generated frontend output.

```bash
npm ci
npm test
npm run validate:catalogue
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

The npm scripts are defined in [package.json](package.json).
Attach command output to the draft PR, plus a screenshot or video for UI changes.
Report any check that was not run and why.

## Human approval gates

Only bubba can approve the following. Stop and ask before proceeding:

- Merging to `main`.
- Deploys, release tags and publishing.
- Scope changes.
- New dependencies.
- Any change to network access, Tauri capabilities or content security policy (CSP), or link opening.
