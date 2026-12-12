# The card

One page. It summarises `RULES.md` and never replaces it. Read it after every
interruption, with the latest entries of `RULINGS.md` and your own notes.

**The one idea:** a claim counts only when someone other than its author can re-run it.

## Laws (the product must never)

- L1. Answer anything outside the home network.
- L2. Show the screen or accept input before approval on the computer; or, in open
  mode (`--open`, design 05), before the phone has given the passphrase.
- L3. Run a session that is not visible on the computer and stoppable there at once.
- L4. Read, write or send files, other than its own certificate, key and log.
- L5. Store anything of the screen.

## Before you write

- The design is the authority. Where it is silent or wrong: stop that part, write the
  question (what, why, options, your lean), carry on only with what the answer cannot
  change.
- Make the wrong thing impossible, then test it. A law is a type first.
- Nothing that decides anything lives in code that cannot run in the workspace
  (design 00; as a standing rule it is proposed, Q5).
- No new library without a row in `DEPENDENCIES.md` and the lead's yes.

## While you write

- Pure functions; the clock is passed in. Say of each function: pure or mutates.
- A value with rules is a type that refuses impossible values.
- Fail loudly, naming the thing. No quiet defaults. No null for "unknown".
- Every number lives in the tuning place with its reason.
- Tags: `[DEBUG]` and `[WIP]` (none may remain), `[ASSUMED]` (listed in the report),
  `[SIGNOFF] <date>` (stays).
- Limits: line 100 characters, file 300 lines (test files 500), function 40 lines.
- One build at a time, through `./x`. Never remove a lock with a live build behind it.

## Tests

- Written against the design, never the code. Never bent to pass.
- Above each: the design row, `// BREAK: <what it must catch>`, hand-worked numbers.
- Direction, not size. No hollow clauses.
- Every edge crossed both ways. Everything arriving from the phone is also sent wrong
  on purpose (design 01, rows E; as a standing rule it is proposed, Q5).
- A test is a claim until `./x prove` shows its break turning it red.

## Before a merge

- A non-author audits: tests read against the design, the running program attacked
  from outside, extra breaks where a test looks weak. Any survivor: no merge.
- A second non-author reads the code itself: correct, well structured, clean (R9).
- Size limits, full tests, no `[DEBUG]` or `[WIP]`, protected documents unchanged.

## The report

Files changed; every `[ASSUMED]`; every number touched and why; every break with the
result seen after the last edit; what was not tested and why; what was left out.
"Not re-run" is never written as "confirmed".

## Protected

`RULES.md`, `CARD.md`, `RULINGS.md`, ruled designs. Only the lead edits them. If one
looks wrong, tell the lead.
