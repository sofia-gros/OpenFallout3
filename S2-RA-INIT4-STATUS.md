# S2-RA-INIT4 — STATUS (independent re-audit of S2-MECH-INIT4-DRAFT-FIN, commit cd1ed58)

Updated: 2026-12-06 09:2x JST
State: **DONE — Overall FAIL (12/13 rows PASS; outlier row FAIL on registration element).**
VM only; PC untouched. Exe MD5 verified cca1519163124089e768cfe336c416a5.

## Binary evidence (own Capstone disassembly, scratch step2-scratch-ra-init4/disasm_audit.py, xref*.py)
- All 13 bodies identical shape: `push dtor; push count; push 4; push array; call 0x00c00799; ret` (plain ret; callee ret 0x10). Push order/values match ledger traces AND draft table for all 13 — no disagreement on body elements.
- CRT 0x00c00799: ptr=array+size*count; loop { count--; if count<0 break; ptr-=size; ecx=ptr; call dtor } — REVERSE order, first destroyed = index count-1, NO off-by-one; dtor receives SLOT ADDRESS in ECX (dtors deref [ecx]).
- Dtor 0x00424aa0: esi=[ecx]; null→ret; call import [0xd9b064] with (pointee+4); nonzero→ret; else edx=[esi], eax=[edx+4], ecx=esi, jmp eax (tail-call vtable+4). As claimed.
- Dtor 0x008865a0: ecx=[ecx]; null→ret; `add dword [ecx+0x64],-1`; jne→ret; else jmp 0x00888c10 (ecx=pointee). DWORD decrement (lane STATUS wording "word" is a nit; draft code correctly i32).
- Seams honest: INIT4-VALIDITY disclosed (model assumes pass, event recorded; binary nonzero-import-result skips — same as CMDVEC CV2). INIT4-POINTEE disclosed (abstract pointee/count only).

## REGISTRATION FINDING (binary governs — FAIL element)
- Own xref scan: the ONLY reference to each cleanup VA in the binary is `push <cleanup>; call 0x00c00d1f` — for ALL 13, including outlier (site 0x00d840bb in FUN_00d840a0). Only one LE reference to 0x00d99820 exists in the whole exe.
- 0x00c00d1f itself IS the CRT atexit wrapper (push arg; call _onexit 0x00c00ce3; converts result to 0/-1). The sibling ledger trace for FUN_00d840a0 named the same call "atexit(...)" while the other 12 siblings named it "FUN_00c00d1f(...)" — a decompiler naming inconsistency, NOT a binary difference.
- Therefore the draft's registration distinction (outlier=AtExit, others=CrtRegistry) does not exist in the binary: all 13 register identically via 0x00c00d1f. Outlier separation is real ONLY for release kind (ReferenceCounted, correct).

## Per-row verdicts
| Row VA | Array/Count/Dtor (binary) | Verdict |
|---|---|---|
| 0x00d88690 | 0x0106fd18 / 3 / 0x00424aa0 | PASS |
| 0x00d99670 | 0x0116f338 / 35 / 0x00424aa0 | PASS |
| 0x00d997b0 | 0x0116fdac / 10 / 0x00424aa0 | PASS |
| 0x00d997e0 | 0x011737c8 / 208 / 0x00424aa0 | PASS |
| 0x00d99800 | 0x01173b08 / 156 / 0x00424aa0 | PASS |
| 0x00d99820 | 0x01173d78 / 759 / 0x008865a0 | **FAIL — registration element only** (body/array/count/dtor/release-kind all correct; AtExit-vs-CrtRegistry distinction spurious, binary registers it via 0x00c00d1f like the other 12) |
| 0x00d99840 | 0x01174958 / 22 / 0x00424aa0 | PASS |
| 0x00d99860 | 0x011749b0 / 22 / 0x00424aa0 | PASS |
| 0x00d998b0 | 0x01175220 / 3 / 0x00424aa0 | PASS |
| 0x00d998d0 | 0x0117522c / 6 / 0x00424aa0 | PASS |
| 0x00d99c40 | 0x011769e8 / 50 / 0x00424aa0 | PASS |
| 0x00d99c60 | 0x01176ab0 / 50 / 0x00424aa0 | PASS |
| 0x00d99ce0 | 0x01176e64 / 10 / 0x00424aa0 | PASS |
Total count sum re-derived: 1334 ✓.

## Tests / blast radius
- Reproduced scoped run (flock, CARGO_BUILD_JOBS=2, private target): 7 passed / 0 failed. Expected values are independent literals in the test, not computed from the table.
- Mutation (throwaway copy, removed `.rev()`): 2 tests FAILED (reverse-order + refcount order) — tests bite. Copy deleted.
- Note: the outlier-isolation test pins the spurious registration distinction — it will pass the wrong model; registration needs fixing in code AND test.
- Diff = new file (373 lines) + 1 lib.rs line only ✓. Warnings in touched files: 0 ✓ (crate warnings are pre-existing, other files).

## Fix needed (small)
Drop the registration dichotomy: all 13 descriptors should carry the same registration kind (0x00c00d1f, the CRT atexit wrapper), or remove the field; keep ReferenceCounted separation for 0x00d99820. Update outlier test accordingly.
