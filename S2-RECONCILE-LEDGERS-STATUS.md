# S2-RECONCILE-LEDGERS STATUS — ledger TSV backfill from the flip records (VM, 2026-12-05)

Lane: S2-RECONCILE-LEDGERS (VM bookkeeping reconciliation; report-only
beyond the backfill). No pushes, no GitHub writes, no code changes.
No tool result carrying this project's own output was flagged during
this lane.

## Result summary

- **Backfilled 1,014 ledger rows** to verdict 合格 across 24 ledger
  TSVs in `audit/chunks/`. Diff audit (pre/post snapshot compare):
  exactly 1,014 rows changed, **verdict column only**, every change
  to 合格, no other column or row touched, nothing unflipped.
- **Final census: 1,084 合格 rows** across all step-2-relevant
  ledgers (70 pre-existing + 1,014 backfilled).
- **STEP2-STATUS standing total at finish (live re-read): 1,097.**
  Residual 1,097 − 1,084 = **13, fully explained line by line below**
  (double-counted rows in the totals chain — not missing flips).
- **ORPHAN-PASS: none.** Every 合格 row in the TSVs is in the net
  flipped set (set equality verified mechanically: net set 1,084 =
  current 合格 set 1,084, both differences empty).
- **UNRESOLVED: none.** Every scope's net set was determined from the
  records; the one prose/count mismatch found (NICONTROLSEQ, below)
  was resolved from the underlying re-audit record, not guessed.

## Method (authority order applied)

Net flipped set built per scope from: (a) the per-batch clauses in
the Totals bullet of STEP2-STATUS.md; (b) S2-BATCH-*-STATUS.md exact
row lists; (c) S2-RR-*-STATUS.md re-flip lists and the RA-*-FULL
per-item PASS lists behind the coordinator bookkeeping flips;
(d) the Per-file state section of STEP2-STATUS.md. RULE VIOLATION
#1/#2/#3 corrections applied as NET (gross flips of the six RV2
scopes and of TESOBJREFR/IMGCONVERT were NOT used; only the RR
re-flips, the RA-FULL/bookkeeping lists, and the later fix batches
were). RA-FULL PASS lists were extracted mechanically from the
per-row verdict tables and count-verified against each record's own
summary (PARTICLE 37, HKPWORLD 23, ANIMCTL 49, MOPP 47, NISKIN 25,
NIAVOBJECT 41 — all exact). Script + extracted lists kept in
`step2-scratch-reconcile/` (`netset.py`, `netset.json`,
`backfill.py`, `backfill-report.json`, pre-backfill ledger snapshot
in `chunks-backup-pre-backfill/`).

Whole-file scopes were derived from the ledgers themselves and
count-verified against the records:
- IMAGESPACE 51 = ledger-G008 imagespacemanager.cpp rows
  (37 missing + 13 divergent + 1 data) — matches BATCH-1 exactly.
- BHKRIGID 20 = G353 bhkrigidbody.cpp 18 (15 missing + 2 divergent +
  1 data) + nibsplinebasis divergent 008cbd70 + G004 hkRigidBodyInfo
  layout data row — matches BATCH-1 / S2-V-BHKRIGID exactly.
- NIOBJECTNET 58 = FUNCTION-INVENTORY grouping of the 6 canon files
  (niobjectnet 17m+1d, niextradata 10m, nistringextradata 6m+1d,
  nibinaryextradata 6m, niswitchstringextradata 9m,
  nistringsextradata 8m) — matches BATCH-3 exactly.
- NIGEOMETRYDATA 64 = ledger grouping nigeometrydata.cpp 29 missing
  + nitexturingproperty.cpp 35 missing — matches BATCH-3 exactly.
  (Inventory grouping misses 00834590 / 00e7cd40, which the W2 lane
  record includes in the ledger-G069 scope; ledger grouping used.)
- TESCORE/TESCOMP 65 = TESCORE 25 ledger rows (W2-TESCORE VA list
  minus hard-excluded 00449210 and minus unindexed 00446ec0, which
  has no ledger row) + TESCOMP 38 (S2-W2-TESCOMP named 26 +
  collaborators 12) + S002 0043bd80/0043bd30 — matches BATCH-5's
  "66 covered − 00449210 = 65" exactly.
