# S2-REPAIR-ROUND8-PREP — STATUS (COMPLETE)

Lane: verify 5 confirmed ledger-defect items vs the binary, produce repair-round-8 SPEC only.
VM-only; owner's PC not touched. No ledger edited, no implementation written.
Exe: p12-3-scratch/Fallout3.exe, MD5 asserted in probe = cca1519163124089e768cfe336c416a5 ✓.
Scratch: ~/workspace/openfallout3/step2-scratch-repair-round8-prep/ (probe.py, probe_output.txt, SPEC.md).

## Verdict: 5/5 VERIFIED — all RA claims hold exactly; all 5 spec'd as field-6 trace edits

| # | Row | VA | Own binary evidence | Disposition |
|---|---|---|---|---|
| 1 | G345:204 | 00849700 | `mov [ecx],0xe237f0; mov [0x108f4ac],0; ret`; dword scans: 0x0109df2c and 0x011f4ab4 occur 0 times exe-wide | EDIT f6 constants → DAT_00e237f0 / AT_0108f4ac (+ f8 distinguishing-element phrase) |
| 2 | G345:203 | 008496f0 | `mov eax,ecx; mov [eax],0xe237f0; mov [0x108f4ac],eax; ret` (stores `this`); `mov [0x108f4ac],eax` pattern = 1 hit, this body | EDIT f6 same constant pair (+ f8 phrase) |
| 3 | G072:348 | 00acd640 | `mov eax,0x116ee70; ret`; 0x01202778 occurs 0 times exe-wide; `mov eax,0x116ee70` = 1 hit, this body | EDIT f6 `RET &g_01202778` → `RET &DAT_0116ee70` |
| 4 | S014:52 | 00625ae0 | field0C chain `[ecx+0xc]→[eax+4]`; null block at 0x625aeb clears [0x116d104] then reloads it (returns 0); no `e8` call byte in body | EDIT f6 tail → IF(field0C)/RET field04; ASN DAT_0116d104=0; RET DAT_0116d104 |
| 5 | G020:268 | 0076ff90 | head correct (+0x5a9==0 → RET [+0x5f0]); else from 0x76ffa0: fs:[0x2c] + DAT_01179af4*4 slot, cmp +0x24c, RET +0x248, else +0x5c→+0x14, else RET 0; no call in body | EDIT f6 tail `RET GetBaseNode()` → TLS slot chain sequence |

**Classification-change flags: NONE.** All 5 rows stay 関数がない未実装; corrected traces
create no port match. Expected census delta from applying SPEC: 合格 0, total rows 0.
No field-2 rename spec'd (identity question, out of the trace-correction scope — flagged in SPEC).
Out-of-scope note recorded in SPEC: third sibling body at 0x00849720 shares the §1 constants; no edit spec'd.

## Remaining-work checklist
- [x] RA claims read (ID7/ID16/SHORT4) + round-7 SPEC format followed
- [x] Current ledger field 6 (and field 5/8 where relevant) quoted verbatim for all 5 rows
- [x] Own capstone disassembly + byte-pattern/dword scans for all 5 VAs (probe_output.txt)
- [x] SPEC.md written — all 5 items spec'd with exact replacement field-6 text, none UNVERIFIED
- [ ] Apply lane (separate, gated): apply SPEC.md with backup+assert, census delta proof (expected 0/0)
