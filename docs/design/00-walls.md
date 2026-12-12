# Design 00: the walls ("slice 0")

State: **Ruled** (R7, 2026-12-12), with the leans under Open questions taken.

**Since then** (this page is kept as it was ruled; what differs now):
- R16: only W5 to W8 have tests. The compiler and the manifests hold W1, W2 and W10;
  W3, W4, W9 and W11 to W13 are held by whoever reads a change. What this page says of
  those rows' tests describes tests that were removed.
- `shell-console` also uses `qrcodegen` and `signal-hook`; the list of what each part
  may use is `docs/DEPENDENCIES.md`.
- W7 looks through the `.rs` files, not the whole tree.
- The real screen has since been run by the owner (rulings O4 onward).

Slice 0 builds no feature. It sets up the parts, the walls between them, and the tests
that keep the walls standing, so that the laws are shapes in the code before any
behaviour exists.

## Parts

```
            phone's browser
                  |
        +---------v---------+        +----------------+
        |     shell-net     |        |  shell-console |
        | sockets and HTTPS |        | prompt and log |
        +---------+---------+        +--------+-------+
                  |                           |
        +---------v---------------------------v-------+
        |                    core                     |
        |  every decision: who may connect, what a    |
        |  message means, what state a session is in  |
        +---------------------+-----------------------+
                              |
                    +---------v---------+
                    |   shell-desktop   |
                    | KDE portal, frames|
                    +-------------------+
```

| Part | Holds | May use | Runs in the workspace |
| --- | --- | --- | --- |
| `core` | Every decision and every type with rules | Nothing: no library, no socket, no files, no clock of its own | Yes, fully |
| `shell-net` | Listening socket, HTTPS, one thread per connection | `core`, `rustls`, `aws-lc-rs` | Yes, on the loopback address |
| `shell-console` | The prompt on the computer, the record, the three own files | `core` | Yes |
| `shell-jpeg` | Turning a frame into a JPEG | `core`, `jpeg-encoder` | Yes |
| `practice` | A drawn test card and a dot, standing in for the desktop | `core` | Yes |
| `shell-desktop` | Asking KDE for the screen and for input; receiving frames | `core`, `ashpd`, `async-io`, `pipewire` | **No.** It is type-checked here against PipeWire's headers and built by GitHub; it has never run. |
| `probe` | A program of its own, `sss-probe`: finds out on the owner's computer what KDE does | `core`, `shell-desktop`, `shell-jpeg` | **No** |
| `app` | Starts the parts and joins them. No decisions. | all of the above | Yes |

Two more crates exist only for tests and are never shipped: `walls` (the tests below)
and `test-phone` (a stand-in for the phone's browser; the one place that opens outgoing
connections).

`core` describes the desktop as two small interfaces (give me the next frame; apply this
input). `shell-desktop` implements them for KDE. A fake in the tests implements them for
everything else, so the whole flow from phone to pointer is tested without a desktop.

## Rows this slice must keep

Since R16 only W5 to W8 have tests. W1, W2 and W10 are held by the compiler and the
manifests; W3, W4, W9, W11 to W13 are held by whoever reads a change.

| Row | Promise |
| --- | --- |
| W1 | `core` depends on no crate and names no socket, file, process, environment, thread or clock (`Instant`, `SystemTime`). It may name address types such as `Ipv4Addr`. |
| W2 | No shell depends on another shell. Only `app` depends on more than one. |
| W3 | Only `shell-console` touches the file system, and only in its one file module. (L4) |
| W4 | Network sockets are named only in the door (`shell-net`), which hands none out under another name. No shipped part "connects" anything, except the KDE part's frames file, which connects a stream of frames to the desktop. No shipped part names the message bus library directly, since it can dial out. No shipped part depends on the test phone. (L1) |
| W5 | Every dependency in a shipped `Cargo.toml` has a row under "In use" in `DEPENDENCIES.md`, and every such row is used. Only a dependency that is one of this project's own parts needs no row; a name that merely looks like one of theirs does. |
| W6 | The size limits hold for every source file, the page's script included (its file and line limits; functions are not measured there). |
| W7 | No `[DEBUG]` or `[WIP]` tag, and no commented-out code, is in the tree. |
| W8 | The `test-peers` switch, which lets this computer itself count as a home network so the program can be tested on one machine, is off by default everywhere, is named by no build script, workflow or instruction, and is not on in what cargo itself resolves for either shipped program. No feature but `kde` is turned on by the build, and the build hands the compiler no switches by any other way: no `RUSTFLAGS`, no `--cfg`, no `--config`, no `.cargo` folder. (L1) |
| W9 | Only the desk makes a message for the phone's channel or an input for the pointer. (L2) |
| W10 | `unsafe` code is forbidden in every part. |
| W11 | Only the console's two files that run `openssl` and `ip` may start another program. (L1, L4, L5) |
| W12 | A part's code is all in its own `src`: nothing is pulled in from another place, and nothing runs at build time. A part is built only from this project's other parts, by their folders under `crates`, and the project's own manifest swaps no library for another. The other walls read `src`, so this is what makes them complete. |
| W13 | Open mode has one way in and the passphrase one way out: the passphrase is made only in the program's entry, its words are given out only where the console is greeted, once, and a desk for open mode is made only in the program's loop. (L2; design 05, rows O1 and O2) |

These tests walk the real source and manifests. They carry no allow-lists: W3's "one
file module" is found by its place in the tree, not by a list of excused names.

What they cannot see: what a library does once it is called. A library can open a
connection, read a file or run a program on its own account; that is why every library
has its row and its check in `DEPENDENCIES.md` (W5). One known case: the message bus is
reached at whatever address the environment names, so a hostile environment could point
the KDE conversation somewhere else.

## Also set up in slice 0

- `./x`: the one wrapper for build, test, format and lint, with a lock.
- `breaks/breaks.txt` and `./x prove`: the lighter proof ruled in R7.
- The build service on GitHub runs `./x check` and `./x build` on every push (R5).

## Not in this slice

Any behaviour. No socket is opened, no page is served, nothing talks to KDE.

## Open questions

- **D0.1** Whether the four shells are separate crates (walls enforced by the compiler)
  or modules of one crate (walls enforced by tests only). Lean: separate crates in one
  workspace, because "does not compile" beats "a test notices".
