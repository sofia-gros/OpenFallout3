# S2-RA-N4B — Independent Re-Audit Status

**Slice:** N4-B (SettingT 3 + BST queues 3 = 6 bodies)
**Target commit:** a34a1f5 on branch port/s2-w100 (parent b16892b)
**Binary:** Fallout3.exe v1.7.0.3, MD5 cca1519163124089e768cfe336c416a5 (re-verified, VM copy p12-3-scratch)
**Lane scratch:** ~/workspace/openfallout3/step2-scratch-ra-n4b/ (my_disasm.txt, fetched sources)

## Status: COMPLETE — 4 PASS / 2 FAIL

## Verdicts
- B-1 (S002,371) 004310a0 SettingT INI — **PASS**
- B-2 (S010,339) 00575420 SettingT Blend — **PASS** (F-N4-2 confirmed in binary)
- B-3 (S017,189) 006ed320 SettingT REG — **PASS**
- B-4 (S017,160) 006e84f0 BSTScrapHeapMessageQueue — **FAIL** (extra per-TryPop destroy_popped hook; see report)
- B-5 (S018,426) 0073a4d0 BSTLLMessageQueue — **FAIL** (same extra per-TryPop destroy_popped on the guard local; all other elements pass)
- B-6 (S021,77) 00aa4800 BSTaskManager — **PASS** (F-N4-3 confirmed: +0x28/+0x2c/+0x30)

## Method notes
- Blob hashes verified vs git ls-tree a34a1f5 (setting 2eb06a05…, bst 0136d470…, lib c8d6ff15… after LF normalization of the CRLF worktree checkout); diff = 2 new files + 2 lib.rs registration lines only; no FUN_/DAT_/param_/Cls_ in added code.
- All 6 ledger rows still field5 == 関数がない未実装.
- All 6 bodies disassembled independently (objdump, my_disasm.txt); EH FuncInfo/unwind maps parsed for B-4/B-5/B-6/SettingT.
- Pin limits: (1) alloc-fail null-manager fault CONFIRMED (deref at 0x431119 etc.); (2) popped-local SEH destruction REFUTED — B-4 FuncInfo 0xf2ea64 sole unwind action 0xc6b9e0 → base dtor 0x6e84e0 on this; no local ctor/dtor in body; B-5 guard dtor 0x607340 runs once (inlined at 0x73a548); (3) 3-arg interlocked entry (CompareExchange via [0xd9b06c], triples (ptr,1,0)/(ptr,0,1)) CONFIRMED as modelled.
- Blast radius: shared destroy_setting verified per-site at all 3 SettingT bodies; shared drain verified per-site at both queue bodies (identical loop bytes), destroy_popped divergence present at both sites.
- Test-pin gate: 20 new tests (8 setting + 12 bst) all pin conditional elements in observable states — but scrap/ll tests also pin the divergent DestroyPopped events.
- Ledgers NOT flipped; STEP2-STATUS.md NOT edited.
