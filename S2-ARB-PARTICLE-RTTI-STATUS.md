# S2-ARB-PARTICLE-RTTI — binary arbitration, 8 PARTICLE rows (ledger-G072)

Lane: VM only, no code changes, no ledger flips, no PC work.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe (PE32, imagebase
0x400000; .text VA 0x401000; .rdata VA 0xd9b000; .data VA 0xf46000, file-backed
raw data ends VA 0x106c800 — every .data address above that is zero-initialised
BSS, so RTTI objects there exist only as constructed by their thunks).
Method: objdump disassembly of the real functions + a mechanical scan of all
480 NiRTTI constructor thunks (pattern `push base; push name; mov ecx,obj;
call 0x7bb010`). Common ctor 0x7bb010 proven from its body:
`mov edx,[esp+8]; mov ecx,[esp+4]; mov [eax],ecx; mov [eax+4],edx; ret 8`
— i.e. every RTTI object is exactly 2 dwords: **{+0 = name-string ptr,
+4 = base-object ptr}**. Root object 0x108ed88 = {"NiObject" @0xe20918,
base 0} (thunk 0xcffd80: push 0; push 0xe20918; mov ecx,0x108ed88).

## HEADLINE CORRECTION to both prior records

The prior lanes conflated two different Ghidra labels. In the real exe:
- the three disputed accessors return objects at 0x1091f78 / 0x1091f98 /
  0x1092688 (interpolator/controller RTTI, thunk block 0xd012a0–0xd01490);
- the IsTargetModifier bodies compare against **0x116ec38**, a completely
  different object (particle RTTI, thunk block 0xd83200–0xd83820) — NOT
  0x1091f98. The fix lane's statement "the compared object at 0x1091f98
  is constructed as NiKeyBasedInterpolator" is therefore wrong: the
  compared object's identity is settled and is exactly the class the
  canon check expects (see rows 5–6).

Real particle RTTI objects (for contrast, all thunk-verified):
- 0x116ebd8 NiParticleSystem {name 0xe8c06c, base 0x1090554 NiParticles →
  NiGeometry → NiAVObject → NiObjectNET → NiObject}; real accessor
  **0xabb750** (`mov eax,0x116ebd8; ret`).
- 0x116ebf8 NiPSysMeshEmitter {name 0xe8bcd4, base 0x116ec38}; real
  accessor **0xabf010**.
- 0x116ebe0 NiPSysEmitterCtlr {name 0xe8bf08, base 0x116ec78
  NiPSysModifierCtlr → NiSingleInterpController → NiInterpController →
  NiTimeController → NiObject}; real accessor **0xabbff0**.
- 0x116ee58 NiPSysEmitterCtlrData {name 0xe8bef0, base NiObject}; real
  accessor **0xacbf30** (a different class from NiPSysEmitterCtlr).
- 0x116ec70 NiPSysVolumeEmitter {name 0xe8d348, base 0x116ec38}.

## Per-row settlement table

