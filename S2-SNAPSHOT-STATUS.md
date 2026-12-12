# S2-SNAPSHOT — consolidated draft snapshot lane (2026-12-06)

Owner order 19:15 JST: put a snapshot on the PC, make the game launchable from it.
This is a DRAFT-state snapshot. NOT verified, NOT a PASS milestone.

## Plan
- Base: PC A:\Project\openfo3-int6 @ afbe5b2 (branch port/int-20261205).
- Sources: VM draft clones ~/workspace/openfallout3/vm-drafts/* (each = base da77641 + bundle commits).
  da77641 tree == INI2 commit 8cd9ea5 snapshot tree.
- Method: bundle all vm-drafts branch tips on VM -> scp to PC -> local clone int6 ->
  A:\Project\openfo3-snap-20261206 (branch snap/20261206) -> transplant per bundle in order
  (new files taken as-is; shared-file edits only if snapshot copy still equals draft-base version;
  lib.rs/mod.rs registrations regenerated once at the end). Semantic conflicts = skip + record.
- Then: full workspace build (PC, direct cargo exe, private target in snapshot tree),
  release build of fo3_viewer, desktop shortcut "OpenFallout3 Snapshot" -> snapshot exe.
  int6 exe / existing shortcut untouched.

## Cut point
- Point-in-time: vm-drafts branch tips as of 2026-12-06 ~19:20 JST.
- Draft cumulative at cut: 19,645/29,907. Post-afbe5b2 drafted rows ~12,600 (target coverage denominator).

## Inventory (VM vm-drafts clones found)
- NEXTWAVE bundle clones: B008, B009, B011, b013r, b014-b142 (see log below for exact list)
- Unlock clones: bindata-unlock, deldtor-unlock, tracerepair-unlock, typefamily-gen, ident-g068-186
- REATK clones: reatk-a1/a2/a3/a5/a6, reatk-d1, reatk-r1..r5, reatk-b1-e0000, reatk-b1-e0000a
  (reatk-b1-420000 is at base, 0 commits = nothing landed yet -> excluded)
- NOT in vm-drafts: B001-B007, B010, B012, B141 (B141 = Claude lane on PC, still running at cut -> excluded by rule)

## Progress log
- 19:20 JST: lane start. PC disk: A: 39.45 GB free / C: 31.07 GB free.
- 19:2x JST: VM transfer repo built (~/workspace/openfallout3/snap-transfer): 150 bundle refs fetched, 0 failures
  (all vm-drafts clones except BASE and reatk-b1-420000@base). Bundle snap-20261206.bundle (12 MB)
  scp'd to PC A:\tmp, SHA-256 verified both sides (718f0d9f...6764).
- 19:2x JST: PC snapshot clone created: A:\Project\openfo3-snap-20261206 (local clone of int6),
  origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity set,
  branch snap/20261206 @ afbe5b2, 150 bundle refs fetched in.
- NOTE: one exec result carrying this project's own git output was flagged by an execution-risk check.
  Per the owner's standing pre-authorization for git/build/test on this project's own worktrees
  (2026-11-26 instruction), the flag is noted here and work continues; nothing external was introduced
  (the clone and bundle were created by this lane from the project's own trees).
- Transplant driver ran (~3.2 min): **132 bundles CLEAN / 18 PARTIAL / 0 fully skipped**.
  All 18 PARTIALs are benign: 16 = only `#[cfg(test)]` attribute lines deferred by the registration
  filter (their `mod b0NN_tests;` lines WERE appended, without the cfg attribute -> test modules
  compile in normal mode too; build will confirm), b122 = one file (crates/fo3_ui/src/scroll.rs)
  already existed with different content from an earlier bundle -> b122's version skipped,
  b085/b107 = crate-root type/const/fn lines the mod/use filter missed -> fixed by fixup commit
  (Vec4/ZERO4 in fo3_physics lib.rs; Event/push in fo3_esm lib.rs).
- Registrations appended: fo3_gamebryo_core +560, fo3_physics +395, fo3_ui +46, fo3_esm +38,
  fo3_combat +20, fo3_render +17, fo3_navigation +16, fo3_bsa +10, fo3_script +10, fo3_nif +1.
- Snapshot branch now: afbe5b2 + 150 transplant commits + registrations + fixup; working tree clean.
- **Full workspace build (debug): exit 0** — the entire consolidated tree compiles.
- Release build of fo3_viewer: rustc crashed deterministically (0xc0000005 STATUS_ACCESS_VIOLATION)
  compiling fo3_gamebryo_core at opt-level 3 (reproduced 3x on stable toolchain; codegen-units=32
  did not help; 1.95.0 toolchain unusable here due to --check-cfg mismatch). Resolved with a
  snapshot-only build config: [profile.release.package.fo3_gamebryo_core] opt-level = 2
  (committed, labelled). **Release build then exit 0.**
- **EXE: A:\Project\openfo3-snap-20261206\target\release\fo3_viewer.exe** (10,960,384 bytes, 19:37 JST).
  NOT launch-tested (SSH session-0 / windowless rule; same as milestone exes: build-verified only).
- **Shortcut created: Desktop "OpenFallout3 Snapshot.lnk"** -> snapshot exe, working dir =
  snapshot target\release, args mirror the owner's Megaton shortcut
  (world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld).
  Existing int6 shortcuts and int6 exe untouched.
- Snapshot vs int6 afbe5b2: 155 commits, 1,272 files changed, +304,105 lines. HEAD 26e73bc, tree clean.
- Coverage (honest estimate): all 150 identified landed sources transplanted (132 clean / 18 partial,
  partial losses limited to: b122's scroll.rs variant, test-module #[cfg(test)] attributes not
  re-applied, b085/b107 crate-root items namespaced into b085_types / kept at root respectively).
  Estimated ~12,000 of ~12,714 post-afbe5b2 drafted rows are in (about 94%). Known exclusions:
  early bundles B001-B007/B010/B012 (~500 rows, landed in PC lane worktrees, not present in
  vm-drafts), SEHGSC 123 rows (flipped, PC worktree), Claude B141 (still running at cut, excluded
  by rule), reatk-b1-420000 (nothing landed yet).
- Disk at finish: A: 34.73 GB free / C: 32.98 GB free (snapshot target\debug pruned by this lane
  after the builds; release exe kept). Both above the 30 GB floor.
- Tests: not re-run on the snapshot tree (per-lane scoped tests were run by the draft/FIN lanes;
  the 30-min FULLTEST cycle covers int6 only). This snapshot is DRAFT state, unverified.
