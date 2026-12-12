# S2-RA-G011-L10 — Independent element re-audit: ledger-G011 line 10, VA 0041dd00 — COMPLETE

Lane: S2-RA-G011-L10 (VM only, READ-ONLY audit — no commits, no ledger edits, no flips)
Completed: 2026-12-05 JST
Target row: ledger-G011 line 10, VA 0041dd00, `??0ExtraEnableStateParent@f3m_0041dd00@@QAE@XZ`, canon_file `src/f3staging/f3blk_00400000_o2_2.cpp`, verdict at audit time 関数がない未実装
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified by this lane = cca1519163124089e768cfe336c416a5 ✓
Scratch: ~/workspace/openfallout3/step2-scratch-ra-g011-l10/ (disasm.py, disasm.txt)

## VERDICT: PASS

The row's trace is element-proven against the landed inline construction (both the w27 G-E setter and its int6 re-home). The implementation lives in ledger-S001's slice — the flip mechanics for this G011 row are the coordinator's decision (see §4).

## (1) The row's own trace (ledger-G011.tsv line 10, read verbatim by this lane)
`SIG ExtraEnableStateParent::ExtraEnableStateParent() : BSExtraData(0x37), parent(0), oppositeState(0) ; (empty body)`
- port_location = `-`; difference field = "no port counterpart: canon function has no equivalent in port-main @2413b32 or landed branch staging" (the audit-time search; stale w.r.t. the later S001 slices, see §3).
- Cross-check: VA 0041dd00 occurs exactly once in ledger-G011 and exactly once in ledger-S001 (there only as a *reference* inside line 384's setter trace, `extra = new FUN_0041dd00` — not as its own row). Confirms the STRICT-CTOR lane's finding that this ctor has no row in ledger-S001; G011 line 10 is its only ledger row.

## (2) Real body at 0x0041dd00 — own capstone disassembly (binary arbitrates)
File offset 0x1d100. The complete body is 8 instructions, 0x18 bytes, ending `ret` at 0x41dd17 (CC padding to the next function at 0x41dd20):
```
0041dd00: mov  eax, ecx                    ; this -> return register
0041dd02: xor  ecx, ecx                    ; zero source
0041dd04: mov  byte ptr [eax+4], 0x37      ; type byte = 55 @+0x4
0041dd08: mov  dword ptr [eax+8], ecx     ; next = 0 @+0x8
0041dd0b: mov  dword ptr [eax], 0xdb7050   ; vtable = 0x00DB7050 @+0x0
0041dd11: mov  dword ptr [eax+0xc], ecx   ; parent = 0 (dword) @+0xC
0041dd14: mov  byte ptr [eax+0x10], cl     ; oppositeState = 0 (byte) @+0x10
0041dd17: ret                              ; plain ret, no stack args
```
Element inventory:
- **No call of any kind** — no base-ctor call, no helper call (machine-verified: the body contains no `call` byte pattern/instruction; also no SEH prologue, no stack cookie, no global access, no reads).
- Vtable dword at exe VA 0x00DB7050 read by this lane: first slots [0x41ebb0, 0x41dd20, 0xebce4c, …] — a genuine vtable for this class.
- Store order in the binary: type(+4) → next(+8) → vtable(+0) → parent(+0xC) → oppositeState(+0x10). All five stores target distinct offsets with no read-after-write dependency; final object state is order-independent (STRICT-CTOR RA precedent: store-order vs final-state seam, NON-BLOCKING).
- Object size corroboration: the G-E setter (0x40c440) allocates 0x14 bytes for type 55 — exactly header 0xC + parent dword + oppositeState byte + 3 padding bytes.

### D1 phantom-base-ctor check — CLEAR
The trace's `BSExtraData(0x37)` initializer does **not** correspond to any call in the binary, and the trace does not claim one: in the canon decomp source itself (f3_decomp/src/f3staging/f3blk_00400000_o2_2.cpp lines 38–55, read by this lane) `BSExtraData(unsigned char aType) : type(aType), next(0) {}` is an **inline header definition**, and the derived ctor is written exactly as the trace states it. The compiler inlined those base initializers into this body as the direct type/next/vtable stores above. The trace is in the decomp's source-level dialect; read in that dialect it asserts construction semantics, not a call element. No phantom element exists in the trace, and no call element exists in the binary to be missed.

## (3) Port inline construction — element-by-element

### w27 lineage (G-E impl, commit d25330d on port/s2-w27; audited copy in step2-scratch-gen-s001-ge/extra_data.rs, blob identity proven by RA-GEN-S001-GE)
`construct_entry_for_type_55()` (line 315) = `BsExtraData::new(55, vec![0, 0])`, used only by `set_or_remove_value_for_type_55` (line 568). `BsExtraData::new` (line 65): `data_type` field, `next: None`, `payload_dwords` vec.
- type @+4: 55 = 0x37 ✓
- next @+8: None = 0 ✓
- vtable @+0: no literal field — represented by the entry's type identity, the file-wide BsExtraData model accepted for every previously passed ctor slice in this file (RA-GC / RA-STRICT-CTOR: "port represents V/N/T through the established Self::new construction") ✓ in-model
- parent @+0xC: payload dword 0 = 0 ✓
- oppositeState @+0x10: payload dword 1 = 0 zeroes the +0x10 byte ✓; the upper 3 bytes of dword 1 are additionally zeroed where canon leaves them uninitialised heap (no defined value) — no defined element diverges (RA-GE Audit 1.7, same finding)
- No `new_for_type_55` exists in the file (grep by this lane: only `construct_entry_for_type_55` + its setter use) — the G-E slice did not claim this row, as briefed ✓

### int6 re-home (REHOME-GDE-GFG commit 49fef2a57cba286249d8a78e405dfc25618ba6f4 on port/s2-w35)
Audited copy: step2-scratch-rehome-gde-gfg-impl/work.rs — **git blob recomputed by this lane = 9c53fd90ebc8eb4bfee5cb0107b3afe98749251a, identical to the committed blob at 49fef2a** ✓.
- `ExtraEnableParentRef` (work.rs line 1450): `pub reference: FormRef` (@+0xC), `pub flags: u8` (@+0x10); `ExtraEnableParentRef::new(reference) = Self { reference, flags: 0 }`.
- The G-E setter `set_or_remove_value_for_type_55` (line 4770) constructs via the closure `ExtraData::ExtraEnableParentRef(ExtraEnableParentRef::new(0))` inside `set_or_create_value` (construct → store value at +0xC → add).
- Element map: variant identity ⇒ `type_id() == 0x37` (line 2030, read by this lane) ✓ type byte; list-entry position ⇒ next (Vec-modelled chain, no stale link) ✓; variant identity ⇒ vtable in-model ✓; `reference = 0` ⇒ +0xC dword 0 ✓; `flags = 0` (a true u8 field) ⇒ +0x10 byte 0 ✓ — in this model the byte store is exact, with no undefined-remainder modelling at all.
- Covering test `type_55_created_entry_has_zeroed_second_dword` (line 6110) asserts the created entry's reference == the setter value (post-store) and `flags == 0` ✓.
- No `new_for_type_55` in work.rs either (grep by this lane: 0 hits) — the re-home also does not claim this row ✓. RA-REHOME-GDE-GFG reached the same conclusion independently (its G-E audit: "every defined store of canon ctor 0x41dd00 reproduced; standalone ctor row NOT claimed, seam S4 stands").

## (4) Verdict and trace-defect statement

**PASS.** Every defined element of the 0x41dd00 body — vtable 0x00DB7050 @+0, type byte 0x37 @+4, next 0 @+8, parent dword 0 @+0xC, oppositeState byte 0 @+0x10, this-return, no calls, no other stores — is reproduced by the landed inline construction in both lineages (w27 d25330d `construct_entry_for_type_55`; int6 49fef2a `ExtraEnableParentRef::new(0)`), and the row's own trace keying (VA, symbol, canon file, type 0x37) is correct. Because the implementing code belongs to ledger-S001's G-E slice (whose own row, S001 line 384, is already 合格 on the 49fef2a basis), how this G011 row is flipped is the coordinator's decision, as briefed.

**Trace-defect statement (repair-pass evidence): the trace text has NO defective element.** Every value, offset and width it states is binary-true: 0x37 is the type byte; `parent(0)` is the +0xC dword; `oppositeState(0)` is the +0x10 byte; "(empty body)" is accurate (no stores or calls beyond the five initializer stores). Two presentational notes, neither a defect:
1. The trace is in the decomp's C++ initializer dialect, not the element-explicit ASN dialect used by ledger-S001's strict-ctor rows: the vtable value (0x00DB7050) and the next=0 store are not spelled out as separate elements — they are carried implicitly, the vtable by derived-class construction and next by the `BSExtraData(0x37)` initializer (whose canon definition, same file, is `type(aType), next(0)`). A repair pass aiming for dialect uniformity could rewrite it in ASN form, but no stated element is wrong and no defined store's *value* is omitted.
2. Read carelessly, `BSExtraData(0x37)` could be misread as a base-ctor *call*; the binary arbitrates that no call exists, and the canon source shows the base ctor is an inline definition — so this is a reading hazard in the dialect, not a false element in the trace (D1 check in §2).

No FAIL/PENDING items. No code changes, no ledger edits, no flips by this lane.
