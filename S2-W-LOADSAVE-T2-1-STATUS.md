# S2-W-LOADSAVE-T2-1 — status

Lane: NiObject Load/SaveBinary **Tier-2 slice 1** (first 8 bespoke-small rows; fo3_nif, worktree w13, branch port/s2-w13).
Base verified on PC before coding: HEAD = FIX-lane commit **e8c437ef406c7db857d871eb68504c711322979a** (S2-FIX-LOADSAVE-DUP), clean tree. Entries written in the POST-CLEANUP table shape (no canon_va field). Local commit only, no push. No ledger flips.

## Candidate rows (first 8 of the prep record's Tier-2 list order) + CURRENT ledger verdicts (checked 2026-12-05 in audit/chunks/ledger-G060.tsv directly; landed-tree check against stream_load_save.rs at e8c437e)

| # | VA | Class / side | Ledger | Current verdict | In landed tree? |
|---|----|--------------|--------|-----------------|-----------------|
| 1 | 008b18f0 | NiBlendInterpolator::InterpArrayItem SaveBinary | G060 | 関数がない未実装 | no |
| 2 | 008b7450 | NiColorInterpolator LoadBinary | G060 | 関数あるが中身が違う | no (no NiColorInterpolator entry/fn) |
| 3 | 008b74e0 | NiColorInterpolator SaveBinary | G060 | 関数がない未実装 | no |
| 4 | 008baaf0 | NiBlendFloatInterpolator SaveBinary | G060 | 関数がない未実装 | no (only its Load mate) |
| 5 | 008cb030 | NiBSplineCompTransformInterpolator SaveBinary | G060 | 関数がない未実装 | no (only its Load mate) |
| 6 | 008cb560 | NiBSplineCompFloatInterpolator SaveBinary | G060 | 関数がない未実装 | no (only its Load mate) |
| 7 | 008cb7f0 | NiBSplineCompColorInterpolator LoadBinary | G060 | 関数がない未実装 | no (only its Save mate) |
| 8 | 008cbb80 | NiBSplineColorInterpolator SaveBinary | G060 | 関数がない未実装 | no |

All 8 still open — none skipped as 合格/already-implemented, no substitutions. Excluded per brief: the 008cf0d0 settled state (post-FIX exactly one quaternion entry — untouched), 00abbc00 (untouched), 004af650/004af670/004afa50, 0061aa60, 00945080 (not in this slice anyway).

## Per-row exe evidence (REAL Fallout3.exe disassembly, capstone; scratch step2-scratch-loadsave-t2-1/dis1.txt)

1. **008b18f0 InterpArrayItem Save**: NO base call. First the stream's link-ID call (stream vtable +0x30) with the item's controller-interpolator pointer (field +0x00); then backing-stream writes in order: weight f32 @+0x04, normalized_weight f32 @+0x08, priority 1 byte @+0x0c, ease_spinner f32 @+0x10. Canon niblendinterpolator.cpp InterpItem::WriteToStream agrees field-for-field (its 3 padding bytes after priority are NOT written).
2. **008b7450 NiColorInterpolator Load**: base call (key-based interpolator base load) → colour-value sub-load (16 bytes) on field @+0x0c → stream DeserializeObject; result stored @+0x1c with refcount release-old/addref-new smart-pointer assignment. Port model: the resolve step is a caller-supplied callback returning the resolved object index; the field holds that index.
3. **008b74e0 NiColorInterpolator Save**: base save call → colour-value sub-save (16 bytes) @+0x0c → stream link-ID call (vtable +0x30) with the colour-data pointer @+0x1c.
4. **008baaf0 NiBlendFloatInterpolator Save**: base save call (blend-interpolator base save) → one 4-byte backing write of the float value @+0x30. Exact mirror of its already-implemented Load mate.
5. **008cb030 NiBSplineCompTransformInterpolator Save**: direct call to NiBSplineTransformInterpolator::SaveBinary (already implemented in this module) → one 0x18-byte backing write @+0x48 = offset/half-range [f32;6]. Chains save_bspline_transform_interpolator, mirroring its Load mate.
6. **008cb560 NiBSplineCompFloatInterpolator Save**: direct call to NiBSplineFloatInterpolator::SaveBinary (@008cab10 in the real exe: spline-interpolator base save + float value @+0x1c + handle @+0x20 — body disassembled and verified by this lane) → one 8-byte backing write @+0x24 = offset/half-range [f32;2]. A `save_bspline_float_interpolator` chaining helper is added with exactly the verified 008cab10 body shape (no spec entry of its own; that row is not in this slice and is NOT claimed/flipped by this lane).
7. **008cb7f0 NiBSplineCompColorInterpolator Load**: direct call to NiBSplineColorInterpolator::LoadBinary (Tier-2 row #9, not this slice — supplied as the base callback) → one 8-byte underlying read @+0x34 = offset/half-range [f32;2]. Mirrors its already-implemented Save mate (single base callback + own pair).
8. **008cbb80 NiBSplineColorInterpolator Save**: base call (spline-interpolator base save) → colour-value sub-save (16 bytes) @+0x1c (the diffuse colour) → one 4-byte backing write @+0x2c = the segment key index (signed; canon nibsplinecolorinterpolator.cpp m_iKey, 0xffff = none).

## Draft deviations (prep drafts were starting points only)
- The prep record gives no field-level drafts for Tier-2 (parameter_table covers Tier-1 only); all 8 bodies were re-derived from the real exe + canon sources above.
- D1 (row 1): ledger trace order confirmed, but the trace's "SaveLinkID" is the FIRST op and there is no base call — a reader assuming the Tier-1 "BaseCall first" convention would mis-shape this row. The spec test's base-call filter is extended for this row.
- D2 (row 6): the ledger row for its base (@008cab10) is titled as a Load-side name in the ledger, but the real-exe body at that address is the SaveBinary (backing-stream writes, spline base SAVE call). Recorded here; ledger repair is the coordinator's, not this lane's.
- D3 (row 2): the ledger's port-side note (blocks/particles.rs NiColorInterpolator::read storing a raw i32 block index) is a different representation in a different module; this slice implements the stream-level body in stream_load_save.rs per the family pattern, with the resolve step as a callback returning the resolved index.

## COMMIT (recorded immediately after committing, Improvement #19)
**268bfb6702809e193cc30b52dd683d3ad537ad93** on port/s2-w13 (parent e8c437e, the FIX-lane commit; tree clean after commit). Local only, no push. No ledger flips. 008cf0d0 settled state untouched (exactly one quaternion entry remains; this slice adds no NiBlendColorInterpolator entry — the similarly named NiBSplineColorInterpolator/NiColorInterpolator are distinct classes).
Rows implemented in this commit (8): InterpArrayItem SaveBinary (008b18f0), NiColorInterpolator LoadBinary (008b7450), NiColorInterpolator SaveBinary (008b74e0), NiBlendFloatInterpolator SaveBinary (008baaf0), NiBSplineCompTransformInterpolator SaveBinary (008cb030), NiBSplineCompFloatInterpolator SaveBinary (008cb560), NiBSplineCompColorInterpolator LoadBinary (008cb7f0), NiBSplineColorInterpolator SaveBinary (008cbb80). Spec table now 38 rows. Diff: 1 file, +364/−6. Also added: StreamOp::Link variant (link-ID write / object-resolve step) and the save_bspline_float_interpolator chaining helper (verified 008cab10 body shape; no spec entry, not claimed).
PC process hardening: a `cargo test -p fo3_esm` batch from another lane was running at first check; waited until tasklist showed NO cargo/rustc before committing. No PC builds run by this lane.

## Tests — VM full fo3_nif suite (git-archive route, flock rule)
- Route: git archive of 268bfb6 on PC → single tar → scp (inline quoted options) → SHA-256 verified both sides: bf703426497568eb3d877bd0665bcf4bb7de6235b31d2c819b8ad8d51d17c132. flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1.
- Result: **39 passed / 0 failed**; doc-tests 0/0.
- Delta reconciliation: FIX status file's expected total at e8c437e = 31 passed (its own VM run was still pending when this lane started; the number is the FIX lane's stated expectation: T1-3's 32 minus the 1 removed blend-color test). This slice adds exactly 8 tests (one per row; the spec-table test was rewritten in place, count unchanged) → 31 + 8 = **39**, matching the run. No other delta.
- Naming grep over the committed stream_load_save.rs: FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon_va — **zero matches**; no canon addresses in code/comments (VAs appear only in this status file).

## Tier-2 family state after this slice
8 of 23 Tier-2 rows implemented (this slice). Remaining 15 start at row #9 (008cbc10 NiBSplineColorInterpolator LoadBinary — the base chain of this slice's row 7) in the prep record's Tier-2 list order. No ledger flips by this lane.
