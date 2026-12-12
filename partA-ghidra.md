# OpenFallout3 — Step 5, Part A1: Original-Binary Inventory (Ghidra side)

Fallout3.exe v1.7.0.3 (32-bit, x86:LE:32, no PDB), auto-analysed with Ghidra 12.1.4,
project `fallout3` at `A:\Project\openfo3-re\ghidra\`. All exports were produced by
read-only headless post-scripts (`-noanalysis -readOnly`); the project was not
re-analysed and nothing in it was renamed or deleted.

## Export inventory

Exports live on the PC in `A:\Project\openfo3-re\notes\` and mirrored on the VM in
`~/workspace/openfallout3/exports/`. Generator: `ExportAll.java` / `ExportEdges.java`
(PC: `A:\Project\openfo3-re\staging\scripts\`; VM copies in `~/workspace/openfallout3/scripts-local/`).

| File | Rows (excl. header) | Contents |
|---|---|---|
| functions.tsv | 49,356 | entry address, name, namespace, body size (bytes), is-thunk, is-external |
| strings.tsv | 22,530 | every defined string data item: address, value (≤300 chars), length |
| imports.tsv | 313 | PE import surface: 256 symbol-table external symbols + 57 thunk targets, grouped by DLL |
| func_refs.tsv | 49,356 | per function: directly referenced string values (≤40) and directly called imported API names (≤40); built from a single global pass over 1,188,977 references |
| call_edges.tsv | 166,808 | internal caller→callee edges (supplementary; clustering evidence) |
| func_clusters.tsv | 49,356 | per-function subsystem assignment + confidence tier (output of the clustering pass) |
| clusters.json | — | machine-readable counts + landmark evidence per subsystem |

Notes on the raw exports:

- **No function is marked external and none is marked thunk** in this project
  (`is_external`/`is_thunk` are 0 throughout functions.tsv). Imported APIs exist as
  313 external symbols; calls to them resolve through import thunks, which the
  func_refs pass resolves to the external API name.
- **Import surface by DLL** (external symbols + thunk targets): KERNEL32.DLL 136,
  D3DX9_38.DLL 50, WSOCK32.DLL 40, USER32.DLL 30, LIBVORBISFILE.DLL 12, BINKW32.DLL 9,
  WINMM.DLL 8, ADVAPI32.DLL 6, OLE32.DLL 6, XINPUT1_3.DLL 4, COMCTL32.DLL 3,
  D3D9.DLL 2, DINPUT8.DLL 2, DSOUND.DLL 2, SHELL32.DLL 2, GDI32.DLL 1.
- **13,466 functions carry a non-`FUN_*` name**, but 12,472 of those are MSVC
  exception-handling pseudo-functions (`Unwind@…`, `_EH4_LocalUnwind`,
  `___FrameUnwindToState`, `Catch…`) generated from the compiler spec — not real
  code. Only ~1,000 genuinely analysis-derived names remain.
- Referenced-string coverage is intrinsically sparse: only 2,859 functions directly
  reference a defined string and 4,777 directly call an imported API (6,828 with
  either). This is why clustering needs the call-graph tier below.

## Subsystem map

49,356 functions total. Tier key: **T0** = structural (EH stubs / DLL-namespace
import stubs), **T1** = direct evidence (name / referenced strings / called APIs),
**T2** = inferred by call-graph label propagation from T1 labels.

| Subsystem | Functions | % | Landmark evidence |
|---|---|---|---|
| Compiler EH / unwind stubs (not real code) | 12,472 | 25.27% | names `Unwind@…`, `_EH4_GlobalUnwind`, `___FrameUnwindToState`, `Catch_All` |
| Renderer — Gamebryo scene graph / NIF | 6,232 | 12.63% | strings `Characters\_1stPerson\Skeleton.NIF`, `SpecialAnims`; RTTI fragments `NiPointer<ParticleShaderProperty>`; global strings: NiNode ×19, `.nif` ×78 |
| UI / menus (Pip-Boy, HUD, tile menus) | 1,979 | 4.01% | `Interface\Icons\Message Icons\glow_message_vaultboy_sad.dds`, `UIPipBoyHighlight`, `Data\Textures\Interface\Shared\missing_image.dds`; global: PipBoy ×64 |
| Havok physics | 2,292 | 4.64% | `.\Utils\hkaRagdollUtils.cpp`, `hkpShape`, `hkClass`, `Unable to build display geometry from hkpShape geometry data`; global: hkpWorld ×19 |
| World / cell / terrain / LOD | 1,479 | 3.00% | `TESObjectCELL::CellRefLockEnter()`, `c:\_Fallout3\...\TESObjectCELL.cpp`, `CELLS: Trying to get exterior cell…`; global: NavMesh ×128 strings |
| Combat / gameplay (VATS, weapons, perks) | 1,042 | 2.11% | `UIVATSEnterFail`, `UIVATSInsufficientAP`, `ProjectileNode`; global: VATS ×189 |
| AI / packages / pathing | 795 | 1.61% | `c:\_Fallout3\...\Code\Fallout\Ai\FleePackage.cpp`, `Pathing failed while moving to destination`, `Perception` |
| Save / load | 699 | 1.42% | `FO3SAVEGAME`, `SaveGame(): %-5i for form %08X…`, `SAVELOAD: (LoadGame Buffer error)…`, `ExtraDataList::SaveGame` |
| Renderer — D3D9 backend | 563 | 1.14% | D3DX9_38.DLL stub namespace; APIs `D3DXMatrixMultiply`, `D3DXVec3TransformCoord`; shader strings `imagespace\2x\v\HDRbase.v.hlsl`, `imagespace\1x\v\base.v.hlsl` |
| FaceGen / character creation | 493 | 1.00% | `BSFaceGenNiNodeBiped`, `FaceGenEyeLeft`, `c:\_fallout3\...\code\sdk\facegen\FanControls.cpp`; global: FaceGen ×80 |
| Animation (NiController / KF) | 145 | 0.29% | `\MTIdle.KF`, `\*.KF`, `ANIMATION: Could not create ControllerManager Sequence…`, `TESAnimGroup::GetSequenceType` |
| Quests / dialogue | 151 | 0.31% | `TopicInfo %08X "%s" in Quest %s…`, `c:\_Fallout3\...\Dialogue\Conversation.cpp`, `GREETING` |
| Memory / allocators | 200 | 0.41% | APIs `VirtualAlloc`, `HeapAlloc`; strings `malloc`, `Allocator` |
| Particles / effects | 76 | 0.15% | `c:\_Fallout3\...\TempEffects\BSTempEffectParticle.cpp`, `Master Particle Systems`, `ParticleShaderProperty` |
| Input | 76 | 0.15% | APIs `DirectInput8Create`, `GetAsyncKeyState`; DINPUT8.DLL / XINPUT1_3.DLL stub namespaces |
| Scripting (FO3 script VM + condition functions) | 74 | 0.15% | `SCRIPTS: AddItem in script '%s' failed…`, `Script Effect`, condition functions `GetStage >> %0.2f`, `GetIsID >> %0.2f`, `GetFactionRankDifference` |
| Audio (Miles/DSound + Vorbis voice/music) | 43 | 0.09% | LIBVORBISFILE.DLL stubs; strings `Data\Sound\Voice`, `%s.lip` (lip-sync), `Data\Music\Special\%s.mp3`, `data\sound\` |
| BSA / archive / VFS | 30 | 0.06% | string `Data\%s*.bsa` (few direct hits — see confidence notes) |
| Network (Winsock leftovers) | 24 | 0.05% | WSOCK32.DLL stub namespace (40 imported sockets APIs; likely debug/telemetry remnants, no gameplay netcode evidence) |
| Video — Bink | 10 | 0.02% | BINKW32.DLL imports (9 APIs: BinkOpen etc.); string `Bink` |
| ESM/ESP plugin data loading | 7 | 0.01% | strings `*.esp`, `Fallout.esm`, `MASTERFILE: Invalid forms were encountered on load…` (few direct hits — see confidence notes) |
| Threading | 5 | 0.01% | API `CreateThread`; string `multithreadLock` (deliberately strict — see method) |
| Main loop / engine init | 3 | 0.01% | strings `Software\Bethesda Softworks\Fallout3`, `Fallout_default.ini`, `WinMain` |
| **Uncategorized remainder** | **20,466** | **41.47%** | — |

Tier totals: T0 structural 12,528 · T1 direct-evidence 1,197 (+ the T0 DLL stubs) ·
T2 propagated 15,165 · uncategorized 20,466.

## Clustering method

Implemented in `~/workspace/openfallout3/scripts-local/cluster.py` (rule table) +
`cluster2.py` (tiers + propagation); outputs `func_clusters.tsv` / `clusters.json`.

1. **T0 structural**: names containing `Unwind` or starting with `Catch`/`_eh` →
   EH stubs. Functions whose namespace is an imported DLL → that DLL's subsystem
   (D3DX9_38→D3D9 backend, LIBVORBISFILE→audio, XINPUT/DINPUT8→input, WSOCK32→network).
2. **T1 direct evidence**: explicit keyword/regex rules over (a) function name +
   namespace, (b) directly referenced string values, (c) directly called imported
   API names. A function takes the **first matching subsystem** in this priority
   order: Bink video → audio → D3D9 renderer → input → Havok → FaceGen → BSA/VFS →
   ESM loading → scripting → animation → particles → Gamebryo renderer →
   world/cell/terrain → AI/pathing → quests/dialogue → combat/gameplay → UI/menus →
   save/load → threading → memory → main/init. (Specific, unambiguous evidence —
   DLL-backed libraries and distinctive file formats — outranks the broad Gamebryo
   `Ni*`/`BS*` net, which would otherwise swallow everything.)
3. **T2 propagation**: undirected call-graph label propagation from T0/T1 labels
   over the 166,808 internal edges, 6 rounds; an unlabeled function adopts a label
   only when ≥2 labeled neighbours agree and the top label holds ≥50% of its
   labeled neighbours. EH stubs never seed propagation.

## Confidence notes

- **High confidence**: EH stubs (25.27%, name-exact), Havok (vendor source-path
  strings survive in the binary), FaceGen, save/load (`FO3SAVEGAME` format strings),
  D3D9 backend (D3DX imports + HLSL shader path strings), Bink (dedicated DLL).
- **The original source tree leaks through strings**: paths such as
  `c:\_Fallout3\Platforms\Common\Code\Fallout\Ai\FleePackage.cpp`,
  `...\Dialogue\Conversation.cpp`, `...\TempEffects\BSTempEffectParticle.cpp` and
  `...\sdk\facegen\FanControls.cpp` anchor the AI, dialogue, particles and FaceGen
  clusters directly to Bethesda's own module layout.
- **Threading is deliberately under-counted**: an early rule treated any function
  calling `Interlocked*`/`TlsGetValue`/critical-section APIs as "threading" and
  produced a bogus 2,677-function seed set (those are pervasive utility calls).
  The final rule requires `CreateThread`-class APIs or threading strings, leaving
  just 5 direct hits; real threading code is inside the uncategorized remainder
  and in the KERNEL32 import surface (136 APIs, incl. 322 `LeaveCriticalSection`
  call sites in func_refs).
- **ESM loading and BSA/VFS are under-counted at function level** (7 and 30):
  their code paths reference few defined strings directly (record-type handling is
  table/vtable driven), so most of both subsystems sits in the uncategorized
  remainder and in T2 neighbours labelled Gamebryo/world. The strings that do
  exist (`MASTERFILE: …`, `Data\%s*.bsa`, `Fallout.esm`) confirm the subsystems;
  their true size needs the data-side census (ESM record types / BSA classes)
  rather than function evidence.
- **T2 labels are inference, not evidence**: propagation assigns by neighbourhood
  majority, so boundary functions (shared utility code called from several
  subsystems) can be pulled to the largest neighbour — the Gamebryo cluster's
  12.63% should be read as "Gamebryo + everything that mostly talks to it".
- **Uncategorized remainder: 20,466 functions (41.47%)** — functions with no direct
  string/API evidence whose call neighbourhoods were too mixed or too sparse to
  label. This is the honest floor of a no-symbols binary: it contains most of the
  ESM/BSA data layer, threading, CRT/library code, and small utility functions.
  It is reported as-is rather than force-assigned.

## Scripts & logs (PC)

- `A:\Project\openfo3-re\staging\scripts\ExportAll.java`, `ExportEdges.java`
- `A:\Project\openfo3-re\staging\run-export.bat`, `run-edges.bat`
- Logs: `A:\Project\openfo3-re\staging\ghidra-export.log` (49,356 functions /
  22,530 strings / 313 imports / 1,188,977 references scanned),
  `ghidra-edges.log` (166,808 edges).
