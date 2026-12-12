# S2-W13-LOADSAVE-T3-1 — status
Lane: NiObject Load/SaveBinary Tier-3 slice 1 (implementation), fo3_nif, worktree w13 (A:\Project\openfo3-s2-w13), branch port/s2-w13, base afdd65c (T2-3 tip).
Scope: ONE Tier-3 slice (~8-10 rows) from GEN-LOADSAVE-PREP Tier-3 list (41 bespoke rows), grouped per canon file in prep order; module crates/fo3_nif/src/stream_load_save.rs. No ledger flips. Local commit only, no push.
Baseline (expected, to verify): HEAD afdd65c, clean tree; fo3_nif tests 50 passed / 0 failed.
Stage: candidate selection (Improvements #10/#23) — candidate table BEFORE coding.

## Candidate table (Improvements #10/#23) — Tier-3 list in prep order (excluded_rows.tsv, conditional/loop/endian rows = 41)
Tree grep at HEAD afdd65c against crates/fo3_nif/src/stream_load_save.rs (49-entry spec table; local copy SHA-256 353a921c... matches T2-3 record).
| # | VA | Row (ledger TSV) | Current verdict | Tree grep at afdd65c | Decision |
|---|---|---|---|---|---|
| 1 | 00b46530 | BSOrderedNode LoadBinary (ledger-G007.tsv) | 関数あるが中身が違う | absent | DEFER: sole bsshader/G007 row, own file slice |
| 2 | 008b19a0 | NiBlendInterpolator LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent as own row (named only as InterpArrayItem parent + doc text) | DEFER: foundation row, 3 version regimes + item loop; own slice |
| 3 | 008b1ee0 | NiBlendInterpolator SaveBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: pair of #2 |
| 4 | 008b2e90 | NiBlendAccumTransformInterpolator SaveBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: stride-item loop + matrix sub-reads |
| 5 | 008b3c60 | NiBlendAccumTransformInterpolator LoadBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: pair of #4 |
| 6 | 008b6310 | NiColorData LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent | DEFER: per-type key create/fill tables (key-data slice, with #8/#15) |
| 7 | 008bacf0 | NiBlendTransformInterpolator LoadBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: legacy branch depends on blend core load (#2) |
| 8 | 008cd8b0 | NiBoolData LoadBinary (ledger-G060.tsv) | 関数あるが中身が違う | absent | DEFER: key-data slice (exe-verified: type default 5, version-gated type read, create/fill tables) |
| 9 | 008ce720 | NiBoneLODController SaveBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: link-group loops, own slice |
| 10 | 008ce9d0 | NiBoneLODController LoadBinary (ledger-G060.tsv) | 関数がない未実装 | absent | DEFER: pair of #9 |
| 11 | 008cfa70 | NiBlendPoint3Interpolator LoadBinary (ledger-G060.tsv) | 関数がない未実装 | spec entry exists for SAVE only (line 62); load absent | SELECT |
| 12 | 008d0080 | NiBlendColorInterpolator LoadBinary (ledger-G060.tsv line 391) | 関数がない未実装 | absent | SELECT |
| 13 | 008a8500 | NiInterpController LoadBinary (ledger-G061.tsv) | 関数あるが中身が違う | absent | SELECT |
| 14 | 008b69e0 | NiFloatInterpolator LoadBinary (ledger-G061.tsv) | 関数あるが中身が違う | absent | SELECT |
| 15 | 008c3180 | NiPosData LoadBinary (ledger-G061.tsv) | 関数あるが中身が違う | absent | DEFER: key-data slice (per-type create/fill tables, exe-verified) |
| 16 | 008d0e00 | NiPSysModifierCtlr LoadBinary (ledger-G061.tsv) | 関数がない未実装 | absent | SELECT |
| 17 | 00b46b80 | LoadBinaryWithVersionCheck (ledger-G061.tsv) | 関数がない未実装 | absent | SELECT |
| 18 | 008afe80 | NiQuatTransform LoadBinary (ledger-G062.tsv) | 関数あるが中身が違う | FLAGGED partial: private sub-object helper load_quat_transform (line 462) reads the modern-layout sequence only; no spec entry, version-gated validity tail absent — row NOT implemented; helper not re-implemented, new row function builds on it | SELECT |
| 19 | 008b2710 | NiSingleInterpController LoadBinary (ledger-G062.tsv) | 関数あるが中身が違う | absent | SELECT |
| 20 | 008d1480 | TimedTextEntry LoadBinary (ledger-G062.tsv) | 関数がない未実装 | absent | SELECT |
| +1 | 008cfc60 | NiBlendColorInterpolator SaveBinary (ledger-G041.tsv line 110) | 関数がない未実装 | absent | SELECT: mate of #12, same canon file niblendcolorinterpolator.cpp (ARB VAMAP record verified) |
Slice = 10 rows (#11,12,13,14,16,17,18,19,20 + 008cfc60), in prep-list order, all in the nianimation corridor; chains InterpController->SingleInterpController->PSysModifierCtlr are implemented concretely. Repair-pass items: none of the selected/deferred rows are on the do-not-touch list (checked: 004af650/670/afa50, 008cf0f0/008cf700, 0061aa60, 00945080, 00abbc00, 00aaa050, 008cab10, markers, 008f7ea0 — none selected).
Expected test count BEFORE running: baseline 50 + 10 new tests (spec-table test updated in place) = 60 passed / 0 failed.

## Per-row binary evidence (REAL Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5; scratch dis1.txt/dis2.txt)
- 008cfa70 BlendPoint3 Load: call base blend load; call 3-float load helper on value at +0x30; then per-component x87 compare vs sentinel constants (all components = bits 0xff7fffff, i.e. -f32::MAX) using the test-0x44 parity idiom (= not-equal incl. unordered); any not-equal -> byte [this+0x3c]=1. Port: value_valid = any component != sentinel (f32 != makes NaN count as not-equal, matching the unordered case).
- 008d0080 BlendColor Load: call base blend load; call 4-float load helper on value at +0x30; call 4-component equality helper with the sentinel colour (all -f32::MAX): helper returns 1 iff any component not-equal (unordered counts); then byte [this+0x40]=1. Matches brief + ARB record (vtable-verified identity).
- 008cfc60 BlendColor Save: call base blend save; call 4-float write helper on value at +0x30. Nothing else.
- 008a8500 InterpController Load: call time-controller base load; if 0x0a010068 <= stream version (at stream+0xd8) < 0x0a01006d: read 1 byte via underlying stream; byte != 0 -> flags word at +8 |= 0x20, else &= ~0x20 (tail block verified past first ret).
- 008b69e0 FloatInterpolator Load: call key-based-interpolator base load; read f32 value at +0x0c; resolve object from stream; refcount swap stores it at +0x10 (old released only if different — net field value = resolved object; refcount bookkeeping is the caller's ownership model, per module Link precedent).
- 008d0e00 PSysModifierCtlr Load: call SingleInterpController load (008b2710, this slice); string at +0x38: if stream version < 0x14010001 call fixed-string reader, else string-table-entry reader (tail verified).
- 00b46b80 VersionCheck wrapper: call the object's LoadBinary (exe: thunk to the single-interp-controller body for this class); if stream version < 0x0a010068 call stream epilogue (ResetStreamState). Port: object's LoadBinary supplied as callback (virtual in canon).
- 008afe80 QuatTransform Load: 3-float load (translation), 4-float load (rotation at +0x0c), read f32 scale at +0x1c; if version < 0x0a01006e: read validity byte — if 0, translation.x = sentinel; read byte — if 0, rotation second component = sentinel; read byte — if 0, scale = sentinel (sentinel float at the exe constant = -f32::MAX). Validity bytes read unconditionally in this order inside the gate.
- 008b2710 SingleInterpController Load: call InterpController load (008a8500, this slice); if version >= 0x0a010068: resolve object, refcount swap stores at +0x34 (net value = resolved).
- 008d1480 TimedTextEntry Load: NO base call; read f32 time at +0; string at +4 with the same < 0x14010001 fixed/table gate (tail verified).
f3_decomp sources for all nine canon files agree with the binary on every element above; no disagreements needed arbitration beyond the sentinel identity (ledger trace named the ctor-default constant; the binary's compare constant is the -f32::MAX sentinel — ARB record already noted the exe address of the LoadBinary constant).

## Implementation + tests
Implemented (10 rows): NiBlendPoint3Interpolator Load, NiBlendColorInterpolator Load + Save, NiInterpController Load, NiSingleInterpController Load, NiFloatInterpolator Load, NiPSysModifierCtlr Load, LoadBinaryWithVersionCheck, NiQuatTransform Load, TimedTextEntry Load. Spec table 49 -> 59 (new StreamOp variants ConditionalField/ConditionalLink for gated steps). 008cfc60 IS in this slice's canon file (niblendcolorinterpolator.cpp) and is included; its Load mate 008d0080 likewise.
Tests (VM, git-archive route, tar SHA-256 deeaa21b... = same deterministic archive as T2-3): flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1. First compile hit one error (duplicate Default impl on the new colour fields struct — derive + manual impl); fixed by dropping the derive (manual impl keeps the sentinel default). Result: **60 passed / 0 failed**; doc-tests 0/0. Delta = baseline 50 + exactly the 10 new tests, as stated before running. cargo check: no warnings.
Naming grep over the new file: FUN_/DAT_/Cls_/GlobalObjectO2/canon_va and canon addresses — zero matches (version words and the sentinel bit pattern are data values, not addresses).
Stage: transfer to PC + commit (after PC cargo/rustc process check).

## COMMIT (recorded immediately after committing, Improvement #19)
**ceb64ee** on port/s2-w13 (parent afdd65c, T2-3; tree clean after commit). Full hash appended below once read back. Local only, no push. No ledger flips.
Rows implemented in this commit (10): NiBlendPoint3Interpolator LoadBinary (008cfa70), NiBlendColorInterpolator LoadBinary (008d0080), NiBlendColorInterpolator SaveBinary (008cfc60), NiInterpController LoadBinary (008a8500), NiSingleInterpController LoadBinary (008b2710), NiFloatInterpolator LoadBinary (008b69e0), NiPSysModifierCtlr LoadBinary (008d0e00), LoadBinaryWithVersionCheck (00b46b80), NiQuatTransform LoadBinary (008afe80), TimedTextEntry LoadBinary (008d1480). Spec table now 59 entries. Diff: 1 file, +660/-6. File SHA-256 verified both sides: 280899b0796f273d3c50e2d8b1074c0656383307fdb71b16c4d87aaaa2ff6b9e.
PC process hardening: tasklist showed no cargo.exe/rustc.exe before copying/committing. No PC builds run by this lane.
Deferred Tier-3 rows (with reasons, in candidate table): #1 BSOrderedNode (own G007 file slice), #2/#3 NiBlendInterpolator Load/Save (foundation, 3 version regimes + item loop), #4/#5 NiBlendAccumTransformInterpolator pair (stride loop), #6 NiColorData + #8 NiBoolData + #15 NiPosData (key-data slice: per-type create/fill function tables), #7 NiBlendTransformInterpolator (depends on #2), #9/#10 NiBoneLODController pair (link-group loops). Remaining Tier-3 rows beyond #20 were not candidates for this slice and are untouched.
Full commit hash: ceb64eebb6a691be301328f73b7f390131d5ef97 (read back from the PC worktree after committing; parent afdd65c9ef14ae5535dee71e635083c8e32b882f).
