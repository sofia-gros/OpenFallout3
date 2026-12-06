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
- Placed crate scoped test: see S2-WV-D-STATUS.md for the recorded
  result of `cargo test -p fo3_gamebryo_core` (single run under the
  shared flock, private target dir, deleted afterwards).

No FULLTEST was run (owner stop in effect). No rows were flipped.
