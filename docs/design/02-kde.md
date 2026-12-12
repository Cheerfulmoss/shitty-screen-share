# Design 02: the KDE part

State: **Ruled** (R11, 2026-12-12), with the leans under Open questions taken. Step 2a
(the probe) is built and was run by the owner: 8 of 8 (rulings log O3). Step 2b is built
and has been run by the owner since (O4 onward): the share, the pointer, scrolling and
a second session in one run all work on the owner's desktop.

**Since then**: the desktop is asked for no more than 30 frames a second, only the
newest waiting frame is taken, and it is copied before the lock is taken, not under it
(second big review, 2026-12-13; not yet tried on the desktop). Where the page below
says this part has not been run, that was true when it was written.

This is the part that turns practice mode into the real thing: the phone sees the real
screen and moves the real pointer. It is also the one part the lead cannot run: the
workspace has no desktop, and cannot even build the screen-capture library. So the
step is cut in two, and the first half exists only to find out, on the owner's
computer, whether KDE does what this design assumes.

## How KDE lets a program see the screen and move the pointer

On Wayland no program may read the screen or move the pointer by itself. It asks the
desktop through the "portal", and KDE asks the person:

1. The program asks the portal for one session that covers both the screen and input.
2. KDE shows its own dialog: which screen, and whether to allow control.
3. On yes, KDE hands over a handle to a video stream of that screen, and accepts
   pointer movements and button presses for as long as the session is open.
4. While the session is open, KDE shows its own indicator in the system tray, from
   which the person can end it.
5. When the session is closed, by either side, the stream stops and input is refused.

That fits the laws well: L2 and L3 are also enforced by KDE itself, not only by this
program.

## Step 2a: a probe the owner runs once

A second small program, `sss-probe`, built from the same `shell-desktop` part that the
real program will use. It talks to nobody on the network. Run in a terminal on the
computer, it does this and prints one line for each, ending in PASS or FAIL:

| Line | What it shows |
| --- | --- |
| P1 | The portal answers, and which version of screen sharing and remote control it speaks. |
| P2 | KDE's dialog appeared and was answered (the owner picks a screen and says yes). |
| P3 | The stream KDE gave: its size, and the layout of its pixels. |
| P4 | 60 frames arrived, how long that took, and whether each had the size promised. |
| P5 | One frame turned into a JPEG, and its size in bytes. (Shown nowhere, stored nowhere.) |
| P6 | The pointer moved in a small square around the middle of the screen. The owner watches and answers `y` or `n`. |
| P7 | The session closed; a frame asked for afterwards did not come. |
| P8 | A second session asked for and then withdrawn before answering: KDE's dialog went away by itself. |

The owner pastes the output back. Every later decision in this design that says
"assumed" is settled by a line of the probe.

### What reading KDE's own source showed, before the probe was run

The code reviewer read the source of KDE's portal and window manager (not run here):

- **KDE offers no choice of screen in a remote-control session.** With one monitor it
  shares that monitor. With several, it shares them all as one wide picture, unless the
  program asks for several streams. So K1's "one screen" does not hold as written on a
  computer with several monitors. See D2.6.
- **A pointer position on the far edge is refused.** Positions must be inside the
  screen, the last point not included. Step 2b keeps positions inside.
- **KDE says nothing when it cannot move the pointer.** So only the owner's eyes can
  confirm P6, which is why the probe asks.
- **The portal's version numbers come back even when there is no portal.** P1 therefore
  asks the portal a real question (what it offers) and does not trust the versions.

## Step 2b: the real desktop in the program

`shell-desktop` takes the practice desktop's place behind the same three interfaces
the core already has (`Desktop`, `Screen`, `Hands`). `--practice` stays, for trying
things without KDE. Without it, the program shares the real screen.

### Rows

| Row | Promise |
| --- | --- |
| K1 | The program asks KDE for one screen, with the pointer drawn into the picture, and for the pointer only: no keyboard, no touch, no clipboard. |
| K2 | KDE's dialog is shown for every session. No token to skip it is asked for, kept or used. (L2) In open mode (design 05, row O7) it is shown once, when the program starts, and the share it grants is kept until the program is quit; still no token. |
| K3 | A touch at a share of the picture lands on the same share of the shared screen, whatever that screen's size, scaling or place among several monitors. |
| K4 | A press is the left button going down; a release is it going up. If a session ends while the button is down, the button is let up first. |
| K5 | A frame from KDE becomes a picture only if its size and byte count agree with what the stream said: neither too few bytes nor more than its rows can account for. Anything else is dropped and counted, never guessed at. A buffer that carries no picture at all is passed over. |
| K6 | Closing the session (C3) is asked of KDE and waited for at most 2 seconds. If KDE has not confirmed by then, the program says so on the console and tells the owner to quit it: quitting drops the connection to KDE, which ends the session on KDE's side whatever state it was in. (As first written, the program dropped the connection itself; the portal library shares one connection for the whole program, so only quitting drops it.) |
| K7 | If the person does not answer KDE's dialog within the 60 seconds (B5), the question is withdrawn: the dialog goes away. No question is ever left on the screen for a session that has ended. |
| K8 | If KDE ends the session (the tray icon, logging out, the screen going away), the program's session ends at once (C2). |
| K9 | Nothing from the phone reaches KDE except a position inside the shared screen, or how far to scroll, and one of four kinds: move, press, release, scroll. (E6; scroll added by design 03) |
| K10 | A phone that goes without a word (its Wi-Fi gone, the phone asleep) is asked every 2 seconds whether it is there and counts as gone after 6 seconds of silence, so its session ends and a held button is let up (K4). |
| K11 | What the owner types, and being asked by the system to stop, goes ahead of anything a phone sent. What phones send waits in a line of 64; past that the phone itself is made to wait. A phone that floods can neither delay `stop` nor fill memory. (L3) |
| K12 | Every question to KDE has a time limit: 1 second for an input, 2 for closing, 10 for the rest. An input KDE does not take ends the session, with the reason on the console. A screen whose frames fail, or are all unusable, ends the session with the reason too. |

