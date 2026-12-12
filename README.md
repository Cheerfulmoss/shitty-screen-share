# shitty-screen-share

See and control this computer from a phone's browser, on the home network only.
For KDE Plasma on Bazzite.

**State: it works on the owner's desktop and iPhone** (KDE Plasma on Bazzite, Safari):
seeing the screen, the pointer, scrolling, zooming and open mode have all been used
there. The parts that talk to KDE cannot be run by the tests or by GitHub's build, so
each change to them is tried by the owner. `--practice` shares a drawn test card
instead of the real screen.

## Try it

On the computer, in a terminal:

```sh
./shitty-screen-share              # the real screen and pointer
./shitty-screen-share --practice   # a drawn test card and a dot
```

It prints an address such as `https://192.168.20.180:8443`. Open that on the phone, on
the same Wi-Fi. Type the whole of it, port included. (Without the `https://` the phone
is sent on to it.) The browser warns about the self-made certificate the first time; choose
to continue. The terminal then asks whether to let the phone in:

| Type | To |
| --- | --- |
| `allow 0427` | let the asking phone in: `allow` and the four figures that phone shows. KDE then shows its own dialog, which must be allowed too |
| `deny` | turn it down |
| `stop` | end the session that is running |
| `quit` | end the session and close the program |

The figures are there because the computer knows a phone only by its address, which
another device on the network could borrow. They are on the phone in your hand, so
what you allow is that phone.

### Open mode: when nobody is at the computer

```sh
./shitty-screen-share --open
```

KDE asks once, at the start, whether to share the screen. The terminal then shows an
address that ends in six words, such as
`https://192.168.20.180:8443/apple-river-stone-cloud-green-seven`. Whoever opens that
address on the home network gets the screen and the pointer, with nobody typing
`allow`. The words are new every time the program starts. Without them the computer
answers nothing at all. `stop` ends the session and also keeps every phone out, the
passphrase or not, until `open` is typed at the computer.

This is less safe than the ordinary way, and is meant for being elsewhere in the
house. Keep the screen from locking: there is no keyboard yet to unlock it with. If
Safari shows its certificate warning a second time for the same address, do not go on.

On the phone:

| Fingers | What happens |
| --- | --- |
| one, tapped or dragged | the left button, where the finger is |
| two, dragged together | scrolls what is under the pointer; the content follows the fingers |
| two, pinched | zooms the picture on the phone; moving them slides the zoomed view |
| one, held near an edge while zoomed | slides the view that way |

The tab with two pictures, bottom left, changes what the fingers do. With the four
arrows lit, one finger moves the picture and two zoom it, and nothing is clicked or
scrolled on the computer. Touch it again for the pointer. The picture can be moved until half the
phone's screen is empty beside it, so its edges can be brought to where they are easy
to touch. "Whole screen" puts it back.

Started in a terminal, the program also draws the address as a QR code for the
phone's camera. In open mode the code holds the six words, like the address.

Ctrl+C does the same as `quit`. If closing takes more than three seconds, or you press
Ctrl+C again, the program is cut off at once.

If the computer is on more than one home network, name the one to serve:
`--network 192.168.20.180/24` (this computer's address on it, and its prefix).
`--port 9000` listens on another port than 8443.

The program keeps three files of its own in `~/.config/shitty-screen-share/`: its
certificate, the key for it, and `record.log`, one line for everything that was asked,
refused, approved, started and ended. It touches no other file. (While a new
certificate is being made, the new pair stands there for a moment under names ending
in `.new`.)

A phone gets twelve askings a minute, and its four figures are good for one minute.
After that the page says so and offers to connect again.

## The KDE probe

`sss-probe` is a second small program. It finds out whether KDE on your computer does
what the real thing will need: it asks KDE to share a screen, counts 60 frames, moves
the pointer in a small square, closes, and asks once more only to take the question
back. It talks to nothing on the network, keeps nothing and clicks nothing.

```sh
./sss-probe
```

It asks you four things along the way (pick a screen in KDE's dialog; did the pointer
jump to the four corners of a square; did scrolling move the page; did the second dialog go away by itself) and prints eight lines, P1 to
P8, each PASS or FAIL. Paste all of its output back.

## Getting the program

**From GitHub.** Every push is built and tested by GitHub
(`.github/workflows/build.yml`), in a Fedora container. Open the newest run under the
repository's **Actions** tab and take `shitty-screen-share-linux-x86_64` from its
Artifacts. Unzip it, then `chmod +x shitty-screen-share sss-probe`.

**Building it yourself on Bazzite.** Bazzite's system is read-only, so the build tools
go in a container. The program that comes out runs on the computer itself.

```sh
# once
distrobox create --name sss-build --image fedora:latest
distrobox enter sss-build
sudo dnf install -y git rust cargo clippy rustfmt clang cmake openssl util-linux \
    pkgconf-pkg-config pipewire-devel nodejs

# each time (inside the container)
git clone https://github.com/Cheerfulmoss/shitty-screen-share
cd shitty-screen-share
./x check     # formatting, linter, every test
./x build     # the program
exit

# then, on the computer itself
./shitty-screen-share/target/release/shitty-screen-share --practice
```

> The container steps have been run by GitHub's build, not on a Bazzite machine. The
> `distrobox` lines themselves are not yet run by anyone.

What each tool is for: `rust`, `cargo`, `clippy` and `rustfmt` build and check the
program; `clang` and `cmake` build the HTTPS library's arithmetic; `pipewire-devel` is
for the part that receives the screen from KDE; `nodejs` runs the tests of the page's
script (without it they are skipped, and `./x` says so); `openssl` makes the certificate the first time the program
runs, and the computer itself needs it too, along with the `ip` command.

## Where things are

| Place | What |
| --- | --- |
| `docs/RULES.md` | The rules of the project, and its five laws |
| `docs/CARD.md` | The rules on one page |
| `docs/RULINGS.md` | Every decision by the owner, dated, in the owner's words |
| `docs/DEPENDENCIES.md` | Every outside library: what for, and how it was checked |
| `docs/design/` | The designs, in the order they are built |
| `crates/core` | Every decision the program makes; no network, files or clock |
| `crates/shell-*`, `crates/practice` | The thin parts that touch the world |
| `crates/app` | Joins the parts |
| `crates/walls` | Tests of the size limits, the list of libraries, and leftovers |
| `breaks/breaks.txt` | Deliberate breaks of the code that holds the laws; `./x prove` shows a test catches each |
