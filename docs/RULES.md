# Rules for shitty-screen-share

This is the one rules document. Part 1 is this project's own part. Part 2 is the base
rules, copied whole and unchanged from "Coding and testing practices: a base for any
project" as it stood on 2026-12-12 (doc revision 15, pending suggestions left out).
Where Part 1 and Part 2 differ, Part 1 wins and says so.

The one-page summary is `CARD.md`. It never replaces this document.
Rulings are in `RULINGS.md`; `R4` below means ruling R4 there.

# Part 1: this project

## Roles

- **Owner:** Alex. Decides what the tool should do.
- **Lead:** Claude, in the owner's conversation. Plans, briefs, checks, merges, and is
  the only writer of the protected documents.
- **Auditor:** an agent the lead starts, one per step (R7).
- **Code reviewer:** an agent the lead starts, one per step, that reads the code for
  correctness, structure and cleanliness (R9).
- **Worker:** an agent the lead starts only when the owner has said so.

## What is being built

A program for the owner's computer (KDE Plasma on Bazzite) that lets the owner's phone,
in its browser, see the computer's screen and control its pointer and keyboard, on the
home network only (R1, R2).

## Laws

What the product must never do. Ruled in R4, in these words.

- **L1.** It never answers anything outside the home network.
- **L2.** No screen is shown and no input accepted until approved on the computer. In
  open mode, which is chosen only when the program starts, the phone's passphrase
  approves in place of a person (ruling R13, design 05).
- **L3.** A session is always visible on the computer and can be stopped there at once.
- **L4.** It never reads, writes or sends files.
- **L5.** Nothing of the screen is stored.

Following principle 1, each law is first a shape in the code, and only then a test:

| Law | The shape that makes it impossible |
| --- | --- |
| L1 | Request handling takes a `LanPeer`. The only way to make one is the address check. No shipped part names anything that opens an outgoing connection. |
| L2 | A picture reaches the phone only as an `Outgoing`, and an input reaches the pointer only as a `PassedInput`. Only the desk can make either, and it makes them only for a live session, which exists only after `allow` is typed and the desktop has said yes. In open mode the desk approves at once a phone that asks, and a phone can ask only if its request carried the passphrase: the door reads no request further without it. |
| L3 | Every change of a session's stage comes out of the desk together with the line that shows it on the console. When the keyboard goes away, the session is ended. This law is kept by tests more than by shape. |
| L4 | File access exists in one module, which can name only the program's own three files. No other part may name the file system. |
| L5 | A frame is a type with no way to turn into bytes on disk; the file module takes only record lines. |

Ruled reading of L4 (R7): the program keeps three files of its own, in one folder of
its own: its HTTPS certificate, the key for it, and its log. L4 means "never reads,
writes or sends any file but those three". It runs two commands to do its work:
`openssl`, which writes the certificate and key, and `ip`, which lists the computer's
networks.

## The record (R7)

The record of who asked, what was refused, what was approved, and when sessions started
and ended is always on. It never holds a frame or a pointer position. Debug logging is
off by default. This replaces the base rule "logging is off by default" for the record.

## Proving tests, the lighter way (R7)

This replaces "Proving tests" and steps 2 to 5 of "Audit before merge" in Part 2. The
aim is the owner's: a cycle takes minutes, and every test is still shown to mean
something.

- Every test names its break in a comment above it: `// BREAK: <what it must catch>`.
- Breaks are one line each in `breaks/breaks.txt`: the file, the text to find, the text
  to put in its place, and the test that must go red.
- `./x prove` applies each break in turn, runs only the test it names, and restores the
  file. It prints RED (proven), SURVIVED (the test means nothing yet: fix the test) or
  BROKEN (the break did not compile: fix the break). It checks at the end that every
  file is back as it was.
- A step merges when every break is RED and the full suite is green on restored files.
- The auditor reads the tests against the design, attacks the running program from
  outside, and adds breaks of their own only where a test looks weak. Any survivor is
  fixed before the merge. There are no widening rounds.
- Dropped: a patch file and a note per break, hashing files around each break, a full
  suite run per break, the fixed count of auditor breaks, the seeded sample of old
  tests.
