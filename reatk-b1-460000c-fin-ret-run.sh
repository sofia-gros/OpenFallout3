#!/bin/bash
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/reatk-b1-460000c-target
cd ~/workspace/openfallout3/vm-drafts/reatk-b1-460000c || exit 1
cp ../reatk-b1-460000/Cargo.lock ./Cargo.lock
cargo check --offline -p fo3_gamebryo_core --tests
CHK=$?
echo "CHECK_EXIT=$CHK"
if [ $CHK -eq 0 ]; then
  cargo test --offline -p fo3_gamebryo_core --test reatk_b1_460000c_trace_expectations_a --test reatk_b1_460000c_trace_expectations_b --test reatk_b1_460000c_trace_expectations_c
  echo "TEST_EXIT=$?"
fi
rm -f ./Cargo.lock
