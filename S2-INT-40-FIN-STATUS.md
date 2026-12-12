# S2-INT-40-FIN STATUS — finish INT-40 verification (re-run smoke + test-name check)

Started: 2026-12-06 08:09 JST (lane start)
Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04 23:33). Continue on risk flags, note here.
Verification ONLY — no new merges, no push, no ledger / STEP2-STATUS.md edits.

## Target / pre-declared expectations (from S2-INT-40-STATUS.md)
- Tree: PC A:\Project\openfo3-int6, branch port/int-20261205, HEAD must == 61d20f1ddb983c29947de0c97a40e3cc354901a4, tracked tree clean.
- 9 slice commits must be ancestors: 5ac1638, b9f163d, 4ea0db8, 414673f, 34af909, fed70c0, 9edef18, 9d56345, 32b96df.
- Per-crate: core 1,013/0, ui 237/0, esm 395, nif 268, combat 152, viewer 54, bsa 12, navigation 8, physics 43, render 73, save 23, script 42, vfs 8, testbed 0.
- Workspace total: 2,328 passed / 0 failed.
- Test-name check vs baseline int40-base-names.txt (2,146 names): MISSING=0, ADDED=184 (post = 2,330).

## PC-safety protocol (binding)
- Start light; telemetry (RAM/CPU, ASCII output) before/during; proceed to full smoke as SOLE heavy build only if telemetry nominal (RAM ≤85%, no anomaly). If telemetry wrong at any point: STOP build, record readings, report.
- All PC work windowless via ssh-pc.sh; no scheduled tasks; no key material.

## Checklist
- [x] Verify int6 HEAD / clean / 9 ancestors — HEAD=61d20f1ddb983c29947de0c97a40e3cc354901a4, branch port/int-20261205, tracked clean (only pre-existing untracked int3x name files + target dirs), all 9 ancestors exit=0 (ancestry.log)
- [x] Telemetry baseline — RAM 49.7% used (16.07 GB free / 31.92 GB), CPU load 62% (owner gaming), GPU 48% / 47C, A: 64.56 GB free, C: 33.86 GB free (both above 30 GB floor). Nominal -> proceed light phase.
- [x] Light: cargo test -p fo3_gamebryo_core -p fo3_ui, private target-int40fin — core 1,013/0, ui 237/0 (234 lib + 1 golden_formulas + 2 golden_real_data), LIGHT_EXIT=0. Telemetry after: RAM 50.6%, CPU 59% — nominal.
- [x] Full: cargo test --workspace (sole heavy build, private target-int40fin) — SMOKE_EXIT=0, TOTAL 2,328 passed / 0 failed, every crate at pre-declared count (see final record)
- [x] Test-name check: post 2,330 names, MISSING=0, ADDED=184 (exact)
- [x] Final record — HEAD re-verified 61d20f1, tracked_changes=0

## FINAL RESULT — INT-40 VERIFICATION COMPLETE (all pre-declared expectations met exactly)
- HEAD: 61d20f1ddb983c29947de0c97a40e3cc354901a4, branch port/int-20261205, tracked tree clean; all 9 slice commits ancestors (exit=0 each).
- Per-crate passed/failed (full workspace smoke, SMOKE_EXIT=0):
  core 1,013/0, ui 237/0 (234+1+2), esm 395/0, nif 268/0, combat 152/0 (149+3), viewer 54/0 (53+1, +1 ignored pre-existing), bsa 12/0, navigation 8/0, physics 43/0 (40+1+2), render 73/0 (72+1), save 23/0 (18+5), script 42/0, vfs 8/0 (1+7), testbed 0/0. TOTAL 2,328 passed / 0 failed.
- Test-name check: baseline 2,146 -> post 2,330; MISSING=0, ADDED=184.
- Telemetry (all nominal, no stop triggered): baseline RAM 49.7% / CPU 62% / GPU 48% 47C; during smoke RAM 46.4%; after smoke RAM 50.8%; final RAM 52.6%. Disk: A: 73.55(int40 start) -> 64.56 (start of this lane) -> 59.14 GB free (target-int40fin growth), C: 33.74 GB free — both above the 30 GB floor.
- No merges, no push, no ledger/STEP2-STATUS edits by this lane.

## Stage log
- INIT: status file created; INT-40 record read. Baseline names file located at step2-scratch-int40/int40-base-names.txt.
- Light phase green (core 1,013/0, ui 237/0); full smoke green 2,328/0.
- Test-name check note: first capture used PowerShell `>` redirection, which garbled the 2 Japanese-named fo3_viewer controller tests (controller::tests::低フレームレートでも…, controller::tests::異常に長い…) and showed a false MISSING=2 / post=2,328. Re-captured with INT-40's own method (cmd /c byte-preserving redirect, int40fin-list.ps1): post=2,330, MISSING=0, ADDED=184. The 2 tests were present and passing in the smoke all along; artifact of capture encoding only.
