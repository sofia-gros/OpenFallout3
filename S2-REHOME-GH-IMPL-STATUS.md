# S2-REHOME-GH-IMPL — STATUS

Lane: S2-REHOME-GH-IMPL (PC-side via ssh-pc.sh, windowless). Implement the G-H cast-compare re-home (14 rows) onto the integration lineage's ExtraDataList model, stacked on the GDE-GFG re-home commit.

## Scope
- Rows: ledger-S001 G-H1 dword lines 693, 695, 697, 699, 713, 738, 791 (types 32, 33, 34, 35, 13, 116, 105) + G-H2 float lines 704, 705, 709, 711, 715, 787, 788 (types 37, 122, 39, 40, 48, 92, 93) — 14 cast-compare rows.
- Spec: ~/workspace/openfallout3/S2-REHOME-GH-ANALYSIS-STATUS.md (verdict RE-HOME 14/14; no new variants; no changes to existing int6 bodies). Canon trace: S2-RA-GEN-S001-GH-STATUS.md (cast → base compare on ORIGINAL argument → payload; G-H1 full-32-bit setne; G-H2 x87 unordered ≡ f32 !=).
- Worktree: A:\Project\openfo3-s2-w35, branch port/s2-w35. Expected HEAD: 49fef2a57cba286249d8a78e405dfc25618ba6f4 (REHOME-GDE-GFG-IMPL). Target file: crates/fo3_gamebryo_core/src/extra_data.rs.
- Baseline at 49fef2a: 69 passed / 0 failed → expected final: 82 passed / 0 failed (69 + 13 new tests).
- Private target dir A:\tmp\s2t-w35 (warm); CARGO_BUILD_JOBS=2; nothing build-related written to C:.

## Implementation plan (per analysis, exactly)
1. ONE new `payload_dword_at` arm: type 35 (ExtraIntValue23, i32 field) at 0xC → `value as u32`.
2. NEW `payload_float_at` projection with 7 arms (types 37, 122, 39, 40, 48, 92, 93), keyed by TYPE BYTE (seam S3: int6 names for types 37/48 are swapped vs canon RTTI — type 37 → ExtraHealthPercentage, type 48 → ExtraHealth). Do NOT arm `payload_dword_at` with to_bits for float kinds.
3. 4 private helpers (cast_to_kind, base_differs, differs_from_kind_dword, differs_from_kind_float) + 14 public `differs_from_<kind>` wrappers on ExtraData, literal 3-step shape, base compare on the ORIGINAL argument. Do NOT delegate to the generic `ExtraData::is_not_equal` (Q3 hazard).
4. Tests: `gh_rehome_tests` module, 13 tests — 9 ported from w27 (wrong-kind planting uses an existing non-target variant; no type-126 variant on int6) + 4 new pins (float-projection exposure incl. NaN bits; both-non-kind discriminator; type-35 arm MSB round-trip; dword-projection-stays-None for float kinds).
5. Naming: descriptive names only — no decompiler identifiers, no canon addresses in code/comments.

## Stage log
- [16:36] Stage 0 START — analysis + RA statuses read in full. Writing this status file early. Next: verify PC worktree HEAD + clean tree; read w27 GH impl status for wrapper names/doc style; read the w35 extra_data.rs surfaces (payload_dword_at, type_id, variant ctors for the 14 kinds + ExtraCount).
- [Stage 1 DONE] PC worktree verified: HEAD 49fef2a57cba286249d8a78e405dfc25618ba6f4, branch port/s2-w35, tree clean. w27 wrapper names/doc style confirmed from S2-GEN-S001-GH-IMPL-STATUS.md. All 14 variant ctors + field names read from the w35 file (hash fd95b00b… local copy in step2-scratch-rehome-gh-impl/); type_id arms confirm the type bytes; payload_dword_at has arms for 6/7 G-H1 kinds (missing type 35) and 0/7 G-H2 kinds; no cast_to_kind/base_differs/differs_from_*/payload_float_at exists yet (no collisions). ExtraCount is type 36 (count: i16) — the wrong-kind plant per the analysis adaptation. Note: the working file is CRLF (index blob LF, core.autocrlf=true); edits preserve CRLF.
- [Stage 2 DONE] Edits applied to the local copy and diff-verified as purely additive (0 deletions): (1) type-35 payload_dword_at arm `ExtraIntValue23 → value as u32` beside the ExtraDataValue20/33/34 arms; (2) new `payload_float_at` with 7 arms keyed by variant/type byte (37 ExtraHealthPercentage.health, 122 ExtraHealthPerc.health_perc, 39 ExtraFloatValue27.value, 40 ExtraCharge.charge, 48 ExtraHealth.health, 92 ExtraRadius.radius, 93 ExtraRadiation.radiation — seam S3 respected: type 37's arm is on ExtraHealthPercentage, type 48's on ExtraHealth); (3) helpers cast_to_kind/base_differs/differs_from_kind_dword/differs_from_kind_float + 14 differs_from_<kind> wrappers after is_not_equal, literal 3-step shape, base compare on the ORIGINAL argument, no delegation to is_not_equal; (4) gh_rehome_tests module with the 13 planned tests. Naming grep clean (no decompiler identifiers, no canon addresses).
- [Stage 3 DONE] File copied to the PC worktree (SHA-256 verified identical both sides); git diff +446/−0, only extra_data.rs. Telemetry before the run: RAM free ≈20.6 GiB / 31.9 GiB, A: free ≈98.0 GiB, C: free ≈30.86 GiB (above the 30 GB floor), GPU ≈36 °C. Window-19 process checks before the test run and before the commit: no cargo.exe / rustc.exe running. First test build failed on ONE error in my own new test (`0x89AB_CDEF as i32` literal overflow, deny-by-default lint) — fixed to `0x89AB_CDEFu32 as i32`, re-copied, re-ran.
- [Stage 4 DONE] Verification (PC, CARGO_TARGET_DIR=A:\tmp\s2t-w35, CARGO_BUILD_JOBS=2): `cargo check -p fo3_gamebryo_core` PASS; `cargo test -p fo3_gamebryo_core` — **82 passed / 0 failed** (baseline 69 at 49fef2a + 13 new; doc-tests 0). Only pre-existing warnings (fo3_esm, geometry.rs, slotmap manifest, reserved_noops) — none from the new code.
- [Stage 5 DONE] Committed (below). Tree clean after commit. No ledger edits, no flips, no pushes by this lane.

