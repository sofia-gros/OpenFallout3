# S2-F4-N3C-FIN — STATUS (COMPLETE)
Lane: S2-F4-N3C-FIN (finisher for N3-C, 5 rows)
Worktree: A:\Project\openfo3-s2-w93, branch port/s2-w93, base 83c95e9ee2dae5d97f978eba6fa0032d4151d62b
Commit: b16892b11a7a82663e398776e1f408f6e8d2e88e (local only, NO PUSH)
Rows: C-1 NiPathInterpolator (G344:352, 008b7e30), C-2 NiPathController (G345:91, 008c3cb0), C-3 NiLookAtInterpolator (G061:341, 008c5d60), C-4 NiMeshPSysData (G072:411, 00ad0e90), C-5 NiSequence (G345:88, 008c1890)
## Stages
- [x] Previous status + SPEC §4 read; all 5 dumps re-verified element-by-element by this lane
- [x] w93 verify/prepare — existed as clean clone of w92 at 83c95e9; created branch port/s2-w93, re-pointed origin to https://github.com/sofia-gros/OpenFallout3.git, set identity sofia-gros <sofiagros4@gmail.com>; ni_runtime_dtors.rs confirmed to contain N2 rows/helpers
- [x] Implementation appended to crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+1965 lines, 1 file)
- [x] Scoped tests: cargo test -p fo3_gamebryo_core = 555 passed / 0 failed (baseline 529 + 26 new), exit 0, private CARGO_TARGET_DIR A:\tmp\cargo-s2-w93-target
- [x] Local commit b16892b on port/s2-w93 (no push); tree clean after commit
## Notes
- Element arrays modelled as *mut *mut u8 fields indexed by element, per the bhk_runtime_dtors HkpGenericConstraintData precedent (a first cut used 4-byte byte-stride indexing, which misaligned on the 64-bit test host; corrected before the green run).
- Dead re-decrefs (C-1/C-2) pinned observably: the free hook reinstalls fresh counted objects into the slots and the dead releases decrement/delete them.
- No execution-risk flags encountered this lane.
