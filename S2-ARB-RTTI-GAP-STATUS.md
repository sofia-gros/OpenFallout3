# S2-ARB-RTTI-GAP status — COMPLETE (VM-side only, no edits to ledger/code/worktrees)

## Verdict summary
- **All 39 GAP rows: class (c) LEDGER-DEFECT — mis-keyed duplicates, each fully resolved to a settled binary initializer.** None is (b) twin-space-only, none (d) unproven, and none needs a new (a) extraction: every row's real initializer is already one of the GEN lane's 429 drafted rows.
- Mechanism: each GAP row's ledger `va` field = the **object-address token embedded in the twin placeholder symbol name** (`??__Eg_01268f78@@YAXXZ`, twin global `g_01268f78`), not the initializer's function VA. Each row's own canon_trace states the truth: "??__E bound in canon-index at VA 00d83690 size 21 bytes" (etc.) — that bound VA is the real initializer, in this exe, already in the GEN parameter table with name/base extracted from exe bytes. Ledger-S052 in fact contains both rows: one keyed at the bound VA (GEN-drafted) and the duplicate keyed at the bogus object VA (the GAP row, same canon_symbol).
- Consistency check passed for all 39: bound size (21 with base / 18 root) matches the GEN row, and the 5 traces whose placeholder arg1 is `(const char*)0` (0126f59c, 0126f7c4, 01270910, 01270920, 01270928) are exactly the 5 whose GEN row has base_va = 0.

