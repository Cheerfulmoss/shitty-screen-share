# Design 02: the KDE part

State: **proposed, not ruled.** The owner has said to start on the KDE part (R10); this
is its design, written first. Nothing in it is built yet.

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

## Step 2b: the real desktop in the program

`shell-desktop` takes the practice desktop's place behind the same three interfaces
the core already has (`Desktop`, `Screen`, `Hands`). `--practice` stays, for trying
things without KDE. Without it, the program shares the real screen.

### Rows

| Row | Promise |
| --- | --- |
| K1 | The program asks KDE for one screen, with the pointer drawn into the picture, and for the pointer only: no keyboard, no touch, no clipboard. |
| K2 | KDE's dialog is shown for every session. No token to skip it is asked for, kept or used. (L2) |
| K3 | A touch at a share of the picture lands on the same share of the shared screen, whatever that screen's size, scaling or place among several monitors. |
| K4 | A press is the left button going down; a release is it going up. If a session ends while the button is down, the button is let up first. |
| K5 | A frame from KDE becomes a picture only if its size and byte count agree with what the stream said; anything else is dropped and counted, never guessed at. |
| K6 | Closing the session (C3) is asked of KDE and waited for at most 2 seconds; then the connection to KDE is dropped, which ends the session on KDE's side whatever state it was in. |
| K7 | If the person does not answer KDE's dialog within the 60 seconds (B5), the question is withdrawn: the dialog goes away. No question is ever left on the screen for a session that has ended. |
| K8 | If KDE ends the session (the tray icon, logging out, the screen going away), the program's session ends at once (C2). |
| K9 | Nothing from the phone reaches KDE except a position inside the shared screen and one of three kinds: move, press, release. (E6) |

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
- **D2.5 With KDE's own dialog in place, is typing `allow` still wanted?** KDE's dialog
  does not say which phone is asking; the terminal does. Lean: keep both.
