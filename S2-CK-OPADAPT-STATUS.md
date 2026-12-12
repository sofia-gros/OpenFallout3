# S2-CK-OPADAPT — Clean-check of OPADAPT snapshot — FINAL

- Commit: d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3
- Branch: port/s2-w117 (PC worktree A:\Project\openfo3-s2-w117)
- Files of interest: crates/fo3_script/src/opcode_adapters.rs, crates/fo3_script/src/lib.rs
- RA record: S2-RA-OPADAPT-STATUS.md — 78 PASS / 0 FAIL, PC rerun 120/0
- Checked: 2026-12-06 07:39–07:47 JST, VM fresh git-archive extraction. Verification only; no implementation, ledger, or STEP2-STATUS.md files edited.
- Authorization note: git/build/test on this project pre-authorized (owner 2026-11-26 / 2026-12-04); no execution-risk flag occurred.

## VERDICT: FAIL

One required check mismatches exactly: the brief requires **zero warnings in
opcode_adapters.rs / lib.rs**, but the clean build produces **59 warnings in
opcode_adapters.rs** (0 in lib.rs). All other checks match exactly. Per the
procedure (PASS only if every check matches exactly; any mismatch = FAIL with
measured values), the verdict is FAIL on that single criterion.

## Measured record

### PC side (windowless ssh via ssh-pc.sh)
- `git rev-parse HEAD` = d4c9e935d5b62fcec53026aaf4a3fbc7cefdd1c3 ✓
- Branch = port/s2-w117 ✓
- Tracked tree clean: `git status --porcelain --untracked-files=no` produced no output ✓
- `git ls-tree -r <commit>` count = 476
- Archive: `git archive --format=tar` (uncompressed tar), 17,500,160 bytes,
  written to A:\tmp\ck-opadapt.tar
- Archive SHA-256 (PC, certutil): ea7c69fd625d78780e13f80b22ff69d526817c3d7fac4f98a67c8444577b1f27

### Transfer / VM side
- Transferred by scp (inline quoted options) to
  ~/workspace/openfallout3/step2-scratch-ck-opadapt/ck-opadapt.tar
- VM SHA-256 of the same uncompressed tar archive:
  ea7c69fd625d78780e13f80b22ff69d526817c3d7fac4f98a67c8444577b1f27 ✓ (matches PC)
- Extracted file count = 476 ✓ (equals git ls-tree -r count 476)

### Blob identity (set comparison, no brief-supplied file assignment relied on)
- ls-tree blob set for the two files of interest:
  { 78a2c2151231148d1cf69c00b53f353167bb7caa, 16288f92a0204b070789d9e0c7348245c35e2395 }
  (from PC: lib.rs = 78a2c215…, opcode_adapters.rs = 16288f92…, per ls-tree output)
- Extracted files are CRLF in the tar; LF-normalized `git hash-object` results:
  - opcode_adapters.rs → 16288f92a0204b070789d9e0c7348245c35e2395 ∈ set ✓
  - lib.rs → 78a2c2151231148d1cf69c00b53f353167bb7caa ∈ set ✓
  (Raw un-normalized hashes, for the record: opcode_adapters.rs 4b9362dca63891b241c7d86a780eed4ed73345ba, lib.rs 00ca5a9cb4bc7801dce84563cc6ca2fc53a5cae2 — differ only by CRLF.)

### Build / test (VM)
- All extracted file mtimes reset to NOW before building (touch, 2026-12-05 22:40 UTC).
- Environment: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-opadapt/target,
  rustup 1.99.1 PATH (~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin; cargo 1.99.1, rustc 1.99.1).
- `cargo check` → exit 0 ✓
- `cargo check --tests` → exit 0 ✓
- `cargo test -p fo3_script` → exit 0; **120 passed / 0 failed** exactly ✓ (plus doc-tests 0/0)
- Warnings in files of interest:
  - lib.rs: 0 ✓
  - opcode_adapters.rs: **59 ✗ (expected 0)** — all 59 are
    `non_upper_case_globals`: "constant `SCRIPT_OPCODE_ADAPTER_0052xxxx` should
    have an upper case name", for the 59 descriptor constants whose hex VA
    suffix contains a lowercase a–f letter (first at opcode_adapters.rs:64,
    `SCRIPT_OPCODE_ADAPTER_005221a0`). Cargo summary: "`fo3_script` (lib)
    generated 59 warnings" in check, check --tests, and test runs alike.
- Known pre-existing warnings elsewhere observed as expected (not failures):
  fo3_esm ×2, fo3_gamebryo_core geometry.rs:1081 ×1, plus other pre-existing
  workspace warnings (fo3_bsa ×1, fo3_render ×19, etc.) in the workspace-wide
  check; the -p fo3_script test run's own warnings were the 59 above.

## Scratch
- ~/workspace/openfallout3/step2-scratch-ck-opadapt/ : ck-opadapt.tar, extract/, target/, check.log, check-tests.log, test.log, check2.log, check-tests2.log, test2.log
- PC side effect: A:\tmp\ck-opadapt.tar left in A:\tmp (scratch, outside the project tree). No source files touched, nothing committed.
