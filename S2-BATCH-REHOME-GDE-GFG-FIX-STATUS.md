# S2-BATCH-REHOME-GDE-GFG-FIX — STATUS

Lane: S2-BATCH-REHOME-GDE-GFG-FIX (PC snapshot verification + flip-basis re-point record for ledger-S001 line 277)
Started: 2026-12-05 16:48 JST
Scope: Verify commit 688c04f73d14220b6f27aba6d811a23cc3114a2d (port/s2-w35) from a git-archive snapshot in A:\tmp\s2snap-w35 (target A:\tmp\s2t-snap-w35), never the live worktree. Run cargo check + full cargo test -p fo3_gamebryo_core. Tripwire: 82 passed / 0 failed, corrected test every_field_ref_points_at_payload_dword_zero present and passing, extra_data.rs blob 3bfde4f2... No code changes, no ledger edits. On PASS, record RA re-point sentence verbatim in this file.

## Stages
- [x] Stage 0: early status written; evidence chain read (FIX / RA PASS / CK PASS)
- [x] Stage 1: gate grep on RA record
- [x] Stage 2: ledger-S001 合格 count reading (before)
- [x] Stage 3: PC snapshot build (lock, archive, mtime reset, telemetry, check+test)
- [x] Stage 4: tripwire + blob verification
- [x] Stage 5: ledger count reading (after) + re-point record

## Gate grep (Stage 1)
Command: grep -inE "unproven|modelled|modeled|disclosed|not element-proven|spot-check only|recorded-not-claimed|residual risk|could not be isolated|not isolated|risk named" S2-RA-REHOME-GDE-GFG-FIX-STATUS.md
Result: GREP_EXIT=1 — ZERO hits. No blocking markers. The payload_dword_at no-arm seam is explicitly judged in RA Audit 4 as "Not a trace issue for line 277; does not block the re-point" with reasons — non-blocking per gate rule. GATE: PASS.

## Ledger readings
- Ledger file: ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv (844 lines)
- BEFORE: 217 合格 (field 5 count, own read) — matches expected 217.
- Line 277: field1=0x0040aa10, field5=合格 (already flipped; this lane makes NO ledger edit).

## Build script
- Local: ~/workspace/openfallout3/s2snap-w35-batch-rehome-gde-gfg-fix.ps1 (SHA-256 recorded below after PC transfer verification)
- PC staging: A:\Project\openfo3-re\staging\s2snap-w35-batch-rehome-gde-gfg-fix.ps1
- Snapshot: A:\tmp\s2snap-w35, target: A:\tmp\s2t-snap-w35, CARGO_BUILD_JOBS=2, lock: A:\tmp\s2snap-w35.batch-rehome-gde-gfg-fix.lock
- Pre-check on PC: w35 HEAD=688c04f73d14220b6f27aba6d811a23cc3114a2d, blob 688c04f:extra_data.rs=3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3, no s2snap-w35 lock present, no cargo/rustc running.
Build launched via WMI at 07:49 JST - cargo check+test running on PC snapshot A:\tmp\s2snap-w35

## Snapshot build results (Stage 3-4)
- Script SHA-256: 56aa2bf51840c65eb80ad648af54e317f5fc849db39238a9de01f77364c3e7ce (local == PC Get-FileHash, verified identical). Launched via WMI Win32_Process.Create, PID 10068, RET=0, windowless.
- Lock: A:\tmp\s2snap-w35.batch-rehome-gde-gfg-fix.lock written before extraction, no foreign lock present, removed on completion (verified Test-Path=False after run).
- Telemetry BEFORE: RAM free 20.58 / 31.92 GB; A: free 97.49 GB; C: free 30.86 GB (above 30 GB floor; nothing build-related written to C:); GPU temp 37.12 C, 1591/8188 MiB, 1%.
- Telemetry MID: RAM free 20.48 GB; A: 97.48 GB; C: 30.86 GB; GPU unchanged.
- No conflicting cargo/rustc against the snapshot dir before starting (script check: NO CARGO CONFLICT).
- git archive EXIT=0; tar extract EXIT=0; all extracted files' mtimes reset to now (MTIMES RESET DONE).
- cargo check -p fo3_gamebryo_core: CHECK EXIT=0.
- cargo test -p fo3_gamebryo_core (FULL crate suite): TEST EXIT=0.
- Logs on PC: A:\tmp\batch-rehome-gde-gfg-fix-main.log / -check.log / -test.log.

## Tripwire + blob verification
- TRIPWIRE PASS: test result: ok. 82 passed; 0 failed (exact expected total).
- Corrected test present and passing in the test log: "test extra_data::gd_ge_gf_gg_rehome_tests::every_field_ref_points_at_payload_dword_zero ... ok".
- BLOB PASS: git rev-parse 688c04f:extra_data.rs = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3, and git hash-object of the snapshot's extracted extra_data.rs = 3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 — the run provably contains the fix, not pre-fix code.

## Ledger readings (final)
- BEFORE: 217 合格. AFTER: 217 合格. UNCHANGED — this lane made no ledger edits and no code changes; count did not decrease.

## RE-POINT RECORD (no ledger edit; line 277 already 合格)
RA re-point sentence, recorded verbatim from S2-RA-REHOME-GDE-GFG-FIX-STATUS.md:
Line 277 (G-D, type 104, ExtraTimedValue) re-points to 688c04f73d14220b6f27aba6d811a23cc3114a2d on port/s2-w35 — the payload_dword_mut arm now returns &mut timed.words[0] = entry+0xC = TimedValue.value, element-equal to canon body 0x40aa10 per scoped RA S2-RA-REHOME-GDE-GFG-FIX.

Per the brief: line 277 (G-D, type 104, ExtraTimedValue) now stands on commit 688c04f (int6 lineage model) as its verification basis, superseding the w27 basis @ 1479609.

## RESULT: PASS — snapshot check/test green (82/0), tripwire + blob verified, gate grep clean (0 hits), re-point recorded, ledger-S001 unchanged at 217.
