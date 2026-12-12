# S2-PRUNE-4 STATUS
Started: 2026-12-05 20:49 JST
Baseline (20:52 JST, measured): A: 63.04 GB free / C: 32.49 GB free. NOTE: C: margin over 30GB floor is only ~2.49 GB (no C: scope in this lane).
Growth cause (per STEP2-STATUS disk alert + telemetry): this window's many snapshot target dirs (s2t-snap-* created continuously 13:41-20:47 JST) plus per-lane s2t-wNN targets.

## Telemetry BEFORE deletion (GB)
### A:\tmp\s2snap-* (source copies, each ~0.009-0.014): w01,w05,w08,w13,w23,w25,w26,w27,w29-niskinfix,w30-w57 incl w52,w52-combat,w52-esm — total ~0.6
### A:\tmp\s2t-snap-* (snapshot targets): w01 .512, w05 .292, w08 .206, w13 .161, w23 .382, w25 1.199, w26 .459, w27 1.300, w29-niskinfix .082, w30 .265, w31 1.570, w32 .287, w33 .387, w34 .394, w35 .403, w36 .409, w37 .407, w38 .409, w39 .422, w40 .423, w41 .423, w42 .425, w43 .428, w44 .436, w45 .524, w46 .439, w47 .446, w48 .446, w49 .452, w50 .372, w51 .778, w52 .805, w52-combat .244, w52-esm .476, w53 .787, w54 .366, w55 .373, w56 .372, w57 .378 — total ~21.5
### A:\tmp\s2t-wNN (worktree private targets): w01 2.751, w03 2.521, w04 .359, w05 .293, w06 .198, w07 .271, w09 2.766, w10 .326, w11 2.551, w12 1.545, w13 .137, w14 .382, w15 .206, w17 .125, w20 1.375, w22 .442, w23 .450, w27 1.314, w28 .079, w29-fixmismatch .095, w30 .266, w31 1.398, w32 .237, w35 .404, w36 .410, w37 .407, w38 .409, w39 .424, w40 .423, w41 .423, w42 .426, w43 .428, w44 .437, w45 .486, w46 .358, w47 .363, w48 .365, w49 .368, w50 .374, w51 .788, w52 1.159, w53 .793, w54 .368, w55 .375, w56 .374 — total ~31.4
### A:\tmp\s2t-int*: int6 1.196 (KEEP - int6 target, excluded), int16 .395, int17 1.337, int18 .850, int27 .910
### Project target dirs: openfo3-s2-w25\target 1.218, w27\target .118, w41\target .342, w57\target .379; all other wNN have NO target dir.
### Git: ALL worktrees openfo3-s2-w01..w57 DIRTY=0 (clean). No cargo/rustc processes at telemetry time.

## Completion evidence
- Explicit list (w52-esm, w52-combat, w52, w51, w53, w57, w29-niskinfix, w27, w25, w23, w08, w26): GEN-SETTERS family CLOSED 20:47 (esm +22, combat +95 flips), HKSTRINGPTR batch PASS 20:42 (w08 tip fb163ae), PARTICLE-FIX-2 batch PASS 20:42 (w27 tip 55852b7), NISKIN-FIX-PASS3 PASS 20:49 (w29 tip 009356e).
- Snapshot batches w30-w56: flips recorded through the day; INT-27 complete 20:36 (int6 @ 596de0d, contained 5,134); RHB5-FP (w55 snap @ 9229aab) PASS 20:24.
- INT-16/17/18/27 lanes complete per their STATUS files.

## Deletion plan
DELETE: all A:\tmp\s2snap-*; all A:\tmp\s2t-snap-*; A:\tmp\s2t-wNN for w01,w03-w07,w09-w15,w17,w20,w22,w23,w27,w28,w29-fixmismatch,w30-w52 (all clean, chains flipped/integrated); A:\tmp\s2t-int16,int17,int18,int27; project targets of w25,w27,w41,w57.
KEEP/SKIP: A:\tmp\s2t-int6 (int6 target, excluded); s2t-w53,w54,w55,w56 (chain identity not individually verified by this lane - when in doubt keep, ~1.9 GB); openfo3-int6 tree entirely; all source trees/.git.

## Result (2026-12-05 ~20:58 JST)
- DELETED 128 dirs, per-item sizes as in the plan tables above (full per-item log in the lane transcript; categories: all 39 s2snap-* ~0.53 GB, all 39 s2t-snap-* ~21.47 GB, s2t-int16/17/18/27 3.49 GB, 41 s2t-wNN dirs ~26.0 GB, 4 project target dirs 2.06 GB).
- TOTAL FREED (script sum of per-dir sizes): 53.53 GB.
- AFTER: A: 115.07 GB free (was 63.04; drive delta +52.03 GB, difference = rounding/concurrent activity), C: 32.49 GB free (unchanged).
- A: floor margin restored: 115.07 - 30 = ~85 GB.
- Verify pass after deletion: remaining A:\tmp s2* dirs are exactly the kept set (s2t-int6, s2t-w53, s2t-w54, s2t-w55, s2t-w56); no cargo/rustc processes; A: stable at 115.07 on re-measure.
- No FAILED deletions. No dirty worktrees existed (all w01-w57 clean), so nothing was skipped for dirtiness.
- WARNING for manager: C: free is 32.49 GB = only ~2.49 GB above the 30 GB floor. This lane's scope was A: only; C: needs its own watch/prune if anything writes there.
- Growth cause: confirmed - this window's snapshot mechanism created a fresh s2t-snap-* target (~0.4 GB each, 39 of them) plus per-lane s2t-wNN targets continuously from 13:41 to 20:47 JST; ~15 GB in the 20:14-20:44 window alone matches the batch cadence in that window (w50-w57, w52-esm/combat, w26/w27/w08/w23/w25/w29-niskinfix snapshots all created 20:01-20:47). If the burn rate rises again, look first at newly created A:\tmp\s2t-snap-* / s2t-wNN dirs from the current window's batches.
Scripts used (staged on PC at A:\Project\openfo3-re\staging\): prune4-telemetry.ps1, prune4-gitstatus.ps1, prune4-delete.ps1 (local copies in ~/workspace/openfallout3/).
DONE.