| VA | Ledger attribution | Verdict | Binary-proven content (what the port must return / do) |
|---|---|---|---|
| 008b4ff0 | niparticlesystem.cpp, `RET &g_01202538_arg1`; port `ParticleSystem::class_names() = ["NiParticleSystem"]` | **SETTLED-LEDGER-WRONG** | Body: `mov eax,0x1091f78; ret` (0x8b4ff0). Thunk 0xd013f0 constructs 0x1091f78 = {"NiGeomMorpherController" @0xe2c8f8, base 0x1091ef4}. Full chain: NiGeomMorpherController → NiInterpController (0x1091ef4, thunk 0xd012a0) → NiTimeController (0x108f3ec, thunk 0xd00170) → NiObject (0x108ed88, base 0). This VA denotes NiGeomMorpherController's RTTI accessor, not NiParticleSystem's (real one: 0xabb750 → 0x116ebd8, chain above). Port content for this VA, element by element: name "NiGeomMorpherController", base chain ["NiInterpController","NiTimeController","NiObject"]. The port's ["NiParticleSystem"] does not match this VA. |
| 00c1c2f0 | nipsysemitterctlr.cpp, coverage-gaps marker, `RET &g_01203340_arg1`; port `EmitterController::class_names() = ["NiPSysEmitterCtlr"]` | **SETTLED-LEDGER-WRONG** (the VA itself) | At 0xc1c2f0 the real exe has a large unrelated function (`push ebx; mov ebx,[0xd9b224]; push esi/edi; …` ebp-frame, import calls) — there is NO accessor at this VA; it is a decomp/marker VA, not a real-exe accessor address. The real NiPSysEmitterCtlr RTTI accessor is **0xabbff0** → object 0x116ebe0 = {"NiPSysEmitterCtlr" @0xe8bf08, base 0x116ec78}. Full chain: NiPSysEmitterCtlr → NiPSysModifierCtlr → NiSingleInterpController → NiInterpController → NiTimeController → NiObject. Port content: name "NiPSysEmitterCtlr" plus that base chain (the port's single-name list has the right name but drops the chain). Do not confuse with NiPSysEmitterCtlrData (0x116ee58, accessor 0xacbf30). |
| 008b6c30 | nipsysmeshemitter.cpp, `RET &g_01202500`; port `mesh_emitter_class_names() = ["NiPSysMeshEmitter"]` | **SETTLED-LEDGER-WRONG** | Body: `mov eax,0x1091f98; ret` (0x8b6c30). Thunk 0xd01470 constructs 0x1091f98 = {"NiKeyBasedInterpolator" @0xe2daac, base 0x1092a00}. Chain: NiKeyBasedInterpolator → NiInterpolator (0x1092a00 {"NiInterpolator" @0xe313d0}, thunk 0xd01d30) → NiObject. This VA denotes NiKeyBasedInterpolator's RTTI accessor, not the mesh emitter's (real one: 0xabf010 → 0x116ebf8 NiPSysMeshEmitter). Port content for this VA: name "NiKeyBasedInterpolator", base chain ["NiInterpolator","NiObject"]. |
| 008b7570 | nipsysmeshemitter.cpp, `RET &g_01202508`; port `volume_emitter_class_names() = ["NiPSysVolumeEmitter"]` | **SETTLED-LEDGER-WRONG** | Body: `mov eax,0x1092688; ret` (0x8b7570). Thunk 0xd01490 constructs 0x1092688 = {"NiColorInterpolator" @0xe2c9b8, base 0x1091f98}. Chain: NiColorInterpolator → NiKeyBasedInterpolator → NiInterpolator → NiObject. This VA denotes NiColorInterpolator's RTTI accessor, not NiPSysVolumeEmitter's (real NiPSysVolumeEmitter object: 0x116ec70, thunk 0xd83400, base 0x116ec38 NiPSysEmitter). Port content for this VA: name "NiColorInterpolator", base chain ["NiKeyBasedInterpolator","NiInterpolator","NiObject"]. |
| 00abbda0 | nipsysemitterctlr.cpp IsTargetModifier (controller variant); port `is_target_modifier(..., emitter_modifier_class_id: caller-supplied)` | **SETTLED-BINARY** | Real body 0xabbda0: call 0x8b2580 (target gate on this); false → return false. FindModifier call 0xabaf00 with target = [this+0x2c], key = this+0x38; null → false. RTTI via vtbl call [vtbl+8]; null → false. Walk: `cmp eax,0x116ec38` at 0xabbdd0, follow [eax+4] base links until null; true iff any entry == **0x116ec38**. Thunk 0xd83320 constructs 0x116ec38 = {"NiPSysEmitter" @0xe8cc68, base 0x116ec68 NiPSysModifier → NiObject}. So the checked class is NiPSysEmitter — exactly the emitter class canon expects; there is no conflict. Port fix (no further evidence needed): the class-id parameter must be the NiPSysEmitter RTTI identity, i.e. chain ["NiPSysEmitter","NiPSysModifier","NiObject"], not an arbitrary caller value and not NiKeyBasedInterpolator. |
| 00acba70 | nipsysemitterctlr.cpp IsTargetModifier (particle-system variant); same port function | **SETTLED-BINARY** | Real body 0xacba70: gate call 0xac6740(pkTarget); false → false. FindModifier 0xabaf00 on pkTarget with key at this+0x38; null → false. RTTI via vtbl+8; walk [eax+4]; `cmp eax,0x116ec38` at 0xacbaa0; true iff the chain contains **0x116ec38 = NiPSysEmitter** (same object/thunk as row 00abbda0). Same port fix as above. |
| 00855550 | nipsysmeshemitter.cpp static-init shell, ledger `CALL FUN_00c31750()`; port `init_mesh_emitter_class` = counter increment | **SETTLED-BINARY** (behaviour complete; remaining question is representation only) | Real body is exactly 5 bytes: `jmp 0x831b00` at 0x855550, nothing else — no value, no counter, no local state. It forwards ecx (this) and the caller's stack unchanged; target 0x831b00 is a thiscall function ending `ret 4` (one stack argument), so this row forwards this + that one argument and returns whatever the target returns. (The ledger's FUN_00c31750 is a Ghidra label, not the real target VA.) Provable port representation: a direct forward/call to the base function with the same this and argument — not a counter increment, which only counts invocations and cannot be element-proven against a forward. |
| 00abf400 | nipsysmeshemitter.cpp CloneItems; port `clone_items` discards the mapped lookup and always registers a fresh clone of the source geometry | **SETTLED-BINARY** (behaviour complete; remaining question is representation only) | Real body 0xabf400, element by element: (1) base call 0xac5ed0(process). (2) clone-map lookup 0xbea7b0(map = [process+0], key = this, out) → output emitter = the map's clone of this. (3) Loop i over count = u16 at [this+0x60], items = array at [this+0x58]; null items skipped. (4) Per item: map lookup(item) succeeds → output.SetSkinGeom (call 0xabf2a0) with the MAPPED CLONE object; fails → SetSkinGeom with the ORIGINAL item. Nothing else. Required port representation: CloneProcess must be an object→object map whose lookup returns the cloned geometry object itself (a distinct object/value from the source), and `clone_items` must pass that mapped object on success and the original on failure. An id→id map that discards the mapped object cannot express the mapped-vs-original choice; with the object-valued map the row is fully provable as written above. |

