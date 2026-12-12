# S2-REPAIR-ROUND3-APPLY — STATUS: COMPLETE (all edits applied, delta proof exact)

Lane: S2-REPAIR-ROUND3-APPLY (VM ledger-repair lane). Date: 2026-12-06.
Mandate: apply repair round 3 **Parts 1 and 2 ONLY**, exactly as prepared in
S2-REPAIR-ROUND3-PREP-STATUS.md. Part 3 is evidence for a later ruling —
NOTHING from Part 3 will be applied.

## Plan / stages
1. [done] Backup: all files to be touched (ledger-G353.tsv,
   ledger-G069.tsv, step2-scratch-f4-model-prep/slice_table.tsv; wider
   435-ledger backup set per prep checklist also acceptable) into
   step2-scratch-repair-round3-apply/backup/ + SHA-256 manifest, BEFORE
   the first edit.
2. [done] Before-census from raw per-item records over all 435 ledgers
   (FNR>1, field 5). DELTA-based proof (concurrent lane S2-BATCH-F4-M5
   may flip 2 rows in ledger-G022: 合格 +2 / 未実装 −2):
   required deltas attributable to THIS lane: 現代化層 −2,
   関数がない未実装 +2, 合格 0 (any 合格 delta must be exactly the
   batch's +2 in G022, verified by file), total rows 0.
3. [done] Edits, each preceded by (file, FNR, VA) triple + verbatim
   current-text assertion against the prep table; mismatch = STOP that
   edit, record, continue with others:
   - ledger-G353.tsv FNR 28 (VA 0082e4f0): f2, f3, f5, f6 (SIG fix +
     INSERT + APPEND), f8 APPEND annotation.
   - ledger-G069.tsv FNR 217 (VA 00840610): f2, f5, f6 WHOLE replacement,
     f8 APPEND annotation; f3 UNCHANGED.
   - slice_table.tsv: line 8 field 1 `M5` → `M7`; append true-M5 row;
     append IDENT §5 correction block as `# `-prefixed trailing notes
     (fallback home per prep if tooling rejects comments).
4. [done] Diff audit: changed set exactly {ledger-G353.tsv (1 row),
   ledger-G069.tsv (1 row), slice_table.tsv}. Post-checks: exactly one
   `M5` and one `M7` slice row; G353:28 / G069:217 field 5 read back as
   関数がない未実装.
5. [done] After-census + delta proof. Any delta beyond the permitted set:
   STOP, record, report (restore from backup only if caused by my edits).

## Log
- 2026-12-06 02:45 JST: lane started; prep record read in full.
- Backup complete BEFORE first edit: all 435 ledger TSVs + slice_table.tsv
  (436 files) in step2-scratch-repair-round3-apply/backup/, SHA-256 manifest
  backup-sha256.txt written and verified (`sha256sum -c` clean).
- Before-census (raw per-item records, FNR>1, field 5; script
  step2-scratch-repair-round3-apply/census.py, output census-before.txt):
  matches the prep baseline exactly.

## Edits applied (3/3, none skipped)
All pre-edit assertions passed on the first attempt: (file, FNR, VA) triples
and every current field matched the prep table verbatim (incl. full current
f6 texts on both rows, f5 == 現代化層 on both, slice line 8 field 1 == `M5`
with the §E rows field). New texts were extracted programmatically from the
prep record itself (backtick-quoted verbatim strings / `> `-quoted IDENT §5
block) — no hand retyping. G353 f6 additionally passed a structural
decomposition check (new SIG + INSERT ASN + old remainder verbatim + APPEND).
- **ledger-G353.tsv FNR 28 (0082e4f0) APPLIED**: f2 → `??1NiNode@@UAE@XZ`;
  f3 → `src/gamebryo2.2/corelibs/nimain/ninode.cpp`; f5 → 関数がない未実装；
  f6 SIG fix + INSERT vtable-reset + APPEND array-vtable/base elements
  (prep verbatim); f8 prep `[REPAIR ROUND-3: …]` annotation appended.
  f1/f4/f7 unchanged.
- **ledger-G069.tsv FNR 217 (00840610) APPLIED**: f2 →
  `??1NiTriStripsData@@UAE@XZ`; f3 UNCHANGED (verified byte-identical to
  backup after edit); f5 → 関数がない未実装； f6 WHOLE-trace replacement
  (prep verbatim); f8 prep annotation appended. f1/f4/f7 unchanged.
- **slice_table.tsv APPLIED**: line 8 field 1 `M5` → `M7` (no other field of
  that line changed); true-M5 row appended after the M6c line (prep verbatim,
  7 fields); IDENT §5 correction block appended as 13 `# `-prefixed trailing
  note lines (prep's primary home — no fallback substitution needed; the raw
  block in the prep file is 13 consecutive `> ` lines, extracted whole and
  key-phrase-verified). Part 3: NOTHING applied.

## Diff audit
Byte-compare of all 436 backed-up files vs live tree: changed set is EXACTLY
{ledger-G353.tsv, ledger-G069.tsv, slice_table.tsv} — no other file differs
(in particular ledger-G022.tsv is byte-identical to backup: the concurrent
S2-BATCH-F4-M5 flips had not landed during this lane's window).
Line-level diffs: G353 = 1 row replaced (2 diff lines); G069 = 1 row replaced
(2 diff lines); slice_table = 1 line modified + 14 lines added (1 M5 row +
13 note lines) = 16 diff lines. Ledger line counts unchanged (G353 85,
G069 456); slice_table 11 → 25 lines. Both edited ledger rows keep exactly
8 fields.

## Post-edit spot verification (19/19 PASS)
Both rows re-read from disk: f2/f3/f5 exact; f6 character-for-character equal
to the prep's proposed verbatim strings; f8 ends with the prep annotation
verbatim; G069 f3 byte-identical to backup. Slice table: exactly one `M5`
row (the new Ni-family row, verbatim) and one `M7` row (carrying the §E row
set); no `M5` row carries the §E set; 13 `# ` note lines present.

## Census proof (DELTA-based, vs this lane's own before-census)
| class | before | after | delta | required |
|---|---|---|---|---|
| 現代化層 | 51,123 | 51,121 | **−2** | −2 ✓ |
| 関数がない未実装 | 23,073 | 23,075 | **+2** | +2 ✓ |
| 合格 | 5,793 | 5,793 | **0** | 0 attributable to me ✓ (batch +2 in G022 not yet landed — verified by file: G022 byte-identical to backup) |
| 関数あるが中身が違う | 654 | 654 | 0 | 0 ✓ |
| データ差異 | 286 | 286 | 0 | 0 ✓ |
| 移植側にのみ存在 | 238 | 238 | 0 | 0 ✓ |
| SPLIT-FOLDED | 226 | 226 | 0 | 0 ✓ |
| PASS | 19 | 19 | 0 | 0 ✓ |
| NOT-YET-READ | 4 | 4 | 0 | 0 ✓ |
| (no field 5) | 11 | 11 | 0 | 0 ✓ |
| TOTAL rows | 81,427 | 81,427 | **0** | 0 ✓ |

No out-of-band delta appeared; no restore was needed. Artifacts:
step2-scratch-repair-round3-apply/{backup/, backup/backup-sha256.txt,
apply.py, census.py, census-before.txt, census-after.txt}.
