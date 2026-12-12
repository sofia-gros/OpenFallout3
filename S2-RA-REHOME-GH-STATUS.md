# S2-RA-REHOME-GH — STATUS (independent element re-audit) — COMPLETE

Lane: S2-RA-REHOME-GH (VM-side, read-only). Target: commit 57c1c11a409f5b479e5a1ce8c33134cc697bbd6f on port/s2-w35, parent 49fef2a57cba286249d8a78e405dfc25618ba6f4. File: crates/fo3_gamebryo_core/src/extra_data.rs (+446/−0, verified via PC `git show --stat`).
Canon standard: RA-GEN-S001-GH (own exe derivation, PASS 14/14): every body = (a) cast of other to kind, null→differs; (b) base compare 0x40a130 on ORIGINAL argument (null→true, else type-byte setne); (c) payload +0xC — G-H1 full 32-bit cmp/setne, G-H2 x87 fucompp unordered ≡ Rust `f32 !=` (identical-NaN→differs, +0.0/−0.0→equal).

## Method / evidence
- Diff fetched from PC (`git show 57c1c11`, scratch: step2-scratch-ra-rehome-gh/diff.txt) and read element-by-element.
- type_id() arms re-read from the committed file on PC: ExtraDataValue20=0x20, ExtraOwnership=0x21, ExtraGlobal=0x22, ExtraIntValue23=0x23, ExtraScript=0x0D, ExtraDataValue74=0x74, ExtraDataValue69=0x69, ExtraHealthPercentage=0x25, ExtraHealthPerc=0x7A, ExtraFloatValue27=0x27, ExtraCharge=0x28, ExtraHealth=0x30, ExtraRadius=0x5C, ExtraRadiation=0x5D, ExtraCount=0x24.
- Greps over added lines: `is_not_equal` absent; no float-kind `payload_dword_at` arm; no FUN_/DAT_/Cls_/GlobalObjectO2; no canon addresses.

## Element findings
1. **3-step shape — PASS, all 14 wrappers.** `cast_to_kind`: Some only when other present and `type_id()==K`. Both helpers: cast fail → return true; then `self.base_differs(other)` with the ORIGINAL `other` (not `cast` — verified literally in both `differs_from_kind_dword`/`_float`); then payload compare at 0xC. NO wrapper/helper delegates to `ExtraData::is_not_equal` (grep: absent from the diff; helper doc even states the both-non-kind divergence reason). Q3 hazard avoided.
2. **G-H1 payload — PASS.** Via `payload_dword_at(0xC)`; 6 arms pre-existing, ONE new arm type 35: `ExtraIntValue23(v) if byte_offset==0xC => Some(v.value as u32)` — `as u32` on the i32 field is bit-preserving, exactly canon's full-32-bit setne on the stored dword (signedness immaterial).
3. **G-H2 payload — PASS.** NEW `payload_float_at` with exactly 7 arms, each returning the kind's typed f32 field at 0xC (health / health_perc / value / charge / health / radius / radiation). Helper compares `Option<f32> !=` → f32 `!=` semantics (NaN vs identical NaN bits → differs; +0.0 vs −0.0 → equal). `payload_dword_at` was NOT armed with to_bits for any float kind (only added to_bits occurrence is a test-side `map(f32::to_bits)` NaN assertion, not a projection); pin `dword_projection_unchanged_for_float_kinds` asserts None for all 7.
4. **Type-byte keying / seam S3 — PASS.** Wrapper constants in order: dword 32,33,34,35,13,116,105; float 37,122,39,40,48,92,93 — exactly the canon bytes. Lines 704/715 verified against type_id(): type 37 lives on variant ExtraHealthPercentage (0x25) and its float arm + builder + `differs_from_health(…,37)` all target that variant; type 48 lives on ExtraHealth (0x30) and arm/builder/`differs_from_scale(…,48)` target it. Names swapped vs canon RTTI, bytes correct everywhere.
5. **13 tests — PASS (model check).** All 13 named tests present. `compare_differs_when_both_entries_share_a_non_kind_type`: receiver+argument both ExtraCount with equal planted payload → all 14 wrappers true; an `is_not_equal` delegation would compare ExtraCount counts equal → false, so the pin discriminates. `every_float_compare_differs_on_nan` (identical-NaN + both directions vs 1.5), signed-zero equality, `every_compare_differs_when_receiver_type_differs` (cast passes on argument, base on original reports) all test the canon trace and discriminate the wrong models (bit-compare / collapsed-base). `rank_payload_dword_projects_through_new_arm`: see seam J2.
6. **Wrong-kind plant — PASS.** ExtraCount type_id = 0x24 = 36, verified from the committed file; 36 is none of the 14 row kinds; cast rejects on type byte alone → genuine wrong-kind entry.
7. **Naming grep on diff — PASS.** No decompiler identifiers, no canon addresses in added code/comments (0xC/0x10 are entry-relative offsets, not addresses).

