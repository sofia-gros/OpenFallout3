# S2-RA-PARTICLE-FULL — FULL per-item independent re-audit of ALL remaining unflipped PARTICLE rows (w27 @ b25527e)

Lane: S2-RA-PARTICLE-FULL (VM, read-only audit; no builds, no tests, no
flips, no code changes). Port read from the VM git-archive extract of
A:\Project\openfo3-s2-w27 @ b25527ec35ccb468bfe198ce70d5f1e1b0a00b35
(step2-scratch-ck-particle/tree, the S2-CK-PARTICLE verified archive).
Canon: f3_decomp C++ (primary) — niparticlesystem.cpp /
nipsysemitterctlr.cpp / nipsysmeshemitter.cpp + collaborators
(nitimecontroller.cpp for FUN_00a36250, nisingleinterpcontroller.cpp
for FUN_00a38e90); ledger traces as check; Fallout3.exe
(playercam-work) as arbiter for every disputed value.

## Scope correction (recorded, not a deviation)

The brief named ledger G065; the PARTICLE ledger is **G072** (per
S2-W2-PARTICLE-STATUS.md and S2-RA-PARTICLE-STATUS.md; G065 is the
NiD3D render-state chunk). This audit uses G072. The 3 canon files
hold 93 ledger rows: 13 divergent + 78 missing + 2 modernization.
S2-BATCH-6 flipped 20 (11 divergent + 9 missing). Remaining in scope:
**71 rows** (2 divergent + 69 missing). The 2 modernization rows
(008cd870, 00abc000) are out of scope, untouched. Row 00abf4a0 is the
mesh-emitter LinkObject row the earlier records called "00abf990"
(that VA exists in no ledger/inventory; fnv 0x00c1f990 = row 00abf4a0).

## Binary arbitration — the previously UNPROVEN values are now SETTLED

Ghidra DAT_ addresses in this unit are offset by +0x148000 from the
real on-disk VAs (proven by the two string pointers and the cap
global, all referenced by absolute address in the disassembly of the
functions themselves). All values below were read from the exe at
the real addresses the code actually references:

1. **Per-interval cap (00abc080) = 15.** EmitParticlesInInterval at
   0xabc14e executes `mov ax, [0x01066f5c]` and caps the count with
   it; the u16 at 0x01066f5c in the file-backed .data is **15**. The
   only other reference (0x5304e6) is a setter that stores a parsed
   value ≤ 0xFFFF — a runtime-tunable global whose initial value is
   15. The port's placeholder default is u16::MAX (65535). MISMATCH.
2. **Controller-ID strings (00abb890 / 00c1ba50) = "BirthRate" /
   "EmitterActive"** (no spaces). GetInterpControllerIndex at
   0xabb890 loads the pointers stored at 0x01066f54 / 0x01066f58;
   dereferenced they are the .rdata strings "BirthRate" (0xe8c20c)
   and "EmitterActive" (0xe8c1fc). The id-by-index function at
   0xabb850 uses the same two pointers. The port uses
   "Birth Rate" / "Emitter Active" (Gamebryo-convention guess).
   MISMATCH on both rows.
3. **Phase-random range (00abbb40 / 00abbe90) = 100.0**, not 2π.
   CopyMemberData at 0xabbbaa–0xabbbc3: `phase = (rand() / 32767.0)
   * f64[0x00dba730]`, and the f64 at 0x00dba730 is **100.0**; the
   divisor is the same f64 32767.0 at 0x00dc8dc8 the first audit
   verified. LinkObject at 0xabbfa0 has the identical
   `fmull 0xdba730`. The port multiplies by TAU (≈6.283). MISMATCH
   on both rows.
4. **Manager time (00abc2f0) = −FLT_MAX**, not 0.0. In the update at
   0xabc328–0xabc33b, when the manager-controlled flag bit is set,
   the controller-time field is stored from `flds [0x00e2cc48]`,
   whose f32 is **−3.402823466e+38** (the NEG_TIME sentinel bits).
   The port assigns 0.0. MISMATCH.
