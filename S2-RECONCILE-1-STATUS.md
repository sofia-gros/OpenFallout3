# S2-RECONCILE-1 — Ledger-count reconciliation (VM, READ-ONLY) — COMPLETE

- Lane: S2-RECONCILE-1, depth-2 subagent, 2026-12-05 11:38–11:52 JST.
- Scope: classify every 合格 row in ~/workspace/openfallout3/audit/chunks/ledger-*.tsv (435 files)
  as step-2-covered (legitimate flip record) or residue (a/b/c). READ-ONLY: no ledger edited.
- Scratch: step2-scratch-reconcile-1/ (goukaku_rows.json, netset_vas.json, delta_vas.json,
  cover_<ledger>.json, va_mentions.json, residue_candidates.json).
- No tool result carrying this project's own output was flagged during this lane.

## Stages — all done
- [x] Stage 1: per-ledger 合格 counts verified; PASS-labelled rows located.
- [x] Stage 2: flip-record set built (predecessor netset + post-netset batch records).
- [x] Stage 3: per-ledger covered / residue split.
- [x] Stage 4: residue classification (residue = 0 rows; see below).
- [x] Stage 5: deliverable table + bottom line.

## Headline result

**Residue = 0. All 3,160 合格 rows are covered by step-2 flip records. Class (a) = 0,
class (b) = 0, class (c) = 0. The corrected total is unchanged: 3,160. No ledger needs a
verdict edit.**