- NICONTROLSEQ 16: BATCH-10's prose names only 15 VAs while claiming
  16 (11 missing); the 11th missing row is **008af1e0**
  (ConvertOldSequence), which carries a spot-check PASS in
  S2-V-NICONTROLSEQ-STATUS.md alongside the other flipped
  spot-check rows. Included on that record; count now exact.

## Per-ledger before/after 合格 counts

| Ledger | Before | After | Backfilled |
|---|---|---|---|
| ledger-G004.tsv | 0 | 1 | 1 |
| ledger-G008.tsv | 0 | 103 | 103 |
| ledger-G023.tsv | 0 | 3 | 3 |
| ledger-G030.tsv | 0 | 1 | 1 |
| ledger-G051.tsv | 0 | 34 | 34 |
| ledger-G060.tsv | 0 | 1 | 1 |
| ledger-G061.tsv | 0 | 83 | 83 |
| ledger-G067.tsv | 0 | 138 | 138 |
| ledger-G068.tsv | 0 | 47 | 47 |
| ledger-G069.tsv | 0 | 155 | 155 |
| ledger-G072.tsv | 0 | 70 | 70 |
| ledger-G145.tsv | 26 | 88 | 62 |
| ledger-G294.tsv | 0 | 48 | 48 |
| ledger-G308.tsv | 0 | 42 | 42 |
| ledger-G312.tsv | 0 | 18 | 18 |
| ledger-G350.tsv | 0 | 13 | 13 |
| ledger-G353.tsv | 0 | 19 | 19 |
| ledger-S002.tsv | 0 | 2 | 2 |
| ledger-S003.tsv | 44 | 198 | 154 |
| ledger-S011.tsv | 0 | 6 | 6 |
| ledger-S016.tsv | 0 | 2 | 2 |
| ledger-S017.tsv | 0 | 8 | 8 |
| ledger-S023.tsv | 0 | 3 | 3 |
| ledger-S038.tsv | 0 | 1 | 1 |
| **Total** | **70** | **1,084** | **1,014** |

All other ledger TSVs: 0 合格 before and after (no flips on record).

Verdict-column movement check: 未実装 28,640 → 27,707 (−933),
中身が違う 911 → 838 (−73), データ差異 294 → 286 (−8);
933 + 73 + 8 = 1,014 ✓. 現代化層 unchanged at 51,013 (+1 vs the
51,012 in the charter — the step-1 baseline count in the ledgers
themselves; not touched by this lane).

## Special cases (handled exactly as the records state)

- **ledger-G312 21-vs-20 discrepancy**: both marker rows
  **00e0ab60 and 00e0ac80 are flipped** (both are in the
  S2-RA-MOPP-FULL 47-row PASS list; per the Totals bookkeeping note
  exactly one is a first-time flip rather than a re-flip — the
  ambiguity is in the old flip bookkeeping, not in the proof).
  G312 total flipped = 18 (RR 4 G312 rows + RA-FULL 11 + FIX3 3,
  deduped).
- **TESOBJREFR 008f9cf0 stays NOT flipped** (coordinator overrule):
  verdict remains 関数がない未実装 in ledger-G051. RR certified 35;
  net flipped = 34 (the 3 modelled rows 008f9fc0 / 008fb600 /
  009261e0 also stay pending, as recorded).
- **TESFile 00449210 stays NOT flipped** (owner arbitration):
  verdict remains 関数がない未実装 in ledger-S003.
- **Modernization-confirmed rows are NOT PASS rows — left
  untouched**: the 22 G145 arbitration rows and the 2 NIOBJECTNET
  rows (007289e0, 00557f30) keep their current ledger verdicts
  (関数がない未実装); this lane changed no verdict to or from
  現代化層.
- **MOPP data rows** (G308/G312 file-scope layout rows): stay
  pending — RR-MOPP held them [D] and no later record PASSes them;
  not flipped.
- **hkpphysicssystem.cpp data row** (ledger-G294, VA "-"): NOT
  flipped — RR-HKPWORLD's 3 data items cover only the hkpworld.cpp
  data rows; this 4th data row has no flip record.
- **SLOPE**: only ledger row 00a062a0 flipped; the G028 0096c050 /
  G025 0090a9b0 elements are element-scoped flips the Totals bullet
  explicitly records as "not additional ledger rows".