## Per-row verdicts (14)
| line | type | tail | basis in 57c1c11 | verdict |
|---|---|---|---|---|
| 693 | 32 | dword | differs_from_original_reference→kind_dword(32); ExtraDataValue20 arm (pre-existing) | PASS |
| 695 | 33 | dword | differs_from_ownership→(33); ExtraOwnership arm | PASS |
| 697 | 34 | dword | differs_from_global→(34); ExtraGlobal arm | PASS |
| 699 | 35 | dword | differs_from_rank→(35); NEW ExtraIntValue23 `value as u32` arm | PASS |
| 713 | 13 | dword | differs_from_script→(13); ExtraScript arm | PASS |
| 738 | 116 | dword | differs_from_encounter_zone→(116); ExtraDataValue74 arm | PASS |
| 791 | 105 | dword | differs_from_combat_style→(105); ExtraDataValue69 arm | PASS |
| 704 | 37 | float | differs_from_health→kind_float(37); float arm on ExtraHealthPercentage (0x25 ✓) | PASS |
| 705 | 122 | float | differs_from_health_percentage→(122); ExtraHealthPerc arm | PASS |
| 709 | 39 | float | differs_from_time_left→(39); ExtraFloatValue27 arm | PASS |
| 711 | 40 | float | differs_from_charge→(40); ExtraCharge arm | PASS |
| 715 | 48 | float | differs_from_scale→(48); float arm on ExtraHealth (0x30 ✓) | PASS |
| 787 | 92 | float | differs_from_radius→(92); ExtraRadius arm | PASS |
| 788 | 93 | float | differs_from_radiation→(93); ExtraRadiation arm | PASS |

## Seam judgements
- J1 S1 (cast = exact type-byte equality vs RTTI dynamic_cast) + S3 (37/48 name swap) + S6 (is_not_equal coexistence): **NON-BLOCKING** — carried from RA-GH/analysis; closed enum makes derived-class arguments inexpressible, all surfaces keyed by byte, and test 11 pins the surfaces apart.
- J2 Test-12 wording deviation (IMPL-flagged): analysis text's example mixed constants (`new(0x09AB_CDEF as i32) → Some(0x89AB_CDEF)` is arithmetically impossible as a round-trip). The pin AS IMPLEMENTED stores `0x89AB_CDEFu32 as i32` (MSB set, negative i32) and asserts `Some(0x89AB_CDEF)`, plus `new(-1) → Some(0xFFFF_FFFF)` — this DOES prove the MSB round-trip through the new type-35 arm, strictly the property the pin exists for. **NON-BLOCKING**; the implemented pin is correct, the analysis example was the flawed text.

## Re-point statement — CONFIRMED
The analysis's re-point statement holds with the impl's stacking substitution (per analysis S4/Q5): the 14 rows (G-H1 lines 693, 695, 697, 699, 713, 738, 791; G-H2 lines 704, 705, 709, 711, 715, 787, 788) re-point to commit **57c1c11a409f5b479e5a1ce8c33134cc697bbd6f** on branch port/s2-w35, based on the GDE-GFG re-home commit 49fef2a (itself on int6 f28e94b), superseding 171e008 on port/s2-w27. No row stays on the w27 basis. (Impl lane reports PC test run 82 passed / 0 failed = 69 baseline + 13 new; this lane audited elements/test-models read-only — the batch snapshot remains the run-evidence step.)

## Overall verdict
**PASS — 14/14 rows.** No FAILs; all seams NON-BLOCKING. No code changes, no ledger edits, no flips by this lane.
