# S2-VM-DISK-PRUNE — STATUS

Lane: VM housekeeping only. No PC work, no git operations, no cargo builds except one final verification.
Started: 2026-12-06 12:45 JST (task dispatch). Inventory written BEFORE any deletion.

## Problem
VM per-user filesystem quota exhausted (EDQUOT / "Disk quota exceeded") although `df` shows 44 GB free on /home/hatch (250G total, 206G used, 83%).

## Inventory (measured BEFORE deletion)
- `du -sh ~/workspace/openfallout3` = **177 GB**
- Cargo target dirs ARE the bulk (proceeding with target-only pruning per brief):
  - `find -name "target*"` (pruned): **438 dirs, 140.29 GiB**, every large one verified cargo output (contains `.rustc_info.json` / `debug/`).
  - `find -name "target" -o -name "*-target" -o -name "ra-target"` (pruned): **447 dirs, 139.64 GiB** (overlapping set; union ≈ 150 GiB incl. `target-ra`, `target-s4`, `target-fix`, `cargo-target`, `verify-target` variants).
- Top consumers are per-lane scratch/clone dirs, each dominated by its target dir (e.g. datalayout-s3-draft 5.2G, nextwave-b002 4.3G, nextwave-b004 2.7G, s2-datalayout-s4-fix-scratch 2.6G, datalayout-s2-draft 2.5G, ra-id16 2.4G).
- Non-target remainder (~27 GB) is source clones / evidence / ledgers — NOT touched.

## Completion basis
Completed-lane list taken from the lane brief (sourced from STEP2-STATUS.md completion entries; spot-checked against STEP2-STATUS.md, e.g. DATALAYOUT-S4 draft completion entry 2026-12-06 10:46 JST). Running lanes per brief are excluded (see Skipped).

## Planned deletion set (cargo target dirs of COMPLETED lanes only; each re-verified as cargo output before removal)
See "Deleted" section below — filled in after deletion with exact sizes.

