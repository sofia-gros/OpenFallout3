# S2 FULLTEST CYCLE29 RET5 STATUS

Owner pre-approval: standing (2026-11-26, 2026-12-06). Project's own build/test/git output risk notices do not stop this lane.

## Start measurements (2026-12-07 ~01:53 JST)
- PC C: free 32.72 GB (>30 GB floor, no cleanup needed)
- PC A: free 82.49 GB
- PC memory used: 33.6%
- Staging: A:\Project\openfo3-staging26 HEAD 774eac864677368f50fdb167bec9cbb5f887284f, clean

## Transfer
- VM-side SHA-256 of all 6 bundles verified == brief values (a 2623d666..., b 7fd80049..., b2 bb2023db..., c 88a7f1cd..., c2 4ce73cf4..., d 7244d973...)
- scp to A:\tmp\cycle29\ : EXIT=0
- PC-side SHA-256 verified: all 6 match brief values exactly.

## Fetch
- git fetch of all 6 bundles into staging refs/c29/{a,b,b2,c,c2,d}; tips match brief: a=94201e3, b=fe6d0bc, b2=145e3f4, c=29ead98, c2=e38782c, d=21ebec4.

## Transplant (snap-driver, new driver written for this cycle)
- New files checked out from clone refs (28 src/test files).
- world.rs: concatenated merge (c content + d content appended byte-exact via cmd git show >>).
- band.rs: b version kept at tests/band.rs; b2 version renamed to tests/band_reatk_b1_500000b2.rs. NOTE: first pass of the driver overwrote b's band.rs with b2's before the move; caught in the staged list, fixed by re-checking out b's band.rs and amending the commit. Final commit contains both files (verified in show --stat).
- lib.rs: 29 pub mod lines appended (union of all 6 clones, 'world' once), UTF-8 no BOM.
- Commit: e2d88f41b8a83b663e434afa2dd812edb8daf405 "FULLTEST CYCLE29: transplant reatk-b1-500000a/b/b2/c/c2/d (+175 lines, cumulative 22831)", 33 files, +6903 insertions. Worktree clean.
- All file mtimes reset to now (excluding .git/target).
- Cumulative incorporated: 22,831 (as briefed).

## Build + Test
- Running via schtasks C29Build (session 0, no /IT): cargo build --offline --all-targets, then cargo test --offline --no-fail-fast, CARGO_BUILD_JOBS=6, logs at A:\tmp\cycle29\{build,test}.log. Memory sampler task C29Mem running.

### Run 1 result
- BUILD_EXIT=101, TEST_EXIT=101, memory max 42.5%. Zero test binaries ran.
- Single error: E0428 in merged crates/fo3_script/src/world.rs — `mod tests` defined twice (line 113 from c half, line 317 from d half). The brief's collision analysis covered public items only; both halves also carry a private `mod tests`, which collide under plain concatenation. This is a merge artifact (each draft compiles standalone), analogous to the prescribed band.rs rename.
- Merge-artifact fix applied on staging (rename only, no computation change): d-half `mod tests` -> `mod tests_d`, commit 49d5024dd5aa991d4f1b7dba2d90f6b266446a4f. Recorded here transparently; the underlying draft-side note is that c/d world.rs both define `mod tests`, so any future re-merge needs the same rename.
- Run 2 (build+test) started after the rename.

### Run 2 result (final)
- Build: SUCCESS — `cargo build --offline --all-targets` finished ("Finished dev profile", fo3_script compiled with the renamed tests_d module).
- Test: `cargo test --offline --no-fail-fast` ran to completion. Totals across all suites: **11,362 passed / 0 failed / 2 ignored**. Failure list: none.
- Note: the BUILD_EXIT/TEST_EXIT echo lines are absent from the run-2 logs (present in run 1); completion is evidenced directly by the build "Finished" line and the complete per-suite test results in A:\tmp\cycle29\test.log.
- Observation items (all ok):
  - playercam_probe::probe_megaton_runtime_sim ... ok (long-running, >60 s notice, passed)
  - hk_string_ptr::tests::assign_returns_the_holder_itself ... ok
  - fo3_vfs test_dump_dialog_menu ... ok
- Memory max during run 2: 49.8% (run 1: 42.5%). Well under the 85% watch line.
- schtasks C29Build / C29Mem / C29Transplant all deleted after use.

## End measurements
- PC C: free 32.72 GB (start 32.72 GB)
- PC A: free 82.33 GB (start 82.49 GB)
- Staging HEAD: 49d5024dd5aa991d4f1b7dba2d90f6b266446a4f (transplant e2d88f4 + merge-fix 49d5024), worktree clean, branch staging26. No push.
- Cumulative incorporated: 22,831.

## Draft-side fix note (not fixed here, per brief)
- reatk-b1-500000c and reatk-b1-500000d both define a private `mod tests` in their world.rs drafts. Any combined world.rs needs one renamed (done on staging as tests_d for this cycle). If the drafts are ever merged at the source, rename one draft's test module there.

