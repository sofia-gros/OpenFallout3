# S2-RA-GEN-ACC-6 STATUS — independent element re-audit of ACC-6 (6 rows)
Lane: S2-RA-GEN-ACC-6 (VM-side, read-only; no code/ledger edits, no commits)
Commit under audit: 2060ec00045736bbc71ae7efdee61387a83acdda on port/s2-w51 (base 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5)
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED 2026-12-05 (md5sum matches)
Impl record: ~/workspace/openfallout3/S2-GEN-ACC-6-STATUS.md
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-acc-6/

## Rows enumerated BEFORE auditing (ledger, line, VA from impl record)
1. ledger-S006 line 340 — VA 0x004f0760 — bhkRigidBody accessor returning constant 224 — fo3_physics::havok_accessors
2. ledger-G014 line 115 — VA 0x005eaa50 — PathBuilder filter mov al,1; ret 0x10 (bool-true, 4 stack args) — fo3_navigation/src/path_accessors.rs
3. ledger-S020 line 401 — VA 0x007bc2e0 — Explosion accessor dword load [ecx+0xc8] — fo3_combat/src/explosion.rs
4. ledger-G031 line 211 — VA 0x00a48490 — hkXmlPackfileReader lea field +0x38 — fo3_physics::havok_accessors
5. ledger-G349 line 398 — VA 0x00a498c0 — hkPackfileReader dword load [ecx+0x14] — fo3_physics::havok_accessors
6. ledger-G349 line 328 — VA 0x009b0620 — hkClass dword load [ecx+0x14] (identity PROBABLE in census, impl lane confirmed via header+binary; THIS lane re-verifies identity independently) — fo3_physics::havok_accessors

## Stages
- [x] Status file written first; binary MD5 verified
- [ ] Independent capstone disassembly of all 6 bodies + whole-file context
- [ ] G349:328 hkClass identity verification (RTTI/vtable/referencing context)
- [ ] Port code fetch at 2060ec00 + element comparison
- [ ] Naming grep (no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses)
- [ ] Per-row verdicts

## Audit execution (this lane, independent)
- Binary MD5 re-verified: cca1519163124089e768cfe336c416a5 OK.
- Capstone disassembly (scratch disasm.py/disasm.txt): all 6 bodies re-derived byte-exact; vtable/dword-ref and E8-caller scans run over the whole image; RTTI names read from each vtable's COL (identity.py).
- Port code read in full at 2060ec00 (git show diff + blob rev-parse + duplicate-definition grep = 1 each). Whole-file context read around every accessor (havok_accessors.rs 255 lines total; explosion.rs append after existing tests; path_accessors.rs entire new file).
- Naming grep on the commit diff: NO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and NO canon VA literals (only field offsets 0x14/0x38/0xc8, which are the proven elements themselves).

## Per-row verdicts
1. S006:340 (0x004f0760) PASS — bytes b8 e0000000 c3 = mov eax,224; ret (no load, no args). Port BhkRigidBodyState::constant_int_224 -> i32 = 224, exact. Identity: function is vtable slot 42 in both .?AVbhkRigidBody@@ and .?AVbhkRigidBodyT@@ vtables (dword refs 0xdce794/0xe36bec).
2. G014:115 (0x005eaa50) PASS (comment-wording note) — bytes b0 01 c2 1000 = mov al,1; ret 0x10: bool true, callee cleanup of 16 bytes = 4 stack args. Port models exactly 4 x i32 params + &self (ecx this) returning true. Identity: the sole dword ref 0xe01e8c is the RTTI-typed entry .?AUFindTriangleForLocationWaterFilter@PathBuilder@@. NOTE (non-blocking): path_accessors.rs header comment says "the caller cleans up sixteen bytes" — ret 0x10 is CALLEE cleanup; wording inverted, all computational elements correct.
3. S020:401 (0x007bc2e0) PASS — bytes 8b81 c8000000 c3 = mov eax,[ecx+0xc8]; ret: dword load, no extension. Port ExplosionState field_0xc8: i32 at pad 200, size 0xcc, exact. Identity: vtable slot 90 of .?AVExplosion@@ (ref 0xe1b96c). Modelled/disclosed: signedness i32 is unprovable from a raw dword mov (port convention); code comment calls the member "pointer-sized" while typing it i32 — same width on x86-32.
4. G031:211 (0x00a48490) PASS (modelled pointee type disclosed) — bytes 8d4138 c3 = lea eax,[ecx+0x38]; ret: address computation, NOT a load. Port field_0x38_ref -> &i32 returns &field at +0x38, exact lea semantics. Identity: vtable slot 7 of .?AVhkXmlPackfileReader@@ (ref 0xe863e4). Modelled: pointee type i32 — lea proves only the address; no width is provable, and the port claims none beyond the i32 storage it declares.
5. G349:398 (0x00a498c0) PASS — bytes 8b4114 c3 = mov eax,[ecx+0x14]; ret. Port HkPackfileReaderState::field_0x14 -> i32 at +0x14, exact. Identity: same slot 9 in the vtables of .?AVhkPackfileReader@@, .?AVhkBinaryPackfileReader@@ and .?AVhkXmlPackfileReader@@ (refs 0xe864b8/0xe86340/0xe863ec) — the base-class accessor, exactly as placed. Signedness i32 modelled (same disclosure as row 3).
6. G349:328 (0x009b0620) PASS — identity CONFIRMED independently (see below). Bytes 8b4114 c3 = mov eax,[ecx+0x14]; ret. Port HkClassState::field_0x14 -> i32 at +0x14, exact.

