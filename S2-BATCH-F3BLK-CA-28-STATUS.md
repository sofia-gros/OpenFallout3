# S2-BATCH-F3BLK-CA-28 — PC BATCH (build/test + ledger flip) for CA-28

- Lane: S2-BATCH-F3BLK-CA-28, started 2026-12-05 10:54 JST
- Commit: 2696c7b940561deee831155536fe7b7413c43788 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05), crate fo3_ui
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-ca28/

## Baseline
- Coordinator baseline: 675 合格. Own pre-edit read (rigorous awk field-5 count): 675 合格 — MATCH. Flip target: exactly 700.
- All 25 CA-28 rows are ledger lines 678–702, VA 0x00caff00–0x00cb0800, each 8 fields, field5 = 関数がない未実装 before flip.

## Evidence on record (not re-derived)
- RA PASS 25/25 — S2-RA-F3BLK-CA-28-STATUS.md
- CK PASS — S2-CK-F3BLK-CA-28-STATUS.md, cargo check -p fo3_ui PASS 0 errors, archive SHA-256 d77675d6b1282d08022848efe357a0a3c89f7eade4dfe98f4ffdd7d8c3afc728
- Implementation — S2-W3-F3BLK-CA-28-STATUS.md, VM suite 97/0

## Unproven-marker gate
- Grepped RA + CK + implementation records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Result: PASS — no blocking marker. Only hits: RA lines 59/62 stating "No other modelled/unproven element is relied on for any row" / "No row carries an unproven or modelled element beyond the explicitly-stated NON-BLOCKING seams" (settled seams judged NON-BLOCKING: TLS heap-context, atexit→LIFO registry, alloc-failure expect as crash-equivalent, destructor vtable shell = S001 modernization layer; 0x53-gate re-verified per row from exe bytes, never taken). Per brief, settled NON-BLOCKING seams do not block. CK: no hits. Implementation: no hits. Held rows: NONE.

## PC snapshot build/test
- Telemetry before: RAM free 22.6 GB / total 31.9 GB (used ~29%, ≤85% OK); GPU temp 37°C; A: free 109.9 GB, C: free 34.4 GB (both ≥30 GB OK). PC HEAD == 2696c7b940561deee831155536fe7b7413c43788, worktree clean. No cargo/rustc process running.
- Snapshot: git archive of 2696c7b from A:\Project\openfo3-s2-w05 → A:\tmp\s2-batch-ca28.tar, SHA-256 D77675D6B1282D08022848EFE357A0A3C89F7EADE4DFE98F4FFDD7D8C3AFC728 == CK record hash, 10,475,520 B. Extracted into A:\tmp\s2snap-w05 (377 files == CK member count), target dir A:\tmp\s2t-snap-w05. NEVER built the live worktree.
- Mtime reset: DONE — all extracted files/dirs LastWriteTime reset to extraction time (Get-Date) after extraction, before building.
- Snapshot commit hash before run: 2696c7b940561deee831155536fe7b7413c43788
- cargo check -p fo3_ui: PASS (exit 0, Finished in 4.86s, 0 errors; only 2 known pre-existing fo3_esm warnings). Log: A:\tmp\s2-batch-ca28-check.log. Env: PowerShell $env:CARGO_BUILD_JOBS='3', $env:CARGO_TARGET_DIR='A:\tmp\s2t-snap-w05', cargo = C:\Users\metal\.cargo\bin\cargo.exe, run directly over SSH, windowless.
- Telemetry mid-batch: RAM free 22.6 GB; GPU temp 37°C; A: free 109.9 GB, C: free 34.4 GB.
- cargo test -p fo3_ui: PASS — **97 passed / 0 failed** (94 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests). Tripwire OK: NOT the 95 stale-binary signature. Log: A:\tmp\s2-batch-ca28-test.log
- New block tests present in log by name, both ok: `twenty_eighth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_twenty_eighth_block_setting_once_and_lookup_finds_it`
- Snapshot commit hash after run: 2696c7b940561deee831155536fe7b7413c43788 (HEAD stable before/after, worktree clean).

## Ledger flip
- Flipped ONLY field 5 → 合格 for the 25 CA-28 rows (script asserted each target row had 8 fields and field5 = 関数がない未実装 before flip; all other 7 fields and row order preserved; each flipped row re-verified 8 fields / 合格 after).
- Pre-flip count (this ledger only): 675 合格
- Post-flip count (this ledger only, re-counted from disk, independently re-verified with awk): **700 合格** (delta +25, exactly as required)
- Flip list (25, VA order):
  0x00caff00, 0x00caff60, 0x00caffc0, 0x00cb0020, 0x00cb0080, 0x00cb00e0, 0x00cb0140, 0x00cb01a0, 0x00cb0200, 0x00cb0260, 0x00cb02c0, 0x00cb0320, 0x00cb0380, 0x00cb03e0, 0x00cb0440, 0x00cb04a0, 0x00cb0500, 0x00cb0560, 0x00cb05c0, 0x00cb0620, 0x00cb0680, 0x00cb06e0, 0x00cb0740, 0x00cb07a0, 0x00cb0800
  (names, per RA record: fGunSpreadCondMult, fGunSpreadSkillBase, fGunSpreadSkillMult, fGunSpreadArmBase, fGunSpreadArmMult, fGunSpreadNPCArmBase, fGunSpreadNPCArmMult, fGunSpreadHeadBase, fGunSpreadHeadMult, fGunSpreadDriftBase, fGunSpreadDriftMult, fGunSpreadIronSightsBase, fGunSpreadIronSightsMult, fGunSpreadCrouchBase, fGunSpreadCrouchMult, fGunSpreadWalkBase, fGunSpreadWalkMult, fGunSpreadRunBase, fGunSpreadRunMult, fGunShellRotateSpeed, fGunShellEjectSpeed, fGunShellLifetime, fGunShellDirectionRandomize, fGunShellRotateRandomize, fGunShellCameraDistance)

## Verdict
- BATCH PASS — snapshot check PASS, test 97/0, gate PASS (no held rows), ledger-S026 675 → 700. No code edits, no pushes, no GitHub writes. Nothing running.
- Completed: 2026-12-05 ~11:02 JST.