- Kept from Part 2: a crashed or uncompiled run is never reported as caught; nothing
  ships from a tree with a break applied (`./x prove` refuses to start on a tree with
  uncommitted changes, puts each file back as it was, and checks at the end that the
  tree is unchanged).

## Size limits (R4: the lead sets them, within reason)

A merge is blocked by:

- a line over 100 characters;
- a source file over 300 lines, tests not counted (tests live in their own files, which
  may run to 500);
- a function over 40 lines.

These replace the base figures of 200, 300 and about 30. Reasons: 100 is what Rust's
own formatter produces; Rust `match` blocks make 30 lines tight.

## Build commands and machine limits

All builds and tests go through one wrapper, `./x`, which takes a lock so that only one
runs at a time.

| Command | Does |
| --- | --- |
| `./x check` | Formatting, the linter with warnings as errors, then every test |
| `./x test` | Every test |
| `./x build` | The program, at `target/release/shitty-screen-share` |
| `./x prove [words]` | Every break in `breaks/breaks.txt`, or those whose test or file name holds the words |

- The lead's workspace has 2 cores, Rust 1.97, no desktop and no PipeWire. It builds
  and tests everything except the KDE part. A full `./x prove` takes about ten minutes
  there; `./x check` about one.
- The owner's computer is the only place the KDE part can run. The owner runs its
  scripted checks from time to time (R7); until then such work is reported as "not run
  on a desktop".
- GitHub builds and tests every push (R5). Pushes are batched (R6).

## Outside libraries

`DEPENDENCIES.md` is their one home. A library is checked as written there before use,
and one that would be used thinly is written here instead (R4).

## Protected documents

`docs/RULES.md`, `docs/CARD.md`, `docs/RULINGS.md` and everything in `docs/design/` that
is marked "Ruled". Only the lead edits them. Where sealed copies live is open (Q6).

## Base rules that this project changes or has not started using

- **Changed:** the size limits, above.
- `[ASSUMED]` **Not used yet** (Q7): "Deterministic: the same seed replays the same run",
  "Extensible by instance", "Tuning is measured", the statistical-test rule and the
  known-failures list. Nothing in the first slices has chance, a family of behaviours,
  or old code being replaced. Each starts to apply the day its subject appears. The
  clock is still passed in, and tunables still live in one place with their reason.

## Open questions

Nothing here is built on until ruled. Each has the lead's lean.

- **Q5. The four suggestions laid in the base document** (thin wall; every dependency
  has a home; hostile input is a behaviour; attack from outside first). Until accepted
  there, they bind only where a ruling already says the same: dependencies (R4).
- **Q6. Where do sealed copies live?** The lead has no lasting storage outside the
  repository. Lean: a hash of each protected document is written into the rulings log
  whenever one changes, and the check before a merge compares against the log.
- **Q7. The "not used yet" list above.**

---

# Part 2: the base rules, unchanged

## How to use this

This is a project-neutral version of the rules built up on the settlers mod. Copy it into a new project as its rules document, then fill in the parts marked **Per project**.

It assumes three roles. They can be people or AI agents, and one person can hold more than one:

- **Owner:** decides what the thing should do. Makes rulings.
- **Lead:** plans, writes briefs, checks work, merges. The only writer of the rules.
- **Worker:** implements one brief at a time and reports exactly.

Everything in it follows from one idea: **a claim counts only when someone other than its author can re-run it.** That applies to "the tests pass", "this test would catch that bug" and "the owner agreed to this" alike.

**Per project:** the laws of the domain (what the product must never do), the size limits, the build commands and machine limits, and the names of the protected documents.

## Principles

