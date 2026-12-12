#!/bin/bash
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/b114-fin3-target
cd ~/workspace/openfallout3/vm-drafts/b114 || exit 99
echo "LOCK_ACQUIRED_AT $(date +%s)"
echo "=== cargo check --offline -p fo3_ui --tests ==="
cargo check --offline -p fo3_ui --tests
echo "CHECK_EXIT=$?"
echo "=== cargo test --offline -p fo3_ui ==="
cargo test --offline -p fo3_ui
echo "TEST_EXIT=$?"