## G349:328 hkClass identity — THIS lane's independent verification (CONFIRMED)
- No vtable entry (non-virtual member); 6 direct E8 callers: 0x93f65d, 0x93f6bc, 0x93f7a0, 0x93fb82, 0x94149f, 0x941529.
- Caller 0x93f1e0 prologue: ebx = [ebp+8] (first stack arg); mov ecx,ebx before the whole getter cluster on the same object: 0x9b0490 (+0), 0x9b04a0 (+4), 0x9b0560 (+0xc), 0x9b0620 (+0x14).
- The caller family is hkClass definition code generation, proven by its own format strings in .rdata: "\textern hkClass %sClass; /* 0x%p */", "hkClass %sClass(\r\n\t\t\"%s\",...", "reinterpret_cast<const hkClassEnum*>(%sEnums)", "\textern const hkClassEnum* %sEnum;", "&%sClass".
- +0x14 is used as a count everywhere: at 0x93f65d/0x93f6bc test eax,eax; jle skip, then a loop calling element getter 0x9b0900 (index arg, ret 4) which reads the array data pointer at [ecx+0x10] and scales the index by 20 bytes (lea eax,[eax+eax*4]; lea eax,[ecx+eax*4]) — i.e. an hkSimpleArray at +0x10 (data) / +0x14 (count) of 20-byte elements (hkClassEnum).
- Chain walks confirm the layout family: 0x9b0570 sums +0x14 along the +4 parent chain (total incl. inherited), exactly paralleling 0x9b0520 summing +0xc along the same chain; at 0x94149f the objects are pulled from a pointer array and each is queried the same way.
- Conclusion: +0x10/+0x14 = m_kDeclaredEnums data/count of hkClass, matching the impl lane's header+binary corroboration. Identity HOLDS; row PASSes on identity and offset.

## Audited identities
- Commit 2060ec00045736bbc71ae7efdee61387a83acdda on port/s2-w51, parent 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, tree clean.
- Blobs at 2060ec00: havok_accessors.rs b18501a5d06fa18eb098d3a81d5436ae2cf30527; explosion.rs f42700dfea64d047330d69c1f9bc25368d8af568; path_accessors.rs f5493c7b1d773060472fc1aaabd2575c3ca6269b; lib.rs 559e9a962a2349e71fc19acc37bbc88af32f06d9.
- Tests NOT re-run (read-only lane); on record physics 24/0, combat 99/0, navigation 3/0 — consistent with the 5 new acc6 tests visible in the diff.

## RESULT: 6/6 PASS (1 comment-wording note on G014:115; modelled elements disclosed on S020:401, G031:211, G349:398 — signedness / lea pointee type)

## Addendum — decomp header corroboration (f3_decomp/include/havok/hkClass.h, read this lane)
hkClass (#pragma pack 1): m_name +0x0, parent +0x4, m_iObjectSize +0x8, m_iNumImplementedInterfaces +0xC, hkSimpleArray<hkClassEnum> m_kDeclaredEnums +0x10 (data +0x10, m_iElementCount +0x14), m_kDeclaredMembers +0x18. Every offset matches the binary getter cluster (+0/+4/+0xc/+0x14) and the 20-byte-element array at +0x10. G349:328 identity corroborated a third way.