## Commit
**57c1c11a409f5b479e5a1ce8c33134cc697bbd6f** on branch port/s2-w35, parent 49fef2a57cba286249d8a78e405dfc25618ba6f4 (REHOME-GDE-GFG-IMPL), local only.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+446 lines).

## Implemented rows (14)
G-H1 dword cast-compares (ledger line, kind type byte, wrapper over `differs_from_kind_dword`):
693 (32, `differs_from_original_reference`), 695 (33, `differs_from_ownership`), 697 (34, `differs_from_global`), 699 (35, `differs_from_rank` — via the ONE new `payload_dword_at` arm on ExtraIntValue23), 713 (13, `differs_from_script`), 738 (116, `differs_from_encounter_zone`), 791 (105, `differs_from_combat_style`).
G-H2 float cast-compares (ledger line, kind type byte, wrapper over `differs_from_kind_float`, payload via the NEW `payload_float_at`):
704 (37, `differs_from_health`), 705 (122, `differs_from_health_percentage`), 709 (39, `differs_from_time_left`), 711 (40, `differs_from_charge`), 715 (48, `differs_from_scale`), 787 (92, `differs_from_radius`), 788 (93, `differs_from_radiation`).
All 14 keep the literal cast → base-compare-on-original-argument → payload sequence; `payload_dword_at` was NOT armed for any float kind.

## New tests (13, all passing)
compare_tables_cover_every_row; every_dword_compare_matches_on_equal_payload; every_dword_compare_differs_on_unequal_payload; every_compare_differs_when_other_absent_or_wrong_kind; every_compare_differs_when_receiver_type_differs; every_float_compare_matches_on_equal_value; every_float_compare_differs_on_unequal_value; every_float_compare_treats_signed_zeroes_as_equal; every_float_compare_differs_on_nan; float_projection_exposes_typed_field_for_every_float_kind; compare_differs_when_both_entries_share_a_non_kind_type; rank_payload_dword_projects_through_new_arm; dword_projection_unchanged_for_float_kinds.
(9 ported from w27 with the analysis adaptation — wrong-kind planting uses ExtraCount, type 36, an existing non-target variant, since int6 has no type-126 variant — plus the 4 new pins.)

## Seams encountered
- Analysis seams S1 (cast = exact type-byte equality on a closed enum), S3 (type 37/48 variant names swapped vs canon RTTI — all arms/builders/tables keyed by TYPE BYTE; type 37 → ExtraHealthPercentage, type 48 → ExtraHealth), S6 (is_not_equal coexistence; the both-non-kind pin test guards against a future collapse) carried as specified, all NON-BLOCKING. S2 (w27 payload panic) has no int6 analogue, as the analysis recorded.
- One deviation from the analysis text, in test 12 only: the analysis's literal example `ExtraIntValue23::new(0x09AB_CDEF as i32) → Some(0x89AB_CDEF)` mixes the two test-3 values; the pin as implemented stores `0x89AB_CDEFu32 as i32` (a negative i32) and asserts the full `Some(0x89AB_CDEF)` round-trip, plus `new(-1) → Some(0xFFFF_FFFF)` — strictly the MSB round-trip the pin exists for.
- Working-file line endings: the w35 working tree is CRLF (index blob LF, core.autocrlf=true); the edit preserved uniform CRLF and git recorded the commit as +446/−0.

## Deliverable
One local commit on port/s2-w35 stacked on 49fef2a; hash + 14-row list recorded here immediately after committing. No ledger edits, no flips, no pushes.
