# S2-MECH-CENSUS-3 — STATUS

Lane: S2-MECH-CENSUS-3 (VM-only READ-ONLY census, NO implementation, NO ledger edits)
Started: 2026-12-06 08:58 JST. PC: NOT touched (owner gaming, PC banned).
Scratch: ~/workspace/openfallout3/step2-scratch-mech-census-3/ only.
Deliverable: step2-scratch-mech-census-3/SPEC.md

## Verified at start
- Exe MD5 cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe)
- Denominator RECONCILED exactly from live ledgers (435 ledger-*.tsv):
  合格 6,725 / 関数がない未実装 22,227 / 関数あるが中身が違う 584 /
  データ差異 286 → remaining work rows = 22,227+584+286 = **23,097** ✓
  (現代化層 51,107, 移植側にのみ存在 238, SPLIT-FOLDED 226, PASS 19,
  NOT-YET-READ 4 are NOT in the 23,097 — matches STEP2-STATUS rollup.)

## Method
- Reuse MECH-CENSUS-2 capstone sweep (sweep_all.json) for VAs already
  computed; fresh-sweep only new/data rows.
- Cluster remaining rows by normalised skeleton; for each candidate
  family ≥15 rows measure: rows, shape uniformity, IDENTITY-EVIDENCE
  fraction (binary-grounded owner/placement — the SHORT-3 lesson),
  placement crate/module, seam prerequisites.
- Exclusions (brief): SHORT, THUNK-JMP, OPADAPT, INI2, APPEND, CMDVEC,
  DELDTOR, HAVOKGET, SEHGSC, GEN-SETTERS, GEN-DTORCORE, GEN-THUNK,
  RTTI initializers, INI F004, F4 N/M series, S001/S026 chains,
  + in-flight ID16.

## Progress — ALL DONE (2026-12-06 09:1x JST)
- [x] Exclusion VA sets collected from lanes' own scratch; disjoint union 1,042; clean set 22,055 (23,097 − 1,042 ✓)
- [x] Clustering: first-ret sweep (reused CENSUS-2) + **full-body re-sweep** (method correction: first-ret skeletons are prefixes for branchy bodies — caught OPCALL 210 and LAZYFLOAT 13 as false families)
- [x] Identity evidence measured per family (Tier A real-method-name fraction + operand-level sample trace↔binary agreement + seam = callee-is-work-row counts)
- [x] SPEC.md written: step2-scratch-mech-census-3/SPEC.md (+ family_rows.json VA lists, census3.py/fullbody.py/analyze3-5.py)

## Headline results
- Candidate families: **454 rows** in 10 families; expected yield **~280 flips** at measured confidences.
  Top: SHORT-4 wave 147 (BITGET 61 / NULLGET 23 / CMPGET 19 / RANGESET 17 / FLOAD 14 / FLAGSET 13; seam-free, sample agreement 100%, Tier A low but GEN-ACC stand-in-model precedent), INIT4 13 (VECINIT sibling, conf 0.90), CREATEWRAP 58 (Tier A 39–45%, ctor-seam-gated → ~32), SCRIPTCTX 48, GUARDCMP 77 (split-block risk measured → PREP-first, ~31), REGCALL 36, VTWRAP 24, PREDWRAP 19, PACK3CALL 17, GLOBAL2CALL 15.
- DATA-LAYOUT (データ差異 286): not code — 281 rows VA `-`, Tier A 91%; separate hand-transcription queue (~200).
- Negatives proven with full bodies: OPCALL (18/210 bodies close), LAZYFLOAT (prefix artefact), SEH-prologue clusters, ctors 857, Havok 1,591, wider SHORT-4 pool 1,023 rows/515 distinct skeletons = bespoke.
- Reconciliation: 23,097 = 1,042 exclusions + 22,055 clean; clean = 18,269 complete bodies + 3,786 no-body. INI2/THUNK-JMP/OPADAPT/S026 residuals ≈ 0 (already flipped).
