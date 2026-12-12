# S2-VV-10F3 STATUS — extern-double holds resolved, f3blk_00a40000_o2_3.cpp (ledger-G031)

Started/finished: 2026-12-07 17:03–17:20 JST (fix lane VV-10F3, implementer only)
Scope: ONLY the 3 named holds of VV-10 (00a542a0, 00a59540, 00a59a70), each blocked solely on an extern double constant whose value INV-03 obtained with dual-source bit-identical evidence. These fixes are class (b) fixed-by-me — NOT flip-ready; a separate lane's independent re-audit is required before any flip. No ledger edits, no flips, no push.
Clone: fresh LOCAL clone `vm-drafts/vv-10f3` of `vm-drafts/vv-10f2` @ dba29a2 (branch nextwave-b075-draft, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, identity sofia-gros <sofiagros4@gmail.com>). Never pushed.
Commit: **949b73e** "VV-10F3: resolve 3 extern-double holds in f3blk_00a40000_o2_3 (G031) with evidenced f64 constants" on top of dba29a2. Working tree clean. Files changed: crates/fo3_physics/src/b075_mopp_b.rs, b075_hull.rs, b075_hull_b.rs (88 insertions, 8 deletions).

## Constant-to-row mapping evidence

Mapping was taken from the ledger-G031 canon traces AND the canon source bodies (f3_decomp/src/f3staging/f3blk_00a40000_o2_3.cpp), cross-checked against S2-INV-03-STATUS.md — not from the brief's ordering. All three agree:

| Row | Function (port) | Canon use | Constant (f64, full precision) | Bits |
|---|---|---|---|---|
| 00a542a0 | `prepare_mopp_cast` (b075_mopp_b.rs) | ledger trace `ASN query.tolerance = object->center.w * DAT_…`; canon line 1289 `query.tolerance = object->center.w * DAT_00dfc230;` (extern declared line 1257) | 1.52587890625e-05 (= 2^-16 exactly) | 3ef0000000000000 |
| 00a59540 | `find_common_tangent` (b075_hull_b.rs) | ledger trace `IF(dot>DAT_…)` in both edge loops; canon lines 3994/4007 `if (dot > DAT_00e01a58)` (extern declared line 3956) | 1.0000000116860974e-07 | 3e7ad7f2a0000000 |
| 00a59a70 | `build_plane_from_points` (b075_hull.rs) | ledger trace `IF(plane.LengthSquared()>DAT_…)`; canon line 1141 `if (plane.LengthSquared() > DAT_00db5748)` (extern declared line 1102) | 9.9999997473787516e-05 | 3f1a36e2e0000000 |

Evidence basis (per INV-03): each value derives bit-identically from (A) the MSVC `__real@<hex>` symbol-name → address mapping in f3_decomp/build/units.json and (B) the raw 8 bytes at the VA in the canon Fallout3.exe v1.7.0.3 `.rdata`. No value is guessed. No decompiler identifiers (DAT_/FUN_) appear in port code or comments — the constants carry descriptive names and bit patterns only.

## The 3 rows — class (b) fixed by me

### 00a542a0 prepare_mopp_cast — relative cast tolerance (b075_mopp_b.rs)
- Canon trace: `query.tolerance` is a float field, but the product is computed in double: float `center.w` is promoted, multiplied by the double constant, then truncated to float on assignment. The scaled deltas then multiply by that float tolerance (unchanged).
- Port before: `center.w * 1.52587890625e-5` computed entirely in f32 (the draft's assumed 2^-16 value happened to be correct, but the computation type was not canon's).
- Fix: `let tolerance = (center.w as f64 * TOLERANCE_SCALE) as f32;` with `const TOLERANCE_SCALE: f64 = 1.52587890625e-05;` — double multiply, then cast to f32, exactly canon's order.
- New test `cast_setup_tolerance_exact_scale`: w=1 → tolerance exactly 2^-16 (1.52587890625e-5), w=0.5 → exactly 2^-17. PASS. (Pre-existing `cast_setup_values`, w=4 → 4×2^-16, also still PASS.)

### 00a59540 find_common_tangent — hill-climb strict-improvement epsilon (b075_hull_b.rs)
- Canon trace: `dot` is a float dot product; the comparison `dot > DAT_…` promotes it to double against the double constant, in both the a-edges and b-edges reverse loops.
- Port before: `dot > 1.0e-7` in f32 (draft's assumed 1e-7).
- Fix: both comparisons are now `(dot as f64) > COMMON_TANGENT_EPSILON` with `const COMMON_TANGENT_EPSILON: f64 = 1.0000000116860974e-07;`. All other elements (reverse scans, 2*(na+nb) passes, reseed on change) were VV-10-verified and are untouched.
- New test `tangent_threshold_boundary`: in a configuration where the direction is (-1,0,0), a candidate whose dot is exactly the threshold (f32 1e-7, whose promoted double equals the constant bit-for-bit) does NOT move the tangent (strict >), while a candidate with twice that dot does move. This boundary distinguishes the evidenced constant from a naive f64 `1e-7` literal, which would wrongly accept the equal case. PASS.

### 00a59a70 build_plane_from_points — degenerate-plane guard (b075_hull.rs)
- Canon trace: `plane.LengthSquared()` returns float; the guard `> DAT_…` promotes it to double against the double constant. On pass: normalise and set w = -dot(a); otherwise the caller drops the plane.
- Port before: `plane.length_squared3() > 1.0e-4` in f32 (draft's assumed 1e-4).
- Fix: `(plane.length_squared3() as f64) > PLANE_MIN_LENGTH_SQUARED` with `const PLANE_MIN_LENGTH_SQUARED: f64 = 9.9999997473787516e-05;` (local to the function). Orientation-dot 1e-6 negate branch and all other elements were VV-10-verified and are untouched.
- New test `plane_from_points_threshold_boundary`: cross (-0.01,0,0) gives length² exactly equal to the threshold in f32 → returns None (strict > fails); cross (-0.02,0,0) gives 4e-4 → returns the normalised plane (-1,0,0,0). PASS.

## Note on numeric equivalence
Each evidenced f64 constant equals the corresponding f32 literal promoted to f64 (the truncated-mantissa bit patterns INV-03 documented), so the old f32 computations were numerically indistinguishable for these rows. The change is nevertheless required for trace fidelity: canon evaluates these three spots in double precision (promotion, double multiply/compare, then truncation where the destination is float), and the port now spells exactly that, with the constants pinned to their evidenced bit patterns rather than decimal approximations.

## Test record
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/.vv10f3-target cargo test -p fo3_physics --lib b075` (rustup 1.99.1 toolchain on PATH via /home/hatch/workspace/.cargo/bin, RUSTUP_HOME/CARGO_HOME set as briefed).
- Result: **29 passed, 0 failed** (40 filtered out). Baseline was 26 passed (VV-10F2 / RA-22); the +3 are the new tests above (1 per row). All 26 pre-existing b075 tests still pass.
- Private target dir `.vv10f3-target` deleted after the run. FULLTEST not run (owner stop order; scoped suite only, per brief).

## Summary for coordinator
3/3 named holds of f3blk_00a40000_o2_3.cpp (ledger-G031) implemented with the INV-03 evidenced f64 constants and committed locally as 949b73e in vm-drafts/vv-10f3 (never pushed). Scoped tests 29 passed / 0 failed. Together with VV-10's 23 class-(a) rows and the RA-22-PASSed VV-10F2 fixes, no row of this file remains on hold — but all 3 rows here are class (b) fixed-by-me and require a SEPARATE lane's independent re-audit before any flip; no flip-readiness is claimed.
