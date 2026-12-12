# Design 01: the first thin slice

State: **Ruled** (R7, 2026-12-12), with the leans under Open questions taken.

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
| A1 | A connection is answered only if its address is a private IPv4 address inside a network that one of the computer's own interfaces is on. |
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
| B4 | Before Live, no frame is sent and every input message is dropped and logged. |
| B5 | `deny`, a closed KDE dialog, or 60 seconds without an answer moves to Ended. |
| B6 | One session at a time. A second request while one is Asked, Approved or Live is refused and logged; it never reaches the prompt. |
| B7 | An approval is for one session. A new connection always asks again. |

### Seen and stoppable (L3)

| Row | Promise |
| --- | --- |
| C1 | From Asked to Ended, the console shows the session with the phone's address and its state. |
| C2 | `stop`, Ctrl+C, the phone closing the page, or KDE ending the share each move Live to Ended. |
| C3 | Ended means: the desktop session is closed first, so KDE itself takes away the screen and the input; then the connection is closed. |
| C4 | After Ended, no frame is sent and no input applied, even if one was already on its way. |

### What the phone may send (hostile input)

| Row | Promise |
| --- | --- |
| E1 | The only requests answered are: the page, and the one upgrade to a message channel. Anything else gets a short refusal and the connection is closed. |
| E2 | A request line or header over its limit, or malformed in any way, is refused without being interpreted. |
| E3 | An input message is exactly one fixed shape: a kind and a position. A message of any other length or kind ends the session. |
| E4 | A position is a point inside the screen, given as two shares from 0 to 1. A value outside that range cannot be made; the message is refused. |
| E5 | Input messages faster than the limit are dropped, not queued. |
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
| Frames per second, at most | 15 | Keeps a slow phone from falling behind |
| JPEG quality | 70 | Size against sharpness |
| Longest side of a frame sent | 1,600 pixels | Size against sharpness |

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
  certificate?** Not known, and it cannot be tried in the workspace. Some browsers
  accept the page after the warning but still refuse the channel. It is the first
  thing the owner's scripted check tries. Fallback if it refuses: frames as one long
  HTTPS answer and input as small HTTPS requests; the rows above do not change.
- **D1.7 The channel's opening handshake needs a SHA-1 sum.** Lean: taken from `ring`,
  which `rustls` already brings in, and kept inside `shell-net`; `core` only checks
  the request and is handed the sum.
- **D1.5 What the tool is called on the command line.** Lean: `shitty-screen-share`.
