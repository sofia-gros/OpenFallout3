# S2-REPAIR-ROUND7-APPLY — STATUS — COMPLETE
Lane: apply repair round 7 to step-1 audit ledgers, exactly per ~/workspace/openfallout3/step2-scratch-repair-round7-prep/SPEC.md. VM-only, no PC access. Scratch: step2-scratch-repair-round7-apply/ (apply.py, census.py, diffcheck.py, census-before.txt, census-after.txt, backup-before/).

## Result: ALL spec'd edits applied — 149 field edits across 21 ledger files. Verdicts and counts provably unchanged.

### Edits applied
1. **§1 SEH-00ce (ledger-S028, 123 rows, field 6 wholesale replacement):** uniform template from SPEC §1; per-row parameters taken from the SPEC table and cross-verified against step2-scratch-ident-seh/seh_identification.tsv (name/kind/object/atexit/EH-handler/line — 123/123 match, 0 mismatches). EH handler inserted as 0x<eh_handler_va> from that file.
2. **§2 OUT-DUP (ledger-G043:56 + :59, field 8 appends):** both rows annotated verbatim per SPEC; L56 marked primary; NO folding (coordinator decision); field 6 confirmed byte-identical in both rows before edit.
3. **§3a G060:97 (008b19a0, field 6):** FOR-loop segment moved out of the IF(!(flags&1)) block to after its closing brace + spec'd loop-count/link-read sentence appended; verdict 合格 untouched. (§3b 008b1ee0 NO-ACTION — untouched.)
4. **§4 SHORT-1 ×6 (field 6 single-token):** G345:102→0x00db3930, G345:313→0x00db7758, G348:187→0x00db7898, G349:242→0x00dbb8fc, G312:4→0x00dbca38, G352:239→0x00dbd3d8. Each old token verified present exactly once in its row.
5. **§6c carriage (field 3 only):** filenames CONFIRMED in f3_decomp tree (build/units.json contains units src/gamebryo2.2/corelibs/nianimation/niblendquaternioninterpolator.cpp and niblendpoint3interpolator.cpp) → G073:79 (008cf0f0) f3 → niblendquaternioninterpolator.cpp; G072:57 (008cf700) f3 → niblendpoint3interpolator.cpp. (Nuance: units.json's own function lists place these VAs under the NiPSys units — the decomp @fnv misattribution the ARB correction already overrode; the class canon files exist in the tree under nianimation exactly as spec'd.)
6. **§6e G060:272 (008cab10, field 8):** stale phrase "this second load body (binary-view variant)" → "this SaveBinary body" per SPEC, exact-phrase replacement verified present once.
7. **§7a N4 K1–K13 (field 8 appends):** per-row `[REPAIR ROUND 7 / F-N4-K<n>] KEYING-DEFECT verified: …` annotations with the SPEC's per-row byte evidence; no re-keying.
8. **§7b LockFree S002:362 (004307f0, field 6 append):** spec'd trace-completion text appended verbatim. Note: round 6 had already appended a bracketed correction covering similar facts; the round-7 string is distinct, was not present, and was applied as spec'd.

### NO-ACTION items — verified untouched
008b1ee0 (G060:98), 00abbc00/00aaa050 (round-2 re-key / G072:548 row already in place), Tier-2 markers 00eb5410/00c2cf90/00c430d0, 008f7ea0 (G348:85). The machine diff confirms none of these lines changed.

### One bounded deviation from the SPEC's stated pattern (not a ledger mismatch)
S028 line 480 (00cfb800, iExplosionDebug): its old field 6 uses a "Setting2" naming variant and does not contain the literal "(inside Setting::Setting())" in field 6 (the phrase sits in its field 8; the SPEC's grep count of 123 is line-level and still holds). The row is in the SPEC §1 table, at the right line/VA/verdict, and seh_identification classifies it IDENTIFIED with the same skeleton; the §1 replacement is wholesale, so it was applied like the other 122. All other 122 rows matched the uniform pattern exactly.

## Gate proof (binding census + diff)
- Backups: 21 touched ledgers copied timestamped into step2-scratch-repair-round7-apply/backup-before/ BEFORE any edit.
- Before census: TOTAL ROWS 81416; 合格 6725; 未実装 22227; 現代化層 51107; 中身が違う 584; データ差異 286; verdict-sequence SHA256 2c1f95d658e462b189b51a79256a5cfb28310f116bf142881ee627dadcad4091.
- After census: **census-after.txt is byte-identical to census-before.txt** (same totals, same per-verdict counts, same verdict-sequence hash, same per-file row counts, same 11 pre-existing continuation lines).
- Machine diff (diffcheck.py, backup vs current, all 21 files): line counts unchanged; exactly **149 changed fields**, precisely the spec'd (line, field) set — S028 f6×123, G043 f8×2, G060 f6+f8, SHORT-1 f6×6, carriage f3×2, G060:272 f8, K1–K13 f8×13, S002 f6×1; **field 5 (verdict) changed in ZERO rows**.
- Expected census delta per SPEC: 合格 0, total 0 — **observed: 0 / 0.** ✅
