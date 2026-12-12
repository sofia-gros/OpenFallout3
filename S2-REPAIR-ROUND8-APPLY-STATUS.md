# S2-REPAIR-ROUND8-APPLY — STATUS — COMPLETE

Lane: apply repair round 8 to step-1 audit ledgers, exactly per ~/workspace/openfallout3/step2-scratch-repair-round8-prep/SPEC.md. VM-only, no PC access. Scratch: step2-scratch-repair-round8-apply/ (census.py, apply.py, diffcheck.py, census-before.txt, census-after.txt, backup-before/ with TIMESTAMP.txt = 20261206-004130).

## Result: ALL 5 spec'd edits applied — 7 changed fields across 4 ledger files. Verdicts and counts provably unchanged. No spec mismatch encountered (every row matched the SPEC's quoted current content exactly, so nothing was forced).

### Edits applied (machine diff, backup vs current — full before/after)
1. **ledger-G345.tsv:204 (00849700) f6:** `… = (int)&DAT_0109df2c ; VAR AT_011f4ab4 ; ASN AT_011f4ab4 = 0` → `… = (int)&DAT_00e237f0 ; VAR AT_0108f4ac ; ASN AT_0108f4ac = 0`. **f8:** distinguishing-element phrase now ends `= (int)&DAT_00e237f0`.
2. **ledger-G345.tsv:203 (008496f0) f6:** `ASN m_p = (int)&DAT_0109df2c ; VAR AT_011f4ab4 ; ASN AT_011f4ab4 = (int)this` → `ASN m_p = (int)&DAT_00e237f0 ; VAR AT_0108f4ac ; ASN AT_0108f4ac = (int)this`. **f8:** phrase now `ASN m_p = (int)&DAT_00e237f0`.
3. **ledger-G072.tsv:348 (00acd640) f6:** `SIG void* __cdecl FUN_00c2d170() ; RET &g_01202778` → `… ; RET &DAT_0116ee70`.
4. **ledger-S014.tsv:52 (00625ae0) f6:** tail `RET Current_625ae0(pThis)` → `IF(pThis->field0C) ; RET pThis->field0C->field04 ; ENDIF ; ASN DAT_0116d104 = 0 ; RET DAT_0116d104` (SIG unchanged; post-clear reload kept as spec'd, not simplified to RET 0).
5. **ledger-G020.tsv:268 (0076ff90) f6:** tail `RET GetBaseNode()` → `VAR slot ; ASN slot = *(fs:[0x2c] + DAT_01179af4 * 4) ; IF(pThis == slot->field24c) ; RET slot->field248 ; ENDIF ; IF(pThis->field5c) ; RET pThis->field5c->field14 ; ENDIF ; RET 0` (SIG + first-person head unchanged).

No field-2 renames, no other rows, no other fields — per scope.

## Gate proof (binding census + diff)
- Backups: the 4 touched ledgers copied timestamped (20261206-004130) into step2-scratch-repair-round8-apply/backup-before/ BEFORE any edit.
- Apply was mechanical (apply.py): every row validated first (line, VA key, field 5 = 関数がない未実装， field 6 byte-equal to the SPEC's quoted current text, field-8 phrase present exactly once for §1/§2) — all 5 validated; any mismatch would have aborted before any write. Resulting field 6 re-asserted byte-equal to the SPEC's proposed text for each row.
- Before census: TOTAL ROWS 81416; 合格 6725; 関数がない未実装 22227; 現代化層 51107; 関数あるが中身が違う 584; データ差異 286; 移植側にのみ存在 238; SPLIT-FOLDED 226; PASS 19; NOT-YET-READ 4; verdict-sequence SHA256 2c1f95d658e462b189b51a79256a5cfb28310f116bf142881ee627dadcad4091; 435 files; 11 pre-existing continuation lines. (Identical to round 7's after-census — ledgers were in the expected state.)
- After census: **census-after.txt is byte-identical to census-before.txt** (cmp: IDENTICAL) — same totals, same per-verdict counts, same verdict-sequence hash, same per-file row counts, same 11 continuation lines.
- Machine diff (diffcheck.py, backup vs current, all 4 files): line counts unchanged; exactly **7 changed fields**, precisely the spec'd set — G345:203 {f6,f8}, G345:204 {f6,f8}, G072:348 {f6}, S014:52 {f6}, G020:268 {f6}; **field 5 (verdict) changed in ZERO rows**.
- Expected census delta per SPEC: 合格 0, total 0 — **observed: 0 / 0.** ✅
