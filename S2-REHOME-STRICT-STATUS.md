# S2-REHOME-STRICT-IMPL — STATUS

Lane: S2-REHOME-STRICT-IMPL (w37, branch port/s2-w37, base int6 23d1ba9)
Started: 2026-12-05 17:25 JST — implementation + verification + commit complete same session.

## COMMIT: b8c1e9fb35703d0dd70b96fc0571c974a0b74240
- Branch port/s2-w37, parent 23d1ba9abe8be21a817aeba10851441fa323796c (INT-18).
- One file changed: crates/fo3_gamebryo_core/src/extra_data.rs, +540 insertions, 0 deletions (purely additive; no existing body modified).
- Local commit only, no push. Tree clean after commit.

## Worktree
A:\Project\openfo3-s2-w37 — LOCAL clone of A:\Project\openfo3-int6 (branch port/int-20261205), branch port/s2-w37 created at 23d1ba9; HEAD verified == 23d1ba9 and tree clean before editing; origin re-pointed to github.com/sofia-gros/OpenFallout3; git user.name "sofia-gros" / user.email set immediately. PC working file is CRLF; edits were made on the LF blob copy (verified byte-identical modulo CRLF against the audited int6 file) and converted back to CRLF, so git diff shows insertions only.
NOTE: an execution-risk check flagged this project's own git output during worktree setup. Per owner standing pre-authorization (2026-11-26 / 2026-12-04), noted here and CONTINUED — pipeline not parked.

## Implemented (26 rows — ledger line / VA / type / construction)
1. 231 / 0x00409530 / 67 (0x43) — NEW variant ExtraFloatValue43 { value: f32 } (struct + enum arm + type_id 0x43 + is_not_equal float-form arm + payload_float_at arm at 0xC + typed getters get_extra_float_value43/_mut); new_for_type_67() = ExtraFloatValue43::new(0.0). [class B]
2. 684 / 0x0041cf10 / 46 — new_for_type_46() = ExtraPair2E::new(0, 0)
3. 689 / 0x0041d030 / 14 — new_for_type_14() = ExtraIntValue0E::new(1) (field_10 = 0 structural)
4. 700 / 0x0041d280 / 36 — new_for_type_36(value: u16) = ExtraCount::new(value as i16)
5. 703 / 0x0041d330 / 37 — new_for_type_37(value: f32) = ExtraHealthPercentage::new(value) [byte-keyed; name trap avoided]
6. 706 / 0x0041d410 / 38 — new_for_type_38(value: u8) = ExtraByteValue26::new(value)
7. 708 / 0x0041d480 / 39 — new_for_type_39(value: f32) = ExtraFloatValue27::new(value)
8. 710 / 0x0041d500 / 40 — new_for_type_40(value: f32) = ExtraCharge::new(value)
9. 712 / 0x0041d580 / 13 — new_for_type_13(payload: u32) = ExtraScript::new(payload, 0)
10. 714 / 0x0041d5f0 / 48 — new_for_type_48(value: f32) = ExtraHealth::new(value) [byte-keyed; name trap avoided]
11. 720 / 0x0041d6f0 / 74 — new_for_type_74(value: u8) = ExtraByteValue4A::new(value)
12. 724 / 0x0041d800 / 49 — new_for_type_49(value: u8) = ExtraByteValue31::new(value)
13. 726 / 0x0041d870 / 24 — new_package_start_location(cell, world_space, position, angle): cell!=0 ? cell : world_space select + ExtraPackageStartLocation::new
14. 729 / 0x0041d9b0 / 25 — new_package_entry_default() = ExtraPackage::new(0, 0, -1, 0, false, false, false)
15. 730 / 0x0041d9e0 / 25 — new_package_entry(package, first, second, flag_a, flag_b, flag_c) = ExtraPackage::new(package, 0, first as i32, second as i32, flags)
16. 733 / 0x0041dad0 / 47 — new_for_type_47(payload: u32) = ExtraIntValue2F::new(payload as i32, 1)
17. 752 / 0x0041dea0 / 30 — new_for_type_30() = ExtraDataValue1E::new(4)
18. 743 / 0x0041dcb0 / 19 — new_for_type_19() = ExtraDataValue13::new([0.0, 0.0, f32::from_bits(0x3F78_51EC)])
19. 775 / 0x0041e340 / 72 — new_for_type_72(value: f32) = ExtraFloatValue48::new(value)
20. 777 / 0x0041e400 / 78 — new_for_type_78(value: u8) = ExtraByteData::new(value)
21. 794 / 0x0041ea90 / 117 — new_for_type_117() = ExtraDataValue75::new(0) [class A*]
22. 795 / 0x0041eab0 / 117 — new_for_type_117_with_payload(payload: u32) = ExtraDataValue75::new(payload as i32) [class A*]
23. 797 / 0x0041eb10 / 136 — new_for_type_136(source_payload: Option<u32>) = ExtraDataValue88::new(source_payload.unwrap_or(0)); doc states the binary stores 0 explicitly on a null source (accurate wording per seam S6)
24. 814 / 0x0041f1a0 / 84 — new_for_type_84() = ExtraFloatValue54::new(0.0) [class A*]
25. 815 / 0x0041f1c0 / 83 — new_for_type_83() = ExtraData::ExtraObject53(ExtraObject53) [class A*]
26. 818 / 0x0041f380 / 87 — new_for_type_87() = ExtraPair57::new(0, 0)

