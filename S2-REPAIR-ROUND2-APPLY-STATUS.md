# S2-REPAIR-ROUND2-APPLY — STATUS: COMPLETE (2026-12-06, VM)

Applied coordinator-approved REPAIR-ROUND2-PREP edit table E1–E21 with
binding rulings. Trace/annotation/key-text ONLY — zero field-5 changes
(asserted per edit in-script and re-verified in the diff audit).
Backups: ALL 435 ledger TSVs + S2-F4-MODEL-PREP-STATUS.md +
S2-REPAIR-PREP-STATUS.md + slice_table.tsv in
step2-scratch-repair-round2-apply/backup/ + backup-sha256.txt
(438 entries), taken BEFORE the first edit.
Scripts/logs: step2-scratch-repair-round2-apply/ (apply.py,
apply-log.json, prep-record-log.json, census-before.json).

## E16 GATE — PASSED, option (i) applied
Own capstone spot-disassembly (exe MD5 cca1519163124089e768cfe336c416a5):
body at 0x00abbc00 = `push esi; mov esi,[esp+8]; push esi;
call 0x8d0e00; mov ecx,esi; call 0x82b560; pop esi; ret 4` — exactly the
ARB facts (0x008d0e00 NiPSysModifierCtlr::LoadBinary + 0x0082b560
ResetStreamState). Vtable 0x00e8c224 slot +0x4c contains 0x00abbc00 and
it is the ONLY raw pointer occurrence of that VA in the exe. No element
contradicted → G072:66 re-keyed 00aaa050 → 00abbc00 with the full
PASS-basis annotation; paired cross-ref annotation appended at
G349:174. Post-check: exactly ONE row in G072 is keyed 00aaa050 in any
spelling — the FNR-548 BSMultiBoundNode row (`0x00aaa050`).

## Census (top-level audit/chunks/ledger-*.tsv, FNR>1, raw records)
| class | before | after | delta |
|---|---|---|---|
| 合格 | 5,793 | 5,793 | 0 ✓ |
| 関数がない未実装 | 23,073 | 23,073 | 0 |
| 現代化層 | 51,123 | 51,123 | 0 |
| 関数あるが中身が違う | 654 | 654 | 0 |
| データ差異 | 286 | 286 | 0 |
| 移植側にのみ存在 | 238 | 238 | 0 |
| SPLIT-FOLDED | 226 | 226 | 0 |
| PASS | 19 | 19 | 0 |
| (no field 5) | 11 | 11 | 0 |
| NOT-YET-READ | 4 | 4 | 0 |
| TOTAL rows | 81,427 | 81,427 | 0 ✓ |
IDENTICAL in every class. (Before-census independently confirms the
coordinator's 5,793; the prep's 5,779 was stale.)

## Diff audit
Changed ledger rows (file: FNRs) — S018:228, G018:123, S009:520,
S020:33+60, S024:339, G059:2, S013:341, G348:185, S021:169,
G072:66+222, G345:160, S003:436, G022:53, S023:191, G021:140,
G349:174 = **20 rows in 16 ledger files**, plus the 2 prep-record
files and slice_table.tsv. NOTE: the prep checklist headline says
"17 ledger files" but its own enumeration lists exactly these 16 —
the changed set equals the enumerated set exactly; no extra or missing
change. Every changed row: 8 fields, field 5 byte-identical to backup.
No row outside the table changed in any file; line counts unchanged.

## Edits applied (all 21; per-edit file SHA-256 in apply-log.json)
- E1 S018:228 (6 vtable ASN inserts + Actor base-call append) +E20 caveat
- E2 G018:123 (6 vtable ASN inserts + MobileObject base-call append) +E20
- E3 S009:520 (15 vtable ASN inserts + tail append: +0x1dc reset/NiFree,
  list head, 3 decrefs, element array, base) +E20
- E4 S020:33 whole-f6 = two destroy_buffer calls (+0x28 then +0x18)
- E5 S020:60 interleaved tail append (8 elements); verified the append
  contains NO FUN_007a7070 and NO 007a1b90 element
- E6 prep-record: A6 steps 5–9 replaced with the interleaved-tail text;
  slice-plan line in the same file and slice_table.tsv M4b note
  corrected to "S020:60 has NO base-destroy call; it does not invoke
  the M4a S020:33 destroy (S2-F4-M4B-IMPL + S2-RA-F4-M4B adjudication)"
  (slice_table DID repeat the false claim — in the M4b row's
  type-change summary — so it was edited)
- E7 S024:339 append with binary store order +0x3c, +0x42, +0x40
- E8 prep-record: A8 step 5 store listing corrected to binary order
- E9 G059:2 whole-f6 replaced with row-VA body trace + RP-8 f8 note +E20
- E10 S013:341 `last.Clear()` element replaced + tail append
- E11 G348:185 whole-f6 replaced (object-is-header) + RP-10 f8 note +E20
- E12 S021:169 whole-f6 replaced (interleaved A/B release/reset order)
- E13 G072:222 SIG sibling-name fix + base tail-jmp append + f8 note +E20
- E14 G345:160 SIG fix + vtable ASN + base tail-jmp append + f8 note +E20.
  Per ruling 2, the `_ReadWriteBarrier` element was left EXACTLY as-is
  (verified present after edit) — NO-ACTION on that element.
- E15a S003:436 vtable ASN insert + second list-head call append +E20
- E15b G022:53 vtable ASN insert + second call + base append +E20
- E16 option (i) — see gate above
- E17 merged into E7/E8 (no separate edit, per prep)
- E18 correction note appended to §A5 of S2-REPAIR-PREP-STATUS.md
  (no ledger row touched)
- E19 G021:140 closing segment replaced offset-based; the final
  list-head call text asserts NO offset ("head base offset unpinned")
  per ruling 3 / R-3 +E20
- E20 fam4 caveat appended to f8 of the 11 enumerated rows (S018:228,
  G018:123, S009:520, G059:2, G348:185, G072:222, G345:160, S003:436,
  G022:53, S023:191, G021:140) — no extra rows
- E21 S023:191 vtable ASN insert + +0x158 decref + base append (with E20)

## No-action items honoured
N1 RP-1 not duplicated; N2 no S024 ledger re-order edit; N3 no G072:66
f2/f6 edit; N4 barrier element untouched (ruling 2); N5 S020:33 f7/f8
NOT touched (ruling 4 — only E4's f6 repair applied); N6 no f2 edits
on E9/E11 rows.

## Skipped
None. Every table edit applied; no (file,FNR,VA) assertion failed.