1. **Make the wrong thing impossible, not forbidden.** Where a write, a read or a dependency is not wanted, shape the code so it does not compile. A test that polices it afterwards is the fallback, not the plan.
2. **Design first, and the design is the authority.** Code and tests are both checked against the written design. When the design is silent or wrong, the question goes back to whoever owns it; nobody builds on their own answer.
3. **Tests are proven, not trusted.** A test earns its place when a deliberate break of the code turns it red. Until then it is a claim.
4. **The author does not grade their own work.** Before a merge, someone who did not write it reads it and tries to break it.
5. **Added, not edited in.** A new behaviour is a new instance in its own file. If adding one thing means touching several existing files, the design is wrong.
6. **No number without a home.** Every tunable lives in one tuning place with its reason. None is chosen by eye, and none is chosen to make a test pass.
7. **Say exactly what was done.** Reports claim only what was run after the last edit, and list what was not tested. "Not re-run" is never written as "confirmed".
8. **Rulings are written down before they are acted on.** Every decision by the owner is logged with its date and the owner's words, then applied to the documents it changes.

## Code

### Shape

- **Boundaries are read-only or immutable.** State changes in one narrow, named place per kind of state; everything else returns what happened.
- **Boundaries speak your own narrow types**, never general collections, so no cast reaches a mutator.
- **A value with rules is a type.** When a value, or values that travel together, carry rules of their own, they become one small immutable type. It refuses impossible values when made, and the maths about it lives on it and nowhere else. Signs one is missing:
  - two values always passed side by side;
  - the same sums on the same values in more than one file;
  - a bare number with a meaning, a unit or a range (a share from 0 to 1, a count of ticks);
  - an absent value that means something;
  - a type borrowed for another job (an id used as a sorting key).
- **Functional first.** Pure functions wherever possible, with clock and chance passed in. A function that both computes and writes is split. Every function says whether it is pure or mutates.
- **Deterministic.** The same seed replays the same run. No hidden clock, no hidden random source, no dependence on arrival order.
- **Extensible by instance.** Families of behaviour are found through a list generated at build time. Adding a member touches no existing file.
- **A rewrite sits beside the old code**, in separate modules, so a wrong read or write between them does not compile. The old code is frozen.
- **One name, one meaning.** Two names for one idea, or one name for two, is a defect.
- **Fail loudly.** A missing instance, a typo in a key, an impossible value: each stops with a message naming the thing. A quiet default hides the bug.
- **Null never means "unknown".** An absent value is a named case of a type.
- **Logging is one-way out**, off by default, and never a channel back into the logic.

### Comments and tags

Comments give the reason, never the history of the work. Every public thing has a contract: what it promises, what it reads, what it may not read. Four tags are written as you go:

| Tag | On what | At the end |
| --- | --- | --- |
| `[DEBUG]` | Every temporary thing: what, why, when to remove | None may remain |
| `[WIP]` | Wherever work stops unfinished: done, left, next step | None may remain |
| `[ASSUMED]` | Anything chosen without a ruling, including a starting value: what, where you looked, what would change it | Listed in the report |
| `[SIGNOFF] <date>` | A line that implements an owner ruling | Stays |

### Restraint

Each principle can be overdone. These are the limits that proved useful:

- Do not copy the whole state on every step in the name of immutability. One record that changes in one guarded place is enough.
- No wiring frameworks (event buses, annotation magic). They hide who calls whom.
- Do not split a tiny function by reflex. Split computing from writing when it buys testability.
- Do not wrap a value in a type when it is used in one place and has no rules.
- Do not build what nothing reads yet. A slot for a later feature is added with the feature.

### What blocks a merge

- **Per project:** size limits. Ours were a line over 200 characters, a file over 300 lines, a function over about 30 lines.
- A number outside the tuning place, or a tunable nothing reads.
- A public thing without a contract.
- Commented-out code. A `[DEBUG]` or `[WIP]` tag left in.
- The rules documents not matching their sealed copies.

## Tests