## NOT implemented (STAY)
- Line 248 / 0x00409e60 / type 90 (0x5A): no new_for_type_90 created. Canon stores a caller-supplied u16 at +0x10; int6's ExtraNavMeshPortal holds only the +0xC portal dword. Row stays on the w27 basis (d4b9d74). Q-A adjudication is not this lane's. Test 9 pins the exclusion (typed portal field + payload_dword_at(0x10) == None documents the missing slot).

## Tests
New module strict_ctor_rehome_tests with the analysis's 10 tests. Adaptations forced by int6's actual projection surface (expectations unchanged, assertion paths only):
- Type 72 (ExtraFloatValue48) has NO payload_float_at arm in int6 (the analysis's parenthetical "all five have arms" holds for types 37/39/40/48 only); test 1 asserts type 72 via its typed field, the other four via typed field AND payload_float_at.
- Types 47 and 136 have no payload_dword_at arms; tests 3/7 assert them via typed fields.
- ExtraNavMeshPortal has no payload_dword_at arm at 0xC either; test 9 asserts the portal via its typed field (the +0x10 None pin is unchanged).
- Test 10 covers all 26 constructors: 24 distinct-type entries in one list (types 13/14 exercise the prepend set) + the 2 same-type constructors (package default, 117-with-payload) in a fresh list.
First run: 93 passed / 1 failed (the test-9 0xC projection assumption above); fixed the test's assertion path only, no implementation change. Final run below.

## Verification (PC, w37, CARGO_TARGET_DIR=A:\tmp\s2t-w37, CARGO_BUILD_JOBS=2, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless)
- cargo check -p fo3_gamebryo_core: PASS (exit 0).
- cargo test -p fo3_gamebryo_core: 94 passed / 0 failed (baseline at 23d1ba9: 84 passed / 0 failed; +10 new tests, 0 failed). Scoped strict_ctor run showed 10 new tests with 84 filtered out, corroborating the baseline count.
- Telemetry before the run: RAM free 19.8 / 31.9 GB; A: free 96.1 GB; C: free 30.9 GB (floor 30 GB; nothing written to C:); GPU 45 C.
- Process checks: a cargo process from the rustup toolchain path (not this lane's .cargo\bin\cargo.exe runs, which had finished) was present in the pre-commit check; it did not touch w37's commit and the commit completed cleanly.
- Naming grep on the edited file: no decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2) and no canon addresses in the added code/comments/tests; the only hex literals are payload offsets, fixture values, and the float constant bits 0x3F78_51EC.

No ledger edits, no flips by this lane. Next: fresh RA -> CK -> record-only re-point batch (26 rows; line 248 stays on d4b9d74).
