# shitty-screen-share

See and control this computer from a phone's browser, on the home network only.
For KDE Plasma on Bazzite.

**State: documents only. There is no program yet.** The designs in `docs/design/` are
proposed and wait for the owner's ruling.

## Where things are

| File | What |
| --- | --- |
| `docs/RULES.md` | The rules of the project, and its five laws |
| `docs/CARD.md` | The rules on one page |
| `docs/RULINGS.md` | Every decision by the owner, dated, in the owner's words |
| `docs/DEPENDENCIES.md` | Every outside library: what for, and how it was checked |
| `docs/design/` | The designs, in the order they are built |

## Automatic builds

Every push is built and tested by GitHub (`.github/workflows/build.yml`), in a Fedora
container. While there is no code, the run only says so. Once there is, each run keeps
the built program for download: open the run under the repository's **Actions** tab and
take `shitty-screen-share-linux-x86_64` from its Artifacts.

## Building it yourself on Bazzite

Bazzite's system is read-only, so the build tools go in a container. The program that
comes out runs on the computer itself, not in the container.

> Not run yet: there is nothing to build. These steps are checked against a real build
> with the first code step, and this note is removed then.

```sh
# once
distrobox create --name sss-build --image fedora:latest
distrobox enter sss-build
sudo dnf install -y git rust cargo clang pkgconf-pkg-config pipewire-devel openssl

# each time (inside the container)
git clone https://github.com/Cheerfulmoss/shitty-screen-share
cd shitty-screen-share
cargo test --workspace --locked
cargo build --workspace --release --locked
exit

# then, on the computer itself
./shitty-screen-share/target/release/shitty-screen-share
```

What each tool is for: `rust` and `cargo` build the program; `clang` and
`pipewire-devel` are needed by the library that receives the screen from KDE;
`openssl` makes the HTTPS certificate the first time the program runs.