5. **Scaled-time helper FUN_00a36250 — canon body FOUND** in
   f3_decomp nitimecontroller.cpp @fnv 0x00a36250
   (NiTimeController::FUN_00a36250): it is an active/force-update/
   compute-scaled gating function — if active (flags bit 3) and
   (lastTime != time or force-update bit 7): if compute-scaled
   (bit 6) is set, compute ComputeScaledTime(time); if the stored
   controller time already equals it and no force-update, return
   true; store it; clear the force-update bit; return false. If not
   active, or time unchanged without force, return true. The port's
   `update_scaled_time` instead implements cycle wrap / ping-pong /
   clamp arithmetic (that is ComputeScaledTime's domain, a different
   virtual) with a clamp-outside-range early-out, stores the scaled
   time into controller_time unconditionally, and never tests bits
   3/6/7. MISMATCH element in 00abc2f0 (see row).

## Verdict summary (71 rows, recounted mechanically from the table)

- **PASS (element-proven): 37** (including the † rows, whose only
  modelled element is a base-class hook/callee in another canon
  file — the standard S2-BATCH-6 already flipped on)
- **MISMATCH: 8** — 00abc080, 00abc2f0, 00abb890, 00c1ba50,
  00abbb40, 00abbe90, 00abbdf0, 00abd330
- **UNPROVEN (modelled-only): 18**
- **NOT-IMPLEMENTED: 8**

37 + 8 + 18 + 8 = 71 ✓

## Per-row verdict table

Port files abbreviated: PS = fo3_render/src/particle_system.rs,
ME = fo3_render/src/particle_mesh_emitter.rs,
NIF = fo3_nif/src/blocks/particles.rs. Line numbers are the port
extract's. † = PASS with a base-class hook/callee modelled as a
counter or parameter (base body lives in another canon file — the
standard S2-BATCH-6 already flipped on).

### niparticlesystem.cpp (22 rows)

