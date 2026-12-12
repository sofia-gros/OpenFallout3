# S2-F4-N2-FIX — STATUS
Lane: S2-F4-N2-FIX. Started 2026-12-06. Target: fix RA-N2 FAIL (4 rows) on commit dbe619f0bc98b62e9d32308920302e1b2c17d648, branch port/s2-w92, PC worktree A:\Project\openfo3-s2-w92.
- [x] RA record S2-RA-N2-STATUS.md read. Two divergences:
  1. fixed_string_release decrements value-4, binary decrements value-8 (NiShader G345:272, NiExtraDataController G345:96, NiMaterialLibrary G022:379).
  2. destroy_bs_win32_tasklet_data zeroes holder offset 0x10, binary zeroes holder offset 0 (G351:405).
- [ ] Worktree HEAD/clean verified = dbe619f
- [ ] Divergence 1: helper + all call sites checked/fixed; tests rebuilt (count at data-8)
- [ ] Divergence 2: impl + tests rebuilt (zero holder offset 0, offset 0x10 untouched)
- [ ] cargo test -p fo3_gamebryo_core (baseline 529/0) + cargo check --tests
- [ ] Committed locally on port/s2-w92, NO PUSH
- [x] Worktree HEAD/clean verified = dbe619f on port/s2-w92 (2026-12-06).
- [x] fixed_string_release call sites in ni_runtime_dtors.rs: exactly 3 (destroy_ni_shader, destroy_ni_extra_data_controller, destroy_ni_material_library) — all three are the RA-named rows; no other users. Helper fixed: value.sub(4) -> value.sub(8).
- [x] Tests rebuilt: fake string blocks place count at block base+0 (data = base+8), guard word at data-4 asserted unchanged; dec event address asserted = base+0. Old code would dec the guard at base+4 -> events/count/guard assertions all fail.
- [x] destroy_bs_win32_tasklet_data: zero store moved from holder_0x10.held_object_0x10 to holder_0x10.vtable (holder offset 0); held_object_0x10 no longer written. Tests pin holder offset 0 == 0, holder offset 0x10 unchanged, both task-present branches.
- [x] git diff reviewed: 1 file, +80/-32, only the two divergences + tests.
- [x] cargo test -p fo3_gamebryo_core (private CARGO_TARGET_DIR A:\tmp\cargo-f4n2fix-target): 529 passed / 0 failed — identical count to dbe619f baseline (no tests added/removed; 2 tasklet tests renamed). fam4_n2 subset: 28 passed / 0 failed, incl. all 5 rebuilt tests.
- [x] cargo check -p fo3_gamebryo_core --tests: exit 0 (only pre-existing warnings in unrelated modules).
- [x] Committed locally on port/s2-w92: 643eb4d03dace7bda3ede896e7aab6cbe8f9a169. NO PUSH. Worktree clean.
DONE.
