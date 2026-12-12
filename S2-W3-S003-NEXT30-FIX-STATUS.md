# S2-W3-S003-NEXT30-FIX lane status

- Lane: S2-W3-S003-NEXT30-FIX — repair 2 element errors RA-NEXT30 found in NEXT30 slice.
- Scope ONLY: (1) scale_references amount element (unsigned 2^32-adjusted conversion, f64 intermediate, single final f32 rounding; correct enshrining test), (2) AttachOwner::ensure_object register gating (register called unconditionally in empty-slot branch incl. null stored; correct gating test). No other rows touched; NEXT31 files must stay byte-identical (verify git diff).
- Target: PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01, stacked on NEXT31 commit f52db915dc05d51f049e2f4267d9593038151408 (verify HEAD + clean before starting).
- Baseline at f52db91 (per brief): fo3_esm lib 307/0 + integration 37/0.
- Expected counts (stated BEFORE test run): lib 307/0 (same count — fixing 2 existing tests, no new tests unless needed), integration 37/0. If a test is split/added, update this line before running.
- Exe MD5 verified VM copy: cca1519163124089e768cfe336c416a5.
- Stages:
  - [x] Read RA + impl status; early status written
  - [x] Verify binary instruction sequences myself — DONE: scale row shows fild of the +8 dword, test/jge, fadd of the constant at the cited address (bytes verified = 4294967296.0), fmul by scale, single-precision store; ensure row shows allocation-failure path zeroing the stored object, the assign, then the register call reached unconditionally with the stored pointer.
  - [x] Verify PC HEAD/clean — HEAD f52db915dc05d51f049e2f4267d9593038151408, branch port/s2-w01, porcelain empty
  - [x] Extract tree (git archive zip SHA-256 a7455a412a72b627cc931a85af50682fb93d0e6032586390e7ccdb75ca636cce, PC hash matched), edit 2 functions + tests — local diff vs extraction confined to scale_references + AttachOwner::ensure_object and their two tests; naming grep on added lines = zero decompiler identifiers / canon addresses
  - [x] VM test under flock, CARGO_BUILD_JOBS=2, private target, toolchain 1.99.1 — lib 307/0, integration 37/0, doc 0 (exact expectation match)
  - [x] PC transfer, SHA verify, process check before commit, local commit, record hash immediately — commit ce22b15 (see below)

## COMMITTED (recorded immediately after commit, Improvement #19)
- Commit: ce22b15bdf59ca7869d677bae248c7cd14c82005 on PC A:\Project\openfo3-s2-w01, branch port/s2-w01, stacked on f52db915dc05d51f049e2f4267d9593038151408. Local only, NO push. Tree clean after commit.
- Process check immediately before commit: tasklist showed no cargo.exe and no rustc.exe running on the PC.
- PC file SHA-256 484301b5100c6910610ddf60ca308376fb0297603851d8bb947eb8ad9c1904c0 == VM-tested file. PC git status/diff: ONLY crates/fo3_esm/src/tagged_holders.rs modified (+32/-14); all NEXT31 files byte-identical. Diff hunks confined to ScaleEntry/scale_references, AttachOwner::ensure_object, and their two tests.

## Fixed rows (2)
1. scale_references amount element: ScaleEntry.value is now u32 (value dword read unsigned); amount = (f64::from(value) * f64::from(scale)) as f32 — extended-precision product, ONE final f32 rounding, matching the binary's fild + 2^32-adjust + x87 multiply + single-precision store (verified in exe bytes: constant 4294967296.0). Enshrining test corrected from binary semantics: value 4294967294 x 0.5 -> 2147483648.0 (was asserted -1.0); added single-rounding pin 16777217 x 3.0 -> 50331652.0 (was 50331648.0 under the old code).
2. AttachOwner::ensure_object register gating: register(arg, 5, stored id) now runs UNCONDITIONALLY in the empty-slot branch, with identity 0 for the empty stored object when create() fails (binary stores the null and still calls register). Gating test corrected: failed creation now asserts register was called with (1, 5, 0), slot stays empty, no count.

## Tests (VM, expectation stated BEFORE the run in the header above)
Run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, cargo test -p fo3_esm on the f52db91 extraction + the one edited file.
- lib: 307 passed / 0 failed (baseline 307 + 0 new — two existing tests corrected in place, one assertion block added inside the scale test).
- integration: 37 passed / 0 failed (9+1+6+8+5+6+2). Doc-tests 0. Total 344 passed / 0 failed — exact match with expectation.
- Naming grep on added lines: zero decompiler identifiers / canon addresses.
- No ledger flips by this lane (scoped RA + CK + batch follow).
