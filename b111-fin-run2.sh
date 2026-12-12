#!/bin/bash
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/b111-fin-target
LOG=/home/hatch/workspace/openfallout3/b111-fin-test2.log
cd /home/hatch/workspace/openfallout3/vm-drafts/b111 || exit 99
python3 -c 'import time; print("WAIT_START", time.time())' > "$LOG"
flock -w 1800 /home/hatch/workspace/.cargo-build.lock bash -c '
export PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/b111-fin-target
cd /home/hatch/workspace/openfallout3/vm-drafts/b111
python3 -c "import time; print(\"LOCK_ACQUIRED\", time.time())" >> /home/hatch/workspace/openfallout3/b111-fin-test2.log
cargo check --offline --tests -p fo3_ui >> /home/hatch/workspace/openfallout3/b111-fin-test2.log 2>&1
echo "CHECK_EXIT $?" >> /home/hatch/workspace/openfallout3/b111-fin-test2.log
cargo test --offline -p fo3_ui >> /home/hatch/workspace/openfallout3/b111-fin-test2.log 2>&1
echo "TEST_EXIT $?" >> /home/hatch/workspace/openfallout3/b111-fin-test2.log
'
echo "FLOCK_EXIT $?" >> "$LOG"
