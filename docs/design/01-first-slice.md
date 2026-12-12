# Design 01: the first thin slice

State: **Ruled** (R7, 2026-12-12), with the leans under Open questions taken.

**Since then** (this page is kept as it was ruled; what differs now):
- R17: `allow` counts only with the four figures shown on the asking phone; the
  console's question says so. Askings are taken twelve a minute.
- A message from the phone is one of five kinds, of two lengths (`input.rs`), not "a
  kind and a position" only: scroll came with design 03, "show this part" with 04.
- At most 30 pictures a second (design 06), not 15.
- R16: only the code that holds the laws is proved with breaks, so "each row has its
  test and break" no longer holds for every row. The page's script is tested
  (`crates/core/tests/*.test.js`), which this page says it is not.
- The audit logs A1 to A9 this page cites were taken out of the rulings log (R16); they
  are in its history.
- The real screen has since been run by the owner (rulings O4 onward).

One thin path through every part: the phone asks, the computer approves, the phone sees
the screen and can move and click the pointer, the computer ends it. Everything else
waits.

## What the owner will see

1. On the computer, run the program in a terminal. It prints its address, for example
   `https://192.168.20.180:8443`, and waits.
2. On the phone, open that address. The first time, the browser warns about the
   self-made certificate, as it does for lan-share.
3. The page shows "Waiting for approval on the computer".
4. The terminal shows `192.168.20.198 asks to see and control this screen. allow / deny`.
5. On `allow`, KDE shows its own dialog asking which screen to share and whether to
   allow input. This dialog is KDE's and cannot be skipped in this slice.
6. The phone shows the screen. A touch moves the pointer there; a tap clicks.
7. The terminal shows one line for the live session. Typing `stop`, pressing Ctrl+C, or
   stopping the share from KDE's own tray icon ends it at once. The phone says so.

## Rows (each gets tests and breaks)

### Who may connect (L1)

| Row | Promise |
| --- | --- |
| A1 | A connection is answered only if its address is a private IPv4 address inside the one home network the program serves. |
| A2 | Any other connection is closed before a single byte of it is read. |
| A3 | IPv6 is not listened on. |
| A4 | The check is made on the address of the connection itself, never on anything the other side sent. |
| A5 | The program opens no outgoing connection, ever. |

### Asking and approving (L2)

| Row | Promise |
| --- | --- |
| B1 | A session has exactly these states: Asked, Approved, Live, Ended. It moves only forward. |
| B2 | Only `allow` typed on the computer moves Asked to Approved. Nothing the phone sends can. |
| B3 | Only KDE's own yes moves Approved to Live. |
| B4 | Before Live, no frame is sent and every input message is dropped. The record says how many, in the session's ending line. |
| B5 | `deny`, a closed KDE dialog, or 60 seconds without an answer moves to Ended. |
| B6 | One session at a time. A second request while one is Asked, Approved or Live is refused and logged; it never reaches the prompt. |
| B7 | An approval is for one session. A new connection always asks again. |

### Seen and stoppable (L3)

| Row | Promise |
| --- | --- |
| C1 | From Asked to Ended, the console shows the session with the phone's address and its state. |
| C2 | `stop`, `quit`, Ctrl+C, the phone closing the page, or KDE ending the share each move Live to Ended. |
| C3 | Ended means: the desktop session is closed first, so KDE itself takes away the screen and the input; then the connection is closed. |
| C4 | After Ended, no frame is sent and no input applied, even if one was already on its way. |

### What the phone may send (hostile input)

| Row | Promise |
| --- | --- |
| E1 | The only requests answered are: the page, and the one upgrade to a message channel. Anything else gets a short refusal and the connection is closed. |
| E2 | A request line or header over its limit, or malformed in any way, is refused without being interpreted. |
| E3 | An input message is exactly one fixed shape: a kind and a position. A message of any other length or kind ends the session. |
| E4 | A position is a point inside the screen, given as two shares from 0 to 1. A value outside that range cannot be made; the message counts as one of the wrong shape (E3). |
| E5 | Input messages faster than the limit are dropped, not queued. The record says how many, in the session's ending line. |
| E6 | Nothing the phone sends is ever used as a file name, a command, or a destination. |

### The screen (L5)

| Row | Promise |
| --- | --- |
| F1 | A frame exists in memory only, and only the newest one is kept. |
| F2 | If the phone is slower than the screen, older frames are dropped, never queued. |
| F3 | A frame is sent only to the one Live session. |

### Files and the record (L4, and Q2 if ruled)

| Row | Promise |
| --- | --- |
| G1 | The program's own folder holds at most: the certificate, its key, the log. |
| G2 | The key is created readable by the owner alone. |
| G3 | Every request, refusal, approval, denial, start and end is one line in the log with its time and the phone's address. The log never holds a frame or a position. |

