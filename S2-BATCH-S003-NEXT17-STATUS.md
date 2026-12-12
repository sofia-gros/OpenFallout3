# S2-BATCH-S003-NEXT17 lane status — COMPLETE, BATCH PASS, 27 rows flipped

- Lane: S2-BATCH-S003-NEXT17 — PC batch build/test + ledger flip for the 27 RA-PASS rows of S003 NEXT17 (0044e680 EXCLUDED, not flipped).
- Worktree: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, crate fo3_esm. No tool result was flagged. No source code edited by this lane. No pushes.

## Telemetry (before build)
- RAM used 27.1%; GPU temp 37 C (nvidia-smi); A: free 112.4 GB; C: free 32.4 GB (both >= 30 GB floor). No anomaly.

## Gate grep (UNPROVEN-MARKER GATE)
- grep -i 'unproven|modelled|disclosed' on S2-RA-S003-NEXT17-STATUS.md: ZERO matches. The record's only blocking item is 0044e680, excluded from this flip list by name.

## HEAD / fold-forward history (hardening record)
1. Dispatch check: HEAD = be6681fb14b2dd6137c6ec65766812223b612fa1 (audited commit exactly), clean tree. Pre-run re-verification immediately before the run: same.
2. RUN 1 at be6681f (CARGO_TARGET_DIR=A:\tmp\s2t-w01, CARGO_BUILD_JOBS=3): cargo check PASS (only the 2 known pre-existing warnings in untouched files + 1 manifest unused-dependency warning); cargo test PASS — lib 158/0, integration 37/0 (environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2), doc-tests 0. Exact baseline match.
3. Post-run HEAD check found HEAD had moved to 3d9753bd433bd525d830b89be1387a9ed5874f91 (NEXT18 additive slice, commit time 2026-12-05 08:29 +0900, during run 1's test-execution tail). Diff be6681f..3d9753b touches ONLY new file crates/fo3_esm/src/actor_base_accessors.rs (+574) and lib.rs (+1 module registration) — actor_flags.rs NOT in the diff, i.e. byte-identical to be6681f. Run 1's lib binary showed exactly 158 tests (NEXT18's 14 lib tests absent), proving run 1 compiled from the be6681f tree.
4. RE-RUN at descendant 3d9753b (pre-run and mid-run HEAD + clean tree re-verified): cargo check PASS; cargo test PASS — lib 172/0 (158 + 14 NEXT18 tests; more tests on a descendant is expected/fine), integration 37/0, doc-tests 0. Post-run HEAD still 3d9753b.
5. Post-run tree note: after the re-run, `git status` showed an UNCOMMITTED working-tree edit to actor_flags.rs (the NEXT17-FIX lane's 0044e680 fix, +44/-11). Inspected in full via git diff: it differs ONLY inside DualSoundComponent::resolve (the 0044e680 function — owner source fetch moved to entry, gated on owner presence, exactly the RA-prescribed fix) and its tests (one comment + one new test dual_sound_resolve_zero_first_with_owner_uses_owner_source). This is the brief's permitted NEXT17-FIX case. The 27 rows' code is identical across all three states (be6681f / 3d9753b / working tree), and the re-run's lib count 172 (not 173) shows its binary was compiled from the committed 3d9753b actor_flags.rs. Flip evidence therefore rests on run 1 (be6681f, audited commit) corroborated by the re-run (3d9753b).

## Flip (ledger-S003 only)
- Pre-flip 合格 = 412 (own read; matches coordinator-measured baseline). Post-flip 合格 = 439 exactly (412 + 27). Delta verified against BOTH baselines.
- Post-flip verdict counts: 合格 439 / 関数がない未実装 219 / 現代化層 28; 686 data rows, all 8 TSV fields preserved per row; only the verdict field of the 27 rows changed.
- 0044e680 remains 関数がない未実装 (unflipped, as required).
- Flip list (27): 0044eac0, 0044f1c0, 0044f2a0, 0044f380, 0044f3e0, 0044f490, 0044f540, 0044f550, 0044f560, 0044f570, 0044f580, 0044f590, 0044f5a0, 0044f5d0, 0044f5e0, 0044f600, 0044f6a0, 0044f6f0, 0044f730, 0044fc00, 00450a00, 00450a10, 00450a20, 00450a30, 00450a50, 00450a60, 00450a70.
- Per Improvement #13: only this flip list + ledger-S003 pre/post counts are recorded here; no cumulative total written.