- **Written against the design, never against the code.** The test says what the design promises; the code is then made to keep the promise.
- **Never bent to pass.** If a test fails, the code or the design is wrong. If the design changed what the test measured, that goes back to the lead as a question; the test is not edited quietly.
- **Direction, not size.** A test of an effect checks which way it moves. No test pins a tunable magnitude, so tuning never breaks tests and tests never freeze tuning.
- **A statistical test carries its own precondition**, so it cannot pass because nothing happened.
- **Every test names its break.** Above each test: the design row it covers, `// BREAK: <what it must catch>`, and hand-worked arithmetic for any expected number.
- **No hollow clauses.** No always-true assertion, no constant probe, no early return standing in for "not exercised".
- **Architecture is tested too.** Module dependencies, public surfaces and forbidden types are checked by tests that walk the real code. They carry no allow-lists.
- **Build inputs are declared.** If a test reads build files or generated lists, the build must know, or the test is skipped as up to date when only those change. We found this the hard way.
- **Small packages.** About 15 to 20 tests at a time, each package audited before the next.
- **Edges are tested both ways.** Any behaviour that crosses a boundary of the system (loaded and unloaded, online and offline, before and after a restart) has a test crossing it in each direction.

## Proving tests

A **break** is a small deliberate change to the production code that makes it wrong in one specific way. A test is proven when its break turns it red.

1. **Write the break as a record that can be re-run.** One patch file and one note per break: what it breaks, which test must go red, who wrote it, the result seen.
2. **Apply it, run the full suite, restore.** Never a filtered run for the final result: a break can be caught by the wrong test, or by none.
3. **Check the file fingerprints.** Hash the files before applying and after restoring. "Not applied" and "not restored" are results of their own.
4. **Read the outcome strictly.** There are four:

| Outcome | Meaning | What follows |
| --- | --- | --- |
| RED by the intended test | The test catches the bug | Proven |
| RED by another test only | Something catches it, the intended test does not | Fix the intended test |
| SURVIVED | Nothing catches the bug | A missing or hollow test: write it |
| BROKEN | The break did not compile or the run crashed | Not a result. Rewrite the break |

**Rules that kept this honest**

- A crashed or uncompiled run is never reported as survived or as caught.
- An author's record is "claimed" until someone else re-runs it.
- After any proof run in a tree, rebuild before shipping from it. We once nearly shipped a build with a break still applied.
- Stale records are retired or re-pointed when the code moves; they are not left to rot as BROKEN.

**The kit.** On a small machine the breaks run one at a time. On a large one, a runner copies the tree once per break and runs them side by side. Ours takes a zip holding a snapshot of the tree and the list of breaks, prints a heartbeat, cuts off a stuck run, resumes after an interruption, and bundles the results. The same runner handles long measurement runs. It is worth building early.

## Audit before merge

Nothing merges on the author's word. The auditor is someone who did not write the code or its tests.

1. **Read the tests against the design**, not against the code.
2. **Write about 10 breaks of your own**, aimed at what the design promises. The author's breaks show what the author thought of; yours find what they did not.
3. **Run them against the full suite.**
4. **Apply the bar.** Two or more survivors: no merge. The audit widens to one break per branch of what changed, and the author gets one list of every survivor, not a round per handful.
5. **One survivor:** fix it, prove the fix with its break, then merge.
6. **Before the merge itself:** size rules, full tests, a search for leftover `[DEBUG]` and `[WIP]` tags, the rules documents checked against their sealed copies, and the known-failures list compared so nothing new has gone red.

An author proves the tests for what changed plus a seeded random sample of the rest. Anything not re-run is reported as "not re-run".

## Working with AI workers

These rules exist because agents restart, lose context, over-claim and fill gaps with their own design. Each rule answers one of those.

### The brief

One brief per task, in a file in the worker's own copy of the project. It holds:

- **What to read first:** the rules document whole, its one-page card, the latest rulings, the design sections that apply, the code to study.
- **What to build**, in the design's terms, and the owner's own words where the task came from them.
- **What is not in this step.** As important as what is.
- **The tests expected**, as behaviours, each needing a break.
- **How to work:** the build commands, the machine's limits, the notes file, the tags.
- **What the report must contain.**

Keep each step small enough to audit in one sitting. A large piece of work is cut into steps, each merged before the next is briefed.

### While working

