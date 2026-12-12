#!/bin/bash
CLONE=/home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-580000a
FLOCKLOG=/home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-580000a-fin-flock.log
TESTLOG=/home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-580000a-fin-test.log
echo "requested $(date '+%Y-%m-%d %H:%M:%S %s')" >> "$FLOCKLOG"
flock -w 1800 /home/hatch/workspace/.cargo-build.lock bash -c '
echo "acquired $(date "+%Y-%m-%d %H:%M:%S %s")" >> "'"$FLOCKLOG"'"
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-580000a/target-fin
cd /home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-580000a
cp /home/hatch/workspace/openfallout3/vm-drafts/reatk-b1-420000a/Cargo.lock ./Cargo.lock
{
echo "=== cargo check -p fo3_combat --offline --tests ==="
cargo check -p fo3_combat --offline --tests; echo "check_exit=$?"
echo "=== cargo test -p fo3_combat --offline ==="
cargo test -p fo3_combat --offline; echo "test_exit=$?"
} > "'"$TESTLOG"'" 2>&1
rm -f ./Cargo.lock
echo "released $(date "+%Y-%m-%d %H:%M:%S %s")" >> "'"$FLOCKLOG"'"
'
echo "flock_exit=$?"
