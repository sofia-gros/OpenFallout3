# S2-VV-14F3 STATUS — fixes for RA-32's 3 MISMATCH rows, hkgpmesh.cpp (ledger-G145)

Lane: VV-14F3 (fix lane; implementer only — no ledger edit, no flip, no push).
File: src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp (58 rows; scope = only the 3 rows RA-32 judged MISMATCH).
Base: f06b440 (VV-14F2 final form). Work clone: ~/workspace/openfallout3/vm-drafts/vv-14f3 (fresh `git clone --local` from vv-14f; identity sofia-gros <sofiagros4@gmail.com>; origin re-pointed to the GitHub URL; never pushed).
Fix commit: **126e382** "VV-14F3: hkgpmesh.cpp precision fixes for RA-32's 3 mismatches (G145)" (3 files, +58/−20).
Evidence: S2-RA-32-STATUS.md read in full; canon bodies re-read by me in the f3_decomp extract (vv-14/scratch/canon_bodies.txt: 00e13fa0 canon lines 8344-8515, 00e1b750 lines 1994-2050, 00e27850 lines 12123-12237); ledger traces in audit/chunks/ledger-G145.tsv.
Discipline note: one exec result during this lane carried an execution-risk notice attached to this project's own search output; per the owner's standing pre-authorization (2026-12-07 14:57 JST) it was noted and work continued, not parked.

## Classification of the 3 rows

All 3 rows: **class (b) fixed-by-me — needs independent re-audit (RA) by a different lane.** No other element of these rows was changed; no other row was touched.

### 00e13fa0 — (b) fixed: hardware reciprocal approximation as the Newton initial guess
- Canon evidence: `r = _mm_rcp_ps(t); p = _mm_mul_ps(_mm_mul_ps(r, t), r); *a2 = _mm_sub_ps(_mm_add_ps(r, r), p);` — the approximated extents are then passed to the centre-normalize callee, the extents-normalize callee, and the node-reset callee, in that order, and only afterwards are the saved extents restored. So the approximation's low bits are consumed before the restore (RA-32's point).
- Draft defect: `r = [1.0/t; 4]` (exact, correctly rounded reciprocal) as the initial guess.
- Fix (b082_mesh_geom.rs, `bounds_center_and_extents`): new helper `reciprocal_approx(t)` supplies the initial guess; the Newton step itself (`p = r*t*r`, result `2r − p`, same operand grouping) is unchanged.
- How the approximation is modelled, and why: this codebase already models a hardware approximation instruction in geometry_mesh.rs `reciprocal_sqrt` — on x86_64 it executes the actual SSE instruction (`_mm_rsqrt_ss`), and off-x86_64 it falls back to the exact value. `reciprocal_approx` follows that precedent exactly: on x86_64 it executes `_mm_rcp_ps` itself (`_mm_loadu_ps` → `_mm_rcp_ps` → `_mm_storeu_ps`), so the initial guess carries the instruction's own ~12-bit approximation rather than a software re-derivation; off-x86_64 it falls back to the exact reciprocal (documented in the doc comment, same limitation as the rsqrt precedent).
- Why the RA-21 precedent does not carry over: RA-21 judged the hkaabbtree ReciprocalHolder row PASS with `_mm_rcp_ps` represented by the exact scalar reciprocal. That representation was exact-only, and in that row the corrected value was stored into a holder field with no intervening callee consuming it in a pre-restore window the way this row's extents-normalize callee consumes the approximated extents before the saved-extents restore. Because RA-32 showed a defined, game-visible difference cannot be excluded here, the exact-only representation is not sufficient for this row; the hardware instruction is used instead.
- Regression coverage: new x86_64-gated test `bounds_reciprocal_uses_hardware_approximation` (in b082_mesh_geom2 tests) captures the value delivered to the extents-normalize seam for t = 0.104110003 (all four lanes) and pins its bits to 0x4119aeff — the hardware-approximation + one-Newton-step result, verified independently with a native SSE probe (exact-reciprocal start gives 0x4119af01, 2 ulp away).

### 00e1b750 — (b) fixed: angle carried in f64 through the sqrt
- Canon evidence: `double angle = DAT_01021928; … f108 = (float)sqrt(angle) * DAT_010290b0 * DAT_0109cc78 * 2.0f;` — double-precision sqrt of the untruncated constant, truncated to float once, then the f32 multiply chain.
- Draft defect: `mesh_state_defaults` took `angle: f32` and computed `angle.sqrt()` in f32 on the already-truncated value.
- Fix (b082_mesh_ops.rs, `mesh_state_defaults`): parameter changed to `angle: f64`; computed field is now `angle.sqrt() as f32 * scale_a * scale_b * 2.0` — f64 sqrt, single truncation to f32, then the same f32 chain in the same order. No other field or seam order changed.
- Regression coverage: assertion added to the existing `defaults_and_factory` test — for angle = 6.907323362443115 the computed field's bits are pinned to 0x40a83415 (f64-sqrt path); truncating the angle to f32 first yields a result 1 ulp lower (verified numerically before writing the test).

### 00e27850 — (b) fixed: pad truncated to f32 first, then f32 add/sub; range also made f64-based
- Canon evidence: `float ptr = (float)(((double)(&s.x)[i] - (double)(&s.x)[j]) * DAT_01011588); mn.f[j] = mn.f[j] - ptr; fa.f[j] = fa.f[j] + ptr;` — pad computed in f64, truncated to f32, then plain f32 arithmetic.
- Draft defect: pad kept in f64 and the adjustments done as `(mn[j] as f64 - pad) as f32` / `(fa[j] as f64 + pad) as f32` (double rounding).
- Fix (b082_mesh_geom2.rs, `transformed_point_bounds`): `let pad = (((size[i] as f64) - (size[j] as f64)) * pad_ratio) as f32; mn[j] = mn[j] - pad; fa[j] = fa[j] + pad;` — single f32 rounding, then f32 ops. The `size[j] = size[i]` direct assignment (already correct) is unchanged.
- Secondary element in the same row, also fixed (RA-32 flagged it as "secondary, same class"): canon `range = (float)(DAT_01029790 - (f * 2.0f))` is a double-precision subtraction (f32 product promoted) truncated to float, while the draft took an f32 `range_base` and subtracted in f32. The parameter is now `range_base: f64` and `range = (range_base - (f * 2.0) as f64) as f32`, with the f32 product formed first as canon spells it. Callers: only this file's own test used the parameter, so no other code is affected.
- Regression coverage: new test `bounds_equalize_pad_truncates_to_f32_first` — inputs (sizes 18.711561 / 6.433967, pad ratio 0.44237266920856716, min[1] = 3.7422037) chosen so the two roundings actually differ; min[1] bits pinned to 0xbfd83368 (canon f32-first path; the f64-adjustment path gives 0xbfd83366, verified numerically before writing the test).

## Test leg (run by me, VV-14F3)
- Command: toolchain PATH prepended (/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin), `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/vv-14f3/target-vv14f3`: `cargo test -p fo3_physics b082`.
- Result: **34 passed; 0 failed** (baseline at f06b440 was 32/32 per RA-32; +2 new tests — the pad test and the hardware-reciprocal test; the f64-sqrt pin is an added assertion inside the existing defaults test). Exit 0.
- Private target dir deleted after the run. File-size house rule kept: b082_mesh_geom.rs 397 lines, b082_mesh_geom2.rs 313, b082_mesh_ops.rs 389 (all ≤ 400).
- No push, no ledger edit, no flip by this lane.
