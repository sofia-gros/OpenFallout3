# S2-INT-21 STATUS — COMPLETE

Lane: S2-INT-21 — PC integration, merge w39 lineage (REHOME-SL3 + REHOME-SL4) into int6
Window: 2026-12-05 18:02–18:12 JST. All work on Gros's PC via ssh-pc.sh, windowless; scripts staged in A:\Project\openfo3-re\staging; local commits only, no pushes.

## Pre-merge HEAD verifications (all PASS)
- int6 (A:\Project\openfo3-int6, branch port/int-20261205): HEAD == b791dd75a703ed2d7c824ec37639e5a94908c534, tree CLEAN (empty porcelain)
- w39 (A:\Project\openfo3-s2-w39, branch port/s2-w39): HEAD == 884193f60d1818e30f46f3c43f220830fe2e00bb, tree CLEAN
- Cap 6a988820243c25fa34b0bcf3c3ec23203668e871 (REHOME-SL3): parent == b791dd7, touches only crates/fo3_gamebryo_core/src/extra_data.rs, +597/-0
- Cap 884193f60d1818e30f46f3c43f220830fe2e00bb (REHOME-SL4): parent == 6a98882, extra_data.rs only, +634/-0; 6a98882 confirmed ancestor of 884193f
- merge-base(int6, w39) == b791dd7 (int6 had not touched extra_data.rs since INT-20, as briefed)

## Merge result
- Method: ONE merge — fetched port/s2-w39 from the w39 worktree into scratch ref int21-w39-src in int6, then `git merge --no-ff` (both caps arrive via 884193f's ancestry). Scratch ref deleted after verification.
- Merge commit: **ba5800b6788139501347c110f84dfc5fdc4688bd** — "INT-21: merge REHOME-SL3+SL4 (w39 caps 6a98882 + 884193f, 16+15 rows, extra_data.rs purely additive)"
- Diff: extra_data.rs only, +1231/-0 (= 597 + 634). **Zero conflict hunks** — stop rule never triggered; no mechanical resolutions needed.
- Tree CLEAN after merge.

## Multiset verification (scripted, on byte-exact `git show` dumps)
- Merged extra_data.rs is BYTE-IDENTICAL to w39 @ 884193f (sha256 064b554e63f5d94f840b7744f5b614e0fdde3be83055d1fcfca99f222e7d1ff6, 463,435 bytes) — expected, since int6's side of the file was unchanged.
- fn multiset: int6@b791dd7 = 901, w39@884193f = 979, merged = 979. merged == w39 exactly; base is a sub-multiset of w39 (nothing lost); 78 fns added. Union check PASS.
- test multiset in extra_data.rs: base 109, merged 139 = 109 + 8 + 22; merged == w39; no tests lost. `mod sl3_rehome_tests` present with exactly 8 #[test]; `mod sl4_rehome_tests` present with exactly 22 #[test].
- Brief-arithmetic note: the brief's "139 + 8 + 22" reads as crate-wide totals — at int6 base the crate had 139 tests total (109 in extra_data.rs + 30 in other files), so the merged crate expectation is 169. In-file arithmetic is 109 + 8 + 22 = 139. Both reconcile with the smoke result below.

## Smoke (merged tree, int6 own target dir, CARGO_BUILD_JOBS=3, windowless, ran ALONE — process list confirmed empty before launch)
- HEAD-stability: re-verified immediately before the build (HEAD == ba5800b, CLEAN); the smoke batch itself also recorded HEAD == ba5800b6788139501347c110f84dfc5fdc4688bd at start.
- `cargo check -p fo3_gamebryo_core`: exit 0 (1 pre-existing manifest warning re unused `slotmap` dependency note; no errors).
- `cargo test -p fo3_gamebryo_core`: exit 0 — **169 passed / 0 failed** (plus 0 doc-tests). Log shows `Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-int6\crates\fo3_gamebryo_core)` — the merged crate was genuinely recompiled (test profile 4.48 s on the warm target), not a stale binary.
- Name-list verification against the run log: 169 "... ok" lines; all 139 extra_data.rs test names present, none missing; all 30 added names ran ok, with exactly 8 under sl3_rehome_tests paths and 22 under sl4_rehome_tests paths; the other 30 ran tests are the crate's pre-existing tests in other files. Expected total met exactly — no discrepancy to diagnose.

## Telemetry
- Before: RAM used 44.6% (free 17.69 GB), A: free 92.5 GB, C: free 33.2 GB, GPU 45.7 C, no cargo/rustc processes.
- Immediately pre-smoke: RAM 44.4%, A: 92.5 GB, C: 33.2 GB, no cargo/rustc processes.
- After: RAM 44.3% (free 17.78 GB), A: 92.5 GB, C: 33.2 GB, GPU 45.4 C, no leftover processes. All within limits (RAM <= 85%, drives >= 30 GB). The build itself took ~9 s wall (warm target), so pre/post readings bracket it.

## Final HEAD
- int6 @ **ba5800b6788139501347c110f84dfc5fdc4688bd** (branch port/int-20261205), tree CLEAN, scratch branch int21-w39-src deleted.

## Contained count
- Re-points add NO flips: the integrated verified-PASS total **stays 5,030**. No exe build follows (contained unchanged).

## Notes
- Inline `$_` PowerShell through ssh-pc.sh is mangled to `0007` (known quirk) and compound `cmd /c cd ... && git` one-liners do not change directory reliably through this SSH layer; all steps therefore ran as staged ASCII .ps1/.cmd files in A:\Project\openfo3-re\staging (scripts also kept VM-side in ~/workspace/openfallout3/int21/). No tool output was flagged during this lane.