### What changes in the core

- `Desktop::open` gains a way to withdraw the question (K7). This closes the item the
  code review carried forward: a desktop that cannot be un-asked.
- The sums of K3 and the checks of K5 are pure and live in the core, with tests and
  breaks, so that the part that cannot be tested here decides nothing.

### What cannot be tested in the workspace

Everything in `shell-desktop`. It is compiled by GitHub's build on every push, which
shows that it builds and nothing more. What it does is shown by the probe (2a) and by
the owner trying the program (2b). Until then every report says "not run on a
desktop".

### What step 2b built

- `shell-desktop` now has KDE as the core's desktop: the real screen behind `Screen`,
  the real pointer behind `Hands`.
- Without `--practice` the program shares the real screen. `--practice` still shares
  the test card. A program built without the KDE part says so and does nothing else.
- A frame is shrunk as it is taken from KDE's buffer (the probe showed 36 MB frames,
  60 a second); the whole frame is never copied. (Changed by design 04: the newest
  frame is now kept whole, so that a part of it can be cut out when asked for.)
- K4 and K7 are decided in the core, with tests and breaks: a held button is let up
  before a session ends, and an unanswered KDE question is taken back when its session
  ends, so the next session is not stuck behind it.
- K3: a touch lands on the same share of the screen's own points (2259 x 1412 on the
  owner's computer), and never on the far edge itself, which KDE refuses.

Tested here: everything decided in the core, and the whole program with a stand-in
desktop that does not answer. Not tested anywhere yet: the real desktop in the
program. The probe exercised the same portal and frames code, but not `kde.rs` itself,
nor pressing a button.

### Changes after the reviews of step 2b (2026-12-12, rulings log A5)

Rows K10, K11 and K12 were added, and these changed:

- K6: a session KDE has already ended (from its tray icon) counts as closed; the
  owner is told to quit only when KDE did not answer. `[ASSUMED]` This is read from
  the words of the library's error, because the walls keep this program from naming
  the message bus library; if the words differ, the owner is told to quit when there
  was no need.
- The screen stops giving frames as soon as the hands close, without waiting for KDE.
- The portal is reached when the program starts, so a computer without one says so
  then and not at the first phone.
- A build without the KDE part refuses before it looks at anything else on the
  command line.
- A question the program took back itself is not also reported as declined.

Known and left:

- (No longer so since design 04, which has its own cost.) Every frame is shrunk as it
  arrives, 60 a second, though 15 are sent. Measured
  here at about 3.5 ms a frame, a fifth to a quarter of one core. Dropping frames
  earlier risks losing the last one before the screen goes still.
- Presses are not rationed (E5 rations moves only), so an approved phone can click as
  fast as KDE takes clicks. K11 keeps that from delaying `stop`.
- If `quit` comes while KDE's dialog is showing, the program may exit before it has
  taken the question back. KDE's portal takes it back when the program disconnects.
- Ctrl+C cuts the program off after 3 seconds (C7). If KDE is stalling at that
  moment, a held button may not have been let up by then.
- With the console's output sent nowhere (`> /dev/null`), sessions are recorded but
  not shown. That is the owner's doing at the owner's computer; it is not detected.
- K10 means a phone whose browser is put in the background long enough loses its
  session, and must ask again.

## Libraries

Both were checked and proposed in `DEPENDENCIES.md` before the first design. Checked
again before use:

| Library | For | Note |
| --- | --- | --- |
| `ashpd` 0.14.3 | The conversation with the portal | Taken with its lighter `async-io` back end, not `tokio`. The count of crates is measured when it is added. |
| `pipewire` 0.10.1 | Receiving the frames | Needs PipeWire's own development files to build: present in GitHub's build and in the README's build container, absent in the lead's workspace. |

The program then needs PipeWire's library on the computer when it runs. Bazzite has
it; assumed until P1.

## Not in this step

Keyboard. Scrolling, right-click, dragging with two fingers. Sound. Clipboard. A
virtual monitor. Remembering an approval. Lower delay through a video codec.

## Open questions

- **D2.1 The probe first, as a step of its own?** It costs one round with the owner
  before the real thing works. It saves building 2b on guesses. Lean: yes.
- **D2.2 Is the pointer drawn into the picture (K1)?** Then the phone sees where the
  pointer is, at the cost of it being a frame behind. Lean: yes.
- **D2.3 Keyboard.** Typing from the phone needs a keyboard on the page and a way to
  name keys. Lean: its own step, after this one.
- **D2.4 KDE's dialog every time (K2).** It is one more click on the computer at the
  start of every session, on top of typing `allow`. Lean: keep it; it is what makes L2
  true even if this program has a bug.
- **D2.6 Several monitors.** KDE would share all of them as one wide picture, or, if
  asked for several streams, each as its own. Options: (a) accept the wide picture; the
  phone shows everything, small. (b) ask for each monitor separately and let the phone
  switch between them. Lean: wait for the probe (it reports the size KDE gives and the
  owner says how many monitors are on); if the owner has one monitor, nothing to do yet.
- **D2.5 With KDE's own dialog in place, is typing `allow` still wanted?** KDE's dialog
  does not say which phone is asking; the terminal does. Lean: keep both.
