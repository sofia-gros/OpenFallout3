# S2-W13-LOADSAVE-T3-2 — status
Lane: NiObject Load/SaveBinary Tier-3 slice 2 (implementation), fo3_nif, worktree w13 (A:\Project\openfo3-s2-w13), branch port/s2-w13, base ceb64ee (T3-1 tip).
Scope: NEXT Tier-3 slice (~8-10 rows) from the T3-1 deferred groups, in prep-list order; module crates/fo3_nif/src/stream_load_save.rs (LOAD_SAVE_SPECS 59 entries at base). No ledger flips. Local commit only, no push.
Baseline verified: PC HEAD = ceb64eebb6a691be301328f73b7f390131d5ef97, branch port/s2-w13, clean tree (git status --porcelain empty). Expected fo3_nif tests at base: 60 passed / 0 failed.
Stage: implementation (candidate table complete; binary evidence gathered).

## Per-row binary evidence (REAL Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; scratch disas.py/dis_load.txt/dis_b.txt; f3_decomp as drafting source, binary arbitrated)
- 00b46530 BSOrderedNode Load: base call; bound sub-object LoadBinary on the member at +0xac (callback); then cmp of the stream version field against 23: if > 23 read 1 byte from the underlying stream into the static-bound byte at +0xbc, else that byte = 1. Decomp bsorderednode.cpp agrees verbatim.
- 008b19a0 NiBlendInterpolator Load (0x540 bytes; decomp noehsc variant agrees on every element): base call. Regime >= 0x0a010070: read flags byte, flags &= ~4; read array-size byte; allocate size items (24-byte stride); read weight-threshold f32; if !(flags&1): read interp-count, single-index, high-priority, next-high-priority bytes, then single-time, high-sum, next-sum, high-ease f32s; loop item loads; resolve single interpolator via the stream resolve call, store at +0x18. Regime < 0x0a010070: if version < 0x0a01006e read u16 old-size (size = its low byte) + u16 old-count (read and discarded), else read size byte; allocate; loop item loads FIRST; read manager-controlled byte -> flags bit0 set/clear; read weight-threshold f32; read only-highest byte -> flags bit1 set/clear; count/single: if < 0x0a01006e two u16 reads truncated to bytes, else two byte reads; if version >= 0x0a01006c: resolve single interpolator, read single-time f32; high/next: if < 0x0a01006e two i32 reads, each mapped 0x80000000 -> -128 (byte 0x80) else truncated to byte, else two byte reads. Item load (helper body verified): resolve controller interpolator, read weight f32, normalized-weight f32, read priority as u32 with the same 0x80000000 -> 0x80 conversion, read ease-spinner f32.
- 008b1ee0 NiBlendInterpolator Save: base save; write flags byte, entry-count byte, weight-threshold (4 bytes); if flags&1 return; else write the four bytes (count, single, high, next), the four f32s (single-time, high-sum, next-sum, high-ease), loop item saves (the already-landed InterpArrayItem SaveBinary), then the stream SaveLinkID call on the single interpolator at +0x18 (caller callback).
- 008b2e90 BlendAccum Save: call BlendInterpolator Save (this slice); loop over entry-count: item stride 0x68 — quat-transform save on item+4, quat-transform save on item+0x24, matrix save (9 floats) on item+0x44; then quat-transform save on the accumulated transform at +0x30.
- 008b3c60 BlendAccum Load: call BlendInterpolator Load (this slice); allocate count*0x68 item array; loop: quat-transform load on item+4, quat-transform load on item+0x24, matrix load (9 floats) on item+0x44; then quat-transform load on +0x30. Quat-transform loads carry the stream version (validity gate landed in T3-1).
- 008b6310 NiColorData Load: base call; read u32 num-keys; if > 0: read u32 key type (unconditional), per-type create-function call (stream, numKeys) -> keys, then the set-keys member call (keys, numKeys, type; stride table is internal to the setter).
- 008cd8b0 NiBoolData Load: base call; type local defaults to 5 (STEPKEY); read u32 num-keys; if > 0: if version >= 0x0a010068 read u32 type; key-data-size byte = per-type size table[type]; per-type create call (stream, numKeys) -> keys; per-type fill call (keys, numKeys, key-data-size); set-keys member call.
- 008c3180 NiPosData Load: base call; read u32 count; if > 0: read u32 type (unconditional — NO version gate, verified in binary), size table lookup, create call, fill call, set call.
Key-size/create/fill tables are runtime-registered in the exe (their storage is in the BSS part of .data, zero in the file image), so the port takes the whole per-type dispatch (create+fill+size) as ONE caller-supplied key-group loader callback per class — the same caller-callback treatment this module gives base calls, link resolution and string readers. The stream-visible trace (count read, gated type read, key bytes consumed by the callback) is preserved exactly in the port bodies.

