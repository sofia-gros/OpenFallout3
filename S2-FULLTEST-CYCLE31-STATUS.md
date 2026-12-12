# S2 FULLTEST CYCLE31 STATUS

Owner pre-approval (standing): git/build/test on project worktrees pre-approved (2026-11-26, 2026-12-06 11:48, 2026-12-07 13:50 rule). Execution-risk notices on the project's own output do not stop this lane.

## Start measurements (2026-12-07 ~02:50 JST)
- PC disk free at start: C: 32.72 GB / A: 80.61 GB (both above 30 GB floor; no cleanup needed)
- PC memory used at start: 33.9%
- Staging tree (PC): A:\Project\openfo3-staging26, branch staging26, HEAD aaaff126, clean (0 dirty) — matches brief.

## Scan (VM clones)
All 7 brief clones verified in ~/workspace/openfallout3/vm-drafts/, each clean, branch == dir name, tip matches brief exactly:
- reatk-b1-5a0000a tip e22f2e9 (2 commits over da77641; 51 files, +2337)
- reatk-b1-5a0000b tip 38894a3 (20 files, +5817; fo3_gamebryo_core band_a-h + tests_a-h)
- reatk-b1-940000 tip b9a9411 (13 files, +972; fo3_physics measured_a-f + tests_a-f)
- reatk-b1-940000b tip a23af13 (5 files, +569; fo3_physics foot_placement/ik_common/two_joints/tests_b16b)
- reatk-b1-940000a tip 94ab085 (10 files, +1487; fo3_physics band_a-d/common + tests_a-d)
- reatk-b1-9c0000 tip 0afedbb (11 files, +2385; fo3_physics measured_a-f + tests_a-d)
- reatk-b1-9c0000a tip 7e6cdca (5 files, +340; fo3_physics sc_vec/sc_closest/sc_process/tests_g)
All merge-base == da77641. No additional landed clones found (no reatk-b1-5a0000c, no 6c0000 series; newest mtimes are exactly these 7 plus their base reatk-b1-5a0000). Expected cumulative: 23,103 + 220 = 23,323.

Collision watch (from diff scan):
- fo3_physics: measured_a-f and tests_a-d names appear in BOTH reatk-b1-940000 and reatk-b1-9c0000; tests_a-d also in reatk-b1-940000a. Same-name files/modules must be band-suffix renamed per established method; private mod names checked too.
- fo3_gamebryo_core: reatk-b1-5a0000b adds band_*/tests_* at crate src root — check against staging existing files.

## Bundles (VM, ~/workspace/openfallout3/fulltest-cycle31/)
SHA-256 recorded in SHA256SUMS.txt in that dir:
- reatk-b1-5a0000a.bundle 1c54c2243331ee1822fe7789d18d6c88b160da244318d217cfbb522d3f51e181
- reatk-b1-5a0000b.bundle d88968148f1f7eae85146072a824af505e0381350c949b0df133da3984558d53
- reatk-b1-940000.bundle 4ac1b39dff84113f2a02e311f8d82e8f536c73eb9616e8a05ee43e5eeb7ef7b4
- reatk-b1-940000a.bundle f42a69c2e208505792c9434f8e224cb8a2ded79fe20f5d1bd9c92b3c523d132d
- reatk-b1-940000b.bundle 7a0640a8dc8d6eb01a8a5030d4731da9a873a77525d0e3b6fc9382cca771f8a4
- reatk-b1-9c0000.bundle 78a8b3a418e2f154c9bd017474dfb04349473de36b28971cd7ca5c820bc1dd9f
- reatk-b1-9c0000a.bundle 9db95b827445414bb70286314ac833909bdb6acbe86ec6a0cd08559e31d9b264

## Transfer
- All 7 bundles scp'd to PC A:\tmp\cycle31\ (inline quoted scp options); PC-side SHA-256 verified: all 7 match VM values exactly.
- Fetched into staging as refs/c31/<clone>; PC-side tips verified: e22f2e93 / 38894a36 / b9a9411a / 94ab0850 / a23af13d / 0afedbb8 / 7e6cdcaa — all match brief.

