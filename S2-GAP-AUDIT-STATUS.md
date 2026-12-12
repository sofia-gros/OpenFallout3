# S2-GAP-AUDIT — integration backlog audit (READ-ONLY) — COMPLETE

Started: 2026-12-06 00:53 JST. Finished: 2026-12-06 ~01:40 JST.
Target: int6 @ b373511146331af3c3f9fe3a118abb5e2af7fd31 (branch port/int-20261205)
No merges, no edits anywhere except this status file + scratch TSVs in
~/workspace/openfallout3/step2-scratch-gap-audit/.

## Headline reconciliation

| class | rows |
|---|---|
| IN — contained in int6 (INT-32 confirmed) | 5,459 |
| IN-FLIGHT — w72 BESPOKE-8D2, INT-33 merging in parallel | 5 |
| OUT — attributed to a non-ancestor commit (this audit, per-row) | 99 |
| LOST-SOURCE | 0 |
| UNATTRIBUTED residual (finding, see below) | 216 |
| **Total flipped (field 5 = 合格, recounted from ledgers)** | **5,779** |

5,459 + 5 + 99 + 0 + 216 = 5,779 ✓ (arithmetic reconciles; but see Finding F1 —
the 5,459 could not be independently reproduced per-row from the records, and
216 rows have no record attributing them to any non-ancestor commit).

## Method (as briefed)
1. Flipped set rebuilt from ~/workspace/openfallout3/audit/chunks/ledger-*.tsv
   (FNR>1, field 5 == 合格): exactly **5,779 rows** — matches the brief.
   File: step2-scratch-gap-audit/flipped-rows.tsv (ledger, line, VA, symbol, file).
2. Attribution from S2-BATCH-*-STATUS.md / S2-V-*-STATUS.md / STEP2-STATUS.md
   flip records (impl commit + worktree per group), cross-checked against
   S2-INT-*-STATUS.md contained accounting (chain verified continuous:
   INT-10 4,302 → INT-13B 4,774 → INT-15 4,882 → INT-16 4,959 → INT-17 4,997 →
   INT-24 5,078 → INT-25 5,104 → INT-26 5,121 → INT-27 5,134 → INT-28/28B 5,279 →
   INT-29 5,381 → INT-30/31 5,441 → INT-32 5,459).
3. Ancestry: full `git log` of int6 @ b373511 (508 commits) and of every
   openfo3-s2-wNN worktree (74 trees) pulled from the PC via ssh-pc.sh;
   membership tested locally, then **spot-verified on the PC** with
   `git -C A:\Project\openfo3-int6 merge-base --is-ancestor <c> b373511…`:
   - OUT commits 2060ec0, 7a4f1fb, e98e8ac, 8803869, f4b9ca7, d009b0a, ee2ca16,
     e64b457 → **exit 128: object not even present in int6's object store**
     (never fetched, let alone merged) — strongest form of OUT.
   - 333da379 (w27 GA basis) → exit 1 (object present via INT-13 fetch, not ancestor).
   - 08d6714 (w72) → exit 1 (fetched by INT-33, not yet ancestor) = in-flight ✓.
   - Controls 3dd74a3 (w70), 0b40305 (RTTI) → exit 0 (IN) ✓.
   No fetches into int6 were performed by this lane; no refs created.
4. Only 51 commits across all 74 worktrees are not ancestors of int6
   (step2-scratch-gap-audit/out-commits.tsv). Every flip batch's impl commit
   was tested against that set.

## The OUT backlog — 99 rows in 8 mergeable groups + 1 blocked group

Per-row detail: step2-scratch-gap-audit/backlog-rows.tsv (104 rows incl. in-flight).
Group table: step2-scratch-gap-audit/backlog-groups.tsv.

