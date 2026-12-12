# S2-PC-SMOKE-CK-SHORT2 — PC telemetry baseline + CK-SHORT-2 snapshot verification

Lane: S2-PC-SMOKE-CK-SHORT2 (independent clean-check, no code changes). Date: 2026-12-06.
Subject: SHORT-2 slice, branch port/s2-w115, tip 96b2ccd (chain 16c6a64 gamebryo_core, 5359858 combat, 485e949 physics, 96b2ccd navigation; base 6a0fa42).
Reference: S2-RA-SHORT-2-STATUS.md — RA element audit PASS 151/151 VM-side; only open item = PC test reproduction.
Expectations (STEP2-STATUS 07:48 entry): gamebryo_core 850/0, combat 159/0, physics 47/0, navigation 9/0, warnings 0 on touched files.
Owner pre-authorization: git/build/test on project worktrees pre-approved; gaming confirmed over 2026-12-06 11:53 JST.
Safety protocol: telemetry baseline BEFORE build; ONE light scoped snapshot build; git archive snapshot; mtime reset; private CARGO_TARGET_DIR on A:; CARGO_BUILD_JOBS=2; RAM sampled during build; stop if RAM > 85%.

## Progress
- [x] Status file created (2026-12-06 ~11:56 JST).
- [x] Telemetry baseline (free RAM, CPU load, A:/C: free disk, responsiveness) — see Telemetry log.
- [x] PC worktree HEAD/clean verification — w115 @ 96b2ccd, branch port/s2-w115, status clean; chain 96b2ccd > 485e949 > 5359858 > 16c6a64 > 6a0fa42 exactly as briefed. ls-tree count at 96b2ccd = 478 files. Touched files (9): fo3_combat/{ai_process.rs, lib.rs, short_accessors.rs}, fo3_gamebryo_core/{lib.rs, ni_runtime_dtors.rs, rtti_getters.rs, short_accessors.rs}, fo3_navigation/path_handler.rs, fo3_physics/havok_accessors.rs.
- [x] git archive snapshot + SHA-256 + file-count vs ls-tree — archive A:\tmp\ck-short2-96b2ccd.tar, SHA-256 2023A1C8C7F8A56F67B60204DF48E6A2B851D942629614BED15AC67181963D44, 17,244,160 bytes; extracted 478 files == ls-tree 478.
- [x] Extraction + mtime reset + blob/file-set consistency — all extracted files' mtimes reset to 2026-12-06T11:56:24+09:00; full blob check: 478/478 extracted files' git hash-object == committed blob SHA at 96b2ccd, 0 mismatches, 0 missing.
- [x] Scoped build+test of 4 touched crates on PC (jobs=2, private target dir A:\tmp\ck-short2-target) — all 4 done (see Results). Note: the first runner (PowerShell Start-Process -Wait) hung AFTER gamebryo_core's tests had fully completed and logged; the stuck runner (PC PID 13360) was killed with no cargo/rustc process active, and the remaining 3 crates were run via a plain cmd batch (exit codes recorded per crate = 0). gamebryo_core's own cargo exit code was not captured due to the runner hang; its complete stdout log shows every suite "ok" with exact counts and a Finished line — recorded honestly here, not papered over.
- [x] Exact test counts vs expectations; warnings on touched files = 0.
- [x] Verdict: **CK-SHORT-2 PASS** (see below).

## Telemetry log
- BASELINE 2026-12-06 11:55:47 JST (PC clock, read-only): RAM total 32,690 MB, free 23,610 MB, used 27.8%; CPU load 7%; A: free 59.08 GB / 1,650.62 GB; C: free 33.52 GB / 222.07 GB. Both disks above the 30 GB floor (C: tight but compliant). PC responsive (SSH round trip ~3-4 s).
- 11:58:36 JST (first launch attempt, no build running): RAM used 28.6%, CPU 1%, A: 59.05 GB, C: 31.35 GB.
- 12:01:10 JST (during gamebryo_core build/test): RAM used 28.7%, CPU 8%, A: 58.59 GB, C: 31.35 GB.
- 12:02:17 JST (during build window): RAM used 31.9%, CPU 17%, A: 58.59 GB, C: 30.85 GB.
- FINAL 12:06:29 JST (after all builds): RAM used 33.3% (free 21,815 MB), CPU 8%, A: 58.05 GB, C: 30.93 GB.
- Peak RAM observed: 33.3% — never approached the 85% stop line. Both disks stayed above the 30 GB floor at every sample (C: minimum observed 30.85 GB). No anomaly; PC responsive throughout. The C: drift (33.52 -> ~31) occurred also while no build was running and the build target dir is on A:, so it is not attributable to this lane's build; flagged for awareness only.

## Results
- fo3_gamebryo_core: **850 passed / 0 failed** (850 lib + 0 doc) — EXACT vs expectation 850/0. Warnings referencing touched files (rtti_getters.rs / short_accessors.rs / ni_runtime_dtors.rs / lib.rs): **0** (20 warning lines total in the build log, all located in untouched files: fo3_esm x2, geometry.rs "world never read" pre-existing, function-pointer-comparison warnings in an untouched file, manifest unused-dependency slotmap note).
- fo3_combat: **159 passed / 0 failed** (156 lib + 3 integration + 0 doc), cargo exit 0 — EXACT vs expectation 159/0. Warnings referencing touched files (ai_process.rs / short_accessors.rs / lib.rs): **0** (6 warning lines, all in untouched files incl. fo3_esm).
- fo3_physics: **47 passed / 0 failed** (44 lib + 1 + 2 integration + 0 doc), cargo exit 0 — EXACT vs expectation 47/0. Warnings referencing touched file havok_accessors.rs: **0** (18 warning lines, all in untouched files).
- fo3_navigation: **9 passed / 0 failed** (9 lib + 0 doc), cargo exit 0 — EXACT vs expectation 9/0. Warnings referencing touched file path_handler.rs: **0** (13 warning lines, all in untouched files / manifest note).
- Snapshot integrity: archive SHA-256 2023A1C8C7F8A56F67B60204DF48E6A2B851D942629614BED15AC67181963D44 (created and consumed on the PC itself; no VM staging, so no cross-machine hash comparison applies); extracted 478 files == ls-tree 478; full blob check 478/478 hash-object == committed blob at 96b2ccd, 0 mismatches, 0 missing; all mtimes reset to 2026-12-06T11:56:24+09:00 before building.
- PC worktree state untouched by this lane (read-only git: log/status/diff/ls-tree/archive/hash-object only). No code, ledger, or STEP2-STATUS.md files edited. No key material touched (scp used inline quoted options with explicit single project-file sources only).

## VERDICT: CK-SHORT-2 PASS (full)
Every CK check measured PASS on the PC: snapshot integrity (archive SHA + 478/478 blob consistency + mtime reset), exact test counts in all 4 crates (850/0, 159/0, 47/0, 9/0), zero warnings on all 9 touched files. This closes the one outstanding item from S2-RA-SHORT-2 (PC test reproduction). The SHORT-2 slice (151 rows) is ready for BATCH-SHORT-2 dispatch by the coordinator.
