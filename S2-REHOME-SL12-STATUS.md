# S2-REHOME-SL12-IMPL — STATUS / DELIVERABLE

Lane: S2-REHOME-SL12-IMPL (re-home SL-1 + SL-2, 39 of 46 rows, onto int6 BsExtraData model)
Worktree: A:\Project\openfo3-s2-w38 (LOCAL clone of A:\Project\openfo3-int6, branch port/s2-w38)
Base: 23d1ba9abe8be21a817aeba10851441fa323796c (extra_data.rs blob 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 — re-verified on PC before editing)
Spec: S2-REHOME-SL12-ANALYSIS-STATUS.md (39 RE-HOME / 7 STAY)

## COMMIT (recorded immediately after committing)
**eea9c8ece49f2f9cf33a3bfbca880c88b6435d36** on port/s2-w38 — "STEP2 REHOME-SL12: SL-1 + SL-2 slices on int6 ExtraData model (39 rows)"
1 file changed (crates/fo3_gamebryo_core/src/extra_data.rs), **1261 insertions, 0 deletions** — pure-insertion diff verified locally (every baseline line is a subsequence of the new file; no existing body, arm, struct, or test modified). Local commit only, no push, no ledger edits, no flips.

## Verification (PC, w38, private target dir A:\tmp\s2t-w38, CARGO_BUILD_JOBS=2, windowless)
- Telemetry before run: RAM free 18.7 GB; A: free 95.6 GB; C: free 30.6 GB (floor 30 GB held; nothing written to C:); GPU temp ~45 C. A cargo process from another lane was running before the run (not against w38; private target dir used). Process list re-checked before committing.
- `cargo check -p fo3_gamebryo_core` — PASS (CHECK_EXIT=0)
- `cargo test -p fo3_gamebryo_core` — **104 passed / 0 failed** (baseline at 23d1ba9: 84 passed / 0 failed; +20 new tests, all 20 sl12_rehome_tests named ok in the log)
- First run failed to compile (6 errors) because the new struct block initially landed between the enum's derive attribute and the enum itself; fixed by moving the insertion above the enum's doc comment and re-ran green. No other changes were needed.
- Naming grep over all 1261 added lines: no decompiler identifiers, no canon addresses.

## What was added (per the analysis spec, additive only)
- 3 new single-dword variants: ExtraDataValue3A (0x3A), ExtraDataValue43 (0x43), ExtraDataValue7E (0x7E) — struct + ::new, enum arm, type_id arm, is_not_equal arm (a != b), payload_dword_at arm at 0xC, typed getter pair each.
- 4 new projections on ExtraData: payload_byte_at (arms: ExtraByteValue26@0xC, ExtraByteValue31@0xC, ExtraDataValue50@0xD, ExtraEnableParentRef@0x10 — NO ExtraPackage arm), payload_dword_ref (ExtraPackageStartLocation@0xC, ExtraDataValue7E@0xC only), set_payload_byte_at (ExtraByteValue26@0xC, ExtraByteData@0xC, ExtraIntValue2F@0x10, ExtraEnableParentRef@0x10 — NO ExtraPackage arm), set_payload_float_at (ExtraRadius@0xC, ExtraRadiation@0xC).
- New arms in existing projections: payload_dword_at +3 (ExtraIntValue2F@0xC, ExtraMultiBoundData@0xC, ExtraDataValue75@0xC) + 3 variant arms; payload_float_at +3 (ExtraFloatValue56@0xC, ExtraFloatValue54@**0x14** — the RA pin, not 0xC, ExtraDataValue43@0xC via from_bits); set_payload_dword_at +4 arms (ExtraScript@0xC and @0x10, ExtraPackage@0x10 and @0x14, ExtraPoison@0xC).
- 13 private helpers on ExtraDataList (float_field_or with the three default kinds as distinct call-site arguments incl. existing SHARED_FLOAT_DEFAULT; byte_field_or; field_or_minus_one; byte_bit_or_zero; field_ref_shared_or_none; set_field_dword; set_field_byte; remove_by_type_if_present — gated lookup then remove_by_type, NOT remove_found_entry; set_or_create_byte; set_or_create_dword with NO zero-remove and NO position parameter — int6 add decides head/tail; set_or_create_float_with_zero_remove — value tested FIRST, ungated remove_by_type, own wrappers, no delegation to set_radius/set_radiation which were not modified; replace_pointer — remove_found_entry first, then the zero test, then construct+add; get_or_create) + 39 wrappers keyed by type byte.
- Test module sl12_rehome_tests with the plan's 20 tests, including the exclusion pins (no type-25 byte arms, no field_for_type_117_at_dword_1, no replace_pointer_for_type_123, no get_or_create_for_type_95) and the shared-ref exclusion pin for the pointer-inlined classes. Expected values from canon semantics via the w27 slices' tests, adapted to typed construction.

