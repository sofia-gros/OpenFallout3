#!/bin/bash
# Runs inside the flock acquisition. $1 = epoch seconds when flock wait started.
START=$1
NOW=$(date +%s)
echo "FLOCK_WAIT_SECONDS=$((NOW-START))"
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/b103/.b103-fin-target
cd ~/workspace/openfallout3/vm-drafts/b103 || exit 1
echo "=== cargo check --offline --tests -p fo3_physics ==="
cargo check --offline --tests -p fo3_physics
CHECK_RC=$?
echo "CHECK_RC=$CHECK_RC"
if [ $CHECK_RC -eq 0 ]; then
  echo "=== cargo test --offline -p fo3_physics ==="
  cargo test --offline -p fo3_physics
  echo "TEST_RC=$?"
fi
rm -rf "$CARGO_TARGET_DIR"
echo "TARGET_DIR_REMOVED"
