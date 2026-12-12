# S2-REATK-B1-15C STATUS (B1-15c, f3blk_005a0000, band body_lines >500) — COMPLETE

Owner pre-approval: standing (2026-11-26; 2026-12-06 "すすめてていいよ"). No approval waits.

## Deterministic extraction (measured)
- named_holds.tsv body_lines > 500: **12 VA**, total **7,598 lines** (< ~11,000 capacity → all taken, **0 returned**).
  005b97f0=505, 005b0ef0=520, 005a09d0=551, 005a53d0=551, 005a8c70=560,
  005a52a0=573, 005a5140=585, 005a57a0=630, 005ac410=678, 005b2560=693,
  005bbe20=810, 005b6500=942.
- Parent drafted.tsv = 41 VA; overlap with this band = **0** (mechanical comm check).
- bodies/ reused from parent; no re-recovery. Fallback route: standalone scratch crate.

## Result
- Modules (all ≤400 lines): sel_a (5140/52a0/53d0), sel_b (57a0/ac410), load_a (8c70),
  load_b (bbe20), validate (b97f0), decal_a (b0ef0), decal_b (b2560), decal_c (b6500 + a09d0).
- Intermediate check (Window 121) after group 1: cargo check --offline --tests OK (warnings only, later resolved by seam-argument note).
- Final: **32 passed; 0 failed** (test2.log line: "test result: ok. 32 passed; 0 failed").
- Re-acquisitions: cargo runs = check x1 + test x2. Test-expectation re-derivation: **1**
  (decode_part_id(1000): initial expectation 1000 was wrong — 1000 is not >1000, so the
  else-branch subtract loop yields 100; test fixed, MAPPING.md corrected). Type-error re-runs: 0.
- Naming grep over self-authored .rs for decompiled identifiers: **0 hits**
  (hex VA addresses in comments are evidence, not violations; no descriptive-English
  substring false positives occurred).
- Private CARGO_TARGET_DIR deleted after use. flock waits: run1 waited ~3 min (other lanes), run2 immediate.

## Seams / hand-off notes
- Unidentified globals kept as named seam parameters, never invented: nonneg threshold,
  z-falloff multiplier, world scale, default effect level, chance factor, setting radius,
  follow package-type constant, calendar seams, geometry/skin streams, matrix ops.
- 005b97f0 edge-info: when the cross-mesh object cannot be obtained, the original skips
  only the triangle-count check and still runs the world check; model expresses this via
  EdgeInfo.other_tri_count = u32::MAX premise (see MAPPING.md).
- 005ac410 follow-type comparison uses a named seam constant (PT_FOLLOW placeholder value
  must be confirmed by FIN against the host enum).
- 005b2560 strip walk: swap test reads the flip flag before the end-of-triangle toggle;
  modelled via needs_swap(strip, flip_at_accept).
- No undefined behaviour reproduced; none encountered that required recording beyond the above.
- 再開点: none — lane complete. Files: step2-scratch-reatk-b1-5a0000c/{MAPPING.md, PLACEMENT.md, drafted.tsv, crate/, test.log, test2.log, check1.log}
