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

# Says the frames half was left out. Where it must not be (GitHub's build
# sets SSS_NEED_KDE), leaving it out is a failure, not a remark.
kde_left_out() {
    echo "x: $1: no PipeWire files here" >&2
    if [ -n "${SSS_NEED_KDE:-}" ]; then
        echo "x: SSS_NEED_KDE is set, so this is a failure" >&2
        exit 1
    fi
}

# The tests of the phone's fingers are run by Node. Without it they pass
# unrun, which is said here; GitHub's build must run them.
node_left_out() {
    if ! command -v node >/dev/null 2>&1; then
        echo "x: the tests of the phone's fingers were not run: no Node here" >&2
    fi
}

case "${1:-}" in
check)
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    # The core on its own first: only then is its home-network rule tested
    # with the test switch off, as it is in every shipped build.
    cargo test -p sss-core --locked
    cargo test --workspace --locked
    node_left_out
    if kde_can_build; then
        cargo clippy -p sss-probe --features kde --all-targets --locked -- -D warnings
        cargo clippy -p shitty-screen-share --features kde --all-targets --locked -- -D warnings
    else
        kde_left_out "the frames half of the KDE part was not checked"
    fi
    ;;
test)
    # The core on its own as well, as in `check`: see there.
    cargo test -p sss-core --locked
    cargo test --workspace --locked
    node_left_out
    ;;
build)
    if kde_can_build; then
        cargo build --release --locked -p shitty-screen-share --features kde
        cargo build --release --locked -p sss-probe --features kde
        echo "built: target/release/shitty-screen-share and target/release/sss-probe"
    else
        kde_left_out "the KDE part was left out; the program built has practice mode only"
        cargo build --release --locked -p shitty-screen-share
        echo "built: target/release/shitty-screen-share (practice mode only)"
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
