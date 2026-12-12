#!/bin/bash
# B127 FIN: single flock acquisition, check + test consecutively
START=$(date +%s)
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
  export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
  echo "FLOCK_ACQUIRED_EPOCH=$(date +%s)"
  cd ~/workspace/openfallout3/vm-drafts/b127
  export CARGO_BUILD_JOBS=2
  export CARGO_TARGET_DIR=~/workspace/openfallout3/b127-fin-target
  echo "=== cargo check --offline --tests ==="
  cargo check --offline --tests
  CHECK_RC=$?
  echo "CHECK_RC=$CHECK_RC"
  if [ $CHECK_RC -eq 0 ]; then
    echo "=== cargo test --offline ==="
    cargo test --offline
    echo "TEST_RC=$?"
  fi
'
echo "TOTAL_RC=$? START_EPOCH=$START END_EPOCH=$(date +%s)"
