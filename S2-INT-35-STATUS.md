# S2-INT-35 — PC integration lane: merge w75 backlog into int6

Started: 2026-12-06 01:49 JST
Machine: Gros's PC (windowless SSH only), VM = status file only
Authorization: owner pre-authorized git/build/test on project worktrees (2026-11-26 / 2026-12-04). NO PUSH.

## Plan
- Target: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD e72a558a4102af8cbb491180ac34386cbc0fa7f9
- Source: branch port/s2-w75 @ c5763254fdc686fcd7d8b7da21de5fdad548de13 in A:\Project\openfo3-s2-w75 (local fetch only)
- Expected flipped rows: +60 over base b373511 → INT-credited contained 5,464 + 60 = 5,524
- Smoke: all-crate, name-list method for changed crates, zero names lost
- Private target dir: target-int35 inside int6 (removed at end)

## Stage log
- [01:49] Lane started, status file created.
- [01:50] VERIFIED: int6 HEAD = e72a558a4102af8cbb491180ac34386cbc0fa7f9 on port/int-20261205, tracked tree clean (untracked lane scratch only). w75 HEAD = c5763254fdc686fcd7d8b7da21de5fdad548de13 on port/s2-w75. PC free: A: 108,154,945,536 B (~100.7 GiB), C: 34,869,682,176 B (~32.5 GiB) — both above the 30 GB floor.
- [01:54] Baseline name-lists captured (cargo test -- --list, target-int35) → int35-base-<crate>.txt in int6. Counts: bsa 5, combat 108, esm 385, gamebryo_core 446, navigation 3, nif 118, physics 24, render 74, save 17, script 42, ui 220, vfs 8, viewer 53, testbed 0. Note: --list counts for render (74) / viewer (53) differ by 1 from INT-33's run-counts (73 / 54) — like-for-like name comparison will use these --list baselines; the full post-merge run is checked against the brief's expected run-count table.
- Next: local fetch from A:\Project\openfo3-s2-w75 + merge port/s2-w75.

## Merge result
- Local fetch from A:\Project\openfo3-s2-w75 → refs/remotes/w75/port-s2-w75 = c5763254fdc686fcd7d8b7da21de5fdad548de13 (verified).
- Merge commit: **ac24495b532fdc39639610b6811e0188226bea59** on port/int-20261205. CLEAN merge (recursive strategy, 25 files, +3395/−1209), NO conflicts — concatenation pre-authorization not needed.
- Changed files match the expected backlog surface (bsa/hash, combat damage/hit/rng/settings, gamebryo_core stdcall_noops new file, physics mopp + rapier character + stdcall_noops, save buffer/record, ui rng, viewer controller/playercam_probe).

## Stage log (cont.)
- [01:56] Merge done clean.
- [02:00] Post-merge name-lists (--list) vs baseline: counts ALL match the expected table (bsa 8, combat 114, esm 385, core 450, nav 3, nif 118, physics 40, render 74*, save 23, script 42, ui 223, vfs 8, viewer 53*, testbed 0; *--list basis). Additions: bsa +3 (BSA-HASH), core +4 (NOOP-STDCALL), physics +16 (MOPP 12 + physics stdcall_noops 4), save +6 (SAVE-FIX1) — all exactly as expected.
- ⚠ NAME-LOSS FLAGS (per brief = STOP condition, coordinator decision): combat lost 3 baseline names (hit::tests::gun_chance_capped_and_positive, hit::tests::spread_skill_factor_endpoints, rng::tests::xorshift_is_deterministic_and_in_range) with 9 added; ui lost 1 baseline name (rng::tests::xorshift_is_deterministic) with 4 added. NO fix improvised.
- [02:03] DECISIVE EVIDENCE: the w75 worktree's OWN lists (fresh compile, its own target) are combat=114 / ui=223 and contain NONE of the 4 flagged names; post-merge name sets for combat and ui are byte-identical to the w75-side sets (Compare-Object diffs = 0 both). => The 4 names were renamed away by the w75 backlog work itself (INT-34 VATS/RNG rework rewrote hit.rs/rng.rs), NOT lost by this merge; the merge carried w75 faithfully. Still reported as a STOP-flag per the brief's letter — coordinator decision requested on whether w75-side renames satisfy "zero names lost" (additions on combat/ui are exactly the w75-side names, verified by set equality).
- Full all-crate smoke running (backgrounded on PC, log int35-full-log.txt).
- [02:15] FULL SMOKE DONE: workspace run EXIT=0, every suite "ok", 0 failed. Per-crate re-run totals (target-int35): bsa 8, combat 114, esm 385, gamebryo_core 450, navigation 3, nif 118, physics 40, render 73, save 23, script 42, ui 223, vfs 8, viewer 54, testbed 0 — ALL exactly the brief's expected post-merge table, 0 failed everywhere.
- [02:20] CLEANUP + FINAL STATE: target-int35 removed from int6; temporary target dir my --list created in openfo3-s2-w75 also removed. int6 HEAD = ac24495b532fdc39639610b6811e0188226bea59 on port/int-20261205, tracked tree CLEAN (untracked lane scratch only: int35-base/post name lists + int35-full-log.txt kept as evidence). w75 untouched at c576325, tracked clean. PC free: A: 108,863,479,808 B (~101.4 GiB), C: 34,614,636,544 B (~32.2 GiB) — above the 30 GB floor. NO PUSH performed.

## Final verdict
MERGE COMPLETE + SMOKE FULLY GREEN, with ONE coordinator-decision flag: 4 baseline test names (combat 3, ui 1) are absent post-merge, proven by set-equality to be renames made by the w75 backlog work itself (INT-34 VATS / INT-34C RNG), not merge losses. No fix improvised. Contained expectation: merge carries the full +60 (INT-credited 5,464 → 5,524) as briefed; the merge itself changed no rows beyond w75's content.

## Conflicts / stops
- (none)
