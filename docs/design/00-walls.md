# Design 00: the walls ("slice 0")

State: **proposed, not ruled.** Nothing is built until the owner rules on it.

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
| `core` | Every decision and every type with rules | Nothing: no library, no network, no files, no clock of its own | Yes, fully |
| `shell-net` | Listening socket, HTTPS, one thread per connection | `core`, `rustls` | Yes, on the loopback address |
| `shell-console` | The prompt on the computer, the log, the three own files | `core` | Yes |
| `shell-desktop` | Asking KDE for the screen and for input; receiving frames; making JPEGs | `core`, `ashpd`, `pipewire`, `jpeg-encoder` | **No** |
| `app` | Starts the parts and joins them. No decisions. | all of the above | Builds only where `shell-desktop` builds |

`core` describes the desktop as two small interfaces (give me the next frame; apply this
input). `shell-desktop` implements them for KDE. A fake in the tests implements them for
everything else, so the whole flow from phone to pointer is tested without a desktop.

## Rows this slice must keep (each gets a test and a break)

| Row | Promise |
| --- | --- |
| W1 | `core` depends on no crate and names nothing from `std::net`, `std::fs`, `std::process`, `std::time::SystemTime` or `Instant::now`. |
| W2 | No shell depends on another shell. Only `app` depends on more than one. |
| W3 | Only `shell-console` names `std::fs`, and only in its one file module. (L4) |
| W4 | No part names a function that opens an outgoing connection. (L1) |
| W5 | Every dependency in any `Cargo.toml` has a row under "In use" in `DEPENDENCIES.md`, and every such row is used. |
| W6 | The size limits hold for every source file. |
| W7 | No `[DEBUG]` or `[WIP]` tag, and no commented-out code, is in the tree. |

These tests walk the real source and manifests. They carry no allow-lists: W3's "one
file module" is found by its place in the tree, not by a list of excused names.

## Also set up in slice 0

- `./x`: the one wrapper for build, test, format and lint, with a lock.
- `breaks/`: one patch and one note per break.
- A first proof runner: apply one break, run the full suite, restore, hash before and
  after, report one of the four outcomes.
- If Q4 is ruled yes: the build service on GitHub runs `./x check` and builds
  `shell-desktop` on every push.

## Not in this slice

Any behaviour. No socket is opened, no page is served, nothing talks to KDE.

## Open questions

- **D0.1** Whether the four shells are separate crates (walls enforced by the compiler)
  or modules of one crate (walls enforced by tests only). Lean: separate crates in one
  workspace, because "does not compile" beats "a test notices".
