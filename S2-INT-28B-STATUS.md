# S2-INT-28B STATUS — surgical integration lane (started 2026-12-05 21:17 JST)

Goal: land ONLY the w27 PARTICLE-FIX render fix (row 00837940) onto int6.
Target: int6 A:\Project\openfo3-int6 @ c8c0b6d2ace9dd478a70cf7317f6467ac796a31a, contained 5,278 -> expected 5,279.
Fix chain on w27: 9cc1541 (initial fix) -> 55852b7 (E1/E2/E3 repair), expected to touch only crates/fo3_render/src/particle_system.rs.
NEVER bring in w27's fo3_gamebryo_core files (extra_data.rs, flag_predicates.rs, lib.rs).
Local commits only, no pushes.

Progress:
- [x] Read S2-INT-28-STATUS.md (chain 3: merge conflicted on fo3_gamebryo_core add/add; particle_system.rs auto-merged cleanly) and S2-BATCH-PARTICLE-FIX-SCALEDTIME-2-STATUS.md (PASS, row flipped; repair tests: nan_key_time_still_runs_the_transform, infinite_equal_key_times_yield_nan_not_lo, wrap_remainder_uses_single_precision_dividend).
- [x] Commit file lists verified: 9cc1541e7d4f1d2f6aa19e213d467881ae0e6733 = particle_system.rs only (+299/-18); 55852b7afc7cced33184e3ac95888d23bbd3ff3c = particle_system.rs only (+43/-9). No other files.
- [x] int6 pre-state: HEAD == c8c0b6d2ace9dd478a70cf7317f6467ac796a31a, branch port/int-20261205, porcelain clean. Identity was "Muse INT-25 <muse-int25@localhost>"; set to sofia-gros <sofiagros4@gmail.com> per brief before committing.
- [x] METHOD = cherry-pick, both clean, no conflicts, no fo3_gamebryo_core files touched: 9cc1541 -> 4f89449 (particle_system.rs +299/-18); 55852b7 -> 57747d1 (particle_system.rs +43/-9). Net diff c8c0b6d..57747d1 = particle_system.rs only (+333/-18).
- [x] BLOB IDENTITY PASS: landed particle_system.rs blob 1015e2f5b55bb001bdd43f38a98bee1feb5a94dc == 55852b7's blob for that file (also matches the CK record's 1015e2f5…94dc).
- [x] Smoke (target A:\tmp\s2t-int28b, CARGO_BUILD_JOBS=2): cargo check -p fo3_render OK (Finished dev profile, 47.12s, 1 pre-existing manifest warning). cargo test -p fo3_render: first run passed against the render-test-fix lane's then-uncommitted animation.rs fix; that fix then landed as commit e4ba0ba on top of 57747d1, so the test was RE-RUN at the final clean HEAD e4ba0ba: lib 72 passed / 0 failed; integration (shadow_stability) 1 passed / 0 failed; doc-tests 0 passed / 1 ignored. All 3 repair tests present and ok: nan_key_time_still_runs_the_transform, infinite_equal_key_times_yield_nan_not_lo, wrap_remainder_uses_single_precision_dividend.
- [x] W50 RULE: A:\tmp\s2t-int28b DELETED (Test-Path False verified, after the re-run).
- [x] FINAL: this lane's tip = 57747d1871f7ff34bd8946d950fce243f0aa3481. Current int6 HEAD = e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b (the separate render-test-fix lane's commit stacked on top during this run; tree clean). CONTAINED: 5,278 + 1 = 5,279. Local commits only, no pushes. No flagged tool output encountered.