- **MGEF seam**: the classify() seam (+1 in the Totals bullet) is
  not a ledger-row flip (the 6 S015 chain rows stay 未実装 per
  S2-V-MGEF) and is not part of the 1,097 standing total.
- **19 pre-existing "PASS"-verdict rows** (step-1 baseline string
  `PASS`, in G001/G007/G060/G061/G062/G068/S011/S016): not 合格,
  not step-2 flips; left untouched and not counted in this census.

## Final census vs standing total — residual explained line by line

- TSV 合格 sum (all ledgers): **1,084**
- STEP2-STATUS standing total at finish (live re-read of the Totals
  bullet, BATCH-34 S003-NEXT7 included): **1,097**
- Difference: **13** = rows the totals chain counted TWICE — each
  was flipped once in BATCH-5's TESCORE/TESCOMP 65 and then flipped
  (and counted) again in a later S003-NEXT batch. Each is a single
  ledger row and is 合格 once in the TSVs:
  - via BATCH-28 S003-NEXT4 (+4): 004525d0, 00452c70, 00452f80,
    00453150
  - via BATCH-31 S003-NEXT5 (+1): 00454290
  - via BATCH-33 S003-NEXT6 (+5): 00454fe0, 00455100, 00455190,
    004551c0, 00455c50
  - via BATCH-34 S003-NEXT7 (+3): 00456390, 00456400, 00456600
  - 1,084 unique rows + 13 double-counts = **1,097** ✓ exact.
- No other residual: every other totals-chain increment maps 1:1
  onto a distinct ledger row in the net set (per-scope counts in
  `step2-scratch-reconcile/netset.py` output reconcile scope by
  scope: prior 36, BATCH-1 net 71, BATCH-2 SAVE 10, BATCH-3 178,
  BATCH-4 DAMAGE 4, BATCH-5 141, BATCH-6 20, BATCH-7 52, BATCH-8 1,
  BATCH-9 2, BATCH-10 16, BATCH-11 13, BATCH-12 2, RR 105,
  BATCH-13 45, PARTICLE bookkeeping 37, BATCH-14 16, HKPWORLD
  bookkeeping 23, ANIMCTL bookkeeping 49, BATCH-15 8, NISKIN
  bookkeeping 25, MOPP bookkeeping 47 − RV3 3 + rounding re-flip 1,
  BATCH-16 7, BATCH-17 16, BATCH-18 8, BATCH-19 2, BATCH-20 6,
  NISTREAM bookkeeping 5, BATCH-21 7, BATCH-22 4, SHADOWSCENE
  bookkeeping 11, BATCH-24 4, BATCH-23 23, BATCH-25 8, BATCH-26 3,
  BATCH-27 18, BATCH-29 2, BATCH-28 23, BATCH-30 32, BATCH-31 24,
  BATCH-32 1, BATCH-33 21, BATCH-35 26, BATCH-34 23, NIAVOBJECT
  bookkeeping 41 — gross sum 1,097 with the 13 overlaps counted
  twice, 1,084 unique).

## ORPHAN-PASS list

None. (Verified mechanically: current 合格 set − net set = ∅ and
net set − current 合格 set = ∅.)

## UNRESOLVED list

None. All scopes resolved from the records; the NICONTROLSEQ
15-named-vs-16-claimed prose mismatch was resolved from
S2-V-NICONTROLSEQ's spot-check list (008af1e0), cited above.

## Files

- Modified: the 24 ledger TSVs listed above (verdict column only).
- Scratch/audit: `~/workspace/openfallout3/step2-scratch-reconcile/`
  (`netset.py`, `netset.json`, `extract_ra.py`, `derive*.py`,
  `backfill.py`, `backfill-report.json`, `census.py`,
  `chunks-backup-pre-backfill/` pre-backfill ledger snapshot).
- This report: `~/workspace/openfallout3/S2-RECONCILE-LEDGERS-STATUS.md`.
- STEP2-STATUS.md was NOT modified by this lane (the coordinator may
  wish to note the 13 double-counted rows in a future rollup; the
  standing total 1,097 is a flip-event count, the TSV census 1,084
  is the unique-row count — both are now reconciled above).
