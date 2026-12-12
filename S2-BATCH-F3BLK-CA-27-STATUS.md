# S2-BATCH-F3BLK-CA-27 — PC BATCH (build/test + ledger flip) for CA-27

- Lane: S2-BATCH-F3BLK-CA-27, started 2026-12-05 10:44 JST
- Commit: 8a3acd97352f06e6a3acd27f8b6cca21b321b18e on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05), crate fo3_ui
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-ca27/

## Baseline
- Coordinator baseline: 650 合格. Own pre-edit read: 650 合格 — MATCH. Flip target: exactly 675.
- All 25 CA-27 rows (VA 0x00caf5a0–0x00cafea0, step 0x60) currently field5 = 関数がない未実装.

## Evidence on record (not re-derived)
- RA PASS 25/25 — S2-RA-F3BLK-CA-27-STATUS.md
- CK PASS — S2-CK-F3BLK-CA-27-STATUS.md, cargo check -p fo3_ui PASS 0 errors, archive SHA-256 0f992aeb17083e9a9d3fedd8a6d922751a43fd9513c6b89f29c83958b744b5b8
- Implementation — S2-W3-F3BLK-CA-27-STATUS.md, VM suite 95/0

## Unproven-marker gate
- Grepped RA + CK + implementation records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Result: PASS — no blocking marker. Only hit: RA line "No other unproven/modelled element was relied on; every per-row element above was proven..." plus settled seams RA judged NON-BLOCKING with reasons (TLS heap-context, atexit→LIFO, alloc-failure, destructor vtable shell = S001 modernization; 0x53-gate re-verified never taken). Per brief, settled NON-BLOCKING seams do not block. Held rows: NONE.

## PC snapshot build/test
- Telemetry before: RAM free 22.6 GB / total 31.9 GB (used ~29%, ≤85% OK); GPU temp 37 (nvidia-smi output in check run); A: free 110 GB, C: free 34.4 GB (both ≥30 GB OK). PC HEAD == 8a3acd97352f06e6a3acd27f8b6cca21b321b18e, worktree clean. No cargo/rustc process running.
- Snapshot: git archive of 8a3acd9 from A:\Project\openfo3-s2-w05 → A:\tmp\s2-batch-ca27.tar, SHA-256 0F992AEB17083E9A9D3FEDD8A6D922751A43FD9513C6B89F29C83958B744B5B8 == CK record hash. Extracted into A:\tmp\s2snap-w05, target dir A:\tmp\s2t-snap-w05. NEVER built live worktree.
- Mtime reset: DONE — all extracted files/dirs LastWriteTime reset to extraction time (Get-Date) after extraction, before building.
- Snapshot commit hash before run: 8a3acd97352f06e6a3acd27f8b6cca21b321b18e
- cargo check -p fo3_ui: PASS (Finished in 4.40s, 0 errors; only 2 known pre-existing fo3_esm warnings). Log: A:\tmp\s2-batch-ca27-check.log
- Telemetry mid-batch: RAM free 22.6 GB / total 31.9 GB (used ~29%); GPU temp ~37; drives unchanged.
- cargo test -p fo3_ui: PASS — **95 passed / 0 failed** (92 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests). Tripwire OK: NOT the 93 stale-binary signature. Log: A:\tmp\s2-batch-ca27-test.log
- New block tests present in log by name, both ok: `twenty_seventh_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_twenty_seventh_block_setting_once_and_lookup_finds_it`
- Snapshot commit hash after run: 8a3acd97352f06e6a3acd27f8b6cca21b321b18e (HEAD stable before/after, worktree clean). Telemetry after: A: free 110 GB, C: free 34.4 GB.

## Ledger flip
- Flipped ONLY field 5 → 合格 for the 25 CA-27 rows, all other 7 fields and row order preserved (each flipped row verified 8 fields).
- Pre-flip count (this ledger only): 650 合格
- Post-flip count (this ledger only, re-counted from disk): **675 合格** (delta +25, exactly as required)
- Flip list (25, VA order):
  0x00caf5a0, 0x00caf600, 0x00caf660, 0x00caf6c0, 0x00caf720, 0x00caf780, 0x00caf7e0, 0x00caf840, 0x00caf8a0, 0x00caf900, 0x00caf960, 0x00caf9c0, 0x00cafa20, 0x00cafa80, 0x00cafae0, 0x00cafb40, 0x00cafba0, 0x00cafc00, 0x00cafc60, 0x00cafcc0, 0x00cafd20, 0x00cafd80, 0x00cafde0, 0x00cafe40, 0x00cafea0
  (names, per RA record: fKnockdownDamageBase, fKnockdownDamageMult, fKnockdownChance, fKnockbackAgilBase, fKnockbackAgilMult, fKnockbackDamageBase, fKnockbackDamageMult, fKnockbackForceMax, fKnockbackTime, fFatigueAttackWeaponBase, fFatigueAttackWeaponMult, fPowerAttackFatiguePenalty, fFatigueBlockBase, fFatigueBlockMult, fFatigueBlockSkillBase, fFatigueBlockSkillMult, fMarksmanFatigueBurnPerSecond, iMarksmanFatigueBurnPerSecondSkill, fMarksmanFatigueBurnPerShot, fFleeDistanceExterior, fFleeDistanceInterior, fFleeDoneDistanceExterior, fFleeDoneDistanceInterior, fAICombatFleeScoreThreshold, fGunSpreadCondBase)

## Verdict
- BATCH PASS — snapshot check PASS, test 95/0, gate PASS (no held rows), ledger-S026 650 → 675. No code edits, no pushes. Nothing running.
- Completed: 2026-12-05 ~10:50 JST.
