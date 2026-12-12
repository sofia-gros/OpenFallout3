#!/bin/bash
# B1-19a FIN test run: single flock acquisition, cargo check + test for fo3_combat.
LOG=~/workspace/openfallout3/S2-REATK-B1-19A-FIN-test.log
CLONE=~/workspace/openfallout3/vm-drafts/reatk-b1-780000a
echo "flock requested: $(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$LOG"
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
  echo "flock acquired: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
  export CARGO_BUILD_JOBS=2
  export CARGO_TARGET_DIR=$HOME/workspace/openfallout3/vm-drafts/reatk-b1-780000a/.fin-target
  cd "$HOME/workspace/openfallout3/vm-drafts/reatk-b1-780000a"
  cargo check --offline --tests -p fo3_combat
  echo "CHECK_EXIT=$?"
  cargo test --offline -p fo3_combat
  echo "TEST_EXIT=$?"
  echo "flock releasing: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
' >> "$LOG" 2>&1
echo "flock released: $(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$LOG"
# cleanup: temporary Cargo.lock copy and private target dir
rm -f "$CLONE/Cargo.lock"
rm -rf "$CLONE/.fin-target"
echo "cleanup done: $(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$LOG"