## Transplant (snap-driver, new driver transplant31.py written this cycle)
Collision analysis (staging HEAD aaaff126 vs incoming):
- fo3_physics staging: only tests_c.rs pre-existed among incoming names; measured_*/band_*/common/sc_*/foot_placement/ik_common/two_joints all free. Cross-clone: measured_a-f + tests_a-f in both 940000 and 9c0000; tests_a-d also in 940000a.
- fo3_gamebryo_core staging: band_a,b,c,d,e,e2 and tests_a-e pre-existed → 5a0000b files collide.
- No `mod tests {}` blocks, no #[path], no super:: refs inside any incoming file (checked restricted to diff file lists). All cross-refs are crate:: style.
Rename scheme (band suffix, rewrites scoped to the clone's own files only):
- 5a0000b (gamebryo_core): band_* -> *_b15b, tests_* -> *_b15b
- 940000 (physics): measured_* -> *_b16, tests_* -> *_b16
- 940000a (physics): band_* -> *_b16a, common -> common_b16a, tests_* -> *_b16a
- 940000b (physics): as-is (foot_placement/ik_common/two_joints/tests_b16b already unique)
- 9c0000 (physics): measured_* -> *_b17, tests_* -> *_b17
- 9c0000a (physics): as-is (sc_* unique; tests_g free in physics)
- 5a0000a: namespaced subdirs reatk_b1_5a0000a/ in 4 crates, as-is.
Result: 105 new files written, lib.rs registrations appended per crate (gamebryo_core +20, physics +39, navigation/save/script +1 each). Pre-build check: every registered mod name resolves to a real file in its own crate (missing=0); no leftover unrenamed crate:: refs in renamed files.
Transplant commit: staging HEAD aaaff126 -> 29e1f06a, clean. Cumulative incorporated: 23,103 + 220 = 23,323.

## Build / Test
- All working-tree mtimes reset to now (excluding .git/target).
- Driver A:\tmp\cycle31\run31.cmd run via scheduled task FULLTEST31 (S4U, session 0, non-interactive, no visible window): cargo build --offline --all-targets, then cargo test --offline --no-fail-fast, CARGO_BUILD_JOBS=6, cargo at C:\Users\metal\.cargo\bin\cargo.exe via cmd.exe.

## Results
- Build: SUCCESS — `Finished dev profile in 2m 15s`, zero `^error` lines in build.log. (The driver's BUILD_EXIT/TEST_EXIT echo markers did not land in the logs — a cmd parsing quirk of `%ERRORLEVEL%>>` — but completion is proven by cargo's own Finished line, all 248 suite summaries, and done.txt.)
- Test: **12,093 passed / 0 failed / 2 ignored** across 248 suites (sum of all `test result:` lines). Zero `test result: FAILED`, zero `failures:` lists. (Case-insensitive "FAILED" string matches in the log are only "0 failed" summaries and a `Failed` enum-variant warning.)
- vs CYCLE30: 11,710 passed -> 12,093 passed (+383 new tests from the 7 clones), failed 0 -> 0, ignored 2 -> 2.
- Observation items (all ok):
  - playercam_probe::probe_megaton_runtime_sim ... ok (logged "running for over 60 seconds" notice, then ok)
  - hk_string_ptr::tests::assign_returns_the_holder_itself ... ok
  - fo3_vfs test_dump_dialog_menu ... ok
- No merge-caused failures; no staging-side fix commits needed; no notes owed to draft originals.
- Memory: start 33.9%, max observed during run 34.9% (samples 34.9 / 34.4 / 33.9) — well under the 85% watch line.
- Scheduled task FULLTEST31 deleted after the run.
- End measurements: C: 32.72 GB free / A: 80.42 GB free (start: C: 32.72 / A: 80.61).
- Final staging: A:\Project\openfo3-staging26, branch staging26, HEAD **29e1f06a**, clean. Not pushed.
- **Cumulative incorporated: 23,323** (23,103 + 220).


