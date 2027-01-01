# Ticket template

Copy this template for each ticket, named as a file `MC-NNN-<slug>.md`.
If the ticket allows it to be committed, store it at `docs/agent/tickets/MC-NNN-<slug>.md`
(a path convention; the directory is created when the first ticket is committed).
Only Factorio changes ticket status in the [ledger](ledger.md).

---

# MC-NNN: <title>

| Field | Value |
| --- | --- |
| ID | MC-NNN |
| Title | <title> |
| Repo | MauGx3/mod-central |
| Base SHA | <full SHA of main> |
| Branch | <branch name> |
| Status | Queued |

Allowed statuses: Queued, In progress, In review, Waiting on user, Parked, Done.

## Outcome & acceptance criteria

<Describe the outcome the user or project gets.>

- [ ] <Observable acceptance criterion>

## Non-goals

- <What this ticket must not do>

## Allowed & forbidden files

- Allowed: <exact list of files that may change>
- Forbidden: <files or areas that must not change; every file not allowed is forbidden>

## Verified context

<Facts checked at the base SHA, with file paths and references. Separate assumptions from verified facts.>

- <Verified fact and how it was checked>

## Verification commands & expected results

| Command | Expected result |
| --- | --- |
| <command> | <expected result> |

## Required proof

- Command output for each verification command, tied to the head commit.
- Screenshot or video for UI changes.
- <Any additional proof, or "None">

## Open human decisions

<Decisions only bubba can make, or "None".>

- <Decision>

## Stop-and-ask conditions

- A change needs a file outside the allowed list or changes the ticket's scope.
- An action requires human approval under [AGENTS.md](../../AGENTS.md).
- The base state or verified context differs from this ticket.
- <Ticket-specific conditions>

## Budget

- Time: 90 min
- Attempts: 3
- Review rounds: 2

If any budget is exceeded, park the ticket and record what was done, what remains and why it stopped.

## Handback

<Filled in by Builder.>

- Branch and draft PR:
- Head SHA:
- Verification and proof:
- Unspecified design decisions made:
- Alternatives considered:
- Remaining issues or notes:
