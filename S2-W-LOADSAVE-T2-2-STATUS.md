# S2-W-LOADSAVE-T2-2 — status

Lane: NiObject Load/SaveBinary Tier-2 slice 2 (rows #9–#16), fo3_nif, worktree w13, branch port/s2-w13, base 268bfb6 (T2-1).
Started 2026-12-05 09:09 JST. Tier-2 order derived from prep excluded_rows.tsv (markers excluded to Tier-3): #9 008cbc10, #10 008d0540, #11 008d1ca0, #12 008d1d80, #13 0083baa0, #14 00849c40, #15 00851810, #16 00851850.
09:20 JST: all 8 ledger verdicts = 関数がない未実装 (G060 x4, G067 x4); none present in landed tree (only Load mates of #10/#14 exist). All 8 bodies re-derived from REAL exe (MD5 verified cca15191...): every row is a clean Tier-2 mirror — no Tier-3 deferrals, no VA/title mismatches. Implementation written (8 spec entries, 46 total; 9 functions incl. both BSResizableTriShape sides; 8 new tests), naming grep clean, SHA-256 verified copy on PC (60a832bc...). Waiting out another lane's `cargo test -p fo3_esm` (PID 5756, started 09:11) before committing, per brief.

## COMMIT (recorded immediately after committing, Improvement #19)
**b893cd4c025568a4791dc7001d549c131fe9fd92** on port/s2-w13 (parent 268bfb6, T2-1; tree clean after commit). Local only, no push. No ledger flips. (First commit fef6fcc was amended in place before any push: the VM run caught a stray comma line at the spec-table seam — `error: expected expression, found ','` at line 325 — fixed, re-copied with SHA-256 verified, amended to b893cd4, +384/−3.)
Rows implemented in this commit (8): NiBSplineColorInterpolator LoadBinary (008cbc10), NiBlendBoolInterpolator SaveBinary (008d0540), NiBSplineInterpolator LoadBinary (008d1ca0), NiBSplineInterpolator SaveBinary (008d1d80), NiCamera SaveBinary (0083baa0), BSPackedAdditionalGeometryData SaveBinary (00849c40), BSResizableTriShape SaveBinary (00851810), BSResizableTriShape LoadBinary (00851850). Spec table now 46 rows. Diff: 1 file, +384/−3.

## Per-row exe evidence (REAL Fallout3.exe, capstone; scratch step2-scratch-loadsave-t2-2/dis1.txt; MD5 cca1519163124089e768cfe336c416a5 verified)
- #9 008cbc10 NiBSplineColorInterpolator Load: base call to the spline-interpolator load (row #11's body) → colour sub-load (16 bytes) on field +0x1c → 4-byte read @+0x2c (key index). Exact mirror of its implemented Save mate. Ledger verdict: 関数がない未実装 (G060).
- #10 008d0540 NiBlendBoolInterpolator Save: blend base save call → 1-byte backing write @+0x30. Mirror of its implemented Load mate. 未実装 (G060).
- #11 008d1ca0 NiBSplineInterpolator Load: interpolator base load call → underlying reads f32 @+0x0c (start), f32 @+0x10 (end) → two stream object-resolve steps, each stored with refcount release-old/addref-new assignment @+0x14 (transform data), @+0x18 (spline basis data). Port model: caller-supplied resolve callback returning the resolved index, per the NiColorInterpolator Load pattern. 未実装 (G060).
- #12 008d1d80 NiBSplineInterpolator Save: interpolator base save call → backing writes f32 @+0x0c, f32 @+0x10 → two stream link-ID calls (vtable +0x30) with fields +0x14, +0x18. Mirror of #11. 未実装 (G060).
- #13 0083baa0 NiCamera Save: AV-object base save call → backing writes in order: u16 constant 0 (flags), f32 @+0xdc/+0xe0/+0xe4/+0xe8/+0xec/+0xf0 (frustum left/right/top/bottom/near/far), 1 byte @+0xf4 (orthographic), f32 @+0x100/+0x104/+0x108/+0x10c (port min/max U/V), f32 @+0x110 (trailing value), stream link-ID call with null (scene), u32 0, u32 0 (item-update counts). Matches the ledger trace token-for-token. 未実装 (G067).
- #14 00849c40 BSPackedAdditionalGeometryData Save: additional-geometry-data base save call → backing writes f32 @+0x2c, f32 @+0x30. Mirror of its implemented Load mate. 未実装 (G067).
- #15 00851810 BSResizableTriShape Save: tri-shape base save call → 4-byte backing write @+0xc4. 未実装 (G067).
- #16 00851850 BSResizableTriShape Load: tri-shape base load call → 4-byte underlying read @+0xc4. 未実装 (G067).
No deferrals, no stopped rows: all 8 were clean Tier-2 (no version gates, loops, or presence-gate allocation in the exe bodies). Exclusions untouched: 00abbc00, 004af650/004af670/004afa50, 008cf0d0, 008cab10 (no spec entry added for it; #11/#12 take the spline-interpolator base as a caller callback, exactly as T2-1 did).

## Tests — VM full fo3_nif suite (git-archive route, flock rule)
- Route: git archive of b893cd4 on PC → tar → scp (inline quoted options) → SHA-256 verified both sides: f6165817a01855765d496df14031a3af33066ffc4cb04a92229eb069e38cb2fa. flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1.
- Result: **47 passed / 0 failed**; doc-tests 0/0. Delta: T2-1 baseline 39 + exactly 8 new tests (one per row; spec-table test updated in place) = 47 ✓.
- Naming grep over the committed file: FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon_va — zero matches; no canon addresses in code/comments/tests (VAs only in this status file).
- PC process hardening: waited out another lane's `cargo test -p fo3_esm` (PID 5756) until tasklist showed no cargo/rustc before the first commit; the amend commit was made with the process list empty. No PC builds run by this lane.

## Tier-2 family state after this slice
16 of 23 Tier-2 rows implemented (T2-1: 8, this slice: 8). **Remaining Tier-2: 7** — next in prep order: #17 00ad20a0 NiPSysCollider LoadBinary (ledger: 関数あるが中身が違う, G072), #18 00abfb50 NiPSysSphereEmitter LoadBinary (中身が違う, G073), #19 008a39f0 BooleanKey LoadBinary (中身が違う, G074), #20 008f7ea0 (staging vtable-dispatch row, G348), plus the 3 rows my Tier-2/Tier-3 boundary reconstruction could not place with certainty (prep counts 23 Tier-2; 20 are firmly ordered above — the coordinator should confirm the last 3 against the prep generator before the next slice). No ledger flips by this lane.
