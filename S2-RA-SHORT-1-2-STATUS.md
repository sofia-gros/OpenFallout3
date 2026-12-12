# S2-RA-SHORT-1-2 — Independent re-audit of SHORT-1-FIX (ae13a8e) — FINAL

Auditor: independent RA lane (did not write the impl or the fix). Date: 2026-12-06.
Subject: commit ae13a8e "SHORT-1 fix" on port/s2-w114, base 089f6b8.
Canon exe: VM copy p12-3-scratch/Fallout3.exe, md5 **cca1519163124089e768cfe336c416a5 — VERIFIED**.
Method: my own capstone disassembly of the 12 ret-N bodies + #117/#247/#248/#242 (scratch step2-scratch-ra-short-1-2/mydis.py/.json); scripted function-by-function diff of the fix file vs the pre-fix file (analyze.py/analyze2.py); scripted sentinel-prefill check + hand-verification of the strengthened tests' assertion logic (analyze3.py).
Source provenance: the pre-fix file used for the diff (step2-scratch-short-1-fix/core.rs.orig) is **byte-identical (md5 67137ca1866ef5ee33feea9209bc66fe)** to both the RA-SHORT-1 audited copy and the impl lane's generated copy, i.e. it is the 089f6b8 file. The fixed file audited is the fix lane's scratch copy (step2-scratch-short-1-fix/core.rs) from which ae13a8e was produced; the commit object itself lives on the PC worktree and was not re-fetched (PC was down per the RA-SHORT-1 notice; no PC access attempted).

## VERDICT: PASS — the full 242-row slice now stands at 242 PASS
- The 12 former FAIL rows are fixed correctly (ret-N modelled, value traces unchanged).
- The 230 previously passing rows are undisturbed (invariance below).
- Test adequacy defects from RA-SHORT-1 verdict (c) are resolved by construction, with the #117/#247 caveat confirmed accurate.