## Summary

**8 of 8 rows settled from the binary; 0 STILL-BLOCKED.**
- 4 SETTLED-LEDGER-WRONG: 008b4ff0 (NiGeomMorpherController, not
  NiParticleSystem), 008b6c30 (NiKeyBasedInterpolator, not
  NiPSysMeshEmitter), 008b7570 (NiColorInterpolator, not
  NiPSysVolumeEmitter), 00c1c2f0 (no accessor at this VA in the real
  exe; real NiPSysEmitterCtlr accessor is 0xabbff0 → 0x116ebe0).
  For the first three, the ledger's per-file attribution and the
  port's single-name lists for those VAs are both wrong; the correct
  name + full base chain for each is stated in the table and is
  implementation-ready.
- 2 SETTLED-BINARY: 00abbda0 / 00acba70 — the compared RTTI object is
  0x116ec38 = NiPSysEmitter, so the canon behaviour is exactly as the
  ledger traces describe, with the class-id value now pinned; the
  port only needs its caller-supplied class-id fixed to that identity.
- 2 SETTLED-BINARY (behaviour complete, representation-only remainder):
  00855550 (single tail jump to 0x831b00 — represent as a direct
  forward) and 00abf400 (CloneItems — represent CloneProcess as an
  object-valued clone map). No behaviour is underdetermined in either.

No code was changed and no ledger rows were flipped by this lane.
