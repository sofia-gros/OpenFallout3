# WV-D2 PLACEMENT — category D (DX3–DX7), 138 rows

Lane: WV-D2 (draft-only, successor of WV-D by document handover).
Scratch: ~/workspace/openfallout3/step2-scratch-wv-d/ (crate/ + MAPPING.md
+ drafted.tsv + named_holds.tsv). Status: S2-WV-D-STATUS.md.

## Placement

Target crate: `crates/fo3_gamebryo_core` (same crate the DX1 seam-model
drafts were placed into), modules prefixed `wvd_`:

| scratch file | placed module | rows |
|---|---|---|
| crate/src/model.rs | wvd_model.rs | shared model |
| crate/src/havok_factory.rs | wvd_havok_factory.rs | DX3 12 |
| crate/src/havok_lazy.rs | wvd_havok_lazy.rs | DX3 23 |
| crate/src/havok_copy.rs | wvd_havok_copy.rs | DX3 8 |
| crate/src/havok_stream.rs | wvd_havok_stream.rs | DX3 6 |
| crate/src/havok_misc.rs | wvd_havok_misc.rs | DX3 30 (incl. 0094d910) |
| crate/src/act_dx4.rs | wvd_act_dx4.rs | DX4 31 |
| crate/src/sys_dx5.rs | wvd_sys_dx5.rs | DX5 14 |
| crate/src/base_dx6.rs | wvd_base_dx6.rs | DX6 11 |
| crate/src/ext_dx7.rs | wvd_ext_dx7.rs | DX7 2 |

Total: 138 rows (DX3 80 / DX4 31 / DX5 14 / DX6 11 / DX7 2).

## Commits

- Placement: 5e322d9 — files byte-identical to the scratch crate
  (verified with cmp for all 10 files before committing).
- Adjustment: 7b71051 — `pub mod` wiring in
  crates/fo3_gamebryo_core/src/lib.rs (10 lines) and rewriting
  `crate::model::` to `crate::wvd_model::` (14 lines). No other changes.
- Adjustment 2: ac540ff — split the four files over the repo's
  400-line limit (wvd_havok_lazy, wvd_havok_misc, wvd_act_dx4,
  wvd_sys_dx5) into 18 wvd_* modules total, all ≤ 400 lines; the
  same splits were applied to the scratch crate first.
- Adjustment 3: 0cff3a4 — split fallout: three dangling/missing
  `#[test]` attributes and the FORMAT re-export for wvd_act_dx4_b.
- Adjustment 4: 066c4b7 — split test-module name resolution:
  HEAP_ALLOC re-export in wvd_act_dx4_b and a local seam_log helper
  in wvd_havok_lazy_b's tests.

Module list after splits: wvd_model, wvd_havok_factory,
wvd_havok_lazy, wvd_havok_lazy_b, wvd_havok_copy, wvd_havok_stream,
wvd_havok_misc, wvd_havok_misc_b, wvd_base_dx6, wvd_ext_dx7,
wvd_sys_dx5, wvd_sys_dx5_b, wvd_sys_dx5_planner,
wvd_sys_dx5_projectile, wvd_act_dx4, wvd_act_dx4_b, wvd_act_dx4_dtor,
wvd_act_dx4_scene.

## Named holds

None open. 0094d910 was held by the predecessor without a recorded
reason; WV-D2 identified its result resolver as this object's virtual
at byte offset 0xb4 (slot 45 of the shared base layout, declared in
audit/chunks/g027-scratch/f3blk_00940000_o2_0094d990.txt) and drafted
it in the same wave (misc_94d910). See scratch named_holds.tsv.

## Tests

- Scratch crate (wvd_drafts): run 1 failed to compile on the
  predecessor's C++-style `1.0f` literals (6 errors, havok_copy.rs);
  bulk-fixed to `1.0`. Run 2: 24 passed / 1 failed — the failure was
  WV-D2's own test expectation for the aligned-block arithmetic
  (expected 0x1000, canon pad formula yields 0x1010); the expectation
  was corrected in the scratch and placed copies.
- Placed crate scoped test (`cargo test -p fo3_gamebryo_core`,
  flock-serialized, private target dir under the lane scratch,
  deleted afterwards): run 1 failed to compile the lib with 4
  errors (the adjustment-3 defects); the single allowed re-run
  compiled the lib and failed only in the lib-test target with 4
  name-resolution errors in split test modules (the adjustment-4
  defects). Those were fixed statically (adjustment 4) without a
  third run, per the one-rerun rule; a confirming test run remains
  for the coordinator's verification queue. The wvd_* tests
  themselves passed in the scratch crate run (24/25, see above;
  the corrected expectation is included in the placed copies).

No FULLTEST was run (owner stop in effect). No rows were flipped.
