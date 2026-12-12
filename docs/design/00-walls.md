# Design 00: the walls ("slice 0")

State: **Ruled** (R7, 2026-12-12), with the leans under Open questions taken.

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
| `shell-desktop` | Asking KDE for the screen and for input; receiving frames | `core`, `ashpd`, `pipewire` | **No. Not built yet.** |
| `app` | Starts the parts and joins them. No decisions. | all of the above | Yes |

Two more crates exist only for tests and are never shipped: `walls` (the tests below)
and `test-phone` (a stand-in for the phone's browser; the one place that opens outgoing
connections).

`core` describes the desktop as two small interfaces (give me the next frame; apply this
input). `shell-desktop` implements them for KDE. A fake in the tests implements them for
everything else, so the whole flow from phone to pointer is tested without a desktop.

## Rows this slice must keep (each gets a test and a break)

| Row | Promise |
| --- | --- |
| W1 | `core` depends on no crate and names no socket, file, process, environment, thread or clock (`Instant`, `SystemTime`). It may name address types such as `Ipv4Addr`. |
| W2 | No shell depends on another shell. Only `app` depends on more than one. |
| W3 | Only `shell-console` touches the file system, and only in its one file module. (L4) |
| W4 | No shipped part names anything that opens an outgoing connection, or depends on the test phone. (L1) |
| W5 | Every dependency in a shipped `Cargo.toml` has a row under "In use" in `DEPENDENCIES.md`, and every such row is used. |
| W6 | The size limits hold for every source file. |
| W7 | No `[DEBUG]` or `[WIP]` tag, and no commented-out code, is in the tree. |
| W8 | The `test-peers` switch, which lets this computer itself count as a home network so the program can be tested on one machine, is off by default everywhere, and is named by no build script, workflow or instruction. (L1) |
| W9 | Only the desk makes a message for the phone's channel or an input for the pointer. (L2) |
| W10 | `unsafe` code is forbidden in every part. |

These tests walk the real source and manifests. They carry no allow-lists: W3's "one
file module" is found by its place in the tree, not by a list of excused names.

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