| # | group | commit (tip) | worktree/branch | rows | ledgers |
|---|---|---|---|---|---|
| 1 | SLOPE (S2-V-SLOPE) | ee2ca169099cfb51fcd869571ae27549ce177e16 | openfo3-s2-w03 / port/s2-w03 | 1 | G030:1 (00a062a0) |
| 2 | DAMAGE/VATS (BATCH-4) | 8803869932b6ffc1d1f29e3966b6455992357ee4 (parent 65ecef9041 also OUT) | openfo3-s2-w06 / port/s2-w06 | 4 | S011:4 (00583cb0, 00582c90, 005830a0, 00582b90) |
| 3 | RNG (S2-V-RNG) | f4b9ca72e9fe28465d50e4f7f8b89add4bd14ce8 | openfo3-s2-w07 / port/s2-w07 | 3 | G023:3 (0086c440, 0086c460, 0086c4b0) |
| 4 | BSA-HASH (S2-V-BSA) | d009b0a2998f15819eaac545317cd6f9b5a8414c | openfo3-s2-w09 / port/s2-w09 | 3 | S023:3 (00bccb20, 00bccca0, 01069244) |
| 5 | SAVE-FIX1 (BATCH-2) | e98e8ac1038efe8aac3b186c8e1fd363e63e77df (parent 52c553f625 also OUT) | openfo3-s2-w10 / port/s2-w10 | 10 | S016/S017:10 (006cd7b0, 006cd840, 006e07a0, 006e08a0, 006e14e0, 006e15f0, 006e16c0, 006e16e0, 006e1850, 006e1c10) |
| 6 | MOPP-FIX2 (BATCH-MOPP-FIX2) | e64b457d44397f978903674b4050b9bdc1454dc0 (incl. d533961e43) | openfo3-s2-w26 / port/s2-w26 | 1 | G308:1 (00a87770, line 34) |
| 7 | GEN-ACC-6 (BATCH-GEN-ACC-6) | 2060ec00045736bbc71ae7efdee61387a83acdda | openfo3-s2-w51 / port/s2-w51 | 6 | S006:340, G014:115, S020:401, G031:211, G349:398+328 (ledger:line) |
| 8 | GEN-NOOP-STDCALL (BATCH-GEN-NOOP-STDCALL) | 7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46 | openfo3-s2-w53 / port/s2-w53 | 38 | G069/G072/G077/G174 + others — all 38 VAs in backlog-rows.tsv, each matched to a flipped ledger row |
| 9 | **S001 STAY / re-home-excluded (BLOCKED, not mergeable)** | w27 basis commits: 333da379 (GA), d4b9d74b (STRICT), 5395d449 (GI-GM), f2f96d5d+911ef315 (SL-1/2), b90c0b17 (SL-3), a865b3e5 (SL-6), 1cf82d93+003a1bc4 (BESPOKE-1/2), da5c94a1 (BESPOKE-3), cbe269d4 (BESPOKE-4) | openfo3-s2-w27 / port/s2-w27 | 33 | ledger-S001 lines: GA 276/279/468/579; STRICT 248, 685; GIGM 300/536/781 (type 131); SL12 366/367/368/369/495/502/577; SL3 617/618/619/646/647/648 (types 56/58/82); SL6 623–626 (R9 keyed types 101/102 — per RA-REHOME-SL6's L623–626 reference); BESPOKE-1/2 353/408; BESPOKE-3 570/578/580; BESPOKE-4 561/571 |

IN-FLIGHT (excluded from backlog): BESPOKE-8D2, 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a,
openfo3-s2-w72 — ledger-S001 lines 430 (0x0040cf70), 548 (0x00410d30), 549 (0x00410e20),
551 (0x00410f60), 560 (0x004116c0), all verified 合格 in the current ledger. INT-33.

## Proposed merge order (INT-34+)
Oldest lineage first; all sources verified present on the PC (no LOST-SOURCE):
1. **w03 SLOPE** ee2ca16 — fo3_physics only, isolated file surface.
2. **w06 DAMAGE** 8803869 (2 commits) — fo3_combat.
3. **w07 RNG** f4b9ca7 — fo3_ui + fo3_combat; merge AFTER w06 (both touch fo3_combat).
4. **w09 BSA** d009b0a — fo3_bsa, isolated.
5. **w10 SAVE** e98e8ac (2 commits) — fo3_save, isolated.
6. **w26 MOPP-FIX2** e64b457 (2 commits) — fo3_physics assembler.rs; after SLOPE
   (same crate, different files; MOPP lineage is much newer than w03's base).
7. **w51 ACC-6** 2060ec0 — base 2b5a302 (post-INT-25); multi-crate accessor slice.
   WARNING: ai_process.rs add/add conflict precedent (INT-19 ACC-5 abort) — brief
   the union rule in advance.
8. **w53 NOOP-STDCALL** 7a4f1fb — base 2b5a302; new registry files + lib.rs
   registrations; merge after ACC-6 (lib.rs overlap possible), sequential.
9. **S001 STAY (33 rows) — NO MERGE.** The re-home analyses (S2-REHOME-*-ANALYSIS)
   declined these on storage-model grounds (types 131, 56/58/82 child-key chains,
   101/102 pair-sequence, type-10/27/123 payload storage). They need coordinator
   model decisions + re-home/re-implementation lanes, not integration lanes.
   The w27 commits themselves must never be merged (INT-13/INT-28 proved the w27
   lineage carries an incompatible second extra_data.rs — add/add whole-file
   conflicts). Cherry-pick/re-home only, extra_data.rs groups in commit order:
   GA → STRICT → SL-1/2 → SL-3 → SL-6 → GIGM → BESPOKE-1/2 → 3 → 4.

## Negative results (checked, NOT part of the gap)
- w04 MGEF classify f68839c (OUT commit): its 6 S015 rows were never flipped
  (still 関数があるが中身が違う in ledger-S015) — 0 rows.
- w11/w12 naming commits (OUT tips): comment-only changes, 0 flips.
- w21 ANIMCTL morph/sentinel fixes 32118434/0923d3a4 (OUT tips): BATCH-ANIMCTL-FIX2
  STOPPED both flips (FROM-value protocol) — 0 rows flipped.
- w27 PARTICLE-FIX 9cc1541 + PARTICLE-FIX-2 55852b7 (OUT tips): rows contained via
  INT-28B cherry-picks (4f89449 / 57747d1, ancestors of int6) — not gap.
- GEN-ACC-5 cap e78ad892: INT-19 aborted its merge, but the commit IS an ancestor
  of int6 (entered via a later w31 cap) — not gap.
- GEN-S001 GDE-GFG line 277: initially excluded from re-point, later re-pointed by
  BATCH-REHOME-GDE-GFG-FIX (688c04f, w35, IN) — not gap.
- RTTI 429 (0b40305), F004 422 (a83ed73), GEN-THUNK-1..10, GEN-ACC-1..5,
  GEN-F005 219 (98cc802), CA/NEXT/LOADSAVE chains: impl commits verified ancestors.

## Finding F1 — the 216-row UNATTRIBUTED residual (reported loudly)
After attributing every flip batch in the records, **216 flipped rows remain that
no batch/V/STEP2 record attributes to a non-ancestor commit** — yet INT-32's
contained count (5,459) says they are not in int6. Working:
- All 255 S2-BATCH-*-STATUS.md files were mined for impl/flip citations; every
  batch not in the OUT table above cites a commit that IS an ancestor of int6
  (verified against the 508-commit int6 log + all 74 worktree logs).
- All 51 non-ancestor commits in existence (across w01–w74) are enumerated in
  out-commits.tsv; the ones carrying flips are exactly groups 1–9 + w72.
- Therefore the 216 cannot be recovered from batch records alone. The plausible
  mechanisms, each documented in INT records, are (a) **union/superseding merges**
  where int6 kept its own version of a file and the flipped basis version was
  dropped while the rows stayed counted as flipped — INT-11's setting_collection
  union (int6 1,882 entries vs w30 cap 662), INT-13's extra_data.rs add/add
  (two incompatible ExtraDataList implementations), INT-19's ACC-5 ai_process
  conflict; and (b) drift in the coordinator's contained chain, which was built
  from INT brief expectations rather than per-row tree censuses.
- Recommended follow-up lane (not done here, out of this lane's read-only scope
  in the time available): a per-row code-presence census — for each flipped row,
  grep the int6 tree for the port function/test names named in its RA record,
  starting with the THUNK/ACC-era ledgers (S025, S018, S004–S024, G022) and the
  S001 re-point totals (re-point statements sum-check vs 567 flipped S001 rows).

## LOST-SOURCE: none
Every attributed OUT commit's source worktree still exists on the PC
(openfo3-s2-w03/w06/w07/w09/w10/w26/w27/w51/w53/w72 all present, HEADs verified
against the batch records). No commit hash cited by a flip record was unfindable.

## Scratch files (~/workspace/openfallout3/step2-scratch-gap-audit/)
- flipped-rows.tsv — all 5,779 flipped rows (ledger, line, VA, symbol, canon file)
- int6-ancestors.txt — 508 commits reachable from b373511
- all-w-logs.txt / worktree-heads-raw.txt — PC worktree logs/HEADs as pulled
- out-commits.tsv — the 51 non-ancestor commits with subjects
- batch-citations.tsv — per-batch cited worktree@hash + IN/OUT status
- backlog-groups.tsv / backlog-rows.tsv — the backlog table (groups + 104 rows)
