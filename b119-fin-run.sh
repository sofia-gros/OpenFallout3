#!/bin/bash
START=$(date +%s)
echo "flock request at $(date -Is) epoch=$START"
flock -w 1800 ~/workspace/.cargo-build.lock bash -c '
ACQ=$(date +%s)
echo "flock acquired at $(date -Is) epoch=$ACQ"
echo "FLOCK_WAIT_SECONDS=$((ACQ - '"$START"'))"
cd ~/workspace/openfallout3/vm-drafts/b119 || exit 99
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/b119-fin-target
echo "=== cargo check --offline --tests ==="
cargo check --offline --tests
CHECK_RC=$?
echo "CHECK_RC=$CHECK_RC"
if [ $CHECK_RC -ne 0 ]; then exit $CHECK_RC; fi
echo "=== cargo test --offline ==="
cargo test --offline
echo "TEST_RC=$?"
'
RC=$?
echo "OUTER_RC=$RC total_elapsed=$(( $(date +%s) - START ))s"
rm -rf ~/workspace/openfallout3/b119-fin-target
exit $RC
