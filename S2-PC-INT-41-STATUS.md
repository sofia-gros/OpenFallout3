# S2-PC-INT-41 STATUS — integrate verified branches into int6

Started: 2026-12-06 12:18 JST (lane start)
Authorization: Owner pre-authorized git/builds/tests on this project's worktrees (2026-11-26 standing rule); PC window confirmed open (gaming ended 2026-12-06 11:53 JST). All PC work windowless. LOCAL COMMITS ONLY, NO PUSHES. No ledger flips (frozen). No EXE-34 build.

## Target
- Integration tree: PC A:\Project\openfo3-int6, branch port/int-20261205, HEAD before = 61d20f1ddb983c29947de0c97a40e3cc354901a4 (verify; STOP if moved/dirty)

## Branch/commit list to integrate (determined from records BEFORE merging)
| # | Family | Flips | PC worktree | Branch | Tip commit | Chain / base (per records) | Verification record |
|---|---|---|---|---|---|---|---|
| 1 | OPADAPT | +78 | A:\Project\openfo3-s2-w117 | port/s2-w117 | 35600015cf1ad584947b0f362467ce58880598ce | parent d4c9e93 (impl) on base 6a0fa42 | RA-CK-OPADAPT-2 PASS (rename-only + VM 120/0); BATCH-OPADAPT-2 DONE 78 flips |
| 2 | SHORT-3 | +22 | A:\Project\openfo3-s2-w116 | port/s2-w116 | b0f7e6524e1f8794149ec206320d5ab26cc9dcc2 | base 6a0fa42 | CK-SHORT-3 measured PASS (core 847/0, physics 57/0), coordinator PASS-equivalent 2026-12-06 07:59; BATCH-SHORT-3 DONE 22 flips |
| 3 | TJ | +253 | A:\Project\openfo3-s2-w119 | port/s2-w119 | 72e8414c287467b0133d8ddc8a0abb5ee1416de9 | parent e1aef79 (impl) on base 6a0fa42 | CK-TJ PASS-equivalent (coordinator arbitration 2026-12-06 08:26); BATCH-TJ DONE 253 flips; impl+fix fo3_ui 285/0 |
| 4 | INI2 | +107 | A:\Project\openfo3-s2-w120 | port/s2-w120 | 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f | base 61d20f1 (current int6 HEAD) directly; single file setting_collection.rs +2819 | CK-INI2 PASS (byte-identity + hash match); BATCH-INI2 DONE 107 flips; impl fo3_ui 453/0 (+216 tests) |
| 5 | SHORT-1 | +242 | A:\Project\openfo3-s2-w114 | port/s2-w114 | ae13a8ebea981709383c5e076a32055d4961a642 | chain 02cb2eb + 089f6b8 + ae13a8e on base 6a0fa42 | CK-SHORT-1 PASS (core 1076/0 + physics 53/0); BATCH-SHORT-1 DONE 242 flips |
| 6 | SHORT-2 | +151 | A:\Project\openfo3-s2-w115 | port/s2-w115 | 96b2ccd (full hash TBD on PC) | chain 96b2ccd > 485e949 > 5359858 > 16c6a64 > 6a0fa42 (per brief) | PC-SMOKE-CK-SHORT2 PASS full (core 850/0, combat 159/0, physics 47/0, navigation 9/0; 478/478 blobs) |
| 7 | CMDVEC | +55 | A:\Project\openfo3-s2-w124 | port/s2-w124 | 57f2fc9 (full hash TBD on PC) | parent 61d20f1 directly | PC-SYNC-CK-CMDVEC FIN: fo3_ui 301/0, commit recorded |

Total flips represented: 78+22+253+107+242+151+55 = 908 rows.