## Skipped — running lanes (NOT deleted)
- step2-scratch-ra-smallwaves/target (RA-SMALLWAVES running)
- ra-s6a4-scratch/** (RA-DATALAYOUT-S6A-4 running)
- ra-s6c-scratch/** (RA-DATALAYOUT-S6C running; no target dir found anyway)
- ra-unlock-havok-callee-scratch/** (RA-UNLOCK-HAVOK-CALLEE running)
- step2-scratch-nextwave-b004/ra-target (RA-NEXTWAVE-B004-2 running; reuses this shared warm target — explicitly protected in brief)
- step2-scratch-nextwave-b007/target, b009/target, b010/target, b011/target + work-target (drafts running)
- step2-scratch-typefamily-gen/cargo-target (TYPEFAMILY-GEN running)
- step2-scratch-nextwave-b001-fix, b002-fix, b003-fix, b005-fix targets (FIX lanes running)
- step2-scratch-datalayout-s5-fix4/target (DL-S5-FIX4 running)
- step2-scratch-append-fix/** (APPEND-FIX running)

## Skipped — uncertain (NOT deleted)
- step2-scratch-ra-short4/target and step2-scratch-ra-short4-2/target: brief names "RA-SHORT-2" completed, but on-disk RA-SHORT-2 dir (step2-scratch-ra-short-2) has no target dir, and mapping of the short4 / short4-2 targets to that lane name is ambiguous → skipped per "when in doubt, skip".
- All RA-DATALAYOUT slices other than the brief's enumerated S4-2 / S6A-3 / S6B-4 (e.g. ra-datalayout-s1, s1-2, s2, s3, s3-2, s4, s5*, s6a, s6a2, s6b, s6b2, s6b3 targets): not in the brief's completed-RA enumeration → skipped-uncertain.
- s6a-fix-scratch (first S6A fix): no target dir found — nothing to delete.
- step2-scratch-nextwave-b004-fix (B004-FIX, completed) and B004-FIN: no target dir found under the lane dir (only cargo-test.log) — nothing to delete; its build output may have lived in a shared target that is protected (b004/ra-target, kept).
- TYPEFAMILY-CENSUS, HOLD-UNLOCK-CENSUS (step2-scratch-hold-unlock), NEXTWAVE-PREP, SYNC-PREP, LEDGER-REFLECT, IDENT-WAVE1: completed per brief but no cargo target dirs exist in their lane dirs — nothing to delete.

## Deleted (34 dirs, all verified cargo output before removal; sizes measured at deletion)
Total freed: **37.87 GiB (40,667,145,206 bytes)**

| GiB | Dir |
|---|---|
| 0.663 | step2-scratch-nextwave-b001/target |
| 2.402 | step2-scratch-nextwave-b002/target |
| 1.838 | step2-scratch-nextwave-b002/ra-target |
| 0.593 | step2-scratch-nextwave-b003/target |
| 1.332 | step2-scratch-nextwave-b004/target (ra-target KEPT — RA-B004-2 running) |
| 0.885 | step2-scratch-nextwave-b005/target |
| 1.192 | step2-scratch-mech-smallwaves-draft/target |
| 0.526 | step2-scratch-datalayout-s1-draft/target |
| 2.410 | step2-scratch-datalayout-s2-draft/target |
| 2.540 | step2-scratch-datalayout-s3-draft/target |
| 2.526 | step2-scratch-datalayout-s3-draft/target-fix |
| 1.935 | step2-scratch-datalayout-s4-draft/target-s4 |
| 2.228 | s2-datalayout-s4-fix-scratch/target |
| 0.303 | s2-datalayout-s4-fix-scratch/target-base |
| 0.956 | step2-scratch-datalayout-s5-draft/target |
| 1.003 | step2-scratch-datalayout-s5-fix/target |
| 1.069 | step2-scratch-datalayout-s6a-draft/target |
| 0.903 | s6a-fix2-scratch/target |
| 0.899 | s6a-fix3-scratch/cargo-target |
| 0.961 | step2-scratch-datalayout-s6b-draft/target |
| 0.961 | s2-datalayout-s6b-fix-scratch/target |
| 0.798 | s2-s6b-fix2-scratch/target |
| 0.961 | s2-s6b-fix3-scratch/target |
| 0.950 | step2-scratch-datalayout-s6c-draft/target |
| 1.552 | ra-datalayout-s4-2/target |
| 0.303 | ra-datalayout-s4-2/target-base |
| 0.899 | ra-s6a3-scratch/target |
| 0.961 | ra-s6b4-scratch/target |
| 0.420 | step2-scratch-ra-b001/target |
| 0.411 | step2-scratch-ra-b003/target |
| 0.682 | step2-scratch-ra-b005/target |
| 0.761 | step2-scratch-ra-append/clone/target-ra |
| 0.700 | step2-scratch-unlock-havok-callee/target |
| 0.351 | step2-scratch-hkstringptr-testfix/target |

No source trees, evidence, ledgers, vm-drafts/BASE, or f3_decomp were touched. No git operations. No PC access.

## Post-checks
- Tree size: **177 GB → 140 GB** measured immediately after deletion (final re-measure 142 GB — other lanes are actively writing/building concurrently; per-dir freed total above is the authoritative figure). `df`: avail 44 GB → 56–57 GB, use 83% → 78%.
- Writability: test writes in ~/workspace and in $HOME both **OK** (files created and removed; no EDQUOT). This STATUS file itself was also written post-prune.
- Cargo verification: **PASS**. In the completed B005 clone (`step2-scratch-nextwave-b005/work`), under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, with a FRESH private target dir: `cargo test -p fo3_physics --lib` → **60 passed / 0 failed, exit 0** (log: step2-scratch-nextwave-b005/verify-cargo.log). Notes: cargo is not on the default PATH in this shell — the toolchain binary at ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin must be on PATH (first two attempts failed on that, not on quota; one piped attempt was SIGTERM-killed by the runtime, the log-file rerun completed cleanly). The fresh verification target dir (703 MB) was **deleted after verification** since it existed only for this check.
- Remaining headroom note: ~100+ GiB of target dirs belonging to non-enumerated / uncertain lanes remain on disk (see Skipped-uncertain). If quota pressure returns, those are the next candidates once their lanes are confirmed complete.
