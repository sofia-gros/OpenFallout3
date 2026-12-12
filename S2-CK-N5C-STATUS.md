# S2-CK-N5C — compile check slice N5-C commit 86f2baa

Result: **PASS**

## Target verification (PC)
- PC HEAD: 86f2baa19601a5550f6251a74bbda7c3a8efbfb4 on branch port/s2-w107 (worktree A:\Project\openfo3-s2-w107)
- Parent in log: e52c7ab "Port N4-F Tile destructors (5 rows)" — matches brief
- Tracked tree clean (only untracked `target-w107/` present)

## Archive / transfer
- Archive form: **tar** (uncompressed, `git archive --format=tar` on PC, A:\tmp\ck-n5c\n5c-86f2baa.tar, 16,599,040 bytes)
- SHA-256 PC: 32640020722907D1E11AC9DBD6EB75488B2700E23713FF0495B6D9537F949157
- SHA-256 VM: 32640020722907d1e11ac9dbd6eb75488b2700e23713ff0495b6d9537f949157 — **PC == VM**, size identical; scp with inline quoted options only; extraction clean, no EOF errors

## Blob check (LF-normalized)
Extracted files are CRLF; LF-normalized blob SHA-1 computed over CRLF→LF content matches git blobs at HEAD exactly:
- crates/fo3_gamebryo_core/src/small_single_dtors.rs: 264b508e57b8dff8f437ab86dbefe064ac107f8b == git ls-tree blob 264b508e57b8dff8f437ab86dbefe064ac107f8b ✓
- crates/fo3_gamebryo_core/src/lib.rs: 3dbfe5d7f00107ba7ccbc42f3d0357d716f1d10b == git ls-tree blob 3dbfe5d7f00107ba7ccbc42f3d0357d716f1d10b ✓
(Note: bare `git hash-object` on the VM did not normalize CRLF, giving raw hashes; the LF-normalized computation above is the protocol check and matches.)

## Stale-binary guard
- All extracted files' mtimes reset to NOW (`find . -exec touch {} +`) before building; verified timestamp updated.

## Cargo checks (VM, rustc/cargo 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-ck-n5c/target)
- `cargo check -p fo3_gamebryo_core` — **exit 0**
- `cargo check -p fo3_gamebryo_core --tests` — **exit 0**
- Logs: step2-scratch-ck-n5c/check1.log, check2.log

## Warning attribution (FULL list)
Check 1 (lib):
1. fo3_esm image_space.rs:32 unused import `Read` — known pre-existing
2. fo3_esm dial.rs:471 unused mut — known pre-existing
3. fo3_gamebryo_core geometry.rs:1072 never-read assignment to `world` — known pre-existing

Check 2 (--tests) adds:
4. fo3_gamebryo_core bs_simple_array_dtors.rs:1154 unused variable `header` — known pre-existing (--tests only)
5. fo3_gamebryo_core bs_simple_array_dtors.rs:1158 unused variable `header` — known pre-existing (--tests only)
6. fo3_gamebryo_core reserved_noops.rs:41 function-pointer comparison — known pre-existing (--tests only)

**ZERO warnings attributable to small_single_dtors.rs or lib.rs.**

No ledgers flipped, STEP2-STATUS.md untouched, no code edited.