| VA | Verdict | Evidence |
|---|---|---|
| 008b4ff0 | UNPROVEN | RTTI name-array accessor (`RET &g_01202538_arg1`). Port PS:974 class_names() returns ["NiParticleSystem"] — a name-list model; pointer/array identity is not element-provable in the model. |
| 00ababe0 | UNPROVEN | World-transform update. Decomp @fnv 0x00c1add0 body = base call FUN_00a68c60(apValue); blockB = blockA; if flag, blockA rotation/translation words = identity constants. Port PS:1042 update_world adds a parent-compose element (world = parent∘local) that is NOT in this body (it belongs, if anywhere, to the base call), and blockA/blockB ↔ local/world/previous_world identity is a model substitution. |
| 00abac50 | PASS | Scheduled update. Canon: task manager present+enabled && data time > 0 && main thread → pop task, assign, queue→return; queue failure → release, fall through; else Update(time). Port PS:936 update_scheduled reproduces every condition and the release-then-update fall-through in order. |
| 00abacf0 | PASS † | Controller-update traversal. Canon: first = m_b8 captured before the loop; per node, next fetched before the call; callee v36(first, arg) per child in list order. Port PS:1161 update_controllers + PS:1147 update_selected reproduce the traversal exactly; the callee's own effect is its own row in another file. |
| 00abad30 | PASS † | Downward update pass. Canon: if aUpd.flag05 { flag06 = true; return }; selective bit = (flags>>2)&1; if set, virtual world-data update; downward pass call either way. Port PS:1115 update_downward: identical conditions/order (already_updated→propagated+return; world_data_calls gated; downward_pass_calls unconditional). |
| 00abad70 | PASS | Bound update. Canon: base call; if !m_bC4 return; if m_bD9: copy holder bound and scale xyz+w by m_fScale98; else NiBound::Update(source, transform at +0xdc). Port PS:1083 update_world_bound: base counter, bound_dirty gate, parent-copy branch scales center AND radius by bound_scale, else update_from (transform point, radius × scale). Every element in order. |
| 00abae30 | PASS | SetSelectiveUpdateFlags. Canon trace and port PS:847 are verbatim: selective=true, rigid=false assigned first; flags |= 2 (selective true branch); flags |= 0xC unconditionally; rigid false branch flags &= ~0x10. |
| 00abae70 | PASS † | System ProcessClone. Canon: base clone call; clone-map GetAt(this) lookup; each modifier ProcessClone in list order; then data (unkB8) ProcessClone. Port PS:923 process_clone: base counter, per-modifier process_clone in order, data process_clone last. GetAt is a pure lookup with no state change (modelled by CloneProcess::lookup existing unused here). |
| 00abaec0 | PASS | System RegisterStreamables. Canon: if base returns false → false; each modifier's RegisterStreamables in list order; return true. Port PS:910 register_streamables: identical gate, order, return. |
| 00abaf00 | PASS | Modifier lookup. Canon: walk list, first item with m_08 == *puiKey returned, else null. Port PS:869 find_modifier_by_key: first position with name_key == key, else None. |
| 00abaf30 | PASS | Reset-on-loop. Canon: data set-geometry-flag(false); data words unk78/unk7A = 0; unkD4 = −FLT_MAX (DAT_01015f5c, binary-verified sentinel); each modifier reset (vfn_94); each controller dynamic-cast to the particle-controller family, cast successes reset (vfn_ec). Port PS:829 reset_on_loop: same five elements in the same order (is_particle_controller models the cast). |
| 00abafe0 | PASS | MultiBoundNode equality. Canon: base IsEqual gate; m_ucType equal; m_ucMode equal; per bound, FindBound in the other list and bound IsEqual(match) (null match fails). Port PS:1281 is_equal + PS:1212 MultiBound::is_equal (None → false; key/center/radius). Element-for-element. |
| 00abb1b0 | NOT-IMPLEMENTED | Stream sub-step (base load call; read world-space bool via stream object, advancing its cursor; ResetStreamState call). No counterpart function: NIF:1040 reads world_space inline inside the monolithic NiParticleSystem::read with no reset-stream-state step and no separate function. Absence confirmed by grep over the port extract. |
| 00abb210 | PASS | MultiBoundNode SaveBinary. Canon: base save; flag byte (u8); enum u32; one SaveLinkID per bound in list order. Port PS:1325 save_binary: base counter, write_u8(stream_flag), write_u32(stream_enum), save_link per bound in order. |
| 00abb2b0 | NOT-IMPLEMENTED | Intrusive-list anchor insertion (allocate node; node->next-anchor links rewired around the anchor; count++). Port RefList (PS:1170) offers only index-based add_head/insert_before/add_tail; no anchor-node insertion primitive exists. Absence confirmed. |
| 00abb4b0 | PASS | MultiBoundNode CopyMemberData. Canon: base copy; dest flag_c4; each bound MakeClone add-tailed into dest list; dest value_d4; dest flag_d9; dest multi_bound = MakeClone. Port PS:1300 copy_member_data: same elements, same order. |
| 00abb5f0 | PASS | System GetViewerStrings. Canon: base call; class-name entry; "World Space" (bool m_c4); "NumMods" (m_d0); "NumParticles" (data m_50); "MaxParticles" (data m_08) — each appended through the grow-by list semantics. Port PS:953 get_viewer_strings + PS:149 ViewerStrings::add (grow by grow_by when index ≥ max_size, then set_at): same entries, same order, same growth rule. |
| 00abb7b0 | PASS | MultiBoundNode Clone (alloc 0x110, construct, CopyMemberData into it, return). Port PS:1311 create_clone = create() + copy_member_data (row 00abb4b0 PASS). Allocation modelled. |
| 00abb800 | UNPROVEN | CreateObject factory (alloc 0x110 + ctor FUN_00c1b5c0). Port PS:1245 MultiBoundNode::create() returns default; the canon ctor's field initializations were not element-verified (ctor body is a separate function not covered by a PASS row), so the factory is modelled-only. |
| 00abb820 | UNPROVEN | Scalar-deleting destructor (list RemoveAll at +0xC8; base dtor; if flags&1 delete 0x110). Port PS:1319 MultiBoundNode::destroy performs only bounds.remove_all(); the base-dtor call is not represented and the conditional delete is ownership-modelled. Modelled-only. |
| 00af0680 | PASS | RefObjectList add-head. Canon: node = list AddHead; element stored; prev = 0; next = old head; old head prev = node else tail = node; count++; head = node. Port PS:1181 RefList::add_head (insert at 0; Vec maintains head/tail/count equivalently). Observable list semantics identical. |
| 00c1b810 | PASS | Duplicate coverage-gaps marker row for NiParticleSystem::LoadModifiers — the same function as flipped row 00abb5b0 (fnv 0x00c1b810), element-proven PASS in S2-RA-PARTICLE and flipped by S2-BATCH-6. Port PS:897 load_modifiers. |

