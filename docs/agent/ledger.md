# Software house ledger

This ledger is owned by **Factorio**. Only Factorio updates it.
See [AGENTS.md](../../AGENTS.md) and the [ticket template](ticket-template.md).

Allowed statuses: `Queued`, `In progress`, `In review`, `Waiting on user`, `Parked`, `Done`.

## Baseline

- `main` at [`4c67afd`](https://github.com/MauGx3/mod-central/commit/4c67afd94bcdbb4a44a5e5d25d253191cbe304f9)
  (full SHA `4c67afd94bcdbb4a44a5e5d25d253191cbe304f9`).
- [CI run 52779632245](https://github.com/MauGx3/mod-central/actions/runs/52779632245):
  Windows and Ubuntu jobs passed; macOS jobs were cancelled by the runner after 15 minutes with 0 steps.

## Tickets

| ID | Ticket | Status | Assignee | Base SHA | Branch/PR | Verified Head SHA | CI & Proof | Approval | Updated (UTC-3) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| MC-001 | Bootstrap lean software house conventions | Done | Builder | `4c67afd` | `cursor/mc-001-bootstrap-software-house-f2a3` / PR #3 (merged into `main` `073a17a`) | `55a5464` | Documentation checks recorded in the bootstrap PR; merged | Approved by bubba (merged) | 2027-01-01 09:27 UTC-3 |
| MC-002 | Add lockfile checks in `scripts/check-release-version.mjs` and tests | Waiting on user | Builder | `4c67afd` | `cursor/mc-002-release-version-lockfiles-a506` / draft PR #4 | `e5b9314` | Draft PR proof recorded | Pending bubba | 2027-01-01 09:27 UTC-3 |
| MC-003 | Enforce `cargo fmt --all --check` in CI and [README.md](../../README.md) | Waiting on user | Builder | `4c67afd` | `cursor/mc-003-enforce-rustfmt-ci-3dce` / draft PR #5 | `b1d6952` | Draft PR proof recorded | Pending bubba | 2027-01-01 09:27 UTC-3 |
| MC-004 | Add unit tests for [`src/format.ts`](../../src/format.ts) | In review | Builder | `073a17a` | `cursor/mc-004-format-unit-tests-94bc` / draft PR #6 | `874def2` | In independent QA & Review | Pending bubba | 2027-01-01 09:27 UTC-3 |
| MC-005 | Update AGENTS.md for five-bot workflow and sync ledger | In progress | Builder | `073a17a` | `cursor/mc-005-five-bot-workflow-and-ledger-5a58` / draft PR | — | Documentation checks in this PR | Pending bubba | 2027-01-01 09:27 UTC-3 |

## Decisions / Blockers / Lessons

Append-only. Add new entries at the end; correct an earlier entry by appending another one.

- 2027-01-01 02:21 UTC-3 — **Decision:** This pilot's rules in AGENTS.md supersede the historical commit and orchestrator rules in [docs/superpowers/plans/2026-12-25-mod-central.md](../superpowers/plans/2026-12-25-mod-central.md).
- 2027-01-01 02:21 UTC-3 — **Blocker:** Baseline macOS CI did not complete; see CI run 52779632245 above.
- 2027-01-01 02:21 UTC-3 — **Lesson:** Treat cancelled CI jobs as unverified, not as passing results.
- 2027-01-01 09:27 UTC-3 — **Decision:** Phase 1 now uses five live bots: Factorio (coordinator), Planner, Builder, QA, and Reviewer. AGENTS.md documents those roles; Factorio still owns this ledger.
