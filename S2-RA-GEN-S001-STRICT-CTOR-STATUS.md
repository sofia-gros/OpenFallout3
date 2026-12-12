# S2-RA-GEN-S001-STRICT-CTOR — Independent re-audit STATUS

Lane: S2-RA-GEN-S001-STRICT-CTOR (VM-side, read-only)
Started: 2026-12-05 16:51 JST — Completed: 2026-12-05 (same session)
Scope: 27 rows of GEN-S001-STRICT-CTOR-IMPL commit d4b9d74bc7a62b799da742ecbf34515bf8fdfc62 (parent 5395d44) on port/s2-w27, file crates/fo3_gamebryo_core/src/extra_data.rs (+354, insertions only — verified via PC `git show --stat`). Plus the widening/exclusion verdict.
Method: binary arbitrates — Capstone (5.0.7) disassembly of the VM exe copy at every VA (full bodies, script-assisted); port read from the PC `git show` diff of d4b9d74; element-level comparison (offset/width/source/order, type byte, vtable store, next store, argument typing/extension, no-call check, named special rows, float constant, 7 tests, naming grep). Ledger traces used as check only.
Evidence: exe MD5 re-verified cca1519163124089e768cfe336c416a5 ✓. Disassembly + script in ~/workspace/openfallout3/ra-s001-strict/ (disasm.py, disasm.txt, diff.txt).
Stage log: [16:51] scope+method recorded → evidence gathered (exe disasm all 27 + 11 exclusion bodies, port diff, ledger lines) → comparison complete → verdict below.

## Per-row verdicts (27/27 PASS)

