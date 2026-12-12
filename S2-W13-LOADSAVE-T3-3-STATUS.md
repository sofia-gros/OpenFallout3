# S2-W13-LOADSAVE-T3-3 — status
Lane: LAST Load/SaveBinary Tier-3 slice (3 rows), fo3_nif crates/fo3_nif/src/stream_load_save.rs, PC worktree A:\Project\openfo3-s2-w13, branch port/s2-w13, base 8fe09ad56ba6746af11d79ed6f929450c5bc7068 (T3-2-FIX). Baseline fo3_nif 71/0. Local commit only, no push, no ledger flips.
Stage: DONE (committed).

## COMMIT (recorded immediately after committing, Improvement #19)
**a49578e43201b95019ff7e6eff5766e1c38c5037** on port/s2-w13 (parent 8fe09ad56ba6746af11d79ed6f929450c5bc7068, T3-2-FIX; tree clean after commit). Local only, no push. No ledger flips.
Rows implemented in this commit (3): NiBlendTransformInterpolator LoadBinary (008bacf0), NiBoneLODController SaveBinary (008ce720), NiBoneLODController LoadBinary (008ce9d0). Spec table now 70 entries. Diff: 1 file, +388/-3. File SHA-256 verified both sides: 8a807182b5a5285c0ad00fe90a2caa2054d30071862c6692e86e63f9054ebb77.
Tests (VM, git-archive-equivalent tree copy of the 8fe09ad base + edited file): flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1. **76 passed / 0 failed** (= baseline 71 + 5 new test functions, exactly as predicted); doc-tests 0/0; cargo check 0 warnings. Naming grep over the file: FUN_/DAT_/Cls_/GlobalObjectO2/canon_va — zero matches.
PC process check immediately before committing: no rustc.exe running; one cargo.exe (PID 29896, started 13:24 JST) running `cargo test -p fo3_esm` — another lane's crate, no rustc child, not a w13 build; the commit is a w13 .git-only operation and proceeded.
This completes the Load/SaveBinary Tier-3 rows: no deferred Tier-3 rows remain.

## Verified base
PC HEAD = 8fe09ad56ba6746af11d79ed6f929450c5bc7068, branch port/s2-w13, clean tree (porcelain empty). Exe MD5 cca1519163124089e768cfe336c416a5 confirmed.

## Candidate table (Improvements #10/#23)
| # | Ledger key | Row (ledger-G060.tsv) | Current verdict | Tree grep at 8fe09ad | Decision |
|---|---|---|---|---|---|
| 1 | 008bacf0 (line 175) | NiBlendTransformInterpolator LoadBinary | 関数がない未実装 | absent (no NiBlendTransformInterpolator in stream_load_save.rs) | SELECT |
| 2 | 008ce720 (line 361) | NiBoneLODController SaveBinary | 関数がない未実装 | absent | SELECT |
| 3 | 008ce9d0 (line 363) | NiBoneLODController LoadBinary | 関数がない未実装 | absent | SELECT |
These are the only remaining Tier-3 rows (per T3-2 status deferred list).

## Per-row binary evidence (real Fallout3.exe; scratch disas.py/dis_rows.txt; f3_decomp as drafting source, binary arbitrated)
- 008bacf0 BlendTransform Load (0x78 bytes): call NiBlendInterpolator LoadBinary (0x8b19a0, the T3-2 body) with this/stream; cmp stream version field [stream+0xd8] vs 0x0a01006e, jae return. Below the gate: build a 0x20-byte scratch quaternion transform on the stack (translation = 3 dwords of the unset sentinel -FLT_MAX from .data, rotation = 4 dwords from a .data constant, scale = -FLT_MAX from .rdata), then call the quaternion-transform LoadBinary (0x8afe80 = the T3-1 load_quat_transform_binary body) on the scratch value with the stream; the scratch value is then discarded (function returns, no store to this). NOTE: the ledger/decomp trace's constant values (zero translate / identity rotation / scale 1.0) DISAGREE with the binary (unset sentinel pre-fill); the disagreement is moot because the transform load overwrites every component (3+4 floats, scale, then the 3 validity bytes of the same <0x0a01006e regime) before the value is discarded. Stream-visible trace = base load + one full quat-transform load, gated on version < 0x0a01006e.
- 008ce720 BoneLOD Save: base SaveBinary call (0x838320); write i32 lod [+0x34]; write u32 lodCount [+0x38]; write u32 node-group count (= u16 array size at +0x46 widened); per group: null -> write u32 0, else write u32 element count then SaveLink (stream vtbl +0x30) per element in order; write u32 skin-group count (u16 size at +0x56); per group: null -> 0, else count then per pair SaveLink(node) then SaveLink(reference); write u32 default-node count [+0x64]; SaveLink per default in order. Decomp agrees on every element.
- 008ce9d0 BoneLOD Load: base LoadBinary call (0x8381d0); read i32 currentLOD -> +0x34; read u32 lodCount -> +0x38; read u32 node-group count; per group: allocate a new group (0xc bytes, zero-filled) and SetAt(i) BEFORE reading its u32 child count (presence-gate allocation); per child: placeholder-add then one stream read-link call (0x82b560); read u32 skin-group count; per group: allocate + SetAt, read child count; per child: allocate a new skin-info (8 bytes), add it, then TWO read-link calls (geometry + instance); read u32 extra count; per extra: placeholder-add to the extra group, then one read-link call. Decomp agrees on every element. Port model: read-link = caller resolve callback returning the resolved index (module convention); placeholder adds are the original's fixup bookkeeping.

## Expected counts (stated BEFORE running)
Spec table 67 -> 70. Tests: baseline 71 + 5 new test functions = 76 passed / 0 failed expected (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir, toolchain 1.99.1).
