# Rules for shitty-screen-share

This is the one rules document. Part 1 is this project's own part. It rests on the
owner's base rules, "Coding and testing practices: a base for any project", as they
stood on 2026-12-12 (doc revision 15). Where Part 1 names "Part 2" it means those base
rules, whose copy was taken out of this file under R16 (see the end). Where the two
differ, Part 1 wins and says so.

The one-page summary is `CARD.md`. It never replaces this document.
Rulings are in `RULINGS.md`; `R4` below means ruling R4 there.

# Part 1: this project

## Roles

- **Owner:** Alex. Decides what the tool should do.
- **Lead:** Claude, in the owner's conversation. Plans, briefs, checks, merges, and is
  the only writer of the protected documents.
- **Reviewer:** an agent the lead starts, one per feature since R16, that reads the
  code for correctness, structure and cleanliness and attacks the running program
  (before R16: an auditor and a code reviewer per step, R7 and R9). The owner may ask
  for more, as for the big reviews of 2026-12-13.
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
| L2 | A picture reaches the phone only as an `Outgoing`, and an input reaches the pointer only as a `PassedInput`. Only the desk can make either, and it makes them only for a live session, which exists only after `allow` is typed with the four figures shown on the asking phone (R17) and the desktop has said yes. In open mode the desk approves at once a phone that asks, and a phone can ask only if its request carried the passphrase: the door reads no request further without it. |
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
- Since R16 only the code that holds the laws is proved with breaks: the door, the
  request, the passphrase, what a phone may send, and the desk. Other tests still name
  what they must catch, and a reviewer may break the code by hand to check one.
- Since R16 one reviewer reads and attacks each feature, where there were two (R7,
  R9); the owner may ask for more, as for the big review of 2026-12-13.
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

# Part 2: the base rules

The base rules are the owner's own document, taken on unchanged where Part 1 does not
say otherwise. The copy that stood here was removed under R16 to keep this file short;
it is in this file's history (commit `86e9735` and before).
