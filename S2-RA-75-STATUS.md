# S2-RA-75 STATUS — re-audit lane RA-75 — COMPLETE

- Scope: VV-67 commit 9a6c093 (parent 08472ab), row 007de400 only, canon src/f3staging/f3blk_007c0000_o2.cpp (Tgt13::FUN_007de400, read in full in f3_decomp).
- VERDICT: **PASS (flip-ready)** for row 007de400. No ledger flip, no push (per brief).

## 1. Form / trace (canon vs port, full body read)
Canon (f3blk_007c0000_o2.cpp:21204-21216): `iB2 = 128.0f; if (actor->FUN_006f9ef0() * (double)0.5f > 100.0) iB2 = DAT_01032adc; i4 = GetTotalPathLength(); cell3 = i4 - iB2; if (cell3 < 0.0) cell3 = (float)(i4 * (double)0.5f); idx = GetPointAtDistance(0.0f, cell3);`
Port (am.rs path_validity_recheck, solve-ok & flags>=2 branch): `let mut limit = 128.0f32; if actor_speed * 0.5 > 100.0 { limit = POINT_AT_DISTANCE_LIMIT; } let mut cell = total - limit; if cell < 0.0 { cell = (total as f64 * 0.5) as f32; }` — order, gates, operand types (f64 speed test, f64 halving cast back to f32) all match canon exactly. Constant form is trace-identical: canon reads a compile-time constant inside the function (extern const float, .rdata, no writes — INV-10 route 1/2d); port defines `pub const POINT_AT_DISTANCE_LIMIT: f32 = 256.0;` directly above the function in the same file and assigns it at exactly the canon read point. No decompiler identifiers in added lines (grep of diff `+` lines for DAT_/raw addresses/FUN_: zero hits); name and comments are descriptive only.

## 2. Signature change (independent grep, whole clone @ 9a6c093)
- `limit_global_value`: ZERO occurrences in the tree (grep exit 1).
- `path_validity_recheck`: definition + header comment in am.rs, and the ONLY call sites are the two new tests in am.rs's own `mod tests` (fast/slow), both written against the new signature. No production caller, no other test caller. VV-67's claim verified; removal breaks nothing, semantically or compile-wise (suite compiles green, §5).

## 3. Value — independently re-derived (not just citing INV-10)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches INV-10).
- units.json: `?DAT_01032adc@@3MB` -> `0x00dc2e08` (lines 182533/601238/603123, plus 3MA at 187939) — confirmed by my own grep.
- objdump of the real function: at 0x007de792 `flds 0xdc2e08`, gated exactly as canon (flds 0xdcb248 default at 0x7de76d; call speed query; fmull 0xdb7de8; fcompl 0xdba730; jne keeps default).
- File bytes: PE parse gives .rdata RVA 0x99b000 / rawptr 0x999a00; VA 0xdc2e08 -> file offset 0x9c1808 -> bytes `00 00 80 43` = bits 0x43800000 = **256.0f**. Neighbour cross-checks from the same bytes: 0xdcb248 = 128.0f, 0xdc31b4 = 512.0f, 0xdb7de8 = 0.5 (f64), 0xdba730 = 100.0 (f64) — all exact. Value confirmed.

## 4. VV-67 caveat — checked, does not limit the verdict (with one precision)
Port body: `let _ = cell;` then tag-only `log.rec("point_at_distance(0,cell)")` — the numeric cell is indeed unobservable through the Log, so no test can distinguish 256 vs the old f32::MAX seam through output; VV-67's reading of the PORT is correct.
Precision vs the brief's presumption: canon does NOT discard cell3 — it passes it to GetPointAtDistance(0.0f, cell3) whose result idx goes to the set-position sibling. The discard is the port's pre-existing tag-only seam abstraction (the sibling call itself is likewise tag-only), already the accepted form in RA-74's PASS for this row; it is not introduced by VV-67. The computation itself (total − limit, halving only if negative, in that order) is present and trace-identical in the port, and the new tests pin the constant's value/bits (0x43800000) plus fast/slow branch selection. So the caveat limits only log-observability of the boundary, not the trace verdict. PASS stands.

## 5. Own test run (TEST-EVIDENCE RULE)
Command: `cargo test -p fo3_combat wv_b13` in vv-67/clone, under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/ra-75/target (deleted after).
Result read from my own log ~/workspace/openfallout3/ra-75/test.log: **149 passed / 0 failed** — confirms VV-67's claim (146 + 3 new).

## Flip-readiness
Row 007de400 is flip-ready on this commit. This completes RA-74's judged-on-form PASS for 007de400 with the value now applied in-tree.
