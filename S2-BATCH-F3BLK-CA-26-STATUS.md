# S2-BATCH-F3BLK-CA-26 — PC BATCH (build/test + ledger flip) for CA-26

- Lane: S2-BATCH-F3BLK-CA-26
- Started: 2026-12-05 ~10:37 JST
- Commit under test: 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681 (PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05)
- Crate: fo3_ui
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-ca26/
- Role: Snapshot build/test on PC + ledger flip only. NO code edits, NO pushes.

## Stage log
- [10:37] Status file created. Evidence records read: RA PASS 25/25, CK PASS (cargo check -p fo3_ui, 0 errors, archive SHA-256 9c6758f6…), W3 implementation record (VM suite 93/0).
- [10:37] Ledger pre-edit read: field-5 counts = 625 合格 / 735 関数がない未実装 / 1 現代化層 (+header). **Pre-edit 合格 = 625 — MATCHES coordinator baseline 625.** Flip target: exactly 650 (delta +25).
- What is running: unproven-marker gate grep, since 10:37 JST.

## Unproven-marker gate — PASS, 0 rows blocked
- Grepped RA + CK + W3 records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named.
- CK record: no hits. W3 record: no hits.
- RA record: ONE hit, line 52 — "No other unproven/modelled element was relied on; every per-row element above was proven from the exe and the extracted port tree in this lane." This is a NEGATIVE statement inside the settled-seams paragraph (seams judged NON-BLOCKING in RA-CA-1..25); it asserts no unproven element touches any row. Does NOT block any row.
- Gate result: **PASS — all 25 rows fully proven, 0 held.**
- Ledger pre-check: all 25 target rows (VA 0x00caec40–0x00caf540) present in ledger-S026.tsv, each currently field5 = 関数がない未実装 (25/25).

## Telemetry
- Pre-batch (10:39 JST): RAM used 29.2% (≤85% OK); GPU temp 37.95 (nvidia-smi, cool); A: free 110.1 GB, C: free 34.4 GB (both ≥30 GB OK).
- PC worktree HEAD before run: 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681, tree clean (0 dirty lines).
- Process check: NO cargo.exe/rustc.exe running — snapshot dir A:\tmp\s2snap-w05 free, no wait needed.

## Snapshot build/test (PC)
- Snapshot: git archive of 3e51bd6 → A:\tmp\s2snap-ca26.tar (10,444,800 bytes — matches CK record size exactly), extracted into A:\tmp\s2snap-w05 (377 files — matches CK), **all extracted files' mtimes RESET TO NOW** (sample setting_collection.rs LastWriteTime == extraction time 2026-12-05 10:35:12 PC clock). Target dir A:\tmp\s2t-snap-w05.
- Snapshot commit (before run): 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681.
- cargo check -p fo3_ui: **PASS** (exit 0; log A:\tmp\s2-batch-ca26-check.log; only the 2 known pre-existing fo3_esm warnings; fo3_ui checked clean).
- cargo test -p fo3_ui: **PASS — 93 passed / 0 failed** (90 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; log A:\tmp\s2-batch-ca26-test.log). TRIPWIRE CLEAR: log shows "Compiling fo3_ui v0.1.0 (A:\tmp\s2snap-w05\crates\fo3_ui)" — fresh compile of the snapshot, NOT a stale binary (count is 93, not the 91 stale signature). Both new block tests present by name and ok: `twenty_sixth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_twenty_sixth_block_setting_once_and_lookup_finds_it`.
- HEAD-stability: snapshot commit before AND after run = 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681 (worktree HEAD re-verified after the run; tree was clean before).
- Post-run telemetry: RAM used 29.4%; GPU temp 37.98; A: free 110.1 GB, C: free 34.4 GB — all within limits.

## Ledger flip — DONE
- Method: awk over the 25 exact VAs; changed ONLY field 5 (関数がない未実装 → 合格); pre-flip copy kept at step2-scratch-batch-ca26/ledger-S026.pre-flip.tsv. FLIPPED=25, no unexpected verdicts.
- Integrity: full-file diff vs pre-flip = exactly 25 lines changed (contiguous block, ledger lines 628–652); fields 1–4 and 6–8 byte-identical across the whole file (NON_FIELD5_IDENTICAL); row order and total line count unchanged (1362).
- **Pre-flip count (this ledger): 625 合格. Post-flip count (this ledger, re-counted from disk): 650 合格.** Delta +25, exactly as required. (Per Improvement #13, only this ledger's counts are recorded — no cumulative total.)
- Flip list (25 rows, VA — name):
  1. 0x00caec40 — iArmorDamageGauntletsChance
  2. 0x00caeca0 — iArmorDamageBootsChance
  3. 0x00caed00 — iArmorDamageShieldChance
  4. 0x00caed60 — fBlockSkillBase
  5. 0x00caedc0 — fBlockSkillMult
  6. 0x00caee20 — fBlockMax
  7. 0x00caee80 — fBlockAmountWeaponMult
  8. 0x00caeee0 — fBlockAmountHandToHandMult
  9. 0x00caef40 — fBlockScoreNoShieldMult
  10. 0x00caefa0 — fCombatMinEngageDistance
  11. 0x00caf000 — fCombatDistance
  12. 0x00caf060 — fCombatHitConeAngle
  13. 0x00caf0c0 — fCombatDeadActorHitConeMult
  14. 0x00caf120 — fCombatStepAdvanceDistance
  15. 0x00caf180 — fCombatSpeakAttackChance
  16. 0x00caf1e0 — fCombatSpeakPowerAttackChance
  17. 0x00caf240 — fCombatSpeakTauntChance
  18. 0x00caf2a0 — fCombatSpeakHitChance
  19. 0x00caf300 — fCombatSpeakHitThreshold
  20. 0x00caf360 — fCombatForwardAttackChance
  21. 0x00caf3c0 — fCombatAdvanceNormalAttackChance
  22. 0x00caf420 — fCombatBetweenAdvanceTimer
  23. 0x00caf480 — fCombatStaffTimer
  24. 0x00caf4e0 — fKnockdownAgilBase
  25. 0x00caf540 — fKnockdownAgilMult

## FINAL VERDICT: BATCH PASS
- Snapshot (git archive of 3e51bd6, mtimes reset) cargo check PASS + cargo test 93/0 on PC; unproven-marker gate PASS (0 rows held); ledger-S026 flipped 625 → 650 (25 CA-26 rows only). No code edits, no pushes. Lane DONE 2026-12-05 ~10:44 JST.