## What the GAP VAs actually hold
- This exe (playercam-work/Fallout3.exe, imagebase 0x400000, SizeOfImage 0xf6c000): 0x01268f78/84/90 + 0x01269160 lie in **.rsrc**; the other 35 lie in **.reloc**. Bytes there are resource data / base-relocation-table data (the GEN "pattern mismatch" hex dumps — float-like dword sequences), not code and not NiRTTI objects (an NiRTTI object is 8 bytes {name*, base*} in .data; .data here spans 0x00f46000–0x0117b79c). Zero imm32 occurrences of any GAP VA anywhere in the exe file; no call site references them.
- Twin space (f3_decomp): units.json indexes functions only; **no twin function exists at any GAP VA** (max twin function address overall = 0x00d9a5f3). The twin *source* does declare the names as placeholder globals — `src/generated/global_object_initializers_o2.cpp:1013: GlobalObjectO2_00a7b610 g_01268f78(g_01268f78_arg0, g_01268f78_arg1);` (likewise g_0126f0f0 at line 2170) — i.e. in twin space 0x0126xxxx is a symbol-name token, not a bound address; the twin unit for that file binds the corresponding ??__E function at the bound VA (all 39 bound VAs verified present in the twin unit's 430 functions).

## Ctor-VA arbitration (0x00a7b610 vs 0x007bb010): GEN lane CONFIRMED
- Real exe at **0x007bb010**: `8b542408 8bc1 8b4c2404 8908 895004 c20800` = mov edx,[esp+8]; mov eax,ecx; mov ecx,[esp+4]; mov [eax],ecx (name→+0); mov [eax+4],edx (base→+4); ret 8 — exactly NiRTTI(name, base). **498 E8 call sites in .text target 0x007bb010; 0 target 0x00a7b610.**
- Real exe at 0x00a7b610 (.text): dword table `08020000 d994240c 020000d9 94241002…` — data, not a ctor body.
- Twin confirms the same: units.json binds `??0NiRTTI@@QAE@PBDPBV0@@Z` at **0x007bb010, size 18** in src/gamebryo2.2/corelibs/nimain/nirtti.cpp, and the o2 unit's symbol table maps `??0GlobalObjectO2_00a7b610@@QAE@PBD0@Z` → **0x007bb010**. So "00a7b610" is a name-embedded twin token inside the placeholder type name GlobalObjectO2_00a7b610, never an address in either space.
- **Which VA the ledger's other S052 traces assume:** textually they all name the ctor "GlobalObjectO2_00a7b610 / ctor VA 0x00a7b610", but every bound ??__E body they cite physically calls 0x007bb010 — i.e. the traces' *names* assume the twin token, their *bindings* assume 0x007bb010, and 0x007bb010 is the only VA any implementation should use.

## Per-row resolution (ledger VA → real initializer VA (size) → object VA → name → base)
| ledger VA | bound init VA | object VA | name | base |
|---|---|---|---|---|
| 0x1268f78 | 00d83690 (21 B) | 0x0116ee08 | NiPSysFieldMaxDistanceCtlr | NiPSysModifierFloatCtlr |
| 0x1268f84 | 00d836b0 (21 B) | 0x0116ee10 | NiPSysFieldMagnitudeCtlr | NiPSysModifierFloatCtlr |
| 0x1268f90 | 00d836d0 (21 B) | 0x0116ee18 | NiPSysFieldAttenuationCtlr | NiPSysModifierFloatCtlr |
| 0x1269160 | 00d836f0 (21 B) | 0x0116ee20 | NiPSysEmitterSpeedCtlr | NiPSysModifierFloatCtlr |
| 0x126f0f0 | 00d83710 (21 B) | 0x0116ee28 | NiPSysEmitterPlanarAngleVarCtlr | NiPSysModifierFloatCtlr |
| 0x126f554 | 00d83730 (21 B) | 0x0116ee30 | NiPSysEmitterPlanarAngleCtlr | NiPSysModifierFloatCtlr |
| 0x126f59c | 00d01130 (18 B) | 0x01091b14 | NiD3DShaderConstantMap | — (root, base 0) |
| 0x126f5a4 | 00d83750 (21 B) | 0x0116ee38 | NiPSysEmitterLifeSpanCtlr | NiPSysModifierFloatCtlr |
| 0x126f5ac | 00d83770 (21 B) | 0x0116ee40 | NiPSysEmitterInitialRadiusCtlr | NiPSysModifierFloatCtlr |
| 0x126f5b4 | 00d83790 (21 B) | 0x0116ee48 | NiPSysEmitterDeclinationVarCtlr | NiPSysModifierFloatCtlr |
| 0x126f5bc | 00d837b0 (21 B) | 0x0116ee50 | NiPSysEmitterDeclinationCtlr | NiPSysModifierFloatCtlr |
| 0x126f5c4 | 00d837d0 (21 B) | 0x0116ee58 | NiPSysEmitterCtlrData | NiObject |
| 0x126f5d8 | 00d837f0 (21 B) | 0x0116ee60 | NiPSysDragModifier | NiPSysModifier |
| 0x126f5e0 | 00d83810 (21 B) | 0x0116ee68 | NiPSysDragFieldModifier | NiPSysFieldModifier |
| 0x126f5e8 | 00d83830 (21 B) | 0x0116ee70 | NiPSysColorModifier | NiPSysModifier |
| 0x126f5f0 | 00d83850 (21 B) | 0x0116ee78 | NiPSysColliderManager | NiPSysModifier |
| 0x126f754 | 00d83870 (21 B) | 0x0116ee80 | NiPSysBoundUpdateModifier | NiPSysModifier |
| 0x126f75c | 00d83890 (21 B) | 0x0116ee88 | NiPSysBombModifier | NiPSysModifier |
| 0x126f7c4 | 00d7dcb0 (18 B) | 0x011692c4 | bhkPositionConstraintMotor | — (root, base 0) |
| 0x126f9a4 | 00d838b0 (21 B) | 0x0116ee90 | NiPSysAgeDeathModifier | NiPSysModifier |
| 0x126f9ac | 00d838d0 (21 B) | 0x0116ee98 | NiPSysAirFieldSpreadCtlr | NiPSysModifierFloatCtlr |
| 0x126f9b4 | 00d838f0 (21 B) | 0x0116eea0 | NiPSysAirFieldModifier | NiPSysFieldModifier |
| 0x126f9d0 | 00d83910 (21 B) | 0x0116eea8 | NiPSysAirFieldInheritVelocityCtlr | NiPSysModifierFloatCtlr |
| 0x126f9d8 | 00d83930 (21 B) | 0x0116eeb0 | NiPSysAirFieldAirFrictionCtlr | NiPSysModifierFloatCtlr |
| 0x126f9e8 | 00d83950 (21 B) | 0x0116eeb8 | NiMeshPSysData | NiPSysData |
| 0x126f9f0 | 00d83970 (21 B) | 0x0116eec0 | NiPSysFieldModifier | NiPSysModifier |
| 0x126f9f8 | 00d83990 (21 B) | 0x0116eec8 | NiPSysCollider | NiObject |
| 0x126fa40 | 00d839b0 (21 B) | 0x0116eed0 | NiPSysModifierBoolCtlr | NiPSysModifierCtlr |
| 0x126fa48 | 00d839d0 (21 B) | 0x0116eed8 | NiPSysModifierFloatCtlr | NiPSysModifierCtlr |
| 0x126fab4 | 00d839f0 (21 B) | 0x0116eeec | BSFadeNode | NiNode |
| 0x12708e4 | 00d83a70 (21 B) | 0x0116ef1c | DistantLODShaderProperty | BSShaderLightingProperty |
| 0x12708ec | 00d83db0 (21 B) | 0x0116f448 | TallGrassShaderProperty | BSShaderLightingProperty |
| 0x12708f8 | 00d83dd0 (21 B) | 0x0116fc60 | ShadowSceneNode | NiNode |
| 0x1270900 | 00d83e10 (21 B) | 0x0116fd88 | BSShaderAccumulator | NiAlphaAccumulator |
| 0x1270908 | 00d83e40 (21 B) | 0x0116fd98 | BSShaderPPLightingProperty | BSShaderLightingProperty |
| 0x1270910 | 00d7dcd0 (18 B) | 0x011692cc | bhkVelocityConstraintMotor | — (root, base 0) |
| 0x1270918 | 00d83e60 (21 B) | 0x0116fda0 | WaterShaderProperty | BSShaderProperty |
| 0x1270920 | 00d7dcf0 (18 B) | 0x011692d4 | bhkSpringDamperConstraintMotor | — (root, base 0) |
| 0x1270928 | 00d865a0 (18 B) | 0x0117a600 | NiGPUProgramCache | — (root, base 0) |

Scratch evidence: ~/workspace/openfallout3/step2-scratch-arb-rtti-gap/ (ledger_gap_rows.json, bound_map.json, per_row_table.md).
Recommendation to parent: the 39 GAP rows should be closed as duplicates of their bound-VA S052 rows (already GEN-drafted); no new implementation work exists for them. No ledger was edited by this lane.