## Precedent / expectations
- INT-40 final: int6 @ 61d20f1, full smoke 2,328 passed / 0 failed (core 1013, ui 237, esm 395, nif 268, combat 152, viewer 54, bsa 12, navigation 8, physics 43, render 73, save 23, script 42, vfs 8, testbed 0). Test-name delta vs INT-39 baseline: ADDED=184 / MISSING=0.
- INT-41 must run full smoke + test-name delta vs the INT-40 baseline names (MISSING must be 0).

## Plan
1. Verify int6 clean + HEAD 61d20f1; verify each worktree HEAD matches table; telemetry/disk baseline (C: gate >=31 GB, RAM stop 85%).
2. Merge one at a time; lib.rs conflicts resolved by keeping BOTH registrations. Scoped build check of touched crates after each merge (jobs=2).
3. Full workspace smoke + test-name delta. Defective single merge: back out that merge only, record, complete with rest.

## PC verification (2026-12-06, log verify-branches.log)
- int6: HEAD=61d20f1ddb983c29947de0c97a40e3cc354901a4, branch port/int-20261205, tracked tree CLEAN. Telemetry baseline: RAM used 33.7%, A: free 56.35 GB, C: free 31.89 GB (above 31 GB gate; target dirs all on A:).
- ALL 7 worktree HEADs match records exactly; refs fetched into int6 as refs/int41/*:
  - OPADAPT 35600015 (2 new commits, merge-base 6a0fa42)
  - SHORT3 b0f7e652 (1 new commit, merge-base 6a0fa42)
  - TJ 72e8414c (2 new commits, merge-base 6a0fa42)
  - INI2 8cd9ea5c (1 new commit, merge-base 61d20f1)
  - SHORT1 ae13a8eb (3 new commits, merge-base 6a0fa42)
  - SHORT2 96b2ccd716f242bfd6e65071a017e639ad0d6348 (4 new commits: 96b2ccd > 485e949 > 5359858 > 16c6a64 > 6a0fa42 — matches brief chain exactly)
  - CMDVEC 57f2fc952a475e105e9fb761492cbb8781cb1f3a (1 new commit, parent 61d20f1)
- NO exclusions: every family located with complete verification record.
- Overlap watch: SHORT3 and SHORT2 both extend fo3_gamebryo_core/src/short_accessors.rs and fo3_physics/src/havok_accessors.rs; TJ/CMDVEC both add a fo3_ui lib.rs registration. Conflicts there resolve by keeping BOTH sides' content.

## Pre-declared expectations (BEFORE merges; baseline = INT-40 final @61d20f1)
Per-branch test deltas from their own records (measured at their bases):
- OPADAPT: script 42 -> 120 (+78)
- SHORT3: core +4, physics +14
- TJ: ui +62 (223 -> 285 at its base)
- INI2: ui +216 (237 -> 453 at base 61d20f1)
- SHORT1: core +232 (843 -> 1075; CK/BATCH record core total 1076, i.e. possibly +233 — flagged, measured delta decides), physics +10
- SHORT2: core +7 (843 -> 850), combat +7 (152 -> 159), physics +4 (43 -> 47), navigation +1 (8 -> 9)
- CMDVEC: ui +64 (237 -> 301 at base 61d20f1)
Expected post-integration: core 1,256 (or 1,257), ui 579, script 120, physics 71, combat 159, navigation 9, esm 395, nif 268, viewer 54, bsa 12, render 73, save 23, vfs 8, testbed 0 — TOTAL 3,027 (or 3,028) passed / 0 failed.
Test-name check vs INT-40 post names (2,330, step2-scratch-int40-fin/int40fin-post-names.txt): MISSING must be 0; ADDED expected ~699.

## Merge log — ALL 7 MERGES DONE, HEAD afbe5b27010327178137e31bb8b3329f44219385
- [x] 1. OPADAPT 3560001 -> 4d6215a. Clean merge (script lib.rs +1, new opcode_adapters.rs). Scoped fo3_script 120/0 = 42+78 exact.
  - Note: first scoped invocation was malformed by argument passing (ran as a name filter, 0 tests executed, exit 0) — detected and re-run correctly as scoped-m1b (120/0). The invalid run is not counted as evidence.
- [x] 2. SHORT-3 b0f7e65 -> 227a7f0. Conflict: core lib.rs only (EOF add/add, INT-40 shape). Resolved = ours + blank + `pub mod short_accessors;` (verified: diff vs ours = only that addition; diff vs theirs = only the INT-40 modules). Scoped: core 1,017/0 = 1,013+4 exact; physics 57/0 = 43+14 exact.
- [x] 3. TJ 72e8414 -> d9f2ad0. Clean merge (ui lib.rs auto-merged +1, new thunk_forwarding.rs). Scoped ui 299/0 = 237+62 exact.
- [x] 4. INI2 8cd9ea5 -> 15dc5a5. Clean merge (setting_collection.rs +2,819 only). Scoped ui 515/0 = 299+216 exact.
- [x] 5. SHORT-1 ae13a8e -> 664bafb. Clean merge (core/physics lib.rs auto-merged, new short_rows_1.rs x2). Scoped: core 1,250/0 = 1,017+233 (delta is +233, matching CK/BATCH's 1,076 total at tip; the impl file's +232 counted lib only — expectation revised to core final 1,257 / total 3,028); physics 67/0 = 57+10 exact.
- [x] 6. SHORT-2 96b2ccd -> 0c6e7fb. Conflicts (3): core lib.rs, core short_accessors.rs (add/add), physics havok_accessors.rs. Resolutions (keep BOTH sides, verified by blob identity):
  - lib.rs: ours + `pub mod rtti_getters;` inserted immediately before the existing `pub mod short_accessors;` (theirs' relative order preserved; short_accessors registered exactly once). Staged diff vs pre-merge HEAD = only that one line.
  - short_accessors.rs: union of SHORT-3's file (4 structs + short3_tests) and SHORT-2's file (13 structs + mechshort2_tests + its `use crate::ni_runtime_dtors::NiShaderState;`); no overlapping type names; SHORT-2's `//!` header converted to `//` (inner doc is only legal at file head). Staged blob 189f472a == locally built resolved file's hash-object.
  - havok_accessors.rs: both sides are exact prefix extensions of the common base (verified: stage1 is a 291-line exact prefix of both stage2 and stage3) -> union = stage2 + stage3[291:]. Staged blob 7da599c3 == resolved file's hash-object.
  - One failed sub-step recorded: a first lib.rs edit attempt failed on a relative-path .NET call (session CWD) and staged ours-only; detected before commit and fixed with an absolute-path script (int41-libfix.ps1).
  - Scoped: core 1,257/0 = 1,250+7 exact; physics 71/0 = 67+4 exact; combat 159/0 = 152+7 exact; navigation 9/0 = 8+1 exact.
- [x] 7. CMDVEC 57f2fc9 -> afbe5b2. Clean merge (ui lib.rs auto-merged +1, new startup_registrations.rs). Scoped ui 579/0 = 515+64 exact.
- Telemetry throughout merges: RAM 34-35% used, A: 56.35 -> 52.41 GB free, C: 31.89-32.02 GB free (never below the 31 GB gate). No execution-risk stop occurred.

## Revised expectations for full smoke (after measured SHORT-1 delta +233)
core 1,257, ui 579, script 120, physics 71, combat 159, navigation 9, esm 395, nif 268, viewer 54, bsa 12, render 73, save 23, vfs 8, testbed 0 — TOTAL 3,028 passed / 0 failed.
Test-name delta vs INT-40 post baseline (A:\tmp\int40fin-post-names2.txt, 2,330 names, still present on PC): MISSING must be 0; ADDED expected 698 (3,028-2,330, if every new passed test is a distinct listed name).

## Progress
- [x] PC verification of int6 + worktrees
- [x] Merges (7/7, HEAD afbe5b2)
- [ ] Full smoke
- [ ] Final record