## Implemented rows (39)
SL-1 (20): line 286 (0x0040ac00, type 35), 287 (0x0040ac20, 37), 288 (0x0040ac40, 38), 292 (0x0040aca0, 40), 296 (0x0040ad20, 48), 306 (0x0040af10, 49), 307 (0x0040af30, 24), 347 (0x0040bb30, 122), 348 (0x0040bb50, 86), 354 (0x0040bc20, 80), 378 (0x0040c2a0, 47), 387 (0x0040c550, 55 bit 1), 388 (0x0040c570, 55 bit 2), 391 (0x0040c5d0, 57), 412 (0x0040cc20, 84 @0x14), 446 (0x0040d5b0, 67), 459 (0x0040dc00, 92), 461 (0x0040dca0, 93), 503 (0x0040e6d0, 117 @+0xC — conditional on the fresh-RA S5 pin, as spec'd), 506 (0x0040e710, 126).
SL-2 (19): line 310 (0x0040b050, 14 get-or-create, head via add), 313 (0x0040b200, 38), 315 (0x0040b3d0, 63), 317 (0x0040b480, 13, head via add, ctor payload [value, 0]), 318 (0x0040b510, 13 @0x10), 361 (0x0040bd90, 25 @0x14), 362 (0x0040bdb0, 25 @0x10), 377 (0x0040c280, 47 byte), 389 (0x0040c590, 55 byte), 394 (0x0040c6d0, 58), 436 (0x0040d220, 78), 458 (0x0040db80, 92), 460 (0x0040dc20, 93), 466 (0x0040dd90, 29), 509 (0x0040e760, 139 get-or-create), 573 (0x00411ca0, 111), 574 (0x00411d10, 118), 576 (0x00411e00, 119), 586 (0x004121e0, 114).

## NOT implemented (7 STAY rows — not claimed; flips stay on their w27 bases)
- Lines 366, 368, 369 (SL-1) + 367 (SL-2): type 25 flag bytes at +0x18/+0x19/+0x1A — int6 ExtraPackage stores them as bool; canon stores/returns raw bytes. No byte arms for ExtraPackage were added.
- Line 502: type 117 dword at +0x10 — ExtraDataValue75 stores one dword; no storage for the second.
- Line 577: type 123 replace-pointer — ExtraRoomData inlines the RoomData object; no slot for the pointer dword.
- Line 495: type 95 get-or-create — ExtraObject5F is a unit variant; the ctor's defined -1 payload stores have no storage.

## Stage log
- Early status written (scope + worktree state); spec + RA-SL1/RA-SL2 records read.
- Worktree created by LOCAL clone; branch port/s2-w38 at 23d1ba9; origin re-pointed; git identity set; HEAD and blob verified; tree clean before editing.
- Implementation assembled as pure insertions; first PC run failed on the enum-derive split (see Verification), fixed, re-ran green 104/0.
- Committed eea9c8ece49f2f9cf33a3bfbca880c88b6435d36; hash recorded here immediately after.
- Next (not this lane): fresh RA (incl. the two S5 offset-identity pins and the line-509 S4 re-confirmations) -> CK -> record-only re-point batch for the 39 rows.
