#!/bin/bash
CLONE=~/workspace/openfallout3/vm-drafts/reatk-b1-600000c
LOG=~/workspace/openfallout3/reatk-b1-600000c-fin-test.log
cp ~/workspace/openfallout3/vm-drafts/reatk-b1-600000d/Cargo.lock $CLONE/Cargo.lock
echo "FLOCK_REQUEST $(date -Is)" >> $LOG
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
echo "FLOCK_ACQUIRED '"$(date -Is)"'"
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
cd ~/workspace/openfallout3/vm-drafts/reatk-b1-600000c
export CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/reatk-b1-600000c/target_priv_b113c
export CARGO_BUILD_JOBS=2
for c in fo3_ui fo3_navigation fo3_gamebryo_core; do
  echo "=== CHECK $c ==="
  cargo check --offline --tests -p $c 2>&1 | tail -5
  echo "CHECK_EXIT_${c}=${PIPESTATUS[0]}"
  echo "=== TEST $c ==="
  cargo test --offline -p $c 2>&1
  echo "TEST_EXIT_${c}=$?"
done
' >> $LOG 2>&1
echo "FLOCK_DONE $(date -Is)" >> $LOG
rm -f $CLONE/Cargo.lock
echo "ALL_DONE" >> $LOG