## How it is put together

- **Page:** one HTML page with its script inside it. No outside resources.
- **Channel:** after the page loads, one message channel (WebSocket) over the same
  HTTPS connection carries frames to the phone and input messages back.
- **Picture:** each frame is one JPEG. No video codec in this slice.
- **Input:** through KDE's remote-desktop portal, which is what lets KDE show its
  dialog, show its tray icon, and take the input away again when the session closes.
- **Certificate:** made once with the `openssl` command, as lan-share does.
- **Addresses:** the computer's own networks are read from the `ip` command's output.

## Numbers (all go in the tuning place; all are starting values)

`[ASSUMED]` None is measured yet. Each is chosen to be safe, and is measured on the
owner's network before anything is said about how it feels.

| Tunable | Start | Why it exists |
| --- | --- | --- |
| Port | 8443 | Does not clash with lan-share |
| Seconds to wait for an answer | 60 | B5 |
| Longest request line and header block | 2,048 and 8,192 bytes | E2 |
| Input messages per second accepted | 120 | E5 |
| Frames per second, at most | 15 (30 since design 06) | Keeps a slow phone from falling behind |
| JPEG quality | 70 | Size against sharpness |
| Longest side of a frame sent | 1,600 pixels | Size against sharpness |

## What is built, and what is not (2026-12-12)

Built and tested: every row above, with a **practice desktop** in place of KDE. The
practice desktop is a drawn test card with a dot for the pointer. `--practice` runs the
program with it, so the whole path (HTTPS, the page, the channel, the prompt, touch to
pointer, stop) can be tried on a real phone before the KDE part exists.

Not built: `shell-desktop`, the KDE part. Until it is, the program shares only the test
card.

Changes made while building, by the lead:

- B4 and E5 said "logged"; they now say the count goes in the session's ending line, so
  a phone cannot fill the record by sending input.
- E4 said "refused"; a position outside the screen now ends the session like any other
  message of the wrong shape.
- A1 is narrower than first written: one network is served, not every network the
  computer is on. Containers and virtual machines on the computer's other private
  networks are turned away.
- The page's script is named by its SHA-256 in the answer's content-security policy.
- A request must name this program's own address as its host, and the channel must be
  opened from this program's own page. Both close doors that a hostile web page open on
  the phone could otherwise knock on.

## Changes after the audit (2026-12-12, rulings log A1)

Rows added or sharpened. Each has its test and its break.

| Row | Promise |
| --- | --- |
| A6 | The network served has a prefix of 8 to 32, so it cannot reach across several private ranges. |
| C5 | When what is typed on the computer comes to an end (the terminal closes, or there never was one), that counts as `quit`: with no keyboard nobody could stop a session. |
| C6 | `quit` tells the phone, then the door shuts for good; nothing is sent or answered afterwards. |
| C4 | Sharpened: a picture already waiting for a slow phone is thrown away when a later status is sent, so no picture can follow the ending. |
| E5 | Sharpened: the limit holds in any one second, not in seconds counted from fixed marks. |
| C7 | Ctrl+C, the terminal closing, or the system asking the program to end all count as `quit`: the phone is told and the record gets its lines. Whatever has not finished within 3 seconds is cut off, and a second Ctrl+C ends the program at once (R10). |
| E7 | A phone that breaks the channel's framing is still told why (status 16) before the door closes. |
| E8 | The whole request head must arrive within 5 seconds of the connection being made, however it is sent: a byte at a time, or nothing at first, earns no extra time. |
| G4 | Every refusal at the door is recorded, including a connection that sent nothing, too slowly, or not HTTPS. |
| G5 | Record lines that anyone on the network can cause without approval are rationed to 60 a minute; the rest are counted in one line at the start of the next minute. A session's own lines (allowed, live, ended) are never rationed. |
| E9 | A request made in plain HTTP is answered with a redirect to the same address over HTTPS, and nothing else. The redirect names this program's own address, never one the request gave. Added after the owner's first run on the phone (rulings log O1). |
| N1 | One address may hold 3 connections at once, within the 8 in all. A place is given back however its connection ends. |

Known limits, accepted for now:

- A device that takes several addresses on the network can still hold all 8 places.
  Stopping that needs approval before the first byte, which the design does not have.
- If the console's output is not being read (the program piped into something that has
  stopped reading), the program stands still: nothing is shown, so nothing moves, and
  `quit` does not get through. It fails closed, but it is a hang.
- A request before Live that is of the wrong shape is only counted (B4), not ended
  (E3). The lead reads B4 as "nothing from the phone is looked at before Live".
