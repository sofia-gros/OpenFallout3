# S2-REATK-R3 STATUS
Updated: 2026-12-06 (in progress)
Pre-approval: project worktree git/build/test/file placement is owner pre-approved (2026-11-26 standing + 2026-12-06 11:48). No stopping on risk notices. VM only, no PC access.
## Target determination (verified by script)
READY-REATK.tsv confirmed_ready=yes = 72; minus canon files f3blk_00bc0000 (23, R1), f3blk_005a0000 (13, R2), f3blk_005e0000 (10, R2) = 26. Matches brief exactly.
- f3blk_00560000_o2.cpp: 10 (00568780,0056a3f0,0056ad60,0056ada0,0056b7c0,0056be60,00572e10,005730d0,0057e780,0057ffe0) bundle B126
- f3blk_00600000_o2.cpp: 8 (00602ef0,006078c0,00608080,0060baf0,006187b0,00619b30,0061e040,0061f160) B139
- f3blk_007a0000_o2.cpp: 5 (007aba60,007ac9b0,007acb30,007bb320,007bc2a0) B128
- f3blk_00500000_o2.cpp: 2 (005130d0,00515da0) B142
- f3iso_006d3130_o2.cpp: 1 (006d3130) B002
## Canon extraction
All 26 bodies extracted from f3_decomp (marker // @f3 0xVA to next marker) into step2-scratch-reatk-r3/canon/*.cpp; brace balance balanced for all (after fixing truncation at next @f3 marker for non-namespaced 0056be60). No lossy rows; no branch invention.
## Clone
vm-drafts/reatk-r3 via git clone --local from BASE, branch reatk-r3-rest, HEAD da77641, identity sofia-gros <sofiagros4@gmail.com> set. No push.
## Placement (pre-checked in BASE)
Crate crates/fo3_gamebryo_core exists in BASE and already houses many draft modules (*_dtors etc). Modules per canon file: reatk_r3_blk0056 / reatk_r3_blk0060 / reatk_r3_blk007a / reatk_r3_blk0050 / reatk_r3_iso006d, registered in its lib.rs. Tests: crates/fo3_gamebryo_core/tests/reatk_r3_tests.rs. Test expectations written from canon traces before implementation.
## Hold decision (body inspection)
- 0057e780: NAMED-HOLD. Body bundles allocation guard (172-byte alloc, guard dtor frees unless detached), construction, NiPointer assignment (refcount release of old), SetFlag x2, and vtable Attach call; plus a null-created dereference path. Too many unmodelled mechanisms bundled in one body to draft faithfully with a single seam; returned to named-hold.
- All other 25: drafted with named seams (closures/traits) for resolved-but-not-in-BASE callees (modernization/ported deps not present as Rust symbols in this clone).

## Progress
- Tests written first from canon traces (24 test fns in reatk_r3_tests.rs).
- Modules written: blk0050 (2 rows), iso006d (1), blk0056 (9), blk0060 (8), blk007a (5) = 25 rows drafted. 0057e780 named-hold (see above).
- Naming grep on own .rs: FUN_/DAT_/Cls_/GlobalObjectO2 and lowercase forms = 0 hits (grep rc=1).
- All own files <=400 lines (238/175/162/62/59, tests 335).
- Committed locally, cargo check/test running under flock.

## Result (final)
- Drafted: 25/26 rows. Commits (local only, branch reatk-r3-rest, no push): 7c51c84 (draft) + 6f5f0eb (test compile fixes x3, test file only).
- Named-hold returned: 1 row — 0057e780 (B126, f3blk_00560000): allocation guard + construction + NiPointer assignment + vtable Attach bundled, plus null-created dereference path; cannot draft faithfully with a single seam.
- Seam notes: all other rows' resolved deps are absent as Rust symbols in this BASE clone, so they are named seams (closures) per brief; 00568780's vtable slot 39 and 0061e040/0061f160's virtual calls are likewise explicit seams.
- Tests (measured from log lines, step2-scratch-reatk-r3/test3.log): check3 rc=0; cargo test -p fo3_gamebryo_core: lib "running 1013 tests" -> 1013 passed; 0 failed; integration reatk_r3_tests "running 24 tests" -> 24 passed; 0 failed; doc 0. Total 1037 passed, 0 failed.
- flock: run1 failed rc=101 because the private target dir was removed mid-run (my cleanup raced the still-running background cargo; logs check.log/test.log show the temp-dir errors). Run2 reached compile and exposed 3 test-file errors (fixed in bulk in 6f5f0eb). Run3 (final): flock wait 52s (reatk-r1-fin lane held the lock), check_rc=0, test_rc=0. Private CARGO_TARGET_DIR deleted after completion.
