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

case "${1:-}" in
check)
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    # The core on its own first: only then is its home-network rule tested
    # with the test switch off, as it is in every shipped build.
    cargo test -p sss-core --locked
    cargo test --workspace --locked
    ;;
test)
    cargo test --workspace --locked
    ;;
build)
    cargo build --release --locked -p shitty-screen-share
    echo "built: target/release/shitty-screen-share"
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
