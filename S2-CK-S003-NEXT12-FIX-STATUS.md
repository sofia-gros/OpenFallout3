# S2-CK-S003-NEXT12-FIX — VM cargo check (independent confirmation)

- Target commit: 57500dc8836f3912f64733d167d57faf9da1e28c
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01, parent 428cfae)
- Check: cargo check -p fo3_esm (VM, flock, CARGO_BUILD_JOBS=2)
- Baseline expected: exit 0, only 2 pre-existing warnings (records/image_space.rs unused import; records/dial.rs unused mut)
- Status: COMPLETE — PASS

## Route / transfer
- PC HEAD verified = 57500dc8836f3912f64733d167d57faf9da1e28c (exact target; log: 57500dc on top of 428cfae)
- PC git archive --format=tar of named commit 57500dc -> A:\tmp\ck-next12-fix.tar
- PC tar SHA-256: 631537D388BA700F0CCF821975DE9677EFE8095F1E1AE12AA852827AC5B729DB, size 10383360
- scp (single file, options inline+quoted) -> ~/workspace/openfallout3/step2-scratch-ck-next12-fix/ck-next12-fix.tar
- Transfer waited to completion before extracting (initial partial read during transfer was NOT used)
- VM tar SHA-256: 631537d388ba700f0ccf821975de9677efe8095f1e1ae12aa852827ac5b729db
- SHA-256 MATCH: YES
- Extracted to: ~/workspace/openfallout3/step2-scratch-ck-next12-fix/src/

## cargo check
- Command: flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next12-fix/target cargo check -p fo3_esm
- Toolchain: rustup 1.99.1-x86_64-unknown-linux-gnu bin on PATH
- Log: ~/workspace/openfallout3/step2-scratch-ck-next12-fix/cargo-check.log
- Exit code: 0
- Error count: 0
- Warning count: 2
  1. unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
  2. variable does not need to be mutable (unused mut) — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response`)
- Summary line: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile in 18.66s`

## Verdict
PASS — exit 0, 0 errors, exactly the 2 pre-existing baseline warnings with matching file attribution. Independent confirmation of the fix lane's report. No ledger rows flipped; no PC builds/tests run.
