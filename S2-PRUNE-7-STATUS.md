# S2-PRUNE-7 — disk-prune lane (w105, w106, w107 target dirs)

Started: 2026-12-06 07:21 JST
Status: COMPLETE — all three target dirs deleted, verified gone, worktrees intact.

Targets (PC): A:\Project\openfo3-s2-w105, A:\Project\openfo3-s2-w106, A:\Project\openfo3-s2-w107 — target/build-output dirs only.
Expected HEADs:
- w105: a20779c59021c701dbff83d681d04a1cafe4443d
- w106: b387656f07389d27115dd97eecb380b6b2a2562f
- w107: 86f2baa19601a5550f6251a74bbda7c3a8efbfb4

Safety: HEAD must match + tracked tree clean, else SKIP that worktree.
Never delete: sources, .git, worktrees themselves, openfo3-int6, OpenFallout3, w108+.

## Before
- A: free 74.10 GB / C: free 32.67 GB (both >= 30 GB floor)
- Target dirs enumerated:
  - w105: target-w105 — 996 files, 0.434 GB
  - w106: target-w106 — 997 files, 0.431 GB
  - w107: target-w107 — 996 files, 0.431 GB
  - Total to reclaim: ~1.296 GB
- Git checks: ALL PASS
  - w105 HEAD a20779c59021c701dbff83d681d04a1cafe4443d == expected; TRACKED-CLEAN (only untracked entry was target-w105/ itself)
  - w106 HEAD b387656f07389d27115dd97eecb380b6b2a2562f == expected; TRACKED-CLEAN (only untracked entry was target-w106/ itself)
  - w107 HEAD 86f2baa19601a5550f6251a74bbda7c3a8efbfb4 == expected; TRACKED-CLEAN (only untracked entry was target-w107/ itself)

## Progress
- [x] Enumerate target dirs + sizes
- [x] Git HEAD / clean checks
- [x] A: / C: free space before
- [x] Delete verified target dirs
- [x] A: / C: free space after + reclaimed total

## After / Result
- Deleted: A:\Project\openfo3-s2-w105\target-w105, A:\Project\openfo3-s2-w106\target-w106, A:\Project\openfo3-s2-w107\target-w107 (each verified existsAfter=False, no target* dirs remain)
- Skips: none — all three passed HEAD + tracked-clean checks.
- Worktrees preserved: all three worktree dirs + .git intact, HEADs unchanged, git status now FULLY-CLEAN in all three.
- Disk: A: 74.10 GB -> 75.36 GB free (+1.26 GB by drive measure; sum of measured dir sizes 1.296 GB). C: 32.67 GB -> 32.67 GB free (unchanged). Both >= 30 GB floor.
- No other paths touched. STEP2-STATUS.md / ledgers not edited.
