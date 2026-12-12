# S2-RA-PARTICLE-RTTI — independent re-audit, 7 PARTICLE-RTTI rows: COMPLETE

Lane: VM re-audit only, no PC builds/tests, no ledger flips, no code changes.
Target: PC A:\Project\openfo3-s2-w27, branch port/s2-w27, HEAD 15b6c8f8bfc3dd0af3a2bcbf800e479009be9ac6 (on 3330688).
Spec: S2-ARB-PARTICLE-RTTI-STATUS.md. Impl record: S2-W3-PARTICLE-RTTI-IMPL-STATUS.md.
Code read from PC git at the exact HEAD (read-only `git show`/`git diff`/`git grep` via SSH helper, owner-authorized). Diff 3330688..15b6c8f saved at ~/workspace/openfallout3/ra-particle-scratch/diff.txt; its index lines confirm the committed blobs (particle_mesh_emitter.rs 8941075, particle_system.rs 3190b8a) match the impl record. Local VM scratch copies do NOT match those blobs and were NOT used as evidence.

## Independent binary re-verification (VM Fallout3.exe, objdump — not taken from either record)

- Common RTTI ctor 0x7bb010 re-read: `mov edx,[esp+8]; mov ecx,[esp+4]; mov [eax],ecx; mov [eax+4],edx; ret 8` → object = {+0 name ptr, +4 base ptr}; thunk push order is base first, name second.
- Accessors re-read: 0x8b4ff0 `mov eax,0x1091f78; ret`; 0x8b6c30 `mov eax,0x1091f98; ret`; 0x8b7570 `mov eax,0x1092688; ret`.
- Thunks + name strings re-read (thunk → {name @VA, base}):
  - 0x1091f78 (thunk 0xd013f0) = {"NiGeomMorpherController" @0xe2c8f8, base 0x1091ef4}; 0x1091ef4 (0xd012a0) = {"NiInterpController" @0xe2cd50, base 0x108f3ec}; 0x108f3ec (0xd00170) = {"NiTimeController" @0xe2215c, base 0x108ed88}; 0x108ed88 (0xcffd80) = {"NiObject" @0xe20918, base 0}.
  - 0x1091f98 (thunk 0xd01470) = {"NiKeyBasedInterpolator" @0xe2daac, base 0x1092a00}; 0x1092a00 (0xd01d30) = {"NiInterpolator" @0xe313d0, base 0x108ed88}.
  - 0x1092688 (thunk 0xd01490) = {"NiColorInterpolator" @0xe2c9b8, base 0x1091f98}.
  - Chains: 0x1091f78 → NiGeomMorpherController/NiInterpController/NiTimeController/NiObject; 0x1091f98 → NiKeyBasedInterpolator/NiInterpolator/NiObject; 0x1092688 → NiColorInterpolator/NiKeyBasedInterpolator/NiInterpolator/NiObject.
- IsTargetModifier pin re-read: 0x116ec38 (thunk 0xd83320) = {"NiPSysEmitter" @0xe8cc68, base 0x116ec68}; 0x116ec68 (thunk 0xd833e0) = {"NiPSysModifier" @0xe8d280, base 0x108ed88 NiObject}. Bodies: 0xabbda0 has `cmp eax,0x116ec38` at 0xabbdd0 with [eax+4] base-link walk (gate call 0x8b2580, FindModifier 0xabaf00 on [this+0x2c] key this+0x38, vtbl+8 RTTI, null→false at each step); 0xacba70 has `cmp eax,0x116ec38` at 0xacbaa0, same walk (gate 0xac6740 on the stack target, `ret 4`).
- 00855550 re-read: exactly 5 bytes `e9 … jmp 0x831b00` at 0x855550, then int3 padding. Target 0x831b00: uses ecx as this (`mov ebx,ecx`), reads one stack argument, ends `ret 4` — a thiscall with one stack arg whose return value is the function's own.
- CloneItems 0xabf400 re-read in full: base call 0xac5ed0(process) FIRST and unconditional; clone-map lookup 0xbea7b0 (map=[process+0], key=this) whose success is NEVER tested — the out slot is loaded (0xabf42a) and used as SetSkinGeom's this regardless; loop bound = `movzwl [esi+0x60]` re-read every iteration (0xabf424/0xabf462), items = array at [esi+0x58], item = [edx+edi*4]; null item skipped (`test ebx,ebx; je` 0xabf43b); per item lookup 0xbea7b0 tested: success → push mapped out object, failure → push original ebx; call 0xabf2a0 (SetSkinGeom) with ecx=output. `ret 4`.

## Per-row verdicts (7 rows)