Coverage rests on two verified layers:
1. **Predecessor netset (1,084 rows)** — S2-RECONCILE-LEDGERS built it from batch clauses,
   RR re-flip lists and RA-FULL per-item PASS lists (RV#1/#2/#3 netted), backfilled 1,014 rows
   and verified set equality with the TSVs. Re-verified here: all 1,084 netset rows are still
   合格 today, and the pre-backfill snapshot (step2-scratch-reconcile/chunks-backup-pre-backfill/)
   contains exactly 70 合格 rows, **all** inside the netset — i.e. at that snapshot there was
   no step-1 合格 row anywhere in the TSVs outside step-2 flip records. Step-1's chunk-lane
   intermediate verdicts therefore left **zero** 合格 residue in the ledgers.
2. **Post-netset batch flips (2,076 rows)** — verified per ledger below by explicit flip VA
   lists and/or continuous pre→post count chains in S2-BATCH-*-STATUS.md.

Why the manager's ~380 "un-itemised" rows *look* stale: **427 netset rows** rest on RA-FULL
coordinator-bookkeeping PASS lists or whole-file derivations (BATCH-1/3) rather than on an
explicit per-batch flip list, and were backfilled into the TSVs by S2-RECONCILE-LEDGERS.
Flips change the verdict column only, so their field-8 basis texts are still the step-1
texts — several of which read as substitution judgements (e.g. G294's rapier bases). The
records behind them are real (RA-FULL per-item lists, extracted mechanically and
count-verified by the predecessor; RR certifications post-RV#2), but they are not itemised
as flip lists in STEP2-STATUS.md's per-file section. Population by ledger: G069 80, G067 76,
G008 62, G061 49, G072 37, G068 37, G308 34, G294 23, G353 18, G312 11 (= 427; the ~380
estimate differs only in where the boundary is drawn).

## (i) Per-ledger table

| Ledger | 合格 total | Step-2 covered | Residue a | Residue b | Residue c | Coverage basis |
|---|---|---|---|---|---|---|
| S026 | 800 | 800 | 0 | 0 | 0 | CA slices 1–32 × 25 (BATCH-50…58, CA-8…15-FIN, F3BLK-CA-16…32); continuous pre/post chains 0→25→…→800; every VA in ledger-naming batch/W3 files |
| S003 | 553 | 553 | 0 | 0 | 0 | Netset 198 (BATCH-5 TESCORE/TESCOMP 50, NEXT 148) + 355 post-netset (BATCH-37…60R NEXT8–15, NEXT16–27 files, TRIAD-FIX 4, FLAGGED4 4); chains spot-verified 288→308→310→333→334→335→359→439→476→484→495→504→526→532→553; every delta VA in ≥2 ledger-naming files, none single-source |
| S052 | 429 | 429 | 0 | 0 | 0 | BATCH-59 RTTI; flip_vas.txt set-equality with ledger 合格 VAs verified exactly (429 = 429, both differences empty) |
| S038 | 423 | 423 | 0 | 0 | 0 | BATCH-F004 422 (RA-F004-1/2 audit_results.json union set-equality verified exactly) + 1 file-scope row via BATCH-11 (below) |
| G069 | 156 | 156 | 0 | 0 | 0 | Netset 155 (NISTREAM/NISKIN/NIOBJECTNET/NIGEOMETRYDATA scopes) + LOADSAVE-T1-3: 008515e0, 155→156 |
| G067 | 143 | 143 | 0 | 0 | 0 | Netset 138 (IMGCONVERT 45 via BATCH-13; NIAVOBJECT 29; NISKIN 19; NIOBJECTNET 16; NIGEOMETRYDATA 29) + LOADSAVE-T1-2 00849ce0 (138→139) + T2-2 4 rows (139→143) |
| G008 | 103 | 103 | 0 | 0 | 0 | IMAGESPACE 51 (BATCH-1 whole-file) + SHADOWSCENE 52 (RR 33 + RA-FULL bookkeeping 11 + BATCH-25 8) |
| G145 | 97 | 97 | 0 | 0 | 0 | Netset 88 (S2-V-HKPGPMESH 29, BATCH-30 32, BATCH-32 1, BATCH-35 26) + BATCH-36 5 + BATCH-39 4 |
| G072 | 92 | 92 | 0 | 0 | 0 | Netset 70 (PARTICLE: BATCH-6 20, bookkeeping 37, BATCH-15 8, BATCH-22 4, BATCH-29 1) + BATCH-43 10 (70→80) + BATCH-44 6 (80→86) + BATCH-46 1 (86→87) + LOADSAVE-T1-3 4 (87→91) + T2-3 1 (91→92) |
| G061 | 83 | 83 | 0 | 0 | 0 | NICONTROLSEQ 16 (BATCH-10; incl. 008af1e0 on S2-V spot-check PASS) + ANIMCTL 67 (RA-FULL bookkeeping 49 + RR 11 + BATCH-16 7) |
| G068 | 51 | 51 | 0 | 0 | 0 | Netset 47 (NIAVOBJECT 29, NIOBJECTNET 18) + LOADSAVE-T1-2 4 rows (47→51) |
| G294 | 48 | 48 | 0 | 0 | 0 | Post-RV#2 re-earn complete: RR-HKPWORLD 9 (6 VA + 3 data rows) + RA-HKPWORLD-FULL bookkeeping 23 + BATCH-17 HKPWORLD-FIX2 16 |
| G308 | 42 | 42 | 0 | 0 | 0 | MOPP: RA-MOPP-FULL bookkeeping 34 (RV#3 netted) + BATCH-20 3 + BATCH-24 4 + RR-MOPP 1 |
| G051 | 34 | 34 | 0 | 0 | 0 | RR-TESOBJREFR 34 exactly; overrule row 008f9cf0 verified still 関数がない未実装 |
| G060 | 26 | 26 | 0 | 0 | 0 | Netset 1 (BATCH-29) + LOADSAVE chain 1→10 (T1-1, 9 listed) →14 (T1-2, 4 listed) →22 (T2-1, 8 listed) →26 (T2-2, 4 listed) |
| G353 | 19 | 19 | 0 | 0 | 0 | BATCH-1 BHKRIGID (18 ledger-derived + 1 nibsplinebasis row 008cbd70) |
| G312 | 18 | 18 | 0 | 0 | 0 | MOPP: bookkeeping 11 + RR 4 + BATCH-20 3. Marker rows 00e0ab60 and 00e0ac80 both 合格 per RA-MOPP-FULL list — the 21-vs-20 discrepancy was in the old flip bookkeeping, not the proof (predecessor) |
| G350 | 13 | 13 | 0 | 0 | 0 | BATCH-8 INI CRC32 00a291a0 (1) + BATCH-11 token_reader 12 (explicit VA list) |
| S017 | 8 | 8 | 0 | 0 | 0 | BATCH-2 SAVE 8 |
| S011 | 6 | 6 | 0 | 0 | 0 | BATCH-4 DAMAGE 4 + BATCH-9 BARTER 2 (the 5 PASS-string rows in S011 are separate, below) |
| G023 | 3 | 3 | 0 | 0 | 0 | RNG (S2-V-RNG) |
| S023 | 3 | 3 | 0 | 0 | 0 | BSA (S2-V-BSA) |
| G073 | 2 | 2 | 0 | 0 | 0 | LOADSAVE-T1-3 00ac6210 (0→1) + T2-3 00abfb50 (1→2) |
| S002 | 2 | 2 | 0 | 0 | 0 | BATCH-5 S002 deps (0043bd80/0043bd30, TESCORE/TESCOMP scope) |
| S016 | 2 | 2 | 0 | 0 | 0 | BATCH-2 SAVE 2 |
| G001 | 1 | 1 | 0 | 0 | 0 | LOADSAVE-T1-2 00ac00d0 (0→1) |
| G004 | 1 | 1 | 0 | 0 | 0 | BATCH-1 BHKRIGID layout data row (line 14) — see caveat below |
| G030 | 1 | 1 | 0 | 0 | 0 | SLOPE (S2-V-SLOPE), row 00a062a0 |
| G074 | 1 | 1 | 0 | 0 | 0 | LOADSAVE-T2-3 008a39f0 (0→1) |
| **Total** | **3,160** | **3,160** | **0** | **0** | **0** | |

All other 406 ledgers: 0 合格 (verified in Stage 1 census).

## (ii) Residue row lists by class

- Class (a) legitimate step-1 PASS: **none.** No current 合格 row traces to the step-1 final
  reconciliation; the audit's official pass population lives in the ledgers under the
  separate `PASS` verdict string (19 rows, below), not under 合格.
- Class (b) stale step-1 verdict: **none.** Proven by the pre-backfill snapshot: exactly 70
  合格 rows existed then, every one inside the step-2 netset; every later 合格 row was added
  by a named post-netset batch flip (chains/lists above).
- Class (c) error: **none.** Every flip I sampled resolves to an explicit batch list, an RA
  per-item PASS list, an RR certification, or a count-verified whole-file derivation.

### Caveats (covered, but the ledger text on its face contradicts the verdict)

Flips rewrite only field 5, so these data rows keep step-1 basis texts that read as
divergent under a 合格 verdict. The PASS judgements live in the cited lane records, not in
the TSVs — a reader of the TSV alone cannot see them:

- **S038 file-scope row (VA "-")** — the brief's "+1 over BATCH-F004's 422". NOT flipped by
  F004 (explicitly pre-existing there). Flipped by **BATCH-11 item 1** (INI defaults data
  scope) on S2-V-INI §1 re-audit (mechanical diff of the 422 pairs: 0 missing / 0 differing
  f32-exact), after BATCH-8 had held it back. Its field-8 still says 271 of 422 pairs differ
  or are missing — that is the pre-fix step-1 text.
- **G004 line 14** (bhkrigidbody layout data row) — BATCH-1 BHKRIGID; field-8 begins
  "NOT OFFSET-EQUIVALENT — the two layouts are different data formats".
- **G294 lines 86/87/89** (hkpworld.cpp data rows) — RR-HKPWORLD data rows; field-8 texts
  describe rapier-layout divergence. (The 4th G294 data row, hkpphysicssystem.cpp VA "-",
  was NOT flipped and is not 合格 — verified.)
- **G008 line 407** (imagespacemanager.cpp data row) and **G353 line 79** (bhkrigidbody.cpp
  data row) — BATCH-1 IMAGESPACE / BHKRIGID data rows, same text-staleness pattern.

### Special-attention answers (brief item 4)

- **G008**: the 51 over SHADOWSCENE's re-earned 52 are the IMAGESPACE rows sharing the
  ledger (BATCH-1 whole-file scope: 37 missing + 13 divergent + 1 data), not SHADOWSCENE.
- **G294 / G308 / G312 / G350 / S017 / S011 / small ledgers**: compositions in the table;
  all rest on named records (RA-FULL bookkeeping + RR for the Havok/MOPP scopes, BATCH-1/2/4/5/8/9/11
  and S2-V lanes for the rest). G051's 34 = RR-TESOBJREFR's 34 exactly.
- **G067**: 143 = IMGCONVERT 45 (BATCH-13) + NIAVOBJECT/NISKIN/NIOBJECTNET/NIGEOMETRYDATA 93
  (netset) + LOADSAVE 5. No unexplained IMGCONVERT surplus.

## PASS-labelled rows (brief item 5)

19 rows with field 5 == `PASS` (≠ 合格, not in the 3,160): S011 ×5 (0x00581770, 0x005851e0,
0x00585330, 0x005853d0, 0x005854e0), G061 ×3 (all VA "-": nicontrollersequence.cpp ×2,
nipathinterpolator.cpp ×1), G062 ×3 (007ff810, 008c1450, "-"), G068 ×3 (008181c0, 00823eb0,
0083faa0), G060 ×2 (008cc780, 008ccb20), G001 ×1 ("-", nipsysrotationmodifier.cpp),
G007 ×1 (00b46590 — the standing PASS re-established per AUDIT-STATUS rule-guard record),
S016 ×1 (006cd5d0). Verified mechanically: no PASS row's VA coincides with a 合格 row's VA
in the same ledger, and the census counts field 5 == 合格 only, so none is double-counted.

## (iii) Bottom line

- Corrected 合格 total if class-(b) rows were reverted: **3,160 − 0 = 3,160 (unchanged).**
- Ledgers needing verdict edits: **none.**
- Optional (coordinator's call, not a count issue): annotate the field-8 text of the 7
  data/dash rows listed under Caveats so the TSVs stop contradicting their own verdicts,
  and consider itemising the 427 bookkeeping/derived rows in STEP2-STATUS.md's per-file
  section so the next recount does not re-raise them as suspected residue.

## Log
- 11:38 lane started; status file created.
- 11:40 Stage 1 census verified: 3,160 total, 29 ledgers, counts identical to brief.
- 11:44 Predecessor netset located and re-verified (1,084/1,084 still 合格; snapshot = 70, all in netset).
- 11:47 S052/S038 set-equality proofs done; LOADSAVE/G072/G067/G068 chains closed.
- 11:50 BATCH-11 record resolves the S038 file-scope row; PASS rows verified disjoint.
- 11:52 Deliverable written. DONE.
