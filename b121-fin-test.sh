#!/bin/bash
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/b121/target-fin-b121
cd ~/workspace/openfallout3/vm-drafts/b121
S=$(date +%s)
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
  echo "LOCK_ACQUIRED"
  cargo check --offline -p fo3_gamebryo_core --tests 2>&1 | tail -5
  echo "CHECK_EXIT=${PIPESTATUS[0]}"
  cargo test --offline -p fo3_gamebryo_core 2>&1 | tail -40
'
echo "FLOCK_WAIT_AND_RUN_TOTAL_SEC=$(( $(date +%s) - S ))"