| VA | Verdict | Evidence |
|---|---|---|
| 008b4ff0 | **PASS** | Port `ParticleSystem::class_names()` = ["NiGeomMorpherController","NiInterpController","NiTimeController","NiObject"] — exact strings and order of the independently re-walked chain of 0x1091f78. |
| 008b6c30 | **PASS** | Port `mesh_emitter_class_names()` = ["NiKeyBasedInterpolator","NiInterpolator","NiObject"] — exact chain of 0x1091f98. |
| 008b7570 | **PASS** | Port `volume_emitter_class_names()` = ["NiColorInterpolator","NiKeyBasedInterpolator","NiInterpolator","NiObject"] — exact chain of 0x1092688. |
| 00abbda0 | **PASS** | Caller-supplied class-id parameter removed; comparison pinned to `EMITTER_CLASS_ID = 0x0116_EC38`; `emitter_class_names()` = ["NiPSysEmitter","NiPSysModifier","NiObject"] matches the re-verified chain of 0x116ec38. Full HEAD body re-read: gate → find-by-key null→false → walk of the chain slice against the pinned constant → false. |
| 00acba70 | **PASS** | Same port function / same pin; binary body independently confirmed to compare against the same 0x116ec38 (cmp at 0xacbaa0). |
| 00855550 | **PASS** | Port `init_mesh_emitter_class(emitter, argument, base_entry)` is a direct forward: forwards `this` and the one stack argument unchanged, returns the base entry's result, no counter, no local state — element-exact against the 5-byte jmp to the `ret 4` thiscall target. |
| 00abf400 | **NOT-PASS** | Proven sub-elements: CloneProcess is now an object→object map (`geometry_clones: HashMap<u32, MeshGeometryData>`, `emitter_clones: HashMap<u32, MeshEmitter>`) whose lookups return the cloned object itself; per item the port registers the mapped clone object on lookup success and the original geometry on failure; the output emitter is the map's clone of this (when present); registrations go through `set_skin_geom` on that output. UNPROVEN / DIVERGENT elements, named: (1) **Base call unconditional-and-first** — canon calls 0xac5ed0(process) unconditionally before any lookup; the port records `base_clone_calls += 1` only after resolving all items AND only if `lookup_emitter_clone_mut(self_id)` succeeds — with no emitter clone in the map the function returns early and the base call never happens (canon has no such condition; "identical when data present" is not sufficient under the standing pattern). (2) **Output-emitter use unconditional** — canon never tests the this-lookup's success and uses its out slot as SetSkinGeom's this for every item; the port aborts the whole function (zero registrations) when the emitter clone is absent. (3) **Loop bound** — canon's bound is the u16 count at this+0x60, re-read each iteration and independent of the +0x58 array; the port iterates a one-time `self.slots` snapshot — the count has no independent representation in the port model (merged into the slot vector), so this element is not proven. (4) **Null-item skip** — canon skips null array entries (`test ebx,ebx` at 0xabf43b); port slots hold geometry by value, so a null entry is unrepresentable and the skip has no port element to prove — the impl lane's "structural" note asserts this rather than proving it. |

## Naming grep
`FUN_|DAT_|Cls_|GlobalObjectO2` over the full diff 3330688..15b6c8f (both files, comments included): **0 matches**. (Canon class names appear only as data strings — proper names, not violations.)

## Blast radius of the CloneProcess representation change — impl lane's claim CONFIRMED
Checked the diff myself (only 2 files, hunks enumerated) plus `git grep` at HEAD 15b6c8f over crates/fo3_render/src:
- The removed id-only `map` field / `lookup()` have no remaining users: no `process.map` / CloneProcess `lookup(` call sites exist at HEAD (the only `lookup(` hits are the unrelated ui_xml atlas).
- Every other CloneProcess user touches only `process_clone_calls`: particle_system.rs process_clone bodies at 616 (increment at 617), 1048 (increments at 1049/1050), 2426 (increment at 2427); the 810/849 bodies increment their own structs' fields; copy_member_data (1488) / create_clone (1499) / the 2398 body take the process as unused `_process`. Outside particle_system.rs, the only CloneProcess reference in the crate is particle_mesh_emitter.rs (import + clone_items itself).
- No already-flipped row's proven element was altered by this commit outside the 7 in-scope rows.

## 00c1c2f0 — confirmed NOT touched, remains pending
The diff 3330688..15b6c8f touches only particle_system.rs and particle_mesh_emitter.rs, and contains no EmitterController / NiPSysEmitterCtlr content (grep of the diff: zero). That row's port content is unchanged by this commit and stays pending, as scoped.

## Flip-ready count
**6 of 7 rows flip-ready** (008b4ff0, 008b6c30, 008b7570, 00abbda0, 00acba70, 00855550). 00abf400 is NOT flip-ready: the object-valued map and the mapped-vs-original choice are proven, but the unconditional base call, the unconditional use of the this-lookup output, the independent u16 loop bound, and the null-item skip are not expressed/proven in the port (named above). No ledger rows were flipped by this lane; no PC builds/tests were run.