## 1. RET-N VERIFICATION — all 12 pairs CORRECT (my own disassembly)
| # | VA | my disasm (body; ret) | fix (count, bytes) | match |
|---|---|---|---|---|
| 2 | 00404d90 | xor al,al; **ret 0x14** (c21400) | 5, 0x14 | ✓ |
| 146 | 005abc80 | mov dword [ecx+4],0; **ret 4** (c20400) | 1, 0x4 | ✓ |
| 182 | 0068b850 | mov al,1; **ret 8** (c20800) | 2, 0x8 | ✓ |
| 186 | 006a0250 | xor eax,eax; **ret 8** | 2, 0x8 | ✓ |
| 194 | 006b75f0 | xor al,al; **ret 0xc** | 3, 0xc | ✓ |
| 198 | 006be840 | xor eax,eax; **ret 4** | 1, 0x4 | ✓ |
| 225 | 00721a40 | xor al,al; **ret 0x10** | 4, 0x10 | ✓ |
| 226 | 00727080 | xor al,al; **ret 0x18** | 6, 0x18 | ✓ |
| 227 | 007270e0 | xor al,al; **ret 8** | 2, 0x8 | ✓ |
| 230 | 00727170 | mov al,1; **ret 4** | 1, 0x4 | ✓ |
| 231 | 00727190 | xor al,al; **ret 0x34** (c23400) | 13, 0x34 | ✓ |
| 232 | 007271b0 | or eax,-1; **ret 0xc** | 3, 0xc | ✓ |
In every row bytes == count×4. The 24 consts in the fixed file carry exactly these (count, bytes) pairs (script-extracted, all 24 listed in scratch analyze.py output). Signatures carry `_ignored_stack_args: [u32; COUNT]` with the matching COUNT (12/12 script-checked); 12 doc lines record the canon `ret N`; the 12 per-row tests pass sentinel arrays `[0xa5c31234; N]` whose size multiset {1×3, 2×3, 3×2, 4, 5, 6, 13} matches the count table exactly; the new combined test `short_rows_1_ignored_stack_args_match_ret_n` asserts all 12 pairs as independent literals — I read it in full, all 12 lines correct.
Value traces unchanged: the 12 function **bodies are byte-identical** to the pre-fix bodies (script-verified), and each body matches my disassembly: xor al/eax→0 (#2,186,194,198,225,226,227,231), mov al,1→1 (#182,230), or eax,-1→u32::MAX (#232), write_u32(object+4, 0) (#146).

## 2. INVARIANCE — CONFIRMED
Function-level diff (474 fns pre-fix → 475 post-fix):
- Changed row functions: **exactly the 12 ret-N rows**, and only in signature+doc — bodies byte-identical (above).
- New items: exactly the 24 consts + exactly 1 new function (the combined ret-N test). Nothing removed.
- Changed tests: exactly 38 = the 12 ret-N call sites + 15 zero-store tests + 12 width tests, minus #146 counted in two groups (12+15+12−1=38). The changed-test VA set matches the RA-SHORT-1 verdict-(c) lists row for row.
- **All other 424 functions (the remaining 220 row bodies, their tests, and the ShortRowMemory helpers) are byte-identical.**
- Physics file: md5 718383ce6fb5ed6c3a74f99755511957 — identical across the fix scratch, the RA-SHORT-1 copy, and the impl lane's copy; untouched, consistent with none of the 12+27 affected rows living in it.

## 3. TEST ADEQUACY RE-CHECK — GREEN by construction
- All 15 zero-store tests: script confirms a non-zero sentinel pre-fill (0xa5c31234 / 0x0badf00d) is written **before** the row call in every one. Hand-verified assertion logic on representatives of each shape: #12 (byte store; prefill dword, assert full dword == 0xa5c31200 — no-op, wrong-offset and over-wide stores all fail), #13 (dword store; target→0 plus neighbour at +4 asserted unchanged — no-op, wrong-offset and under-wide stores all fail), #59 (both targets now pre-filled; +0x178→0 and +0x54→3 both pinned — the formerly vacuous half is fixed), #218 (sentinel written through the pointer target 0x30000000+0x72, assert 0xa5c31200).
- All 12 width tests carry the distinguishing dword sentinel (script-checked). Hand-verified: #7 word load (0xa5c31234 → expect 0x1234; a dword load returns 0xa5c31234 and fails), #248 shr-7 (0xa5c31280 → expect 1; a word load gives 0x25, a dword load far larger — width pinned by value), #242 (neighbour bytes 0xa5/0xc3 at p+1/p+2, expect 0x3000007d; a wider load pulls them in and fails).
- **#117 / #247 caveat ACCURATE**: my disassembly shows `movzx eax, byte [ecx+0x38]; and eax,0x3f` (#117) and `movzx eax, byte [ecx+0x30]; and eax,1` (#247). The masks discard every bit a wider load could add (bits ≥6 / ≥1 respectively, including all neighbour-byte bits), so no value-based test can distinguish load width for these two — exactly as the fix records. Their width rests on the binary body comparison, and the impl bodies do use `read_u8` at +0x38/+0x30 with masks 0x3f/0x1, matching the binary element-for-element.
- Mutation spot-run: **not executed by me** — the VM has no rustc/cargo (checked: no toolchain present), so a Rust mutation run is not cheap here. Substitute evidence: (a) by-construction proof above — for each of the fix lane's 3 mutated rows the strengthened test's expected value is a sentinel-derived literal a no-op cannot produce; (b) the fix lane's mutation file (mut.rs) diffs against the fixed file in **exactly** the 3 claimed no-op bodies (#12, #13, #218) and nothing else, corroborating their reported run (exactly those 3 tests failed, control passed). I do not claim to have reproduced that run.

## 4. Test counts
Not independently reproduced (no VM toolchain; PC down per RA-SHORT-1 notice, no PC access attempted). The fix lane's measured counts (core 1076/0, physics 53/0, 0 warnings in the touched file) are consistent with the diff I verified (+1 new test in core, physics file untouched) but stand as the fix lane's measurement, not mine. This does not block the verdict: the task's PASS criteria are the ret-N pairs, invariance, and adequacy, all verified from the binary and the file diff.

## Overall conclusion for the 242-row slice
**242 / 242 PASS.** RA-SHORT-1's 230 PASS rows remain passing and byte-unchanged; the 12 ret-N FAIL rows now model the canon callee-cleanup (count + bytes as consts, arity enforced by the `[u32; N]` parameter, values ignored) with value traces intact; the 15 vacuous and 12 width-weak tests are strengthened so they fail against no-op / wrong-offset / wrong-width implementations by construction, with the mathematically necessary #117/#247 exception honestly recorded and covered by the binary body comparison. SHORT-1-FIX (ae13a8e) is accepted.

Scratch evidence: ~/workspace/openfallout3/step2-scratch-ra-short-1-2/ (mydis.py, mydis.json, fix.diff, analyze.py, analyze2.py, analyze3.py).
No implementation, ledger, or STEP2-STATUS.md files were edited. No key material touched.
