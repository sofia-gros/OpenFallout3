# S2-F4-N2-FIN — STATUS
Lane: S2-F4-N2-FIN (finisher, 13 rows slice N2). Started 2026-12-06.
- [x] Prior lane status + SPEC read; binary notes govern over SPEC where they conflict
- [x] Worktree w92 spot-verify: HEAD 31e065d, branch port/s2-w92, clean, origin correct
- [x] All 13 disasm bodies re-read and confirmed against prior lane notes
- [x] Implementation: 11 Ni/BS destroys in crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+2091 lines), 2 hkp data destroys in crates/fo3_nif/src/bhk_runtime_dtors.rs (+522 lines)
- [x] Scoped tests (PC, private CARGO_TARGET_DIR A:\tmp\cargo-s2-w92): fo3_gamebryo_core 529 passed / 0 failed (baseline 501, +28); fo3_nif 180 / 0 (baseline 172, +8); total +36, no warnings in the touched files
- [x] Local commit dbe619f0bc98b62e9d32308920302e1b2c17d648 on port/s2-w92, tree clean, NO PUSH
Notes: SPEC estimate was ~+43 tests; landed +36 (28 Ni/BS + 8 hkp) — every conditional store/call is pinned by a test in a non-no-op state (see finisher report). NiMultiTargetTransformController count!=0 path runs base via an early return after the targets free, trace-equivalent to the binary's tail jump. hkpGenericConstraintData elements carry no null test in the binary (dereference is unconditional), so no null-element test is possible in principle.
