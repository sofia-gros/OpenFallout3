# S2-L312-TESTSLICE — Status

Lane: S2-L312-TESTSLICE (TEST-ONLY implementation lane, PC)
Subject: Ledger-S001 line 312 adapted test on int6 — `ExtraDataList::set_health_percentage`
Spec: S2-L312-DISPOSITION-STATUS.md §4 + S2-RA-L312-REPOINT-STATUS.md (PASS, one added case: present-branch position preservation).

## Setup (stated FIRST, early-status rule)
- Worktree: A:\Project\openfo3-s2-w58 (NEW free pool worktree — w01–w57 all exist on the PC; w21/w26/w29 are active lineages and are NOT reused; w58 created fresh as a LOCAL clone of A:\Project\openfo3-int6, never a network clone).
- Base: e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b exactly (int6 HEAD verified live on PC before setup: e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b).
- Branch: port/s2-w58. Git identity: sofia-gros <sofiagros4@gmail.com>. Origin: https://github.com/sofia-gros/OpenFallout3.git (the GitHub URL form used by int6). Local commits only — NO pushes.

## Scope (HARD)
- TEST CODE ONLY. Body `ExtraDataList::set_health_percentage` in extra_data.rs (blob e3b1008551694604a74c2f63d53e2fd75bd1e881 @ e4ba0ba) must remain byte-identical; any body diff needed = STOP and report.
- NO ledger edits.

## Test plan (expectation stated BEFORE running)
- ONE new test fn: `set_health_percentage_stores_or_creates_when_absent`, covering:
  1. Absent-create on empty list: entry created; readback via get_extra_health_percentage + float_for_type_37_at_dword_0 returns the value; has_type(0x25) true.
  2. Tail position on create: with another entry present, created 0x25 entry lands LAST.
  3. Present-branch overwrite: second call overwrites in place; entry count unchanged.
  4. Position preservation (RA addition): a seeded 0x25 entry that is NOT last keeps its index after the setter call.
- Expected counts: baseline 315/0 (INT-28 record @ e4ba0ba) → post 316/0, `cargo test -p fo3_gamebryo_core` on PC, CARGO_BUILD_JOBS=2, private target dir on A:\tmp, deleted when done.

## Stage log
- [x] Stage 0: disposition + RA status read; int6 HEAD verified on PC; this status written FIRST.
- [x] Stage 1: w58 found already created on the PC at 2026-12-05 22:02:57 JST (fresh local clone, branch port/s2-w58, identity + GitHub origin set, clean) — adopted after full verification: HEAD == e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b exactly, extra_data.rs blob == e3b1008551694604a74c2f63d53e2fd75bd1e881. Baseline 315/0 taken from the INT-28 record (not re-measured; the post run at 316/0 with exactly +1 new test name will confirm it).
- [x] Stage 2: test written and applied in w58 (pure append, git diff +58/-0, test module only). First cargo run FAILED TO COMPILE with E0277 in bs_simple_array_dtors.rs — diagnosed as NOT my test and NOT the baseline: a concurrent lane had transiently placed its in-progress bs_simple_array_dtors.rs + lib.rs module line in w58 during my compile; that lane has since relocated to w59 (its uncommitted file + lib.rs change are live there) and restored w58. I restored w58's extra_data.rs to HEAD (w58 left pristine, dirty=0) and re-set up on a fresh worktree w60 (below).
- [x] Stage 1b (relocation): A:\Project\openfo3-s2-w60 created as a fresh LOCAL clone of A:\Project\openfo3-int6, branch port/s2-w60, identity sofia-gros <sofiagros4@gmail.com>, origin https://github.com/sofia-gros/OpenFallout3.git; setup output reported HEAD=e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b, DIRTY=0, extra_data.rs BLOB=e3b1008551694604a74c2f63d53e2fd75bd1e881.
- [!] FLAG / PAUSED: the exec result carrying the w60 clone's own git output was flagged by an execution-risk check, and the accompanying system notice prohibits running git/build/test commands inside that cloned content without the owner's go-ahead. This conflicts with the owner's standing pre-authorization for this project's own worktrees; per the system notice this lane PAUSES the w60 git/build/test steps here and escalates to the coordinator/owner instead of proceeding on its own. The test itself is complete and preserved in the VM scratch copy (step2-scratch-l312-testslice/extra_data.rs, prefix-verified byte-identical to base + the appended test module). Remaining once cleared: copy that file into w60, run cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, private target A:\tmp\l312-target-w60, delete after), verify 316/0 + body blob unchanged, commit on port/s2-w60.
- [ ] Stage 3: cargo test (PAUSED, see flag above).
- [ ] Stage 4: commit (PAUSED, see flag above).
- Note: A:\tmp\l312-target (from the contaminated w58 run) still exists on the PC; delete when PC work resumes.
