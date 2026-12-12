# S2-CORR-06-STATUS — correction lane CORR-06 (step 2, 手順⑦の②) — FINAL

- Run: 2026-12-07 19:07– JST. VM only, ledger reflect only.
- Owner pre-authorization applied (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred in this lane.
- Reflect dir: step2-verify-coord/ledger-reflect-75/ — backup-before/ledger-G008.tsv.corr06-pre, reflect_corr06.py, change_log_corr06.tsv (full before/after per field), reflect_corr06.log.
- No port code modified in any tree. Nothing pushed.

## The revert — DONE

| row | chunk | canon file | before | after |
|---|---|---|---|---|
| 00ae2490 | ledger-G008 | src/bsshader/shadowscenenode.cpp | 合格 | 関数あるが中身が違う |

Basis (cited in the row's appended note and in change_log_corr06.tsv):
- RA-59 re-grounded the body (process_target_if_eligible, crates/fo3_render/src/shadow_scene.rs:2757) element-for-element, but flagged its two callee results as field-modelled (test_accepts / check_passes).
- CORR-05's producer investigation (S2-CORR-05-STATUS.md, ledger-reflect-73) proved NO PRODUCER exists: both fields are Default-false bool fields, never assigned anywhere in the integrated tree; the function has no caller; one canon callee's own ledger row (00c47150, ledger-G347) is itself unimplemented.
- Coordinator ruling: field modelling is acceptable only when a producer computing the canon callee's trace exists on the path — it does not here, so the row's behaviour is not reproduced end-to-end and the pass falls.
- Disposition accuracy: the body exists in the tree; its trace does not close — hence 関数あるが中身が違う, not 未実装.

Field preservation (machine-checked in-run, re-verified independently after):
- Machine diff vs the corr06 backup: exactly 1 row changed (00ae2490); only fields [4, 7] (0-based indices: verdict + difference) moved.
- CORR-05's corrected port_location (field 3), canon trace (field 5) and port_trace (field 6) preserved verbatim; the difference field (field 7) kept its full CORR-05 text as a prefix and only gained the appended CORR-06 false-pass finding.

## Recount (fresh census over audit/chunks/ledger-*.tsv, verdict = field 5)

In-run recount (reflect_corr06.log) and a separate independent recount after the run agree exactly:

- 合格 (PASS): **7,575 → 7,574, delta exactly −1** — nothing else moved except the target class.
- 関数あるが中身が違う: 577 → **578** (+1, this row).
- All other verdict counts unchanged （現代化層 51,106 / 関数がない未実装 21,379 / データ差異 286 / 移植側にのみ存在 238 / SPLIT-FOLDED 226 / PASS 19 / バグ修正済み 6 / NOT-YET-READ 4 / header 'verdict' 435); total rows 81,851 → 81,851.
- Per-file census after: shadowscenenode.cpp = 合格 53 + 関数あるが中身が違う 1 + 現代化層 1 (55 rows; before: 54 合格 + 1 現代化層).

### Baseline discrepancy vs the brief (recorded, not silently absorbed)

The brief required "7,572 → 7,571". The live pre-reflect census was **7,575**, not 7,572: the parallel lane ledger-reflect-74 / MG-28 (chunk G072) landed after the brief was written and flipped 3 rows （関数がない未実装 → 合格； its own log states "global PASS before: 7572 / after: 7575 / flipped rows: 3: 00ad16b0, 00ad16f0, 00ad1770", niparticleinfo.cpp). G008 itself was verified untouched by that lane (its only diff vs the CORR-05 backup is CORR-05's own 5 record corrections). Following the CORR-04 precedent, the reflect asserted the exact **delta −1** against the actual live baseline; the first script run's hard-coded 7,572 assertion aborted before any write (no backup taken, ledger untouched), the script was corrected to the delta assertion with the discrepancy logged, and the re-run completed. Final PASS is therefore **7,574**, not 7,571 — the +3 difference is the brief's stale baseline, not a reflect error. The coordinator's global rollup should use 7,574 as of this reflect (subject to any later parallel landings).

## Completed-file records

- shadowscenenode.cpp **leaves the completed list** — its completion depended on row 00ae2490 (previously 54 合格 + 1 現代化層； now 53 合格 + 1 中身が違う + 1 現代化層, so it no longer qualifies).
- **Completed count: 60 → 59** (per the brief's count basis).
- Recorded in change_log_corr06.tsv for the coordinator to fold in. STEP2-STATUS.md itself was not edited by this lane (coordinator-owned; CORR-04 precedent) — note STEP2-STATUS.md already carries the coordinator's dispatch note anticipating exactly this correction (60 → 59, shadowscenenode leaving the list).
- Port code stays untouched everywhere.

## For the coordinator

1. Revert landed and independently recounted: PASS delta exactly −1 (live 7,575 → 7,574), completed 60 → 59.
2. The implementation/wiring of the two missing computations (including canon callee row 00c47150) is outside this lane — per STEP2-STATUS.md it is already dispatched separately (VV-60); when it lands and is verified, row 00ae2490 can be re-judged on a closed trace.
