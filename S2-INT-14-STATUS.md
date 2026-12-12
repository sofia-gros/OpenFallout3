# S2-INT-14 — REHOME-GA integration into int6

Scope: Merge single commit 36d8dce4bbf2477850ef6c9d2fa513740e1f10db (branch port/s2-w33, A:\Project\openfo3-s2-w33) into integration tree A:\Project\openfo3-int6 (branch port/int-20261205). Merge only — no new implementation code, no ledger edits. Any conflict = STOP.

Expected base HEAD: b26b6d51832f6dac1ff0cc5663fecba145d5cded (INT-13B final), tree clean — to verify.
Commit to merge: 36d8dce4bbf2477850ef6c9d2fa513740e1f10db (parent 12498f1; one file crates/fo3_gamebryo_core/src/extra_data.rs +792/−4; blob SHA-1 expected 56eb0039a483f922c869649ea708fe98fcb5e2b3)

Stages:
- [x] Verify base HEAD + clean tree on int6 — HEAD b26b6d51832f6dac1ff0cc5663fecba145d5cded, branch port/int-20261205, porcelain empty ✓
- [x] Telemetry before — RAM 36.5% used, GPU 39°C, A: 103.8 GB free, C: 30.9 GB free (≥30 GB floor ✓)
- [x] Merge commit — CLEAN, no conflict. Merge commit 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51, parents b26b6d5 + 36d8dce, one file +792/−4
- [x] Verify ancestry both directions + blob — 36d8dce ancestor of HEAD ✓, b26b6d5 ancestor of HEAD ✓, HEAD:extra_data.rs blob = 56eb0039a483f922c869649ea708fe98fcb5e2b3 = w33 version ✓
- [x] Smoke: cargo check -p fo3_gamebryo_core exit 0 ✓; cargo test -p fo3_gamebryo_core exit 0, **32 passed / 0 failed** (25 INT-13B + 7 new) ✓. All 7 ga_accessor_tests present and passing by name: accessor_table_covers_every_row, every_accessor_returns_planted_field_value, every_accessor_returns_zero_when_type_absent, lookup_walks_past_nonmatching_entries, presence_flag_gates_the_lookup, type_beyond_lookup_flag_limit_is_absent, inlined_object_payloads_have_no_dword_projection. F005's 3 registry tests (reserved_noops::tests) still pass: registry_has_one_slot_per_reserved_function, every_slot_is_the_empty_function, calling_any_slot_has_no_observable_effect. Only warning: pre-existing manifest warning (unused slotmap dependency), not an error.
- [x] Record — DONE below. PC temp logs (A:\tmp\int14-*.log) deleted; no scratch refs created (fetch used FETCH_HEAD only).

## FINAL RECORD
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205
- Base HEAD (verified): b26b6d51832f6dac1ff0cc5663fecba145d5cded, tree clean
- Merged commit: 36d8dce4bbf2477850ef6c9d2fa513740e1f10db (w33 REHOME-GA), merge CLEAN, no conflict
- Merge commit / final int6 HEAD: **2a18c2c73d9da3e295929fd2cba4975e0dfc3c51** ("STEP2 INT-14: merge w33 REHOME-GA (36d8dce)"), parents b26b6d5 + 36d8dce, tree clean after
- Merged extra_data.rs blob: 56eb0039a483f922c869649ea708fe98fcb5e2b3 — byte-identical to w33's version at 36d8dce
- Smoke: cargo check exit 0; cargo test 32 passed / 0 failed
- **Contained verified-PASS = 4,824** (4,774 INT-13B contained + the 50 re-homed GA rows now contained; the 4 pointer-flattened GA rows — ledger-S001 lines 276/279/468/579 — remain flipped on the w27 basis and NOT contained, and the GB 36 + GC 42 flips are not yet integrated either)
- Coordinator dispatches EXE-14 from final HEAD 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51.

Log:
- 2026-12-05 15:49 JST lane start, status file created.
- Base verified (HEAD/branch/clean), w33 commit verified (parent 12498f1, +792/−4, blob 56eb0039…), telemetry OK (RAM 36.5%, GPU 39°C, A: 103.8 GB, C: 30.9 GB free).
- Merge clean → 2a18c2c. Ancestry + blob verified. Smoke green 32/32. Record complete.