Notation: T=type byte @+0x4, V=vtable dword @+0x0, N=next dword @+0x8 (=0 in every binary body), payload @+0xC…. Every binary body below contains the V store (immediate matching the ledger's DAT_ vtable for that row), the T store, and N=0; the port represents V/N/T through the established `Self::new(type, payload)` construction used by all previously passed slices. No body contains any `call` (machine-scanned, all 27) and none touches fs:[0] (no SEH) — the pure-store claim holds for all 27.

| # | VA | Ledger line | Type | Binary store sequence (evidence) | Port | Verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00409530 | 231 | 67 | fldz; fstp [+0xC]; T=0x43; N=0; V=0xDB57D8; ret | new_for_type_67 → [0] | PASS |
| 2 | 0x00409e60 | 248 | 90 | arg0 dword [esp+4]→[+0xC]; arg1 word [esp+8]→[+0x10]; T=0x5A; ret 8 | new_for_type_90(u32, u16) → [value, count as u32] | PASS |
| 3 | 0x0041cf10 | 684 | 46 | [+0xC]=0, [+0x10]=0; T=0x2E; V=0xDB6F6C | new_for_type_46 → [0,0] | PASS |
| 4 | 0x0041d030 | 689 | 14 | byte [+0xC]=1; dword [+0x10]=0; T=0x0E | new_for_type_14 → [1,0] | PASS |
| 5 | 0x0041d280 | 700 | 36 | word arg [esp+4]→[+0xC]; T=0x24; ret 4 | new_for_type_36(u16) | PASS |
| 6 | 0x0041d330 | 703 | 37 | fld [esp+4]; fstp [+0xC]; T=0x25; ret 4 | new_for_type_37(f32).to_bits() | PASS |
| 7 | 0x0041d410 | 706 | 38 | byte arg [esp+4]→[+0xC]; T=0x26; ret 4 | new_for_type_38(u8) | PASS |
| 8 | 0x0041d480 | 708 | 39 | fld/fstp [+0xC]; T=0x27; V=0xDB58A4 | new_for_type_39(f32) | PASS |
| 9 | 0x0041d500 | 710 | 40 | fld/fstp [+0xC]; T=0x28 | new_for_type_40(f32) | PASS |
| 10 | 0x0041d580 | 712 | 13 | dword arg→[+0xC]; [+0x10]=0; T=0x0D; ret 4 | new_for_type_13(u32) → [payload,0] | PASS |
| 11 | 0x0041d5f0 | 714 | 48 | fld dword [esp+4]; fstp [+0xC]; T=0x30; ret 4 (float taken from the stack slot; the fastcall register arg is not the payload source) | new_for_type_48(f32) | PASS |
| 12 | 0x0041d6f0 | 720 | 74 | byte arg→[+0xC]; T=0x4A | new_for_type_74(u8) | PASS |
| 13 | 0x0041d800 | 724 | 49 | byte arg→[+0xC]; T=0x31; V=0xDB6FE4 | new_for_type_49(u8) | PASS |
| 14 | 0x0041d870 | 726 | 24 | see special-row note below; ret 0x10 | new_package_start_location | PASS |
| 15 | 0x0041d9b0 | 729 | 25 | [+0xC]=0; [+0x10]=0xFFFFFFFF; [+0x14]=0; bytes [+0x18],[+0x19],[+0x1A]=0; T=0x19; V=0xDB6FFC | new_package_entry_default → [0, u32::MAX, 0, 0] | PASS |
| 16 | 0x0041d9e0 | 730 | 25 | arg0 [esp+4]→[+0xC]; arg1 [esp+8]→[+0x10]; arg2 [esp+0xC]→[+0x14]; byte arg3 [esp+0x10]→[+0x18]; byte arg4 [esp+0x14]→[+0x19]; byte arg5 [esp+0x18]→[+0x1A]; T=0x19; V=0xDB6FFC (same as #15 ✓); ret 0x18 | new_package_entry(package, first, second, flag_a, flag_b, flag_c: bool) → flags = a \| b<<8 \| c<<16 | PASS |
| 17 | 0x0041dad0 | 733 | 47 | dword arg→[+0xC]; byte [+0x10]=1; T=0x2F | new_for_type_47 → [payload, 1] | PASS |
| 18 | 0x0041dea0 | 752 | 30 | [+0xC]=4 (immediate dword); T=0x1E | new_for_type_30 → [4] | PASS |
| 19 | 0x0041dcb0 | 743 | 19 | see special-row note below | new_for_type_19 → [0, 0, 0x3F7851EC] | PASS |
| 20 | 0x0041e340 | 775 | 72 | fld/fstp [+0xC]; T=0x48; ret 4 | new_for_type_72(f32) | PASS |
| 21 | 0x0041e400 | 777 | 78 | byte arg→[+0xC]; T=0x4E | new_for_type_78(u8) | PASS |
| 22 | 0x0041ea90 | 794 | 117 | [+0xC]=0; [+0x10]=0; byte [+0x14]=0; T=0x75; V=0xDB7164 | new_for_type_117 → [0,0,0] | PASS |
| 23 | 0x0041eab0 | 795 | 117 | dword arg→[+0xC]; [+0x10]=0; byte [+0x14]=0; T=0x75; V=0xDB7164 (same as #22 ✓) | new_for_type_117_with_payload(u32) | PASS |
| 24 | 0x0041eb10 | 797 | 136 | source [esp+4] tested: non-null → [+0xC]=[source+0xC]; null → branch at 0x0041EB34 stores 0 to [+0xC] explicitly (xor ecx,ecx; mov [eax+0xC],ecx; ret 4 — bytes c20400 33c9 89480c c20400 verified); T=0x88 | new_for_type_136(Option<u32>) → unwrap_or(0) | PASS |
| 25 | 0x0041f1a0 | 814 | 84 | [+0xC]=0; [+0x10]=0; fldz; fstp [+0x14] (0.0 bits = 0); T=0x54 | new_for_type_84 → [0,0,0] | PASS |
| 26 | 0x0041f1c0 | 815 | 83 | [+0xC]=0; [+0x10]=0; byte [+0x14]=0; T=0x53 | new_for_type_83 → [0,0,0] | PASS |
| 27 | 0x0041f380 | 818 | 87 | [+0xC]=0; [+0x10]=0; T=0x57 | new_for_type_87 → [0,0] | PASS |

### Argument typing / extension (audit point 2)
Every signature reproduces the binary store width exactly: u8 args are loaded as a single byte from the stack slot and stored as a byte (rows 7, 12, 13, 21 — upper bytes of the destination DWORD untouched in the binary, modelled as 0, the file's documented convention); u16 args loaded/stored as words (rows 2, 5 — zero-extended in the port via `as u32`, matching the binary's word load which cannot sign-extend); f32 args go through fld/fstp, i.e. the exact 32-bit pattern is stored, and the port stores `value.to_bits()` (rows 6, 8, 9, 11, 20, and the angle/position elements of row 14). Bool args of row 16 are read by the binary as the low byte of each 4-byte stack slot; the port's `bool` parameters pack to exactly 0/1 in the same byte positions. Argument order in every signature matches the binary's stack-slot order (verified slot by slot; row 16's interleaved load order in the binary does not change routing — each arg lands at its canon offset).

### Named special rows (audit point 3)
- **Type 24, 0x0041d870 — PASS.** Binary: ecx = arg0 (cell, [esp+4]); `test ecx,ecx`; T/N/V stores; `jne` keeps cell, else ecx = arg1 (world, [esp+8]) — select condition is cell-non-null, operand order cell-then-world, exactly the port's `if cell != 0 { cell } else { world_space }`. Then [+0xC]=selected; position pointer arg2 ([esp+0xC]) dwords [0],[4],[8] → [+0x10],[+0x14],[+0x18] in order (verbatim dword copies = float bit copies, as the port's `[f32;3].to_bits()`); angle arg3 fld [esp+0x10] → fstp [+0x1C]. No call.
- **Type 25 pair — PASS.** Default (0x0041d9b0) and 6-arg (0x0041d9e0) share type byte 0x19 and vtable 0xDB6FFC in the binary; the port's pair `new_package_entry_default` / `new_package_entry` shares type 25 likewise, with the default's −1 at DWORD 1 and the 6-arg flag bytes at +0x18/+0x19/+0x1A in argument order.
- **Type 19, 0x0041dcb0 — PASS.** Binary builds a 3-float temp on the stack: fldz → elements 0 and 1 (both stored to [+0xC] and [+0x10] as 0.0 bits), and `fld dword ptr [0x00DB5B4C]` → [+0x14]. The dword at exe address 0x00DB5B4C was read directly from the exe: bytes EC 51 78 3F = **0x3F7851EC** (≈0.97) — exactly the port's constant.

### Tests (audit point 5)
The 7 new tests test the canon sequences, not the implementation surface: float ctors are checked by bit pattern including −0.0 vs +0.0 (types 37/39/40/48/72); byte ctors by value 0xAB landing alone in DWORD 0 (38/74/49/78); word routing by 0xBEEF un-widened and type 90's mixed dword+word placement; no-arg ctors by their immediates including type 19's third element == 0x3F7851EC; the package pair by the −1 default and by two independent flag-packing patterns (0x00010001 and 0x00000100); the start-location select by both branches plus all three position elements and the angle by bits; type 117-with-payload and type 136 Some/None. `next.is_none()` (the N=0 store) is asserted in the float/byte/no-arg tests. Coverage note (non-blocking): a few no-arg rows are asserted on a subset of offsets in their own test (e.g. type 117's zero row checks +0x14, with +0xC/+0x10 covered by the with-payload test) — combined coverage spans every stored element.

### Naming grep (audit point 6)
Diff grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon VA/vtable addresses in code or comments. The only hex literals are test fixture values, structural payload offsets, and the float constant bits 0x3F78_51EC (a value, not an address).

## Widening / exclusion verdict — SOUND

The headline dissolution checks out against the current ledger (the 8 already-合格 rows, 2 cross-ledger rows — 0x0041dd00 and 0x00421810 are indeed absent from ledger-S001, grep count 0 — and 2 non-pure rows), and the widened census shape (pure BsExtraData field-store sequences) is applied consistently. Exclusions spot-verified from the binary, all genuinely non-strict:
- 0x0041e360 — SEH prologue (fs:[0] chain, cookie) + `call eax` through the argument's vtable+0x1F4. ✓
- 0x0041fa20 — SEH prologue + `call 0x0086B930` (heap allocation) for a constructed member pair. ✓
- 0x0041ec50 — SEH prologue + `call edx` through vtable+0x1F4. ✓
- 0x0041f6c0 / 0x0041f740 — SEH prologue + indirect calls (import call + vtable call) on the member release path. ✓
- 0x0041fc20 (type 0x8B) — no call, but payload DWORDs at +0x10/+0x14/+0x18 are loaded from globals 0x0108EC68/6C/70, not from arguments/immediates — correctly outside the strict definition. ✓
- 0x00409690 — SEH prologue present; not an entry-ctor shape. ✓
- 0x00408e30, 0x00401b00, 0x00403260, 0x0040eda0 — disassembled: no byte type store at +0x4 with the vtable/type/next triple (dword/word zero stores at +0x4 instead) — plain struct initialisers, correctly excluded. ✓

## Seam judgements
- **NON-BLOCKING — store order vs final state.** In several binary bodies the payload stores precede or interleave the T/V/N stores (e.g. 0x0041d9e0 stores payload first; 0x0041d870's angle fstp lands before the +0x18 store). All stores target distinct offsets with no read-after-write dependency (the only data-dependent elements, the type-24 select and the type-136 source test, are modelled with identical conditions and operands), so the final object state — the port's model — is identical. Same convention as all previously passed ctor slices.
- **NON-BLOCKING — partial-width stores modelled as full DWORDs.** Byte/word stores (rows 2, 4, 5, 7, 12, 13, 17, 21, 22, 23, 26 and row 16's flag bytes) leave the upper bytes of their DWORD unwritten in the binary; the port materialises them as 0. This is the extra_data.rs file-level documented convention (unwritten = 0) already accepted for earlier slices; no stored byte differs.
- **NON-BLOCKING — comment accuracy on type 136.** The port's doc comment (and the impl lane's status text) says the store "is not performed" when the source is absent; the binary in fact branches to 0x0041EB34 and stores 0 explicitly. The modelled value is identical either way (0 at +0xC); only the comment's mechanism description is imprecise. Worth a one-line comment fix in a later slice; it does not affect any stored element.
- **NON-BLOCKING — impl-lane status wording on 0x0041d5f0.** The lane status parenthetically calls the float a register/fastcall arg "unused by body"; the binary takes the float from the stack slot [esp+4] (the ledger's __fastcall signature carries it there) and the port's f32 parameter reproduces the store exactly. Status-text imprecision only; the implementation is correct.
- No BLOCKING seams found.

## Overall verdict: **PASS — 27/27 rows element-identical to the binary; widening decision and exclusion list verified sound.**

No FAILs. No code changes, no ledger edits, no flips made by this lane (read-only audit).