- **Own tree.** Each worker has its own copy and touches nothing else. An untouched base copy sits beside it for diffs.
- **Progress notes after every step:** done, running (the exact command), next. Another agent must be able to pick up from the notes and the code alone.
- **After any interruption:** re-read the card, the latest rulings and your own notes; check nothing is still running and no break is still applied.
- **A design change comes back to the lead first.** Anything the design or the rules do not say, or say differently, goes into a questions file: what, why, the options, your lean. The worker stops that part and carries on only with work the answer cannot change.
- **"Propose" is the one exception.** Where the brief says so, the worker builds its lean, tags it `[ASSUMED]` and lists it. This kept work moving without letting design drift in unseen.
- **Shared machine, shared manners.** One build at a time through one wrapper that takes and releases a lock. A pause between runs in any loop. Never remove a lock with a live build behind it.
- **Never edit a test to make it pass. Never choose a number to make a test pass.**

### The report

Plain and exact: files changed; every `[ASSUMED]`; every number touched and why; every break with the result seen after the last edit; what was not tested and why; what was left out. Nothing is claimed that was not run after the last edit.

## The lead

- **Plans first.** Keeps the designs short, strict and in step with the rulings.
- **Is sceptical of reports.** Verifies, or says "the worker reports". Relays to the owner only what a report or the code actually says.
- **Reads the code personally** before a merge that matters, and says what was read and what was not.
- **Corrects its own mistakes in the log.** A wrong statement to the owner is corrected in writing, with the right figure.
- **May write small or important fixes directly**, under the same proof rules as anyone.
- **Runs few workers at once** (ours: at most three), and every message to a worker points at the rules and the rulings log.
- **Tells the owner what is assumed.** Anything built on a recommendation the owner has not ruled on is said to be so.

### The rulings log

One append-only file. Each entry has the date and time, the owner's words quoted, and the lead's reading of them marked as a reading. The order is always: log the ruling, then change the documents it affects. Corrections and audit outcomes go in the same log.

### Protected documents

The rules, the one-page card, the rulings log and the ruled designs are read-only for everyone but the lead. Ours are locked at the file-system level, with sealed copies kept outside the project and a check that compares them before every merge. Workers never edit, move or delete them. If one looks wrong, they tell the lead.

### One document, kept tidy

All standing rules live in one document, with a one-page card that summarises it and never replaces it. After every addition it is checked for contradictions. Open questions have their own section, and nothing in that section is built until ruled.

## Delivery and measurement

- **Tuning is measured.** Numbers are chosen by running many seeded cases and reading the spread. A target is a measured band, never a guarantee.
- **A measurement is not a test.** A study prints figures for a person to judge. It asserts nothing, so it cannot quietly become a reason to pick a number.
- **Keep a known-failures list** while old code is being replaced, and compare against it on every full build. The count staying the same is not enough; the names must match.
- **Every build that ships is rebuilt clean and checked**, never taken from a tree that has just been used for proofs.
- **What ships carries its documents:** one current version of each, superseded versions in an archive, an index giving each document's state, and a check by a non-author against the rulings log.
- **No backwards compatibility until asked for.** While the shape is still moving, a change of saved shape bumps the version and old data is refused whole. Migrations are written when someone needs them.
- **Screens and output are held to the same standard as code:** every figure has its unit and "per what"; one name has one meaning; beliefs are marked as beliefs; numbers are rounded, not cut; the words are checked against the code that produces them.

## Starting a new project

- [ ] Write the project's **laws**: the few things the product must never do, in plain words.
- [ ] Copy this document in as the rules. Fill in the size limits, build commands and machine limits.
- [ ] Write the one-page card from it.
- [ ] Start the rulings log with the first decisions, dated, in the owner's words.
- [ ] Lock the rules, the card, the log and the designs; keep sealed copies outside the project.
- [ ] Write the design for the first slice before any code. List its open questions separately.
- [ ] Set up the module walls and their architecture tests before the first feature ("slice 0").
- [ ] Set up one build wrapper with a lock, and the folder for break records.
- [ ] Build the proof runner early, even a simple one.
- [ ] Build one thin end-to-end slice next, through every layer, before widening.
- [ ] For every later step: brief, build, report, audit by a non-author, merge, log.

### What to adapt, and what not to

The laws, the limits and the tooling are the project's own. The parts that should survive unchanged are the ones that make claims checkable: tests against the design, a break for every test, a non-author audit with a fixed bar, exact reports, and rulings written down before they are acted on.