### nipsysemitterctlr.cpp (33 rows)

| VA | Verdict | Evidence |
|---|---|---|
| 008b0920 | PASS | Blend FindHighestWeightIndex. Decomp @fnv 0x00a368f0: if fixed == 1 return fixedIndex; best = 0.0 / 0xFF; loop i < count, entries[i].weight > best strictly; 0xFF if none. Port PS:453 find_highest_weight_index reproduces every element (fixed flag, strict >, first-wins, 0xFF sentinel). |
| 008b2590 | UNPROVEN | Base ctor FUN_00a38e00 (m34 = 0 — controller-interpolator slot starts null). No distinct port function; subsumed by EmitterController::default (controller_interpolator: None). Modelled-only. |
| 008cd640 | NOT-IMPLEMENTED | Static-data address accessor (`RET &g_011f4054`). No counterpart anywhere in the port extract (grep: no such accessor). Absence confirmed. |
| 008d0810 | NOT-IMPLEMENTED | NiRefObject::Initialize (base init call; vtable word = &DAT_0109a864; refcount/fields zeroed). The port has no NiRefObject runtime object. Absence confirmed. |
| 00ab4c30 | PASS | Float primitive-set SetSize. Canon: equal capacity → return; new > 0 → allocate, copy live elements; else null; free old; base/capacity updated. Port PS:199 FloatArray::set_size: same gate, copy of live items, capacity assignment (allocation is Vec-modelled). |
| 00ab4c90 | PASS | Float primitive-set Add. Canon: if size == capacity, SetSize(size > 0 ? 2·size : 1); append. Port PS:210 push_back: verbatim, including the 1-from-empty growth. |
| 00abb850 | PASS † | Controller init helper FUN_00c1ba30: field at +0x48 := −FLT_MAX (DAT_01015f5c), then ResetTiming(). Port PS:1636 init_timing: last_time = NEG_TIME, then reset_timing() (scaled_last_time = NEG_TIME, is_initialized = false). Same elements, same order; field identity modelled. |
| 00abb890 | **MISMATCH** | GetInterpControllerIndex structure is exact (stricmp → 0 / 1 / 0xFFFF; port PS:1403 get_interp_controller_index, INVALID_INTERPOLATOR_INDEX = 0xFFFF at PS:20), but the compared string VALUES differ: canon compares against "BirthRate" / "EmitterActive" (binary-proven, see arbitration §2); port PS:1397-1398 compares against "Birth Rate" / "Emitter Active". |
| 00abb9d0 | NOT-IMPLEMENTED | SetActiveTimeRange propagation on the emitter controller: decomp @fnv 0x00c1bbc0 = base helper FUN_00a38e90 (nisingleinterpcontroller.cpp @fnv 0x00a38e90: forwards to the controller interpolator at +0x34) + the +0x40 visibility interpolator's v49, each if present. EmitterController has no such method; the port's BlendInterpolator::set_time_range (PS:480) is a different class's function and forwards to ALL blend entries, matching neither slot. Absence confirmed on EmitterController. |
| 00abba20 | PASS | BlendController UpdateKeyTimeRange. Canon: manager-controlled → return; lo/hi := first interpolator's range; second's begin lowers lo, second's end raises hi. Port PS:1352 update_key_time_range: identical (None-guards model interpolators canon dereferences unconditionally). |
| 00abbaa0 | PASS | GetInterpolatorByIndex. Canon: 0 → slot at +0x34; 1 → slot at +0x40; else null. Port PS:1688 get_interpolator: 0 → controller_interpolator; 1 → visibility_interpolator; else None. |
| 00abbad0 | PASS † | SetInterpolator. Canon: index 0 → refcounted NiPointer assign at +0x34; index 1 → NiPointer assign at +0x40; other indices ignored. Port PS:1696 set_interpolator: same slots, same ignore-others; refcounting is ownership-modelled. |
| 00abbb40 | **MISMATCH** | CopyMemberData: base copy, visibility interpolator cloned, controller interpolator carried by the base copy (port PS:2154 copy_member_data reproduces all of these) — but the zero-phase randomization constant differs: canon `phase = rand()/32767.0 * 100.0` (binary-proven, arbitration §3; gate (dest flags & 6) == 0 && dest phase == 0.0, which the port matches); port PS:2168 multiplies by TAU (2π ≈ 6.283). |
| 00abbbd0 | UNPROVEN | ProcessClone (base call; visibility interpolator ProcessClone if present). Port PS:2184 process_clone represents both calls only as increments of a shared counter on CloneProcess — counter-modelled only (same basis on which S2-BATCH-6 held 00abbc20). |
| 00abbc20 | UNPROVEN | RegisterStreamables (base failure → false; visibility interpolator registration; true). Port PS:2193 register_streamables models the registration as base_register_calls increments; the Interpolator type has no registration operation. Counter-modelled only — confirms the S2-BATCH-6 hold. |
| 00abbc50 | PASS † | EmitterCtlr SaveBinary. Canon: base save FUN_00a57130; stream SaveLinkID(visibility interpolator at +0x40). Port PS:2205 save_binary: sink base_save_calls increment, then save_link(visibility_link). |
| 00abbc70 | PASS | Transform-data equality (NiPSysEmitterCtlr IsEqual tail). Canon: base IsEqual gate; transform-data presence mismatch → false; both present → sub-object IsEqual. Port PS:2228 transform_data_is_equal: base_equal gate, (None,None) true, (Some,Some) array equality, mixed → false. |
| 00abbcc0 | NOT-IMPLEMENTED | Blend-interpolator child setup FUN_00c1bf10: if third arg > 0, lazily allocate the child object, call its M(first, second, third), clear m14; else call M(0,0,0) if the child exists. No port function has this lazy-child + M() + flag-clear shape (BlendInterpolator::new preallocates entries). Absence confirmed. |
| 00abbd40 | PASS | GetValue (blend resolution). Canon (decomp @f3 0x00abbd40): direct vf54 value ≠ 0 → return it; else dynamic-cast target to blend; key = FindHighestWeightIndex; key ≠ 0xFF sentinel; single-channel (unk0E == 1 && key == unk0F) → unk18; else entries[key·3].unk00 (3-float entry stride, value at offset 0); else 0. Port PS:1374 BlendController::get_value matches every branch, including the single-channel shortcut and the 0 fallback. |
| 00abbda0 | UNPROVEN | IsTargetModifier (controller variant): base target check; FindModifier by the +0x38 key; modifier RTTI chain walked for &g_01202500. Port PS:1491 is_target_modifier reproduces the control flow but takes the RTTI chain and the class id as caller-supplied parameters — the class-id VALUE (g_01202500) is not established anywhere in the port. Modelled-only. |
| 00abbdf0 | **MISMATCH** | Interpolator channel check FUN_00c1c040 (decomp @fnv 0x00c1c040): type 0 → true iff owner has the float-keys or blend-float node; type 1 → true iff owner has the bool-keys node OR the blend cast (FUN_0043b300 vs DAT_011f407c) succeeds; all other types → false. Port PS:1469 interpolator_channel_matches applies the BlendBool fallback to EVERY index (0 and ≥2 included): with only a blend-bool channel present and index 0, port returns true where canon returns false; for index ≥ 2 port can return true where canon always returns false. |
| 00abbe90 | **MISMATCH** | LinkObject: base link; legacy branch (version < 0x0A010068) steals float keys → slot 0 and bool keys → slot 1; current branch = zero-phase randomization + visibility resolution. Port PS:2123 link_object matches the branch structure, BUT (a) the phase constant is TAU where canon uses 100.0 (arbitration §3), and (b) the legacy bool steal differs: canon SetAnimationKeys(fields[7], fields[8], fields[6]) then clears fields[6] (type), fields[7] (keys) and byte 0x24 (presence) — the bool key COUNT (fields[8]) is NOT cleared; port EmitterCtlrData::take_bool_keys (PS:1539) also clears bool_key_count. (The float steal clears count/type/keys/presence in both.) |
| 00abc050 | PASS | EmitterCtlr ctor. Canon init list: m_fScaledLastTime = −FLT_MAX (kNegInfinity), m_bIsInitialized = false; birth-rate age set defaults to empty/zero-capacity. Port PS:1596 EmitterController::default: scaled_last_time = NEG_TIME, is_initialized = false, birth_rate_keys = FloatArray::new() (empty, capacity 0). |
| 00abc080 | **MISMATCH** | EmitParticlesInInterval: every control-flow and arithmetic element matches canon (window guards, duration/start, u16 first/count, back-dated ages duration − ++first/rate, unconditional UpdateEmitter call; port PS:1707) EXCEPT the cap value: canon caps at the global whose initial value is **15** (binary-proven, arbitration §1); port PS:1619 defaults max_particles_per_interval to u16::MAX (65535). |
| 00abc230 | PASS † | Clone: allocate a new controller, CopyMemberData (FUN_00c1bd30) into it, return it. Port PS:2173 clone_controller = EmitterController::new() + copy_member_data. (The copy step itself is row 00abbb40, MISMATCH there on the phase constant — that defect is charged to 00abbb40, not double-counted here.) |
| 00abc2a0 | PASS | CreateObject factory: return a newly constructed controller. Port PS:1631 create() → new() → default, whose initializers are row 00abc050 (PASS above). |
| 00abc2f0 | **MISMATCH** | Controller update. All interval-walk elements verified PASS in S2-RA-PARTICLE stand, but two elements differ: (a) manager-controlled branch — canon stores **−FLT_MAX** into the controller-time field (binary-proven, arbitration §4); port PS:1858 stores 0.0. (b) the scaled-time gate — canon calls FUN_00a36250, whose body (nitimecontroller.cpp @fnv 0x00a36250) early-outs on active bit 3 / lastTime-unchanged / force-update bit 7 / compute-scaled bit 6 with controller time stored only on the compute-scaled path; port PS:1658 update_scaled_time substitutes cycle wrap/ping-pong/clamp arithmetic, early-outs only on clamp-outside-range, and stores controller_time unconditionally. |
| 00acba70 | UNPROVEN | IsTargetModifier (particle-system variant): IsTargetParticleSystem gate, FindModifier by key, RTTI chain walk for &g_01202500. Same modelling as 00abbda0 (chain + class id are parameters; class-id value unestablished). Modelled-only. |
| 00c1ba50 | **MISMATCH** | Controller-id-by-index FUN_00c1ba50: index 0 → pointer at 0x01066f54; index 1 → pointer at 0x01066f58; any other index → null (the (index != 1) − 1 mask trick, verified in the disassembly at 0xabb850). Port PS:1414 interp_controller_id has the same 0/1/other shape, but returns "Birth Rate" / "Emitter Active" where the binary pointers hold "BirthRate" / "EmitterActive" (arbitration §2). |
| 00c1c280 | NOT-IMPLEMENTED | Modifier ctor forwarding pcName to the fixed-string base ctor (decomp @fnv 0x00c1c280: `: BC1C280Base(pcName) {}`). No port constructor takes a name for a modifier/controller object (RuntimeModifier is built by struct literal/default). Absence confirmed. |
| 00c1c2f0 | UNPROVEN | RTTI name-array accessor (`RET &g_01203340_arg1`). Port PS:2221 EmitterController::class_names() returns ["NiPSysEmitterCtlr"] — name-list model only. |
| 00c1c300 | NOT-IMPLEMENTED | EmitterCtlr destructor body: free birth-rate key array at +0x50, decref visibility interpolator at +0x40, base dtor FUN_00c312a0. EmitterController has no destroy/destructor counterpart in the port. Absence confirmed. |
| 00c1ce70 | PASS † | EmitterCtlr GetViewerStrings. Canon: AppendModifierInfo(strings); add the class-name string (g_01203340_arg1); if the +0x40 interpolator exists, its GetViewerStrings (vtbl +0x60). Port PS:2212 get_viewer_strings: modifier name (the AppendModifierInfo content, supplied as parameter), "NiPSysEmitterCtlr", then the visibility interpolator's append_viewer_strings when present. Same order, same condition. |

