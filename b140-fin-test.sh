#!/bin/bash
START=$(date +%s)
echo "flock_wait_start_epoch=$START" > ~/workspace/openfallout3/b140-fin-test.log
flock -w 1800 ~/workspace/.cargo-build.lock bash -c 'export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH; export CARGO_BUILD_JOBS=2; export CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/b140-fin-target; date +%s > /home/hatch/workspace/openfallout3/b140-fin-acquired.txt; cd /home/hatch/workspace/openfallout3/vm-drafts/b140 && cargo check --offline -p fo3_gamebryo_core --tests && cargo test --offline -p fo3_gamebryo_core' >> ~/workspace/openfallout3/b140-fin-test.log 2>&1
echo "exit_code=$?" >> ~/workspace/openfallout3/b140-fin-test.log
END=$(date +%s)
echo "total_elapsed_sec=$((END-START))" >> ~/workspace/openfallout3/b140-fin-test.log
if [ -f ~/workspace/openfallout3/b140-fin-acquired.txt ]; then ACQ=$(cat ~/workspace/openfallout3/b140-fin-acquired.txt); echo "flock_wait_sec=$((ACQ-START))" >> ~/workspace/openfallout3/b140-fin-test.log; fi
