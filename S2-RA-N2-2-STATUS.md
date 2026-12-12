# S2-RA-N2-2 — STATUS (independent re-audit round 2, 4 previously-failed rows)
Lane: S2-RA-N2-2. Started 2026-12-06. VM-side only, no builds.
Target: commit 643eb4d03dace7bda3ede896e7aab6cbe8f9a169 on port/s2-w92 (PC A:\Project\openfo3-s2-w92)
File: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (+80/-32 vs dbe619f)
- [x] File obtained via git archive from PC (A:\tmp\n2-2-ra.tar); LF-normalized blob hash d5782c1f59d5d579453b59f242615b59ac687da8 MATCHES commit object (git rev-parse 643eb4d:<path> on PC).
- [x] Diff dbe619f..643eb4d: single file, 16 hunks — only fixed_string_release, BSWin32TaskletData body/docs, and their tests. No other row's code changed.
- [x] Own disassembly (capstone, Fallout3.exe v1.7.0.3 local copy, md5 cca1519163124089e768cfe336c416a5) of all 4 VAs — scratch disasm.txt.
- [x] No decompiler identifiers (FUN_/DAT_/param_/unk_): 0 in whole file, 0 in added diff lines.
- [x] Element-by-element comparison done. Tests reviewed per row.

## VERDICT: PASS (4/4)

### PASS — NiShader (G345:272, 0085a2f0)
Binary: 0085a2f9 mov eax,[esi+8]; cmp vs [0xe207a8]; 0085a30b add eax,-8; push eax; call [0xd9b064].
Impl: destroy_ni_shader calls fixed_string_release(name_value_0x08) which now does value.sub(8). Other elements unchanged by diff (store 0xe24eac, inlined base 0xdb7764 + dec 0x108ed80).

### PASS — NiExtraDataController (G345:96, 008d0f30)
Binary: 008d0f5b mov eax,[esi+0x38]; 008d0f66 add eax,-8; push; call ebx=[0xd9b064].
Impl: fixed_string_release(name_value_0x38) now sub(8). Undisturbed PASS elements confirmed in code & binary: order +0x3c checked release (008d0f41-59) → +0x38 string → +0x34 checked release (008d0f6c-84) → tail jmp 0x837e80 (008d0f8b).

### PASS — NiMaterialLibrary (G022:379, 0085bd60)
Binary: leading call 0x85bd20(this) at 0085bd64-6b (after store 0xe251cc); 0085bd70 mov eax,[esi+8]; 0085bd84 add eax,-8; push; call edi=[0xd9b064]; inlined base 0xdb7764/dec.
Impl: member_teardown first, then fixed_string_release(name_value_0x08) sub(8), then ref_object_base_teardown. Undisturbed.

### PASS — BSWin32TaskletData (G351:405, 00bce490)
Binary: 00bce494 lea edi,[esi+0x10]; 00bce499 store 0xe01e3c; call 0xbce450; 00bce4a4 cmp [esi+8],0 (test BEFORE zero); 00bce4a8 mov [edi],0 = holder offset 0; 00bce4ae store 0xe01e28; je skip; 00bce4b6 mov [esi+8],0 only if non-null. No write to holder+0x10 ([esi+0x20]) anywhere.
Impl: state.holder_0x10.vtable = 0 (holder offset 0) after holder_teardown and after task_present test; held_object_0x10 never written; order/semantics of all other elements identical to round-1 PASS.

### Test pinning — PASS (judged from test code)
String tests (all 3 rows): fake block data=base+8, set_string_count writes count at base+0 (=data-8), set_ref_count writes guard at base+4 (=data-4) with distinct values (Shader 0x5555, ExtraData 0x3333, Material 0x2222). Assert dec event address == base, count decremented by 1, guard unchanged. OLD sub(4) code would emit dec at base+4, decrement the guard, and leave count untouched — fails on all three assertions.
Tasklet tests (both branches): vtable preset 0xbeef, held_object preset to a live pointer saved as `held`; assert holder vtable==0 AND held_object_0x10==held. OLD code left vtable=0xbeef and nulled held — fails both assertions, in both task-present and task-absent tests.

### Diff scope — CONFIRMED
git diff --stat/name-only dbe619f..643eb4d = 1 file only. Hunks touch only: fixed_string_release (sub 4→8 + comment), tasklet holder struct/body docs + the single zero-store line (held_object_0x10 → vtable), new string-count test helpers, the 3 string tests, the 2 tasklet tests. No other row's code changed.
