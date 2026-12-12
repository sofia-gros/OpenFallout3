#!/bin/bash
echo "FLOCK_ACQUIRED_EPOCH=$(date +%s.%N)"
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=$HOME/workspace/openfallout3/b091fin-target
cd $HOME/workspace/openfallout3/vm-drafts/b091 || exit 1
cargo check --tests -p fo3_gamebryo_core 2>&1 | tail -5
echo "CHECK_EXIT=${PIPESTATUS[0]}"
cargo test -p fo3_gamebryo_core 2>&1 | tail -30
echo "TEST_EXIT=${PIPESTATUS[0]}"