### nipsysmeshemitter.cpp (16 rows)

| VA | Verdict | Evidence |
|---|---|---|
| 00577f20 | PASS | CRT unit random: `(float)rand() / 32767.0`. Port ME:22 crt_unit_random = unit_random (PS:30: (next_int as f64 / 32767.0) as f32). Divisor binary-verified in S2-RA-PARTICLE. |
| 005d89b0 | PASS | Volume-emitter setter: `*(this + 0x54) = pkEmitterObj`, plain store, nothing else. Port ME:337 set_emitter_object stores the Option, nothing else. |
| 00855550 | UNPROVEN | Static-init shell: single call to the base registration FUN_00c31750. Port ME:40 init_mesh_emitter_class models it as a counter increment. Modelled-only. |
| 008b6c30 | UNPROVEN | RTTI/global accessor (`RET &g_01202500`). Port ME:45 mesh_emitter_class_names() returns a name list. Modelled-only. |
| 008b7570 | UNPROVEN | RTTI/global accessor (`RET &g_01202508`). Port ME:50 volume_emitter_class_names() returns a name list. Modelled-only. |
| 00abd330 | **MISMATCH** | Smart-pointer Release. Canon (ledger trace of FUN_00c1d660): decrement the pointee refcount; at zero call its delete virtual; reset own vtable word to &DAT_0101dce4; decrement the global count at DAT_011f4400; if flags & 1, release own memory (FUN_00aa1460, size 0xC); **return this (the slot pointer, always non-null)**. Port ME:207 RefCountedSlot::release matches the decrement/zero-delete/global-decrement elements but (a) has no vtable-reset element and (b) returns `(flags & 1) != 0` — a bool that is false for flags=0 where canon's returned pointer is non-null. Return element differs. |
| 00abe510 | PASS | Emitter-object-list SaveBinary. Canon: base save FUN_00c22530; object count as u16; SaveLinkID per object; fValue0; fValue1; fog-tint colour SaveBinary (4 f32). Port ME:1088 save_binary_emitter_objects: base counter, write_u16(count), save_link per object, write_f32 ×2, write_color4. Same order. |
| 00abeb10 | PASS | Mesh-emitter GetViewerStrings. Canon: base volume-emitter strings; name header; per present emitter object an "Emitter Object" entry with its name; emission-type switch 0–4 with default added via AddAxis("UNKNOWN!!!"); velocity-type switch 0–2 with default via plain Add; axis x/y/z via AddAxis. Port ME:1021 get_viewer_strings reproduces every branch, including the AddAxis-vs-Add asymmetry between the two defaults. |
| 00abf020 | UNPROVEN | Mesh-emitter scalar-deleting destructor: release geometry array (m_68) then skin array (m_58) — port ME:973 destroy clears skin_wrappers then slots, the same order — then base dtor FUN_00c31750 and conditional delete 0x88. The base-dtor call is not represented in the port function and the delete is ownership-modelled. Modelled-only. |
| 00abf2a0 | UNPROVEN | SetSkinGeom. Port ME:912 set_skin_geom reproduces the geometry registration and the parallel skin wrapper reserved to the bone count, but (a) the canon stream-flags target is a flags OBJECT (pkGeom->m_b8, word at +0x38 |= 0x33) while the port sets bits on an Option<u32> field of the geometry — a model substitution, and (b) element order differs: canon sets the 0x33 bits LAST (after slot assign and wrapper construction), the port sets them FIRST. Modelled-only with an order difference noted. |
| 00abf390 | PASS † | Mesh-emitter Clone FUN_00c1f880: allocate 0x88, construct, base CopyTo with the clone-process argument, geometry-array copy (FUN_00c1e9a0), then unk74, unk78, vec7C (axis) carried over. Port ME:981 clone_emitter: new, base counter, slots/wrappers cloned, velocity type, emission type, axis — plus the base-carried speed/variation/world/emitter object. |
| 00abf400 | UNPROVEN | CloneItems. Canon: base call; output = clone-map lookup of this; per geometry, if the clone map yields a clone, output SetSkinGeom(clone), else SetSkinGeom(original). Port ME:999 clone_items discards the mapped lookup result (`let _ = mapped;`) and always registers a fresh clone of the source geometry — the port's id-only CloneProcess cannot yield the mapped geometry object, so the mapped-vs-original element is not representable. Modelled-only. |
| 00abf480 | UNPROVEN | CreateObject factory (`RET new NiPSysMeshEmitterObject`). Port ME:332 create() → default; the canon ctor FUN_00c1f550's field initializations were not element-verified by any PASS row. Modelled-only. |
| 00abf4a0 | PASS | Mesh-emitter LinkObject (the row earlier records call "00abf990"). Canon: base NiPSysEmitter::LinkObject; uiSize = GetLinkID; if nonzero, size the geometry array; per index, GetLoadedObject → SetSkinGeom. Port ME:931 link_object: base counter, get_link_id, reserve(size), set_skin_geom per loaded geometry in order. (SetSkinGeom's own modelling is row 00abf2a0.) |
| 00abce40 | UNPROVEN | EnsureSkinPartition. Trigger/return elements are exact in port ME:813 (no geometry/model data → false; no skin instance → false; partition exists → false; no skin data → false; bones-per-partition = max(bone count, 4); true only when a partition was built), but the construction itself — canon `MakePartitions(modelData, skinData, bonesPerPartition, 4, 0, false, false, false)` — is delegated to a caller-supplied builder callback whose body is not the port's. Modelled-only; confirms the S2-BATCH-6 hold. |
| 00c1eb20 | PASS | Duplicate coverage-gaps marker row for MeshEmitterCandidate::EmitFromMesh — the same function as flipped row 00abe5d0 (fnv 0x00c1eb20), element-proven PASS in S2-RA-PARTICLE. Port ME:514 emit_from_mesh. |

## Naming rule

PASS. Grep of the four audited port files (PS, ME,
fo3_render/src/particles.rs, NIF particles.rs) for
FUN_ / DAT_ / Cls_ / param_ / unk_ / GlobalObject = **0 hits**.

## Bottom line

- All five previously unproven values are now settled from the
  binary/decomp, and every one of them disagrees with the port's
  assumption: cap 15 (port 65535), strings "BirthRate"/
  "EmitterActive" (port has spaces), phase range 100.0 (port 2π),
  manager time −FLT_MAX (port 0.0), and FUN_00a36250 is a gating
  function, not the cycle arithmetic the port implements.
- 37 rows are element-proven PASS and are flip-eligible on the
  coordinator's VM cargo check / PC batch for the w27 stack (the
  port code is unchanged since the S2-BATCH-6 PASS at b25527e).
- 8 MISMATCH rows need a fix lane: 00abc080 (cap default 15),
  00abc2f0 (manager time −FLT_MAX; FUN_00a36250 gating semantics),
  00abb890 + 00c1ba50 (controller-ID strings), 00abbb40 + 00abbe90
  (phase multiplier 100.0; plus 00abbe90's bool key-count clear),
  00abbdf0 (blend-bool fallback scope), 00abd330 (Release return
  element + vtable reset).
- 18 UNPROVEN rows are modelled-only (RTTI accessors, counter-only
  clone/register shells, callback-built skin partition, clone-map
  geometry substitution, destructor/factory shells, RTTI-identity
  parameters) — they stay pending; no evidence source in the
  current port model can element-prove them.
- 8 NOT-IMPLEMENTED rows confirmed absent: 00abb1b0, 00abb2b0,
  008cd640, 008d0810, 00abb9d0, 00abbcc0, 00c1c280, 00c1c300.

Scratch: ~/workspace/openfallout3/step2-scratch-ra-particle-full/
(ledger-remaining.txt = the 73 remaining-row ledger traces used;
decomp-fnv-index.txt).
