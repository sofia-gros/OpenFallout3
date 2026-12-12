# S2-RA-N2 — STATUS (independent re-audit, slice N2)
Lane: S2-RA-N2. Started 2026-12-06. VM-side only, no builds.
Target: commit dbe619f0bc98b62e9d32308920302e1b2c17d648 on port/s2-w92
Files: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+2091, 11), crates/fo3_nif/src/bhk_runtime_dtors.rs (+522, 2)
- [x] Files obtained via git archive from PC (A:\tmp\n2-ra.tar); LF-normalized blob hashes MATCH commit: ni c305e7ef87b1d7485ad322945df07163d017ea40, bhk 61c44c7fac83b0ebcb2f7a2cb5125ee26c111686. NOTE: finisher staged copies in step2-scratch-f4-n2-fin/ do NOT match the commit in the appended region — audit used the archive copies only.
- [x] Append-only verified vs base 31e065d: git diff --numstat = 2091/0 and 522/0, no other files.
- [x] Own disassembly (capstone + objdump cross-check) of all 13 VAs + helpers (837e80, 8337f0, 89edd0, 89f4e0, 85bd20, bce450, 9deff0, 86ba60, 538690); IAT walk confirms [0xd9b064] = KERNEL32 InterlockedDecrement.
- [x] All 13 ledger rows re-verified field5 = 関数がない未実装.
- [x] No decompiler identifiers (FUN_/DAT_/param_/unk_) in appended code/comments.
- [x] Element-by-element comparison done. Tests reviewed per row.

## VERDICT: FAIL (9 PASS / 4 FAIL)

### FAIL — shared helper fixed_string_release (hits 3 rows)
Binary (all 3 bodies): `add eax,-8; push eax; call [0xd9b064]` — InterlockedDecrement
receives value−8, so it decrements the word AT value−8
(NiShader 0085a30b-0085a30f; NiExtraDataController 008d0f66-008d0f6a; NiMaterialLibrary 0085bd84-0085bd88).
Impl (ni_runtime_dtors.rs fixed_string_release): decrements `value.sub(4)` — word at value−4. Off by 4 bytes.
Tests share the misconception: fake string block data=base+8 with count written at base+4, asserting dec at base+4; binary decrements base+0.
Rows failed on this element: NiShader (G345:272), NiExtraDataController (G345:96), NiMaterialLibrary (G022:379). All other elements of these 3 rows match.

### FAIL — BSWin32TaskletData (G351:405, 00bce490)
Binary: 00bce494 `lea edi,[esi+0x10]`; call 0xbce450(edi); 00bce4a8 `mov [edi],0` — unconditional zero store is at this+0x10 (holder offset 0).
Impl zeroes `holder_0x10.held_object_0x10` = holder offset 0x10 = this+0x20, and never writes holder offset 0. Tests pin the wrong slot.
Other elements match: store 0xe01e3c before call; cmp [this+8] taken before the zero; store 0xe01e28 second; zero to +0x08 only if non-null.

### PASS (all elements verified against binary)
- NiRefObject G345:26 00825830 — store 0xdb7764 then InterlockedDecrement(0x108ed80) via [0xd9b064], discarded, no zero check; extent const 0x08.
- NiFloatController G061:430 008d1540 — store 0xe2efe4; checked decref +0x38 (count at obj+4, deleting call = table[+4] at zero); zero store inside non-null branch (008d156b); second checked decref on reloaded slot; tail-jmp 0x837e80.
- NiFile G075:10 0089eec0 — flag +0x2c read before store 0xe2c4e0; flush 0x89edd0(this) + close import-call 0xc03d8b(handle) gated flag && [0x24]!=0; NiFree call 0x89e890 on +0x20 unconditional (incl. null); tail-jmp 0x89f4e0.
- BSCullingProcess G012:4 00469140 — SEH frame; store 0xdbe7e4; checked decref +0xc4, NO zero store; base 0x8337f0 as CALL (004691a2), not jmp.
- NiOBBNode G352:259 0081b860 — primary +0x80 loaded before store 0xe20734; deleting call table[+0] flag 1; secondary +0x84 deleted only inside primary branch and separately null-gated; no base call.
- NiFlipController G061:397 008c9570 — buffer +0x50 loaded before store 0xe2fdcc; NiFree 0x89e890 unconditional; zero +0x50; +0x3c loaded/pushed, store 0xdd8fb0→+0x38 before call 0x538690; checked decref +0x34; tail-jmp 0x837e80.
- NiMultiTargetTransformController G061:102 008a9c40 — store 0xe2cebc; blends +0x34: [ptr−4]!=0 → deleting call table[+0] arg 3 then NiFree(+0x38); ==0 → 0x86ba60(ptr−4, ctx 0x1090a78) then NiFree(+0x38); null → NiFree(+0x38) only; all paths reach base 0x837e80 (impl early-return on count!=0 path is trace-equivalent).
- hkpRagdollConstraintData G266:5 0095a640 — store 0xe7c094; exactly 3 slots +0xe0+4i; null skip; u16 gate [p+4]!=0; u16 count [p+6]−=1; at zero table[+0](p,1); base 0xdcc494 stored last.
- hkpGenericConstraintData G265:6 009ddf00 — store 0xe803ac; signed count +0x50 (jle skip), array +0x4c re-read per iteration, elements released with NO null check (untestable-in-principle exception accepted — binary derefs unconditionally); call 0x9deff0(this+0x18) after walk; base 0xdcc494 last. (Impl stores own table before first count read vs binary's cmp-before-store at 009ddf06/009ddf09 — non-observable, distinct offsets, no intervening hook; accepted per recorded load-before-store exception class.)

### Test pinning
All PASS rows: every conditional store/call pinned observably (order + gate both ways). FAIL rows' tests pin the divergent behaviour itself (see above), so the +36 green tests do not cover the two divergences.
