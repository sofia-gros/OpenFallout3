# S2-BATCH-F3BLK-CA-29 — STATUS

- Lane: S2-BATCH-F3BLK-CA-29 (PC batch build/test + ledger flip, CA-29, crate fo3_ui)
- Commit: 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 (PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05)
- Started: 2026-12-05 ~11:07 JST
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-ca29/

## Baseline (Improvement #18)
- Coordinator baseline: ledger-S026.tsv = 700 合格. Own pre-edit read: **700 合格** — MATCH. Flip target: exactly 725 (+25).

## UNPROVEN-MARKER GATE — PASS (no held rows)
- Grepped RA + CK + implementation records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named.
- Hits: only (1) "disclosed" in RA — the implementation record's own first-generation aggregate bug disclosure, root-caused, regenerated, and independently confirmed repaired by RA's aggregate-array prefix check (first 700 entries exact prefix; gun_shell_camera_distance present exactly once at index 699). Per brief this is a closed process note, not an unproven element of the shipped code — NON-BLOCKING. (2) "modelled/unproven" in RA seam section in negation: "No other modelled/unproven element was relied on … no row carries an unproven element." Settled seams RA judged NON-BLOCKING do not block.
- CK record and implementation record: no marker hits.
- Gate result: **all 25 rows clear to flip** (subject to PC test tripwire 99/0).

## Stage log
- 11:07 JST — status created; baseline + gate done. PC snapshot build/test next.
- Telemetry (pre-batch): RAM used 29.3%, GPU temp ~37 °C, A: free 109.9 GB, C: free 34.4 GB (both ≥30 GB floor). No cargo/rustc running. PC HEAD == 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8.
- Snapshot: git archive of 9bdfd5e from A:\Project\openfo3-s2-w05 extracted to A:\tmp\s2snap-w05 (377 files, matches CK count); ALL extracted files' mtimes RESET TO NOW (sample setting_collection.rs mtime == extraction time 11:08:13). Target dir A:\tmp\s2t-snap-w05. Snapshot commit (pre-run): 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8.
- Running since ~11:09 JST: cargo check -p fo3_ui, then cargo test -p fo3_ui in snapshot dir (CARGO_BUILD_JOBS=3).

## PC snapshot build/test — PASS
- cargo check -p fo3_ui: **PASS**, exit 0 (log A:\tmp\s2-batch-ca29-check.log; only the 2 known pre-existing fo3_esm warnings).
- cargo test -p fo3_ui: **PASS**, exit 0 — **99 passed / 0 failed** (96 unit + 1 golden_formulas + 2 golden_real_data + 0 doc-tests). Tripwire satisfied: NOT the stale-binary 97 signature. Log: A:\tmp\s2-batch-ca29-test.log (copy in scratch: test-utf8.log).
- New block tests present in log by name, both ok: `twenty_ninth_block_settings_carry_measured_names_and_value_bits`, `register_inserts_each_twenty_ninth_block_setting_once_and_lookup_finds_it`.
- Freshness: log shows `Compiling fo3_ui v0.1.0 (A:\tmp\s2snap-w05\crates\fo3_ui)` — the snapshot tree was compiled, not a stale binary (mtimes were reset to now after extraction per protocol).
- HEAD stability: snapshot commit 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 before AND after the run.
- Telemetry mid/post-batch: RAM used 29.3%, A: free 109.9 GB, C: free 34.4 GB — all within limits.
- Note: one SSH call dropped transiently before the first test attempt (no log/process existed on retry check); re-ran cleanly. No project output was flagged.

## Ledger flip — DONE
- File: ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv — ONLY field 5 changed to 合格 on the 25 CA-29 rows (lines 703–727); all 8 fields and row order preserved (verified: no row with ≠8 fields; frontier line 728 / 0x00cb11c0 still 関数がない未実装).
- Pre-flip count (this ledger): **700 合格**. Post-flip count re-read from disk: **725 合格** (delta +25, exactly as required).
- Flip list (25, VA order): 0x00cb0860 fGunDecalCameraDistance; 0x00cb08c0 fGunParticleCameraDistance; 0x00cb0920 fGunReferenceSkill; 0x00cb0980 fDebrisFadeTime; 0x00cb09e0 iDebrisMaxCount; 0x00cb0a40 fNonAttackGunWobbleMult; 0x00cb0aa0 fGunWobbleMultScope; 0x00cb0b00 fGunWobbleChaseDriftTime; 0x00cb0b60 fGrenadeAgeMax; 0x00cb0bc0 fMineAgeMax; 0x00cb0c20 fArrowSpeedMult; 0x00cb0c80 fArrowAgeMax; 0x00cb0ce0 fArrowBounceRotateSpeed; 0x00cb0d40 fArrowBounceLinearSpeed; 0x00cb0da0 fArrowBounceBlockPercentage; 0x00cb0e00 fArrowGravityBase; 0x00cb0e60 fArrowGravityMult; 0x00cb0ec0 fArrowGravityMin; 0x00cb0f20 fArrowBowTimerBase; 0x00cb0f80 fArrowBowTimerMult; 0x00cb0fe0 fArrowWeakSpeed; 0x00cb1040 fArrowWeakGravity; 0x00cb10a0 fIronSightsFOVTimeChange; 0x00cb1100 fVATSTargetFOVMultNear; 0x00cb1160 fVATSTargetFOVMultFar.
- No code edits, no pushes, no GitHub writes. Lane DONE.
