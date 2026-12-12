# Outside libraries

The one home for every dependency (ruling R4: "check them before use, also if they're
used thinly then they may not be required"). "In use", at the end, is what the program
is built from today. "Proposed" is the check made before the first design; a library
moves to "In use" only with the step that first needs it.

## How a library is checked

1. What we need from it, and how much of it we would use.
2. Could that part be written here in a size we can test? If yes, it is not taken.
3. Size: how many crates it brings in (`cargo tree`, normal and build edges, unique).
4. Licence.
5. Freshness: date of the newest release.
6. Known problems: its entries in the RustSec advisory database, and whether the
   version we would take is past every fix.

Checked 2026-12-12 by the lead. Figures 3 to 6 were run, not recalled: crates.io for
versions, licences and dates; `cargo tree` in an empty project for counts; a fresh
clone of `rustsec/advisory-db` for advisories. Not done: reading the source of any of
them, and building any of them.

## Proposed, as first checked (all four are now in use; `ring` was replaced by `aws-lc-rs`)

| Library | For | Version | Crates | Licence | Newest release | Advisories |
| --- | --- | --- | --- | --- | --- | --- |
| `ashpd` | Asking KDE for the screen and for input, through the desktop portal | 0.14.3 | 36 | MIT | 2026-11-21 | none on record |
| `pipewire` | Receiving the screen frames KDE hands over | 0.10.1 | 48 | MIT | 2026-08-19 | none on record |
| `rustls` (with `ring`) | HTTPS | 0.23.49 | 14 | Apache-2.0 / ISC / MIT | 2026-12-11 | 7 on record, all fixed by 0.23.46 |
| `jpeg-encoder` | Turning a frame into a JPEG picture | 0.7.1 | 1 | MIT or Apache-2.0, and IJG | 2026-07-27 | none on record |

Counts overlap, so the total is smaller than the sum. The measured total is further down.

Why each cannot be written here:

- `ashpd`: the portal is a D-Bus conversation with many steps. `ashpd` is a thin wrapper
  over `zbus` (29 crates on its own), so it adds 7 crates to save us writing that
  conversation by hand. Thin enough to revisit: if we use only four or five calls, the
  lead will measure writing them on `zbus` directly.
- `pipewire`: binds the system's PipeWire library. There is no other way to receive
  portal screen frames. It needs PipeWire's development files and `clang` to build.
  The lead's workspace has `clang` but no PipeWire, so **it cannot be built here.**
- `rustls`: nobody should write TLS by hand.
- `jpeg-encoder`: a correct, fast JPEG encoder is a few thousand lines of careful
  arithmetic. One crate, no dependencies.

Notes:

- `ring` (under `rustls`) is marked in RustSec as "security maintenance only"
  (RUSTSEC-2025-0007, informational). The other back end, `aws-lc-rs`, needs a C build
  with more tooling. This lean was overturned while building: see "In use".

## Checked and not taken

| Library | For | Crates | Why not |
| --- | --- | --- | --- |
| `hyper` | HTTP server | 12 | We serve one page and one upgrade. A strict parser for exactly that is small, pure and testable with hostile input. |
| `tungstenite` | WebSocket | 27 | We need one fixed message shape each way. The framing is about 200 lines, pure. One old advisory (2023, fixed). |
| `tokio` | Async runtime | 11 | Threads are enough for one phone at a time. Two advisories this year, both fixed in 1.54.2; still not needed. |
| `rcgen` | Making the HTTPS certificate | 19 | The `openssl` command does this, as lan-share already does. |
| `zbus` alone | The portal, without `ashpd` | 29 | Kept as the fallback described above. |

## In use

| Library | Used by | For | Version |
| --- | --- | --- | --- |
| `rustls` | `shell-net` | HTTPS, TLS 1.3 only | 0.23.49 |
| `aws-lc-rs` | `shell-net` | The arithmetic under `rustls`; also the two fingerprints the door needs (SHA-256 of the page's script, SHA-1 for the channel's handshake) and the system's random numbers, for the passphrase and for where the figures for `allow` start | 1.20 |
| `jpeg-encoder` | `shell-jpeg` | Turning a frame into a JPEG picture | 0.7.1 |
| `qrcodegen` | `shell-console` | Working out the squares of the QR code of the address (design 06). Nothing under it; MIT; 1.8.0 of 2022, its author's reference library. Not written here: the error-correcting sums and masks are some hundreds of lines that a phone's camera does not forgive. Checked 2026-12-13: one crate, no advisory found by name; its source not read. | 1.8.0 |
| `signal-hook` | `shell-console` | Hearing Ctrl+C, so a session can be ended the clean way (R10) | 0.4.6 |
| `ashpd` | `shell-desktop` | The conversation with the desktop's portal: asking for a screen and the pointer | 0.14.3 |
| `async-io` | `shell-desktop` | Waiting for `ashpd`'s answers, and the timer by which a waiting question notices it was withdrawn | 2 |
| `pipewire` | `shell-desktop` | Receiving the screen's frames. Only in builds with the frames half | 0.10.1 |

Changed from the proposal, 2026-12-12: `rustls` now marks its `ring` back end as
deprecated ("no support for post-quantum algorithms"), so the back end is `aws-lc-rs`,
the one `rustls` recommends. Checked the same way: 18 crates with `rustls`; MIT-style
licences (ISC, Apache-2.0, MIT, OpenSSL); five advisories on record for `aws-lc-sys`,
all fixed by 0.39, and the version taken is 0.48. It builds C code, so a build needs a
C compiler and `cmake`.

`signal-hook`, checked 2026-12-12 before use: 4 crates (`signal-hook`,
`signal-hook-registry`, `libc`, `errno`); MIT or Apache-2.0; newest release 2026-10-31;
no advisories on record. The other candidate, `ctrlc`, brings 6 crates and was not
taken. It cannot be written here: catching a signal needs `unsafe`, which W10 forbids.

`async-io` (MIT or Apache-2.0, no advisories on record) is not brought in by `ashpd` as
first written here; it is a dependency of this project's own, and adds about nine
crates. It is kept for its timer, which is what lets a withdrawn question stop waiting.

`ashpd` and `pipewire`, checked again 2026-12-12 before use: `ashpd` is taken with its
`async-io` back end, not `tokio`. No advisories on record for either. The count of
crates they add is in the line below, measured, not recalled.

Measured 2026-12-12 with `cargo tree` (normal and build edges, unique, the program
itself not counted): `shitty-screen-share` is built from 27 crates (28 since
`qrcodegen` was added, measured 2026-12-13); `sss-probe` from 47
without the frames half and 85 with it. The frames half is the heavy one: `pipewire`
brings a C-header reader (`bindgen`) that is used while building and is not part of the
program that runs.

Used by tests only, never shipped: `rustls` again, as the stand-in phone's client.