- The record is rationed, not capped: under a constant attack it grows by about
  10 KB a minute.

## Changes after the code review (2026-12-12, rulings log A2)

Fixed, each with its test and break unless marked:

- E5 sharpened again: only pointer moves are rationed. A press or a release always
  passes, because a dropped release would leave the button held on the computer.
- The page (not tested: no browser test exists yet, see below): gives back every
  picture it is sent, so a slow phone no longer fills up; a press or release throws
  away the move still waiting, so an older position cannot land after it; only the
  first finger counts; touches are measured inside the picture's border; the picture
  fits the visible screen on iPhones; the channel is tried again up to three times if
  it closes before the computer has said anything.
- The door reads and throws away what the phone is still sending before it closes, so
  the last status is not cut off (not testable on one machine; from reading). A test for
  it was written and removed: with the reading taken out, the test still passed on one
  machine, so it proved nothing.
- A key file left empty by a failed making is made again.
- Arguments that are not understood fail instead of printing help as if all were well.
- A status is a type of its own; its number is written in one place.
- A frame that needs no shrinking is no longer copied.
- The wall tests' own reading of Rust source now handles nested comments, escaped
  quotes and array types in signatures, and has tests of its own.
- `./x prove` fails when no break matches, and gives up on a test that hangs.

Carried forward to the next step, on purpose:

- **The desktop cannot be un-asked.** If KDE's question is left unanswered past the 60
  seconds, the thread asking stays blocked, and later approvals queue behind it. Safe
  (a late yes is closed at once) but stale questions would pile up. The KDE part needs
  a way to withdraw the question; it is designed with that part.
- **A decision still in `app`:** choosing the first network when none is named.
  (Reading the arguments has moved into the core, with tests.)
- **The frame rate is kept by a pause in `app`,** not decided by the desk.
- **Two names for a session's stages** (`Step` inside the desk, `Stage` on the console)
  and "frame" used for both a picture and a piece of the channel's framing.
- **Numbers still outside the tuning place:** the certificate's 820 days and one-day
  check, file modes, the test card's size and colours, the page's own numbers.
- **The record's ration counts minutes from fixed marks,** so two minutes' share can
  land in one second across a mark. The limit over any longer stretch still holds.
- **No test runs the page's script.** A browser test is the first thing to add once the
  page does more.

## What cannot be tested in the workspace

Everything in `shell-desktop`: that KDE's dialog appears, that frames arrive, that the
pointer moves, that closing the session really takes input away (C3, the desktop half).
For each, the slice ships a scripted check the owner runs once and pastes back. Until
then the report says "not run on a desktop", never "works".

## Not in this slice

Keyboard. Scrolling, dragging, right-click, pinch to zoom. Remembered devices or
skipping KDE's dialog. A pairing code or QR. More than one phone. Sound. Clipboard.
Choosing among monitors beyond KDE's own dialog. Installing as a web app. Starting at
login. Lower delay through a video codec.

## Open questions

- **D1.1 Is typing `allow` and then answering KDE's dialog one step too many?** The
  terminal prompt names the phone; KDE's dialog does not. Lean: keep both in this slice.
- **D1.2 JPEG pictures or a video codec?** JPEG is simple and has one small library; it
  uses more of the network and will feel a little behind on fast motion. Lean: JPEG
  now, measure, decide after.
- **D1.3 The HTTP and message-channel parsing is written here, not taken from a
  library** (see `DEPENDENCIES.md`). It is the part that faces hostile input, so it is
  small, pure, and gets the most breaks. Lean: written here.
- **D1.4 Skipping KDE's dialog on later sessions.** KDE can hand back a token that
  restores a session without asking. Its bug tracker shows this has been unreliable
  across restarts, and it weakens L2. Lean: not in this slice; a ruling before it is
  ever added.
- **D1.6 Will the iPhone's browser open the message channel to a self-made
  certificate?** Answered on the owner's iPhone, 2026-12-12: yes (rulings log O2).
  As first written: not known, and it cannot be tried in the workspace. Some browsers
  accept the page after the warning but still refuse the channel. It is the first
  thing the owner's scripted check tries. Fallback if it refuses: frames as one long
  HTTPS answer and input as small HTTPS requests; the rows above do not change.
- **D1.7 The channel's opening handshake needs a SHA-1 sum.** Taken from `aws-lc-rs`,
  which `rustls` already brings in, and kept inside `shell-net`; `core` only checks
  the request and is handed the sum.
- **D1.8 Ctrl+C.** Ruled (R10): it ends the session the clean way but never waits
  long. Built as row C7.
- **D1.5 What the tool is called on the command line.** Lean: `shitty-screen-share`.
