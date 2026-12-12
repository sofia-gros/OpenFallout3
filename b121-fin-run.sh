#!/bin/bash
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=$HOME/workspace/openfallout3/vm-drafts/b121/target-fin-b121
cd $HOME/workspace/openfallout3/vm-drafts/b121
START=$(date +%s); echo "START=$START"
flock -w 1800 $HOME/workspace/.cargo-build.lock bash -c '
  echo "ACQUIRED=$(date +%s)"
  cargo check --offline -p fo3_gamebryo_core --tests > /home/hatch/workspace/openfallout3/b121-check.log 2>&1; echo "CHECK_EXIT=$?"
  cargo test --offline -p fo3_gamebryo_core > /home/hatch/workspace/openfallout3/b121-test.log 2>&1; echo "TEST_EXIT=$?"
'
echo "END=$(date +%s) START_WAS=$START"
