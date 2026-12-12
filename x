#!/usr/bin/env bash
# The one way to build, test and prove this project. One run at a time:
# a second run waits for the first (RULES.md, "Shared machine, shared manners").
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p target
exec 9>target/.x.lock
if ! flock -n 9; then
    echo "x: another run holds the lock; waiting for it" >&2
    flock 9
fi

# The KDE part's frames half needs PipeWire's development files. Where
# they are missing it is left out, and said to be.
kde_can_build() {
    pkg-config --exists libpipewire-0.3 2>/dev/null
}

case "${1:-}" in
check)
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    # The core on its own first: only then is its home-network rule tested
    # with the test switch off, as it is in every shipped build.
    cargo test -p sss-core --locked
    cargo test --workspace --locked
    if kde_can_build; then
        cargo clippy -p sss-probe --features kde --all-targets --locked -- -D warnings
    else
        echo "x: the frames half of the KDE part was not checked: no PipeWire files here" >&2
    fi
    ;;
test)
    cargo test --workspace --locked
    ;;
build)
    cargo build --release --locked -p shitty-screen-share
    echo "built: target/release/shitty-screen-share"
    if kde_can_build; then
        cargo build --release --locked -p sss-probe --features kde
        echo "built: target/release/sss-probe"
    else
        echo "x: sss-probe was not built: no PipeWire files here" >&2
    fi
    ;;
prove)
    shift
    python3 tools/prove.py "$@"
    ;;
*)
    echo "usage: ./x check | test | build | prove [words to pick breaks by]" >&2
    exit 2
    ;;
esac
