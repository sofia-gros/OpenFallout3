# S2-RA-36 STATUS — independent re-audit of VV-10F3's 3 extern-double fixes, f3blk_00a40000_o2_3.cpp (ledger-G031)

Lane: RA-36 (independent re-audit; judge only, no fixes, no ledger edits, no flips, no push)
Date: 2026-12-07 (JST). Owner pre-authorization (2026-12-07 14:57 JST) applied; no execution-risk stop occurred.
Final form audited: `vm-drafts/vv-10f3` @ **949b73e** (diff vs dba29a2 inspected in full: only the 3 constant sites + 3 new tests changed).
Sources re-read independently by this lane: canon bodies in `f3_decomp/src/f3staging/f3blk_00a40000_o2_3.cpp`, ledger traces in `audit/chunks/ledger-G031.tsv`, S2-VV-10F3-STATUS.md, S2-INV-03-STATUS.md. All bit-pattern arithmetic below was recomputed by this lane (Python `struct`, IEEE-754), not copied from the fix lane's report.

## Verdict summary

| Row | Verdict |
|---|---|
| 00a542a0 | **PASS** |
| 00a59540 | **PASS** |
| 00a59a70 | **PASS** |

3/3 PASS. With the other 43 rows already flip-ready (out of this lane's scope), the file stands 46/46 merge-ready from this lane's judgement. This lane made no flip.

## Constant-to-row mapping — verified from traces, not brief order

Confirmed independently in BOTH the ledger-G031 traces and the canon source (grep -n on the canon file):

| Row | Canon DAT | Canon declaration / use lines | Ledger trace element |
|---|---|---|---|
| 00a542a0 | DAT_00dfc230 | decl line 1257; use line 1289 `query.tolerance = object->center.w * DAT_00dfc230;` | `ASN query.tolerance = object->center.w * DAT_00dfc230` |
| 00a59540 | DAT_00e01a58 | decl line 3956; uses lines 3994 AND 4007 `if (dot > DAT_00e01a58)` (a-loop and b-loop) | two `IF(dot>DAT_00e01a58)`, one per loop |
| 00a59a70 | DAT_00db5748 | decl line 1102; use line 1141 `if (plane.LengthSquared() > DAT_00db5748)` | `IF(plane.LengthSquared()>DAT_00db5748)` |

The mapping in the port matches this exactly (TOLERANCE_SCALE in prepare_mopp_cast / COMMON_TANGENT_EPSILON in find_common_tangent / PLANE_MIN_LENGTH_SQUARED in build_plane_from_points). No cross-wiring.

## Constant values and bit patterns — recomputed by this lane

Each Rust f64 literal in the port was re-encoded to IEEE-754 bits independently:

| Literal in port | Recomputed bits | Required bits | Result |
|---|---|---|---|
| `1.52587890625e-05` | 3ef0000000000000 | 3ef0000000000000 (2^-16 exactly) | MATCH |
| `1.0000000116860974e-07` | 3e7ad7f2a0000000 | 3e7ad7f2a0000000 | MATCH |
| `9.9999997473787516e-05` | 3f1a36e2e0000000 | 3f1a36e2e0000000 | MATCH |

Cross-checks: the tangent epsilon equals f32(1e-7) promoted to f64 bit-for-bit (3e7ad7f2a0000000), and the plane threshold equals f32(1e-4) promoted (3f1a36e2e0000000) — consistent with INV-03's dual-source (units.json `__real@` + raw .rdata bytes) evidence, which this lane re-read and found internally consistent. The naive f64 literal `1e-7` has bits 3e7ad7f29abcaf48 — different, and strictly smaller; this matters for the boundary test below.

## Per-row element verdicts

### 00a542a0 — prepare_mopp_cast (b075_mopp_b.rs) — PASS
- Canon precision shape: `center.w` is float, constant is double → product computed in double, then truncated on assignment to the float field `query.tolerance` (canon struct QueryA542 declares `float tolerance`); the scaled deltas then multiply by that float.
- Port: `let tolerance = (center.w as f64 * TOLERANCE_SCALE) as f32;` — f64 multiply, single truncation to f32 at exactly canon's point; downstream `mul4(tolerance)` stays f32. MATCH, element by element.
- New test `cast_setup_tolerance_exact_scale`: w=1 → exactly 2^-16, w=0.5 → exactly 2^-17 (both exactly representable; recomputed by this lane). PASS in my run.

### 00a59540 — find_common_tangent (b075_hull_b.rs) — PASS
- Canon precision shape: `dot` is a float dot product; `dot > DAT_00e01a58` promotes dot to double against the double constant, strict >, in BOTH loops (lines 3994, 4007).
- Port: both sites are `(dot as f64) > COMMON_TANGENT_EPSILON`. Both loops changed, neither left in f32. MATCH.
- Boundary test discrimination — verified by hand-trace by this lane: in the test configuration vertexA=(0,0,0), vertexB=(0,1,0) gives perpendicular_seed direction exactly (-1,0,0) (else-branch: dn=(0,-1,0), cross with (0,1,0) is zero → fallback cross with (0,0,1) → (-1,0,0), normalised). Candidate (x,0,0) with x = f32(-1e-7) yields dot = f32(1e-7) exactly; its f64 promotion equals the epsilon bit-for-bit, so strict > is false and the tangent does NOT move (state.left stays 0). With x = f32(-2e-7), dot promotes to 2.0000000233721948e-07 > epsilon and it moves (left=1). Crucially, had the port used a naive f64 `1e-7` literal (bits 3e7ad7f29abcaf48, strictly less than the promoted dot), the equal case WOULD move and the test would fail — so the test genuinely discriminates the evidenced constant from the naive literal, not merely strict-vs-nonstrict comparison. PASS in my run.

### 00a59a70 — build_plane_from_points (b075_hull.rs) — PASS
- Canon precision shape: `plane.LengthSquared()` returns float; the guard `> DAT_00db5748` promotes it to double against the double constant, strict >; on failure the caller drops the plane (port: returns None).
- Port: `(plane.length_squared3() as f64) > PLANE_MIN_LENGTH_SQUARED` with the constant local to the function. MATCH.
- Boundary test arithmetic — recomputed by this lane in f32 semantics: cross (-0.01,0,0) → length² computed in f32 = f32(0.01)² = 9.999999747378752e-05, whose f64 promotion has bits 3f1a36e2e0000000, exactly the threshold → strict > fails → None. Cross (-0.02,0,0) → f32 length² 0.00039999998989515007 > threshold → normalised plane (-1,0,0,0). The equality case is exact, not approximate. PASS in my run.

## Own test leg (run by this lane)

- Fresh `git clone --local` from vm-drafts/vv-10f3 into `vm-drafts/ra-36`, HEAD confirmed 949b73e, tree clean.
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/.ra36-target cargo test -p fo3_physics --lib b075` (cargo from /home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin prepended to PATH).
- Result: **29 passed, 0 failed** (40 filtered out) — independently reproducing VV-10F3's count, including all 3 new tests (`cast_setup_tolerance_exact_scale`, `tangent_threshold_boundary`, `plane_from_points_threshold_boundary`) and all 26 pre-existing b075 tests.
- Private target dir `.ra36-target` deleted after the run. FULLTEST not run (owner stop order; scoped suite only, per brief).

## Summary for coordinator
Independent re-audit complete: rows 00a542a0, 00a59540, 00a59a70 all **PASS** — constant values and bit patterns exact, constant-to-row mapping confirmed from ledger traces and canon lines (1289 / 3994+4007 / 1141), f64-evaluation and f32-truncation points match canon at every site, and the tangent boundary test genuinely discriminates the evidenced epsilon from a naive f64 1e-7. Own scoped test run: 29 passed / 0 failed. No MISMATCH elements. This file (46 rows) is 46/46 merge-ready by this lane's judgement; no ledger edit, flip, or push was made by RA-36.
