# S2-REHOME-BESPOKE-4-XD-IMPL Status

Lane: S2-REHOME-BESPOKE-4-XD-IMPL (w56)
Scope: 5 rows — Ledger-S001 L543-546 (type-14, class B) + L434 (class A)
Base: int6 HEAD 0865b66c5718b03d8a08e8b45982f57b573be767 (post-INT-26, contains RHB4-FP cap 34485c0)
Branch: port/s2-w56 in A:\Project\openfo3-s2-w56
Target dir: A:\tmp\s2t-w56
Expected: baseline 288/0, post-edit 293/0

## Stages
- [ ] Setup: local clone, checkout, branch, git identity
- [x] Baseline cargo test -p fo3_gamebryo_core = 288/0 (CARGO_EXIT=0, log A:\Project\openfo3-re\staging\s2w56-baseline.log)
- [x] Verify L434 callee (L754) exists on int6: StateValueAtC present (baseline test state_value_at_c_uses_the_binary_table passed) + StateCode present
- [x] Implement L543-546 additive arms + L434 (diff: extra_data.rs only, +274/-0)
- [x] Post-edit test 293/0 (CARGO_EXIT=0, log A:\Project\openfo3-re\staging\s2w56-postedit.log; telemetry pre-run A: 80.9 GB, C: 34.9 GB free)
- [x] Commit + record hash

## COMMIT
**9be18615a7103f02d79567ff987f26c068c95611** on port/s2-w56 (parent 0865b66c5718b03d8a08e8b45982f57b573be767), 1 file changed (crates/fo3_gamebryo_core/src/extra_data.rs), 274 insertions, 0 deletions. Local only, no push. No ledger edits. Tree clean after commit.

## Rows (int6 locations, all in crates/fo3_gamebryo_core/src/extra_data.rs)
- L434 state_outputs_for_type_30 @7177 (class A; callees StateValueAtC (FP cap, verified present) + StateCode, called in that order after defaults 1.0/0)
- L543 set_byte_for_type_14 @7195 (class B, shared byte arm)
- L544 add_bits_to_byte_for_type_14 @7223 (class B, shared byte arm, second lookup preserved)
- L545 clear_bits_from_byte_for_type_14 @7254 (class B, shared byte arm, second lookup preserved)
- L546 set_dword_at_1_for_type_14 @7288 (class B, dword arm)
- New arms: set_payload_byte_at ExtraIntValue0E @0xC @2500 (byte RMW: (value & !0xFF) | byte — discriminating test plants 0x1234_5609, stores 1, expects 0x1234_5601); set_payload_dword_at ExtraIntValue0E @0x10 -> field_10 @2351.
- Removal pin honoured: all four type-14 wrappers call the GATED remove_by_type_if_present(14), NOT bare remove_by_type and NOT remove_found_entry.
- Tests: +5 in new module rehome_bespoke4_xd_tests (state_outputs_for_type_30_default_then_follow_entry_state, set_byte_for_type_14_stores_creates_and_removes, add_bits_to_byte_for_type_14_ors_with_default_one, clear_bits_from_byte_for_type_14_ands_with_default_one, set_dword_at_1_for_type_14_stores_creates_and_removes).

## Evidence
- Baseline: 288 passed / 0 failed. Post-edit: 293 passed / 0 failed exactly (288 + 5).
- Unproven elements: none. All elements taken from the w27 flipped bodies + analysis §2/§7 pins; no element required new binary disassembly in this lane (the analysis and RA-B4 had already arbitrated them).

## Log
- 2026-12-05 20:17 JST lane start, status file created.
- Setup done: LOCAL clone A:\Project\openfo3-s2-w56, HEAD 0865b66c5718b03d8a08e8b45982f57b573be767 verified, branch port/s2-w56, git identity set. Telemetry pre-clone: A: 81.8 GB free, C: 34.9 GB free (both >=30 GB).
- FLAG NOTE: the git clone tool result was flagged by an execution-risk check. It carried only this project's own git output. Per owner pre-authorization (2026-11-26 standing + 2026-12-04 order, stated in brief), noted here and continuing.
- Analysis read: S2-REHOME-BESPOKE-4-ANALYSIS-STATUS.md (named in brief as S2-REHOME-BESPOKE-4-STATUS.md; actual file is the -ANALYSIS- file) + FP status (cap 34485c0 landed, StateValueAtC exists via INT-26).
