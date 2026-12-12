# S2-TRIAGE-01 STATUS — sorting / wave plan (手順⑦の②)

Lane: TRIAGE-01 (sorting only — no port code modified, no ledger flipped, no row judged)
Started: 2026-12-07 18:40 JST
Target: classify ALL remaining files (合格 7,568 / 残り 22,339 rows; completed 57/1,267 files per coordinator brief) into WAVE-F / WAVE-C / WAVE-H + WAVE-F thick bundles (100+ rows).

## Method
- Fresh recount of audit/chunks/ledger-*.tsv (all chunks, .bak excluded): remaining = verdict in {関数あるが中身が違う, 関数がない未実装, データ差異}.
- Draft evidence: step2-verify-coord/file_landscape.json (census dispositions per file).
- Canon body sizes: parsed from f3_decomp `// @fnv 0xVA` annotations (lines to next @fnv) — canon-derived, NOT ledger spans (ledger spans known to overstate).
- Risk flags per row from canon_trace/difference text: DAT_/str_/PTR_ globals (unproven constants/strings), float/double literals, NiSprintf/sprintf/format-% rows, canon body >200 lines, VA absent from canon file.
- In-flight exclusion (per brief): bsshaderproperty, bsstrippsysdata, tallgrassgroup, niparticleinfo, bsdistanttreeshader, niplane, nicolor, hkgpmesh, tallgrassshaderproperty, hkclass, nimemstream + completed files (fresh target = 0).

## Progress
- 18:40 sources inspected: landscape = 1,248 files w/ target rows (2026-12-07 05:45 snapshot); assignments.tsv read; canon @fnv format confirmed.
- Running full classification script in triage-01/ …
- ~18:52 classification v1 discarded: canon-absent proxy via @fnv only was wrong (staging files use @f3 / FUN_<va>); v2 parses @fnv+@f3+FUN_ markers and text-presence for absence. Float flag narrowed to literals only (per brief wording).
- ~19:00 DONE. Results (fresh recount, live ledger):
  - WAVE-F: 57 files / 75 rows — only ONE bundle possible (WAVE-F-01, 75 rows).
  - WAVE-C: 349 files / 3,452 rows — bundled WAVE-C-01…26 in bundles.tsv, mildest-risk first; first 11 are single large fully-drafted staging files (101–346 rows each).
  - WAVE-H: 793 files / 18,591 rows (incl. ≈11,165 landscape-drafted rows trapped in mixed files with holds).
  - INFLIGHT-EXCLUDED: 19 files / 134 rows.
  - Reconciliation: fresh remaining 22,252 vs brief 22,339 — diff 87 = 3 concurrent flips (合格 7,568→7,571 during the run) + 19 PASS-verdict rows + 65 rows of the established 29,907 now carrying reclassified verdicts (documented census drift / 66-row gap family). Not forced.
  - Special: 247 files carry データ差異 rows; 34 files SPLIT-FOLDED; 43 files port-only — see triage-01/special_disposition_files.tsv + SUMMARY.md reasoning.
- Outputs: triage-01/{SUMMARY.md, triage.tsv, triage.json, bundles.tsv, special_disposition_files.tsv, triage.py}.