## Group taken and why
Deferred groups in the T3-1/prep order are: (1) BSOrderedNode Load (1 row, G007), (2) NiBlendInterpolator Load/Save (2 rows), (3) NiBlendAccumTransformInterpolator Save/Load (2 rows), (4) key-data group NiColorData/NiBoolData/NiPosData Load (3 rows), (5) NiBlendTransformInterpolator Load (depends on blend core), (6) NiBoneLODController pair. Groups (1)-(3) are each too small to form a ~8-10 row slice alone, so this slice takes the deferred groups IN ORDER, accumulating (1)+(2)+(3)+(4) = 8 rows, stopping before group (5) (which depends on the blend core landed in this same slice) and group (6). The key-data group named in the brief is included as the 4th group in that order.
Repair-pass do-not-touch check: none of the 8 selected VAs are on the list (004af650/004af670/004afa50, 008cf0f0/008cf700, 0061aa60, 00945080, 00abbc00, 00aaa050, 008cab10, 00eb5410/00c2cf90/00c430d0, 008f7ea0) — verified per row below.

## Candidate table (Improvements #10/#23)
Tree grep at HEAD ceb64ee against crates/fo3_nif/src/stream_load_save.rs (59-entry spec table) — to be filled from the actual file grep before coding.
| # | VA | Row (ledger TSV) | Current verdict | Tree grep at ceb64ee | Decision |
|---|---|---|---|---|---|
| 1 | 00b46530 | BSOrderedNode LoadBinary (ledger-G007.tsv) | 関数あるが中身が違う | absent (no match in file) | SELECT |
| 2 | 008b19a0 | NiBlendInterpolator LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent as own row; only the InterpArrayItem Save spec (line 288) + item save fn exist — reused, not re-implemented | SELECT |
| 3 | 008b1ee0 | NiBlendInterpolator SaveBinary (ledger-G060.tsv) | 関数がない未実装 | absent as own row (same InterpArrayItem note) | SELECT |
| 4 | 008b2e90 | NiBlendAccumTransformInterpolator SaveBinary (ledger-G060.tsv) | 関数がない未実装 | absent | SELECT |
| 5 | 008b3c60 | NiBlendAccumTransformInterpolator LoadBinary (ledger-G060.tsv) | 関数がない未実装 | absent | SELECT |
| 6 | 008b6310 | NiColorData LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent | SELECT |
| 7 | 008cd8b0 | NiBoolData LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent | SELECT |
| 8 | 008c3180 | NiPosData LoadBinary (ledger-G061.tsv) | 関数あるが中身が違う | absent | SELECT |
Deferred after this slice: NiBlendTransformInterpolator Load (008bacf0, depends on blend core from this slice), NiBoneLODController Save/Load (008ce720/008ce9d0, link-group loops).
Expected test count BEFORE running: baseline 60 + new tests = 71 passed / 0 failed (spec-table count test updated in place 59 -> 67).

## Implementation + tests
Implemented (8 rows): BSOrderedNode Load, NiBlendInterpolator Load + Save, NiBlendAccumTransformInterpolator Load + Save, NiColorData Load, NiBoolData Load, NiPosData Load. Spec table 59 -> 67. The blend Save reuses the already-landed InterpArrayItem SaveBinary function and the accum pair reuses the T3-1 quat-transform load/save helpers (not re-implemented).
Tests (VM, git-archive route, tar SHA-256 df274f55... verified both sides): flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1. First run: 69 passed / 2 failed — both failures were TEST fixture errors (legacy test used version 0x0a01006a, which is below the 0x0a01006c resolve gate, and the mid-regime fixture placed the high/next bytes before the resolve+single-time block the binary reads first); fixtures fixed, code unchanged. Final: **71 passed / 0 failed** (= baseline 60 + 11 new test functions); doc-tests 0/0; no warnings.
Naming grep over the new code: FUN_/DAT_/Cls_/GlobalObjectO2/canon_va and canon addresses — zero matches (version words are data values).
Stage: transfer to PC + commit (after PC cargo/rustc process check).

## COMMIT (recorded immediately after committing, Improvement #19)
**fae132c4eea37f88129a2f9c54bb71ec65d2eb80** on port/s2-w13 (parent ceb64eebb6a691be301328f73b7f390131d5ef97, T3-1; tree clean after commit). Local only, no push. No ledger flips.
Rows implemented in this commit (8): BSOrderedNode LoadBinary (00b46530), NiBlendInterpolator LoadBinary (008b19a0), NiBlendInterpolator SaveBinary (008b1ee0), NiBlendAccumTransformInterpolator SaveBinary (008b2e90), NiBlendAccumTransformInterpolator LoadBinary (008b3c60), NiColorData LoadBinary (008b6310), NiBoolData LoadBinary (008cd8b0), NiPosData LoadBinary (008c3180). Spec table now 67 entries. Diff: 1 file, +945/-3. File SHA-256 verified both sides: 2f84159a820fd39db3d1ecebcec3b3ca51ea506c6b69c39116fc2e0db631590e.
PC process hardening: process list showed no cargo.exe/rustc.exe before copying/committing. No PC builds run by this lane.
Deferred Tier-3 rows remaining (with reasons): NiBlendTransformInterpolator Load (008bacf0 — depended on the blend core, which landed in this slice; now unblocked for a later slice), NiBoneLODController Save/Load (008ce720/008ce9d0 — link-group loops, own slice). All other Tier-3 rows were already landed in T3-1 or earlier slices.
Stage: DONE.
