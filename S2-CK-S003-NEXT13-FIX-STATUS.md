# S2-CK-S003-NEXT13-FIX — VM cargo check (independent confirmation)

- Lane: VM cargo-check lane, OpenFallout3 STEP 2. VM-side only.
- Target commit: 0fa2bfa3b8e823965d6e9b92b094c14b1bf80794
- PC worktree: A:\Project\openfo3-s2-w01 (branch port/s2-w01, parent 2172e7bcc90c3250b8fe3ba59ef5f101733506ce)
- Check: cargo check -p fo3_esm (VM, flock, CARGO_BUILD_JOBS=2)
- Baseline expected: exit 0, only 2 pre-existing warnings (records/image_space.rs unused import; records/dial.rs unused mut)
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. No tool result in this lane was flagged; had one been, it would be noted here and work would CONTINUE.
- Status: COMPLETE — PASS

## Route / transfer
- PC HEAD verified = 0fa2bfa3b8e823965d6e9b92b094c14b1bf80794 (exact target; HEAD has NOT advanced past it — archived the NAMED commit, which was also HEAD)
- PC parent verified via `git log -1 --format=%P`: 2172e7bcc90c3250b8fe3ba59ef5f101733506ce (matches brief)
- PC branch: port/s2-w01; `git status --porcelain`: empty (clean tree)
- Commit subject: `S003-NEXT13 fix: in-place word read and truncating float conversion`
- Diff vs parent: crates/fo3_esm/src/plugin_file.rs only, 27 insertions(+), 13 deletions(-)
- PC git archive --format=tar of named commit 0fa2bfa -> A:\tmp\ck-next13-fix.tar
- PC tar SHA-256 (certutil): 8d938436f82d5a8cbe2e3ac0c766978f6f8a3f300592c834929dfc7ac8319300, size 10403840 bytes
- scp (single file, options inline+quoted, never in a shell variable) -> ~/workspace/openfallout3/step2-scratch-ck-next13-fix/ck-next13-fix.tar, scp exit 0, size 10403840 bytes
- Transfer waited to completion before extracting
- VM tar SHA-256: 8d938436f82d5a8cbe2e3ac0c766978f6f8a3f300592c834929dfc7ac8319300
- SHA-256 MATCH: YES (also matches the hash reported by the fix lane S2-W3-S003-NEXT13-FIX)
- Extracted to: ~/workspace/openfallout3/step2-scratch-ck-next13-fix/src/ (changed file present: crates/fo3_esm/src/plugin_file.rs; lib.rs line 36: `pub mod plugin_file;`)

## cargo check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=<toolchain-bin>:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-next13-fix/target ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo check -p fo3_esm`
- Toolchain: rustup 1.99.1-x86_64-unknown-linux-gnu bin on PATH (~/.cargo/bin shims absent on this VM, as briefed)
- Log: ~/workspace/openfallout3/step2-scratch-ck-next13-fix/cargo-check.log
- Exit code: 0
- Error count: 0
- Warning count: 2
  1. unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32:29 (`use std::io::{self, Cursor, Read};`)
  2. variable does not need to be mutable (unused mut) — crates/fo3_esm/src/records/dial.rs:471:13 (`let mut finish_response`)
- Summary line: `warning: fo3_esm (lib) generated 2 warnings` / `Finished dev profile [unoptimized + debuginfo] target(s) in 18.33s`
- No warnings in the changed file (plugin_file.rs).

## Verdict
PASS — exit 0, 0 errors, exactly the 2 pre-existing baseline warnings with matching file attribution. Independent confirmation of the fix lane's report. No ledger rows flipped; no PC builds/tests run.
