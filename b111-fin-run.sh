#!/bin/bash
cd ~/workspace/openfallout3/vm-drafts/b111 || exit 99
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/b111-fin-target
LOG=~/workspace/openfallout3/b111-fin-test.log
START=$(date +%s.%N)
echo "WAIT_START $START" > "$LOG"
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
  echo "LOCK_ACQUIRED $(date +%s.%N)" >> ~/workspace/openfallout3/b111-fin-test.log
  cd ~/workspace/openfallout3/vm-drafts/b111
  cargo check --offline --tests -p fo3_ui >> ~/workspace/openfallout3/b111-fin-test.log 2>&1
  echo "CHECK_EXIT $?" >> ~/workspace/openfallout3/b111-fin-test.log
  cargo test --offline -p fo3_ui >> ~/workspace/openfallout3/b111-fin-test.log 2>&1
  echo "TEST_EXIT $?" >> ~/workspace/openfallout3/b111-fin-test.log
'
echo "FLOCK_EXIT $?" >> "$LOG"
