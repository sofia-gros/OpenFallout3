# AUDIT STATUS — OpenFallout3 full difference inventory

## CHARTER — owner's governing rules (2026-12-04 19:03 JST)
These rules supersede every earlier definition, percentage, residue framing and
carve-out anywhere in this project:

1. The decompiled data is canon. Compare the current implementation against it in
   fine detail — function names, each processing method, and the insides of
   functions. Only items matching 100% are PASS. Everything else is classified,
   for ALL functions and processes, as: "function exists but insides differ" /
   "function missing — unimplemented" / and the corresponding categories
   (PORT-ONLY and DATA-DIVERGENT are kept as additional classes under the same
   rule).
2. The items found in step 1 as "insides differ" or "missing" are then
   implemented to 100% source-code match (the phase after this audit — this
   ledger is its work list).
3. All items PASS = 100% compatibility with 100% certainty = the 100% complete
   port. No other completion definition exists.

Ledger labels (exact strings): PASS / 関数あるが中身が違う / 関数がない未実装 /
移植側にのみ存在 / データ差異, plus the working state NOT-YET-READ (never a final
classification) and the H-chunk bookkeeping label SPLIT-FOLDED. (Pre-charter
aliases PORT-ONLY / DATA-DIVERGENT / MATCHED-BODY / DIVERGENT / MISSING-IN-PORT
in early ledgers are normalized to the owner's labels by the rollup.)
DEPTH RULE (unchanged): PASS only when the lane compared operation-level traces
of BOTH bodies (see audit/PROTOCOL.md). Purpose summaries are not evidence; a
row without a trace is NOT-YET-READ.

Owner's order (2026-12-04 18:56 JST): wash out EVERYTHING, however many hours it
takes — a complete inventory of differences between (A) the entire current port code,
down to function bodies and all data handling, and (B) the canon: Fallout3.exe
v1.7.0.3 + its byte-matching decompilation (f3_decomp). Until this ledger is
complete, no completion claim anywhere in the project may rest on anything less.

Unit of work and completion = the canon SOURCE FILE (owner rule): the ledger index
below rolls up per file. A file is complete only when every row in it is
MATCHED-BODY or a filed divergence. The same file-unit rule will govern the fixing
phase after the audit.

## Sources and indexes
- Canon index: audit/canon-index.tsv — 63,681 functions (VA, symbol, size, canon
  file, prior subsystem/owner/state from the scaffold FUNCTION-INVENTORY.tsv).
  Partition: audit/chunks.tsv — 405 chunks (52 solo files >=400 funcs; 353 grouped
  chunks of tiny files, grouped within directory, <=450 funcs).
- Ghidra-only supplement: audit/ghidra-only-sorted.tsv — 13,144 Ghidra function
  starts not bound in f3 units.json; audit/ghidra-chunks.tsv — 30 chunks (H001..H030).
  H lanes first fold Ghidra splits of bound functions back into those rows.
- Port text: audit/port/port-main/crates = port/main @ 2413b32 (round 6), plus
  per-file Phase-12 branch overrides fetched by lanes per audit/PROTOCOL.md.
- Known indexing note: bridge.tsv distinct unit_source count was 1,713 vs 1,712 in
  the joined index; function totals agree exactly (63,681). To reconcile at final
  rollup.

## Wave assignments
- Completed: S025 (under corrective re-audit), G294, H001. Errored in the
  service restart and re-dispatched: G043.
- Scale-out (owner order 2026-12-04 19:06 JST, ~50 concurrent): G001–G042,
  G044–G046, G043 (respawn), S026, G067, S025-corrective, plus a canon
  acquisition lane decompiling FUN_00c046e0 / FUN_00681d60 / FUN_00a14ee0.
  Assignment table = audit/chunks.tsv (no file assigned twice; H002–H030 and
  the remaining S/G chunks follow in later waves as lanes free up).
- Port staging (shared, VM-local, read-only for lanes): port/port-main
  (port/main @ 2413b32, verified 288/288 .rs) + port/branch-<clone> for all
  17 Phase-12/fix clones (4,943 .rs files).

## Picture-changing findings (coordinator relays these immediately)
- S025 (PROVISIONAL, under correction): the canon file f3blk_00c80000 is the
  INI-Setting collection (Setting objects self-registering with a manager).
  The port has NO such runtime registry machinery, but DOES have a static INI
  registry table (fo3_ui/src/ini_registry.rs) carrying the same setting
  names/defaults as data. Exact per-row classification is being re-audited.
- H001: FUN_00c046e0 (79 B) has never been read, and the port's VATS gun-path
  chance formula is an admitted placeholder for it (fo3_combat/src/hit.rs:
  190-192 substitutes distance × fVATSDistanceFactor 2.0). Canon acquisition
  lane dispatched. Also: FUN_00681d60 (4,641 B) and FUN_00a14ee0 (27,240 B,
  possibly a Ghidra over-merge) never had bodies read despite the prior
  inventory's "implemented-not-body-verified" label — that label covers 198
  of H001's 267 distinct VAs and is NOT body verification (262/267 have no
  body text anywhere). 183 of H001's 450 starts (40.7%) are Ghidra splits,
  folded into bound functions' rows (label SPLIT-FOLDED).
- G294: the Havok deferred-operation layer (critical-op locks, typed
  pending-op queue, simulation islands, phantoms) is substituted wholesale by
  a thin Rapier wrapper (~430 lines); only 3 of 85 functions have any port
  counterpart and all 3 diverge on every surrounding operation. Port gravity
  is internally inconsistent and not canon-derived: fo3_physics uses
  (0,0,-700.0) from a doc-comment unit conversion while fo3_viewer's
  character controller uses -980.0 (coordinator-verified at
  fo3_physics/src/rapier/world.rs:47 and fo3_viewer/src/controller.rs:155);
  the canon gravity default lives in a ctor outside G294's files.

## Spot-check log (coordinator re-reads a sample of each lane's PASS rows and
verifies absence claims for missing rows)
- S025: REJECTED as filed. Lane's traces are genuine operation traces, but its
  関数がない未実装 (filed as MISSING-IN-PORT) verdicts rested on searching only
  8 of 14 port crates; coordinator's grep found fo3_ui/src/ini_registry.rs
  with literal matching entries (("Display","iMaxDecalsPerFrame","10") etc.).
  Corrective re-audit dispatched; PROTOCOL.md amended with the explicit
  14-crate enumeration rule.
- H001: ACCEPTED. Coordinator re-verified sample split containments against
  canon-index ranges (004218a2 ⊂ 00421880+130; 0042a7d4 and 0042a805 ⊂
  0042a750+338). Split rows relabelled DIVERGENT → SPLIT-FOLDED by the
  coordinator (they were filed pre-charter).
- G294: ACCEPTED. Sampled differs rows carry full operation traces of both
  bodies; coordinator independently verified the gravity inconsistency in the
  port sources (see findings).

## Wave update 2026-12-04 ~19:22 JST (coordinator)
- Completed and ACCEPTED this batch: G002, G003, G004, G005, G006, G009, G010, G043, G045 (+ S025 corrective, S026, H001, G294 previously). Rollup: 81/1,712 files accounted; PASS 1 (first PASS in the audit — a data row, NiPSysRotationModifier stream field order, field-by-field trace verified by coordinator), 関数あるが中身が違う 9, 関数がない未実装 3,157, データ差異 16, 移植側にのみ存在 16, NOT-YET-READ 1 (file-side).
- New picture-changing findings:
  - BSAudio/BSAudioManager subsystem wholly absent (G002): port audio is a rodio SoundEngine in fo3_viewer written from observation (module header cites OpenMW, not canon).
  - Port has NO RTTI layer at all (G003): zero RTTI/base-chain machinery in all 14 crates; canon behaviours built on RTTI-chain membership are unimplemented as a class.
  - Canon queued-file IO object layer absent (G005): no IOTask/BSTask/QueuedFile/BSStream counterparts; port VFS is synchronous, archive index built at mount.
  - bsmenu Tile/Tile3D system absent (G006): port substitutes a name-keyed XML layout evaluator (fo3_render ui_xml, NodeType Menu/Rect/Image/Text/HotRect/Template only); canon numeric trait IDs and tile type 3 (3D/NIF tile) have no counterpart.
  - ArchiveStreamFile/BSFile multiple-inheritance stream hierarchy: no trace in port (G009); port BSA layer is an independent design.
  - BSWin32FileCache/BSConsoleFileCache absent (G010): only INI key-name strings survive in fo3_ui ini_registry.
  - G043: AI process hierarchy (BaseProcess/MiddleHighProcess/CombatController/ProcessLists/SpectatorPackage) absent as classes; 30/45 functions are the Havok/bhk layer substituted by rapier; port AI runtime is a single AiManager built from ESM-data behaviour.
- One lane spawn failed at submission ("restart drain in progress; rejecting new submission", agent 72c4c2be) — its chunk assignment is unidentified; coverage is tracked from ledgers on disk + chunks.tsv, so any gap will surface at rollup and be re-dispatched.
- Next wave dispatched: G047-G056.

## Wave update 2026-12-04 ~19:27 JST (coordinator)
- Completed and ACCEPTED: H000 (canon acquisition pilot), G001, G004, G035, G036, G037, G038, G044, G045.
- H000 results (bodies acquired from the canon binary via PC Ghidra, now in audit/ghidra-bodies/):
  - FUN_00c046e0 is NOT a VATS function: it is an MSVC CRT x87/SSE FP-environment dispatcher stub. The port's VATS placeholder formula (distance x fVATSDistanceFactor 2.0 in fo3_combat hit.rs) corresponds to NOTHING in canon: canon FUN_005830a0 uses radius = tan(angle)*distance on raw distance, clamp if(radius*2 < bound) targetArea *= (radius*2)/bound. The port's clamp effectively uses 4*distance instead of 2*tan(angle)*distance — wrong whenever tan(angle) != 2.0. Fix belongs to FUN_005830a0's chunk row.
  - FUN_00681d60 (4,641 B) is the StartMenu/Settings option-table builder (23 StartMenu options + 31 Settings options), NOT "world_cell_terrain" as the prior inventory labelled it. Missing in port.
  - FUN_00a14ee0 (27,240 B) is ONE genuine function (Havok code-generated constraint-solver schema walker), not a Ghidra over-merge. Substituted by rapier.
  - WARNING for all lanes: f3_decomp's staging body at @fnv 0x00c046e0 (ImageSpaceShaderParam setter) does NOT match the binary bytes at that VA — a misassignment in the decomp staging. On any disagreement the binary/Ghidra body is authoritative (already in PROTOCOL; this is the first concrete instance).
- New picture-changing findings:
  - G001: the D3D9/Gamebryo renderer layer (NiRenderedTexture, NiD3DPass, NiD3DVertexShader, the 25-function ImageSpace blur-shader family with TEXTAP macro selection) has no port implementation; replaced by wgpu code written from observation. Particle rotation was reimplemented from observation and diverges in detail (no absolute-time recompute, no >10pi wrap, per-particle rotation AXIS dropped entirely, RNG differs: C rand()/RAND_MAX vs xorshift32).
  - G004: Havok runtime layer for bhkCollisionObject/bhkRigidBody substituted wholesale by rapier; the port has only NIF data parsers for bhk, no runtime behaviour (no runtime motion-type change, no physics->scene transform sync, no NiStream Havok save/load).
  - G044: no AI combat-procedure runtime in the port (RunCombatProcedure absent; only a fo3_script condition stub).
  - G045: no DetailedActorPathHandler/ActorPathHandler/ActorMover at all; fo3_navigation is navmesh A* only.
- BULK CLASS NOTED (for the parent/owner, not a coordinator decision): chunks G035/G036/G037/G038 alone contribute 1,472 missing rows that are compiler-generated "twin" boilerplate — MSVC static-initializer stamps, scalar deleting destructors, address getters, forwarder thunks, CRT dynamic-init. They are classified 関数がない未実装 per the charter (nothing discarded; Rust runtime/Drop substitutes wholesale, recorded per row). A large fraction of the 63,681 canon functions is this boilerplate; step 2 will need an explicit treatment ruling for this class. Two real data debts inside it: the 186 f006 global strings' contents and the f001/f002 shared double constants live only in the binary .rdata (NOT-YET-READ data rows; resolution = binary data extraction workstream, same as H-side bodies).
- Next wave dispatched: G057-G066.

## Wave update 2026-12-04 ~19:30 JST (coordinator)
- Completed and ACCEPTED: G011, G039.
- G011 picture-changing finding: the extra-data save serializer FUN_0040edd0 has 54 extra-type cases with live-object field extraction in canon; the port's only version (branch-p12-save fo3_save/src/extra_data.rs) covers 13 types as opaque payloads and states in its own header that it is not wired anywhere. Port-main has nothing. The rest of G011 (436 functions) is the engine in-memory runtime layer (ExtraDataList/BSExtraData, BipedAnim, BGSDecalManager, cell-grid/water construction) — the port implements file-format/record-level equivalents only.
- G039: another 435 compiler/CRT twin rows (deleting destructors, static initializers, atexit thunks, pointer fixups) — same bulk class as G035-G038; running total for the boilerplate class is now ~1,900 rows. The step-2 treatment ruling flagged to the parent stands.
- Next wave dispatched: G068, G069 (G067 already in flight).

## Wave update 2026-12-04 ~19:33 JST (coordinator)
- Completed and ACCEPTED: G046. Finding: InterfaceManager / RenderStateManager / runtime ImageSpaceManager / NiRefObject refcount model — none of these subsystems exist in the port (only ESM IMGS/IMAD record parsing). The 641 B render-state dispatch FUN_00b98610 is substituted by wgpu pipeline state. Notable trace: canon interface.cpp buffer writer's field sequence (settings key 0x1771 length, flag bytes, player-state byte, 2 floats, size-prefixed 100-byte text) exists nowhere in the port's save writer.
- Next wave dispatched: G070.

## Wave update 2026-12-04 ~19:36 JST (coordinator) — S025/S026 full reports now in
- S025 corrective re-audit CONFIRMED (replaces the rejected first pass): 137 関数あるが中身が違う / 677 関数がない未実装. The port has the INI subsystem's DATA as inert static tables (fo3_ui INI_REGISTRY 1,036 pairs / INI_DEFAULTS 722 triples) but no Setting type, manager, registration, typed values, or teardown. Value-level findings: of the file's 140 named registrations, INI_DEFAULTS carries only 34 defaults; 3 defaults outright DISAGREE with canon (sFileTypeGame:Voice canon "mp3" vs port "ogg"; iNumBlurpasses:BlurShaderHDR canon 2 vs port "1"; sGeneralMasterMismatchWarning missing its trailing CRLF); 106 canon defaults (all 35 BudgetCaps, 46 skeleton strings, 11 LANGUAGE placeholders) exist nowhere in the port; INI_REGISTRY holds one corrupted key ("AuLoadedAreaNonActorMemoryBudgetCap", spurious leading 'A').
- S026 (f3blk_00ca0000, 1,361 functions): the same class at larger scale — 1,360 self-registering Setting initializers vs the port's 722 game-wide defaults; the one name-identifiable setting (fDispTargetFactionMult = 1.0) is absent from the port even as table data.
- Pattern for step 2: the INI/Setting subsystem must be rebuilt as canon's runtime registry machinery, and the port's static tables audited value-by-value against canon registrations (they are a partial, partly corrupted extract, not a substitute).

## Wave update 2026-12-04 ~19:39 JST (coordinator)
- Completed and ACCEPTED: G048, G052, G054, G055.
- New whole-system absences: no runtime magic-item class layer (G055: AlchemyItem/IngredientItem/runtime EffectItem objects do not exist; fo3_esm has only EFIT record parsing — canon EffectItem::IsHostile's state-byte + vcall behaviour has no counterpart; the port's is_hostile is the unrelated MGEF flags check). No distant-tree system at all (G052: BGSDistantTreeBlock/BSDistantTreeShader absent; only INI key-name strings survive). G048: bhkTelekinesisListener and the MagicBoltProjectile Emitter absent. G054: Havok listener adjustor thunks, rapier substitution as before.
- Next wave dispatched: G071-G074.

## Wave update 2026-12-04 ~19:42 JST (coordinator)
- Completed and ACCEPTED: G021 (363 functions). Finding: the entire runtime projectile / actor-movement layer (Projectile/Missile/Grenade/Flame/Beam hierarchy, bhkPickData collision queries, HitData, ActorMover/PathController, combat-procedure state machines) has NO counterpart layer in the port — zero hits for the whole 0x007c/0x007d VA window across all 14 crates. The port has only a formula-level combat crate and the PROJ record parser. Zero divergent rows because there is no port body close enough to diverge from.
- Next wave dispatched: G075.

## Wave update 2026-12-04 ~19:46 JST (coordinator)
- Completed and ACCEPTED: G047, G049, G050, G053, G056.
- New whole-system absences: menu Tile/trait system (G047 — chargen/container/levelup Tile callbacks have no counterpart; port menu code is reimplemented from observation with different mechanisms; canon LevelUp menu and LevelValue clamp routine absent). BSFaceGen RUNTIME layer (G053 — the port's FaceGen, including the P12-3 branch, is data-side only: EGM/EGT parsing and coefficient application; P12-3-STATUS itself confirms the data-side scope). Runtime pathfinding object layer (G056 — NavMeshObstacleManager, PathingRequest, runtime NavMesh classes absent; port has the NAVM record parser plus a fresh A* over parsed triangles). Gamebryo/Win32 main-loop glue (G049 — renderer-init, BSBatchRenderer pass lists, SceneGraph ctor substituted by wgpu/own scene module; InterfaceManager per-frame teardown absent).
- Notable single item (G049): canon Calendar::GetGameDayOfWeek as bound is teardown-shaped returning constant SUNDAY; the port has no Calendar class — weekday exists only as a data field fed by an approximation ((2+elapsed)%7 from 2277-08-17) in fo3_viewer::schedule_instant_from_vm.
- Next wave dispatched: G076-G080.

## Wave update 2026-12-04 ~19:49 JST (coordinator)
- Completed and ACCEPTED: G059, G064.
- G059: BSTempEffectGeometryDecal runtime wholly absent (skin-instance PurgeSkinInstance path, temp-effect class) — the port plumbs decal candidate points only; matches the P12-5 residue that canon temp-effect projection/lifetime was never implemented, now ledger-confirmed.
- G064: the NiD3DShaderProgramCreator D3D9/D3DX shader path (CreateVertexShader/CreatePixelShader checked wrappers, D3DXAssembleShader file/memory paths) substituted wholesale by wgpu hand-written WGSL; no counterpart functions.
- Next wave dispatched: G081, G082.

## Wave update 2026-12-04 ~19:52 JST (coordinator)
- Completed and ACCEPTED: G026, G034.
- G026 (386 functions, the 0x920000 block): Havok 5.5 middleware internals in three classes — hkp dynamics/collide core, ~150 hkCompat version converters driven by the hkClass reflection family, and hkSerialize class-definition generation. The port has NO Havok layer: physics is a 1,154-line rapier adapter, and classes (2)/(3) have no substitute of any kind anywhere. Closing this gap means implementing a Havok-equivalent physics + serialization layer, not per-function fixes.
- G034 notable rows: NiDynamicEffect stream load DIVERGES from fo3_nif in 3 specific ways (port reads an extra switch_state bool canon never reads; canon gates the affected-node list on NIF version >= 0x0a00010e, port reads unconditionally; canon prepends non-null nodes (reversed, nulls skipped), port appends all refs in file order including -1). ExitGame script function (0051ed10): the port's scda_table registers FnSpec index 437 but has NO dispatch body — no "Bye." print, no quit flag. Also missing: save moved-record decode 006d3130, NiStream saver factory (fo3_nif is read-only), BSAudioManager commands.
- Next wave dispatched: G083, G084.

## Wave update 2026-12-04 ~19:55 JST (coordinator)
- Completed and ACCEPTED: G057, G058, G066.
- G066 (213 functions): the entire Gamebryo 2.2 D3D9 renderer layer (NiD3D shader system + geometry-group vertex-buffer pooling) — no D3D9 renderer exists in the port; wgpu substitution recorded per row.
- G058: SpeedTree runtime wholly absent (no BSTreeModel/BSTreeNode, no .spt loading, no tree cloning); the port parses only the ESM TREE record. Canon builds a Havok capsule collision node per tree (material 9, filter 0x40009, motion 7) — nothing corresponding exists.
- G057 methodological catch (recorded for all lanes): sky.cpp's sole checklist function is bound under a misleading identity — the decomp comment calls it a TESWeather colour getter, but the @f3-verified body is a Havok hkArray/hkDataObject free-list entry insert. The lane classified on the BODY, not the comment; auditing by the comment would have produced a false match against the port's WTHR colour getters. Rule reinforced: comments and names are not evidence; bodies are.
- Next wave dispatched: G085-G087.

## Wave update 2026-12-04 ~19:58 JST (coordinator)
- Completed and ACCEPTED: G081. Finding: the Havok animation (hka) motion-analysis subsystem is absent from the port with NO library substitution covering it (rapier substitutes physics only; hka appears in the port solely as bhk NIF block parsing). Another wholesale-absence data point for the animation layer.
- Next wave dispatched: G088.

## Wave update 2026-12-04 ~20:01 JST (coordinator)
- Completed and ACCEPTED: G008 (406 functions: PASS 1 / divergent 17 / missing 388). Coordinator spot-checked the PASS row (FUN_00b8cb30 IMAD IAD accumulation vs branch-p12-arb ImadRecord::apply_iad): full canon body trace + per-word correspondence — stands. NOTE: this PASS lives ONLY on branch-p12-arb; port-main's evaluate used invented GECK-order IAD slot hypotheses.
- G008 findings: (1) the D3D9 shader layer (runtime-compiled HLSL, SM3Lighting 57+50 permutations, water 74 passes) is replaced wholesale by fixed WGSL pipelines. (2) Image-space accumulation semantics are LOST in port-main: canon tint/fade modifiers are alpha-premultiplied, max-alpha-tracked and ADDED (plus separate weather accumulators); blur radii max-accumulated or added. Port-main's ImageSpaceState::evaluate OVERWRITES with the last sample (8 divergent rows from this one class). Radial-blur / depth-of-field / double-vision passes do not exist in the port chain at all. (3) PostParams::default in port-main matches NONE of the canon DAT_011ff940 default values; the arb branch reproduces them except first[14], which canon never writes and the branch hard-codes to 1.0 by assumption. (4) Canon's full shadow scene graph (per-light ShadowSceneLight with own rendered texture, frustum culling, per-point attenuation summation) is replaced by a single directional shadow map — 75 shadow-scene rows missing. (5) Zero port existence for SpeedTree shaders, precipitation, volumetric fog, the MT rendering task-thread system, and the FNV shader-buffer name/id tables.
- Next wave dispatched: G089.

## Wave update 2026-12-04 ~20:04 JST (coordinator)
- Completed and ACCEPTED: G082. Finding: hkaSkeletonUtils (track-to-bone mapping, chain walking, modifier constraints) absent — the port has no Havok animation subsystem; its skeletal animation is Gamebryo-side KF sampling only. Consistent with G081's hka absence.
- Next wave dispatched: G090.

## Wave update 2026-12-04 ~20:07 JST (coordinator)
- Completed and ACCEPTED: G084 (hka ragdoll-penetration detector ctor — absent; rapier substitution noted). Coverage flag from the lane, recorded for final reconciliation: FUN_00d1fb00 and FUN_00d1fe70 appear in the decomp text of hkadetectragdollpenetration.cpp but nowhere in canon-index.tsv; their ownership must be confirmed at the final rollup (staging-chunk or unbound class).
- Next wave dispatched: G091.

## Wave update 2026-12-04 ~20:10 JST (coordinator)
- Completed and ACCEPTED: G083 (hkaRagdollInstance ctors + pose/keyframe append utility — absent; no ragdoll instance type, bone->rigid-body map, or pose-snapshot array anywhere in the port).
- Next wave dispatched: G092.

## Wave update 2026-12-04 ~20:13 JST (coordinator)
- Completed and ACCEPTED: G075 (Gamebryo NiSystem console layer — NiFile/NiBinaryStream buffered-file class, CRT string wrappers, NiPath helpers — never ported as functions; Rust std substitutes inline at call sites). Decomp-internal notes recorded by the lane: FUN_00aa1370's rendered signature contradicts its call sites (filed on call-site evidence as the NiStrncmp thunk); nifilename.cpp's SetFullPath is not in the canon-index checklist (another reconciliation item, same class as the G084 flag).
- Next wave dispatched: G093.

## Wave update 2026-12-04 ~20:16 JST (coordinator)
- Completed and ACCEPTED: G028 (438 functions, the whole 0x960000-0x99FFFF Havok staging window: hkBase/hkMath, hka, hkp — zero Havok functions in the port). Corroborating evidence from inside the port itself: fo3_physics/src/traits.rs carries PhysicsBackend::HavokEmu as an explicitly unimplemented "future work" placeholder.
- Next wave dispatched: G094.

## Wave update 2026-12-04 ~20:19 JST (coordinator)
- Completed and ACCEPTED: G090 (hkStatisticsCollectorUtil — Havok reflection/statistics layer absent). Third instance of the decomp comment-vs-body mismatch class (comment describes a string-hash/emit function; the body is a list-append) — lane correctly traced the body. The fleet-wide rule (bodies, not comments) is doing its job.
- Next wave dispatched: G095.

## Wave update 2026-12-04 ~20:22 JST (coordinator)
- Completed and ACCEPTED: G070 (42 functions). Finding: the Gamebryo runtime object layer — NiRTTI, the NiProperty framework, NiViewerStrings (all 11 formatters), NiTSet/NiTStringTemplateMap/NiTStringPointerMap containers — has no port existence. NiVectorExtraData / NiVertWeightsExtraData / NiVertexColorProperty / NiZBufferProperty blocks fall through to NifBlock::Unknown raw-byte storage in fo3_nif, so even their LoadBinary stream consumption (with its version gates) is unimplemented. Depth behaviour is substituted by hardcoded wgpu DepthStencilState in fo3_render pipelines.
- Next wave dispatched: G096.

## Wave update 2026-12-04 ~20:25 JST (coordinator)
- Completed and ACCEPTED: G089 (hkStreamStatisticsCollector stream/monitor pipeline — debug/profiling subsystem, absent; in scope under the 100% rule, filed like everything else).
- Next wave dispatched: G097.

## Wave update 2026-12-04 ~20:28 JST (coordinator)
- Completed and ACCEPTED: G051 (158 functions — the decomp flag-variant/stand-in layer: 54 MSVC adjustor thunks + 104 stand-in bodies for Gamebryo/Havok/NiStream/D3D internals, all absent; near-misses in the port checked and rejected with reasons, incl. no TESFile ScriptLoader and no name-table count validation).
- Next wave dispatched: G098.

## Wave update 2026-12-04 ~20:31 JST (coordinator)
- Completed and ACCEPTED: G076, G077, G078, G079, G080.
- Havok animation is now confirmed absent in every sub-area audited: retargeting/skeleton mapping (G080), foot-placement IK (G079 — port skeletal animation is forward-kinematics only), wavelet-compressed animation (G078), hkaAnimation annotation API (G077). Gamebryo animation key-type registration initializers (G076 — global fn-pointer callback tables + key-size table) absent; the port substitutes direct enum dispatch in fo3_nif.
- COVERAGE WORKSTREAM OWED (accumulating evidence): several lanes (G077, G079, G084, G075) found substantive @fnv bodies in decomp file texts that have NO canon-index rows anywhere (e.g. hkaAnimation's CountAnnotationsInRange / GetAnnotationsInRange / copy ctor). Before the audit can be called complete, a reconciliation pass must extract every @fnv/@f3 VA from the decomp text and diff it against canon-index + the Ghidra-only list, and audit whatever falls out. Lanes' summaries record the known instances with traces.
- Next wave dispatched: G099-G103.

## Wave update 2026-12-04 ~20:34 JST (coordinator)
- Completed and ACCEPTED: G041 (448 functions — another pure MSVC twin-boilerplate chunk: static-init stubs, deleting destructors, adjustor thunks, refcount thunks; none of the 536 distinct DAT_/IMP_ tokens referenced by these bodies occurs anywhere in the port). Boilerplate class running total is now ~2,800 rows.
- Next wave dispatched: G104.

## Wave update 2026-12-04 ~20:37 JST (coordinator)
- Completed and ACCEPTED: G095 (hkMath float->int bit-trick helpers absent; lane correctly refused to credit fo3_ui conv.rs casts, which their own doc comments bind to different canon functions — near-miss discipline holding).
- Next wave dispatched: G105.

## Wave update 2026-12-04 ~20:40 JST (coordinator)
- Completed and ACCEPTED: G092 (hkQsTransform/hkMatrix math layer absent; rapier/nalgebra substitution recorded).
- Next wave dispatched: G106.

## Wave update 2026-12-04 ~20:43 JST (coordinator)
- Completed and ACCEPTED: G096 (hkMathUtil ragdoll/constraint helper — absent; fo3_physics has no ragdoll/constraint-solver layer at all).
- Next wave dispatched: G107.

## FORMAT CORRECTION (owner, 2026-12-04 19:25 JST) — element-level records
- Every function's record must now transcribe BOTH bodies element-by-element:
  name+signature, every variable name as written, every if/else-if/while/for
  condition VERBATIM, every assignment/computation in order, every call in
  order, every constant. Verdict = element-by-element correspondence; PASS =
  every element matched. Spec: PROTOCOL.md "ELEMENT-LEVEL RECORD FORMAT".
- ALL ledgers written before this correction are LEGACY-standard: moved to
  audit/chunks/legacy/ (196 files). Their verdicts do NOT count under the new
  standard; those chunks are queued for element-level re-recording (legacy
  ledgers serve as counterpart maps). AUDIT-STATUS counts the two standards
  SEPARATELY — never mixed. New-standard ledgers carry summary line 1
  "FORMAT: element-v1"; anything else arriving in chunks/ is filed as legacy
  at acceptance.
- Spot-checks now verify presence of variable names + verbatim condition
  expressions in each record; summarizing records are bounced.

## LEDGER INPUT — MGEF arbitration (2026-12-04, project-side arbitration lane)
- Attaches to chunk S015 (src/f3staging/f3blk_006a0000_o2.cpp) and S001
  (FUN_004023B0 in f3blk_00400000_o2.cpp). Full record:
  ~/workspace/openfallout3/p12-6-scratch/arb1/.
- Verdict: port classify() in crates/fo3_esm/src/records/effects.rs is
  関数あるが中身が違う. Element basis: canon routing core FUN_006BD020 decides
  the channel SOLELY by the Recover bit (flags58 >> 1) & 1 — SET → temporary/
  modifier channel (actor vtable +0x398), CLEAR → damage channel (+0x3A8).
  NO Hostile branch exists anywhere in the ValueModifierEffect chain (ctor
  FUN_006BC930 / Start FUN_006BCC80 / Update FUN_006BCDA0 / Finish FUN_006BCE80
  / Apply FUN_006BC590, all read in full). Hostile (FUN_004023B0 = flags & 1)
  is used only for attacker attribution; Detrimental is not read by the
  routing core (sign role = in-channel data convention: ChemInc 0x72 → +,
  AddictRed/Reduce 0x76 → −).
- Population over 123 archetype-0 MGEFs: combos 0×10, 1×0, 2×51, 3×0, 4×0,
  5×21, 6×40, 7×1. Combo 5 (×21): port output correct, stated reason wrong.
  Combo 7 (AttackHealth 0x9FB00, ×1): port output WRONG on channel and sign
  (correct: −mag, ModifierPool; channel binary-proven, sign by the
  Detrimental convention — recorded honestly as convention, not proof).
- The S015/S001 lanes must adopt this input as the filed record for the
  classify() counterpart rows. Applying the fix is step-2 work — NO code
  change under the freeze.

## RULE-GUARD CORRECTIONS (2026-12-04, for the 19:49 guard run)
1. Raw chunk ledgers: all 71 pre-charter alias verdicts corrected in place to
   the owner's exact strings (PORT-ONLY→移植側にのみ存在 ×55 in G294/S025/S026;
   DATA-DIVERGENT→データ差異 ×11; MISSING-IN-PORT→関数がない未実装 ×5 in H001).
   Verified after fix: the verdict field of every ledger row carries only
   PASS / 関数あるが中身が違う / 関数がない未実装 / 移植側にのみ存在 / データ差異 /
   NOT-YET-READ / SPLIT-FOLDED. PROTOCOL.md now forbids the aliases explicitly
   ("VERDICT STRINGS" note) so new chunks are born correct.
   Canonical-string note: the fleet-wide label is 関数あるが中身が違う (the
   PROTOCOL Verdicts-section string, verified by guard run 1); all artifacts
   (ledgers, rollup, sync, AUDIT-STATUS) use exactly that string.
2. FUNCTION-INVENTORY.tsv / FUNCTION-INVENTORY-BY-FILE.tsv are now SYNCED
   from the audit ledgers by audit/sync_inventory.py (run after every rollup):
   state column carries rule classifications (PASS 17 / 関数あるが中身が違う 150 /
   関数がない未実装 14,898 / SPLIT-FOLDED 183 / NOT-YET-READ 34,108 of 49,356);
   scaffold states (implemented-not-body-verified / divergence-open /
   not-yet-read) occur 0 times. BY-FILE: 1,713 rows with rule-label count
   columns; file_state ∈ {element-complete, legacy-recorded, in-progress,
   not-started} — never overstates (element-complete requires full element-v1
   coverage). Parser lesson recorded in the script: TSVs must be read with
   newline="\n" (canon-index carries a bare \r in its size field; the csv
   module and newline="" both corrupt rows).
   FUNCTION-INVENTORY row set is the Ghidra-side 49,356 VAs; VAs outside it
   keep their verdicts in the chunk ledgers + BY-FILE counts.

## MODERNIZATION LAYER (owner rule refinement, 2026-12-04 19:31 JST)
- New classification 現代化層 added to PROTOCOL with the boundary rule
  (game-visible computation stays 100% in scope even inside substrate
  libraries; per-function, never per-file; category named on the record).
  AUDIT-STATUS now counts 現代化層 separately in both standards.
- Re-marked immediately (wholesale-qualifying chunks, symbols sampled):
  G038 ×400 and G039 ×435 → 現代化層 (CRT/compiler-generated: address getters,
  static-init, scalar deleting destructors, thunks); G087 ×20 → 現代化層
  (middleware utility string class, hkString). Total 855 rows.
- Mixed chunks go to per-function re-mark/re-record lanes (split
  behaviour-touching from pure substrate): G008 (D3D9 vs image-space),
  G028/G031/G294 (Havok: character-controller/collision math STAYS in scope),
  G075 (NiSystem: stream-reading semantics stay in scope), S026 (INI init:
  Setting registration/defaults stay in scope).
- G098 (hkFreeList allocator group) landed legacy-standard: 9 missing. At its
  element re-record, the genuine allocator-internal rows (hkFreeList /
  hkFreeListAllocator / hkLargeBlockAllocator) are 現代化層 candidates
  (memory allocator internals). The lane's decomp-attribution caveat stands:
  4 of its 9 checklist bodies are community-matched @f3 bodies that are NOT
  allocator code (0050a800 shader-pass init 'MANL'; 0049e910 'RDAT' chunk
  writer; 00aae990 particle add-emitter — game-visible, stays in scope;
  00594fb0 secure-SCL std::copy_backward) — noted for the coverage
  reconciliation pass (bodies over file names).
- G099–G103 (Havok memory allocator/router/thread-memory group) landed
  legacy-standard: 14 rows, all 関数がない未実装 (wholesale Havok absence).
  At their element re-records, allocator-internal and TLS/threading-runtime
  rows are 現代化層 candidates (memory allocator internals / threading
  runtime categories). Their summaries preserve 37 unindexed @fnv/@f3 bodies
  (G102 ×16, G101 ×12, G100 ×5, G103 ×4, G099 ×4, incl. VA-discrepancy flags
  where canon-index VA ≠ decomp @fnv VA) — harvest from legacy/summary-*.txt
  in the coverage-reconciliation pass.

## Wave update 2026-12-04 ~19:55 JST (coordinator)
- 18 more legacy chunks landed (G007, G013–G020, G022–G025, G027, G029,
  G031-old, G040, G042) — all coarse-standard, filed in legacy/, all owed
  element re-records. G040 (407 rows, f3twins boilerplate) re-marked
  wholesale to 現代化層 (CRT/compiler-generated), same class as G038/G039 —
  cumulative 現代化層 re-marks now 1,262 rows.
- Substantive confirmations this wave (legacy evidence, element re-record
  will re-verify): BSShader/D3D9 shader runtime wholesale-substituted by
  wgpu and BSShaderLightingProperty not even parsed as data (G007); the
  canon navmesh runtime cost model (door ×100, crouch ×4/×5, revisit ×100)
  absent — port navigation is a from-scratch A* substitute (G013/G014);
  Tile/Menu system absence confirmed a third time incl. VATS menu and
  save-file management (G015/G016/G017); the entire Actor/TESObjectREFR
  runtime layer absent as one subsystem (G018, 192 entry points); AI
  process layer + DAT_00f6ee80 procedure dispatcher absent (G019/G020);
  Bink wholesale-replaced by ffmpeg (G022); the port character controller
  is an observation-based reimplementation whose constants (gravity −980,
  jump 350, speeds 43.89/308/77) appear nowhere in canon (G024 — ties to
  the owner's slope-speed playtest divergence); RGDL DATA layout misparse
  and the unimplemented TESForm post-load FormID-resolution phase (G042).
- Re-record split notes filed: G042/G023/G029/G027/G025/G024 ledgers mix
  現代化層 candidates (CRT/memory-manager/D3D9/Havok substrate) with
  in-scope behaviour (MT19937 gameplay RNG divergent in G023 — xorshift64*
  substitution in fo3_combat/fo3_ui; collision math; RGDL parsing) — the
  split is per function at re-record, never per file.
- Process note (G016): a lane's pre-compaction working checklist contained
  ~280 VAs not in canon-index; rows were discarded and rebuilt from the
  index. Coordinator acceptance therefore always re-verifies ledger row
  counts against canon-index per file (already in the acceptance loop).
- G068/G069 (Gamebryo NiMain corelibs) landed legacy-standard. Concrete
  data bug filed by G068: port NiMaterialProperty::LoadBinary never reads
  the ambient/diffuse colors — it reads specular/emissive in their place
  (BSVersion≥26 path; the <26 dummy-color path is also absent). G069's
  summary enumerates 現代化層 reclassification candidates with VAs
  (nistring.cpp utility rows, 5 D3D9-layer rows, compiler-generated
  deleting-destructor shells) — to be applied at their element re-records.
  G069 also leaves one cross-chunk NOT-YET-READ (00855850
  NiTriBasedGeomData::LoadBinary — base body NiGeometryData::LoadBinary
  lives in nigeometrydata.cpp, another chunk's file).
- G067 (nimain group) landed legacy-standard. Concrete numeric divergences
  in implemented code: NiBound::Update scale order (canon T + (R*c)*s vs
  port R*(c*s) + T); billboard mode semantics (canon mode 1 = absolute XZ
  yaw, mode 5 = identity reset; port merges 1|5 into a Z-yaw delta); alpha
  sorting (canon accumulator quicksort over all alpha geometry vs port
  stable sort of flagged meshes only). No frustum culling exists anywhere
  in the port (canon NiCamera/NiFrustum + NiCullingProcess + NiBSPNode
  plane-ordered traversal replaced by draw-everything in scene order).
  Reconciliation item: NiGeometryData::LoadBinary (@fnv 0x00a67ea0) is in
  nigeometrydata.cpp but has no canon-index row in this chunk.
- G106 (hkDebugMemorySnapshot, 1 function) landed legacy-standard as
  関数がない未実装; debug-allocator tooling — a 現代化層 candidate at its
  element re-record. Two unindexed @fnv bodies recorded in its summary
  (0x00dd6ec0, 0x00dd6f20) for the reconciliation pass.
- G093 (hkQuaternion) landed legacy-standard: 4 missing, quaternion math
  delegated wholesale to glam. At re-record, split per function: primitive
  math-library internals are 現代化層 candidates, but conversion/selection
  algorithms whose numeric output is game-visible (Shepperd matrix→quat,
  slerp weighting) stay in scope.
- G105 (hkMemorySystem, 4 tiny functions) landed legacy-standard as
  関数がない未実装; memory-system substrate — 現代化層 candidates at
  re-record. Unindexed @fnv bodies (0x00cbbff0, 0x00cbc450, 0x00cbc000,
  0x00cbc220) recorded in its summary for the reconciliation pass.
- G097 (hkVector4, 2 functions) landed legacy-standard. Split note for
  re-record: CheckFloatsFinite is a substrate candidate, but
  bhkCharacterController::FUN_00c6fa20 (forward-obstruction ray sweep:
  range = GetSettingFloat + 4.572055339813232, ≤3 cumulative z-advance
  casts, layer skip set) is game-visible movement behaviour and stays in
  scope — the port's RapierCharacterController has no ray sweep at all.

## Wave update 2026-12-04 ~20:05 JST (coordinator)
- First element-v1 lanes landed and spot-checked (element streams verified
  present: SIG/VAR/verbatim conditions/ASN/CALL in order): G107 (2 rows,
  both 現代化層 — memmove/memset forwards), G108 (2 rows, both 現代化層 —
  monitor plumbing), G110 (5 現代化層 refcount plumbing + 1 in-scope
  missing: FUN_00c90e60 derived-geometry precomputation, correctly kept in
  scope by the boundary rule), G075 RE-RECORD (see below).
- G075 re-record demonstrates the modernization split working as intended:
  the legacy "17 wholesale missing" became 6 関数がない未実装 (only the
  NiFile/NiBinaryStream stream core, kept in scope because its buffered
  semantics feed data parsing) + 11 現代化層 (CRT wrappers, path/system
  utility, 1 generated destructor, threading runtime) + 2 データ差異 +
  3 移植側にのみ存在 candidates. Legacy verdict shapes do not survive
  element-level re-classification — expect the same compression across the
  Havok/NiMain legacy chunks.
- S026 re-record landed at element level (spot-checked): 1,361 rows —
  1,360 関数がない未実装 (Setting registration initializers, kept in scope
  per the boundary rule) + 1 現代化層 (one pure CRT forward, flagged by the
  lane as its judgment call). Legacy INI findings re-verified at element
  level against ini_registry.rs directly: 3 wrong defaults (Voice "mp3" vs
  "ogg"; iNumBlurpasses 2 vs "1"; MismatchWarning trailing CRLF dropped),
  corrupted key "AuLoadedAreaNonActorMemoryBudgetCap" (line 144), 106 canon
  defaults absent, fDispTargetFactionMult=1.0 absent everywhere.
- G109 landed at element level: 29 rows all 現代化層 (hkMonitorStream
  analyzer = developer profiling plumbing; per-function boundary checks
  documented in its summary).

## Wave update 2026-12-04 ~20:15 JST (coordinator)
- 10 element-v1 chunks landed (G112–G120, G122 — Havok base/system/io
  group), spot-checked. Mostly 現代化層 with disciplined per-function
  boundary calls; G116 kept 3 rows in scope (physics dispatch table,
  broadphase-listener world step, bhkMoppBvTreeShape NiStream MOPP load).
- COORDINATOR RULING issued and written into PROTOCOL (arbitrating the
  G114-vs-G115 inconsistency — same layer, opposite verdicts): the test is
  whether the port's data path traverses the layer for data the game
  ships. Havok hkStream/hkArchive/hkPackfile plumbing = 現代化層 (the port
  consumes no Havok-serialized assets); NiFile/NiBinaryStream (NIF) and
  NIF-embedded bhk/MOPP load semantics stay in scope. Applied: G115 ×24
  and G113's stream-reader factory ×1 converted 関数がない未実装→現代化層
  with the ruling cited on each record. The ruling is recorded in one
  place (PROTOCOL) so it can be overturned in one place.
- G117's flagged question (byte-movement stream IO) is answered by the
  same ruling: its 3 flagged rows stay 現代化層.
- G121 (hkBsdSocket) landed at element level: 13 rows all 現代化層 (OS
  socket transport for Havok's remote monitor/debugger; the port has zero
  networking code). Consistent with the coordinator ruling's traversal
  test — the lane's own boundary note (rows flip mechanically if the
  transport is ever ruled in-scope) is preserved in its summary.
- G091 (Havok matrix math) landed legacy-standard: 15 missing + 1 data
  row, glam substitution recorded. Re-record split per the G093 note:
  primitive math internals are 現代化層 candidates; numeric behaviours
  glam cannot reproduce (hkMatrix3 transpose zeroing the 4th column
  component, variable-count norm) stay in scope.
- G060/G061/G062 (NiAnimation), G063 (NiCollision), G065 (NiD3D renderer)
  landed legacy-standard. Notes: G065 is the whole D3D9 renderer layer —
  at re-record most of it is 現代化層 (rendering-engine internals); G063's
  NiCollision absence stays in scope (collision math is game-visible) and
  its 6 NOT-YET-READ rows (incl. 0080e5c0/0080e5e0 symbol-vs-size
  contradictions) go to the H-side Ghidra acquisition list; G062 flags a
  decomp quirk worth a binary spot-check (NiTransformInterpolator::Update
  uses the rotation last-index slot for the position channel and vice
  versa — if the binary disagrees, the binary wins). Animation findings:
  the port evaluator is from-observation (LOOP scaled-time wraps where
  canon returns END; NIF<0x0a01006e priority INT_MIN→−128 mapping absent;
  BSpline basis recomputed vs canon serialized weights + last-time cache;
  path animation lacks arc-length reparameterization entirely).

## Batch 2026-12-04 ~20:40 JST — G127/G128/G131 accepted; G135–G146 dispatched
- G127 (hkoffsetonlystreamwriter, 6 rows): all 現代化層 — stream substrate per coordinator ruling.
- G128 (hkstdiostreamwriter, 9 rows): all 現代化層 — stdio backend of hkStreamWriter, writer-side sibling of the ruled stream layer. 2 unindexed bodies recorded (0x00d2bfb0, 0x00d2bfd0) — reconciliation list.
- G131 (hkwin32criticalsection, 1 row): 現代化層 (threading runtime; 0x18-byte CRITICAL_SECTION ctor).
- Rollup now: element-complete 75 files; element tallies 未実装 1,664 / 現代化層 271 / 中身が違う 27 / NOT-YET-READ 27 / データ差異 2 / PASS 0. Legacy-recorded 981 files.
- Dispatched fresh element-v1 lanes G135–G146 (12). Still owed: re-records of ~100 legacy chunks; S001/S015 (MGEF arbitration input); H002–H030; reconciliation pass.

## Batch 2026-12-04 ~20:42 JST — G031 re-record accepted
- G031 (11 Havok files, 367 rows): legacy "all 367 missing" does NOT stand at element standard. Per-function modernization split after re-reading every body: 88 現代化層 (CRT/生成初期化・破棄 46, threading 18, middleware utility 19, allocator 5) + 279 関数がない未実装 — the real in-scope gap: the entire Havok 5.5.0 hkp physics/collision/solver layer + hkSerialize packfile layer, substituted wholesale by rapier3d/parry or absent entirely (hkSerialize; MOPP interpreters — MOPP bytes parsed as NIF data, never executed).
- Boundary calls (body-driven, recorded in summary-G031): solver-work jobs (BuildJacobianTask/constraint-solve) stay IN scope — only hkJobQueue transport is modernization; hkClass copy/clone/interpret stay in scope; two keyword-matched rows (00a292c0, 00a45f20 packfile version matcher) returned to 未実装 after body inspection. Modernization compression effect confirmed again (367 → 88 substrate + 279 real).

## Batch 2026-12-04 ~20:43 JST — G111 accepted
- G111 (6 Havok hkClass files, 70 rows): port has NO hkClass reflection system at all (0 hits across 14 crates + branch staging). Split: 現代化層 57 (member accessors, name-lookup scans, traversal/container mechanics) / 関数がない未実装 12 (data-interpretation core kept in scope: WriteToStream, ComputeSignature, hkClassEnum serialization, typed read/write, member size, alignment, bit-offset, version-update metadata patch) / データ差異 1 (DAT_011b6ab0 native-type-properties table, no port counterpart). Consistent with G031's boundary ruling (interpret in scope, container mechanics modernization). Unindexed bodies listed in summary for reconciliation.

## Batch 2026-12-04 ~20:44 JST — G012 accepted (steered lane, element-v1 adopted mid-flight)
- G012 (54 files, 422 rows: 415 canon + 3 data + 4 port-only candidates): PASS 0 / 中身が違う 27 / 未実装 294 / 現代化層 70 / NOT-YET-READ 27 (24 cross-chunk identity rows + 3 binary-.rdata data rows: DAT_00f5aca8, DAT_00f4ca28, DAT_0106f2f8 — data-debt list).
- PICTURE-CHANGING: (a) systematic ESM-parser divergence class — OBND dropped by EYES/HAIR/GLOB/AVIF/HDPT/REGN parsers; WTHR legacy 12-byte DATA rejected (port demands exactly 15); WATR legacy DATA delta/default-fill grammar replaced by strict 2/186-byte grammar; RACE SPLO/XNAM unhandled; WEAP model/texture-swap subrecords unhandled; DIAL QSTI flattened (XIDX unhandled); PROJ VNAM clamp (v > 3 → 1) lost. (b) LIP: port lacks the magic≠1 stream path and per-frame channel 14/15/16 scaling; sample() is full-channel lerp vs canon weighted argmax + 5-frame box smoothing. (c) Script execution architecture: canon ScriptRunner::FUN_00540270 interprets the raw SCDA stream unit-by-unit (36-entry block table DAT_00f525d0, skip/skipBlock/blockSize protocol); the port pre-decodes SCDA into an AST and executes that — filed 中身が違う. (d) Whole runtime subsystems absent: ContainerChanges/InventoryChanges/ExtraDataList runtime, TESWaterSystem, AnimData + NiControllerSequence runtime (incl. text-key Sound:/StopSounds/HitShader), BSFaceGen keyframe/mood system (absent in port-main AND branch-p12-facegen), MiscStatManager, queued object loader, TESRegionData object model, AI package runtime.
- Boundary discipline verified: gamma setter/ramp deliberately NOT modernized (visual grading input) — stays 未実装. Extraction traps corrected in-lane (FUN_00481490 = InventoryChanges::RemoveItem; FUN_00540270 = ScriptRunner::Run).

## Correction 2026-12-04 ~20:47 JST — rollup snapshot race
- The element totals quoted in the ~20:42 and ~20:44 reports were mid-write snapshots (the G135–G146 wave was landing ledgers during those rollup runs). Verified by direct comparison: rollup per-file totals == raw ledger sums exactly; no counting bug. The only unattributed rows are 移植側にのみ存在 candidates with empty/'-' canon_file (10 total), by design.
- G012's ledger was already on disk and counted before its handoff arrived; its 422 rows are inside the totals below, not additive to them.
- Current verified totals: element-complete 120 files — 未実装 2,284 / 現代化層 646 / 中身が違う 30 / データ差異 17 / 移植側にのみ存在 10 / NOT-YET-READ 28 / PASS 0. Legacy-recorded 949 files.

## Batch 2026-12-04 ~20:50 JST — G294 + G028 re-records accepted
- G294 (hkpworld family, 85 canon functions + 4 data rows + 10 port-only candidates): PASS 0 / 中身が違う 3 (addEntity, RemoveEntities, set-position — each corresponds only at the bare set-mutation step) / 未実装 73 / 現代化層 9 (thunks, watchdog accessors, refcount helper, scalar deleting dtor, stub). Gravity inconsistency RE-VERIFIED at element level: fo3_physics world.rs:47 (0,0,-700.0) vs fo3_viewer controller.rs:155 (-980.0) — 40% disagreement, neither canon-derived (chunk holds only the m_kGravity field in the hkpWorld layout; filed in the layout data row as データ差異). Havok deferred-op layer (14 op type codes re-verified) absent — port mutations apply immediately via Rapier.
- G028 (438 functions): legacy "438 all missing" decomposed — 現代化層 197 (hkSerialize/hkClass substrate, allocators, deleting dtors, threading/TLS, hkMath primitives) / 未実装 241 (210 hkp: world stepping, islands, solver/TOI, broadphase, collide agents, GJK, mass properties, contact managers, character controller; 22 hka: pose matching, ragdoll, skeleton mapper, QsTransform blending; 9 base-labelled game-visible kept in scope) / データ差異 10. Judgment calls flagged in summary (multithreaded-sim step begin/end in scope; hkpSimulation ctor in scope — installs 0.0001f numeric parameter; FUN_0098c100 modernization with a noted flip condition).

## Spot-check log 2026-12-04 ~20:52 JST — first element PASS claimed, BOUNCED
- G008 row 00b1ce50 (FUN_00b8cb30, imagespacemanager.cpp) claimed PASS for ImadRecord::apply_iad (branch-p12-arb). Coordinator re-read both traces: the arithmetic core corresponds (t = add + mul*current, lerp by weight) but three canon elements have no port counterpart — BSAudioThreadContext save/set 0x27/restore, mode-switch single-field pointer selection (+0x50/+0x14/+0x78), and (mul,add) arriving as the apValues argument vs port in-function keyframe sampling. Verdict flipped in place to 関数あるが中身が違う with the differing elements named in the difference field. Element-standard PASS count returns to 0. Lesson recorded: formula-level equivalence is not element-level PASS; lanes must account for EVERY canon element incl. side effects and argument provenance.
- Also accepted this batch: G294 re-record (85 fns: divergent 3 / missing 73 / modernization 9) and G028 re-record (438 fns: modernization 197 / missing 241 / data 10). Re-record wave dispatched: G001–G007, G009–G011, G013, G014.

## Batch 2026-12-04 ~20:55 JST — G003 + G005 re-records accepted
- G003 (2 canon functions): both legacy verdicts hold at element standard — 00825200 MyHost RTTI walk and 00989ef0 memorymanager shell op both 関数がない未実装 (port has no RTTI hierarchy; no TESFile type). 2 データ差異 (layouts) + 2 port-only candidates. 20 unindexed @fnv bodies in memorymanager.cpp recorded in summary for the reconciliation pass (incl. 0x005f5760 TESQuest::GetConditions, 0x0087f4c0 Actor::GetSex).
- G005 (queuedfiles_o2_variant, 1 function): QueuedFile task ctor 関数がない未実装 confirmed. Boundary call endorsed: NOT 現代化層 — the ctor body performs the shipped-data file path itself (filename set + archive entry lookup), which the port traverses via VfsManager; consistent with the coordinator traversal test.

## Batch 2026-12-04 ~20:57 JST — G009 + G010 re-records accepted (legacy verdicts flipped)
- G009 (archive.cpp, 1 function): legacy 未実装 does NOT stand — VA 00bc9250 is an MSVC multiple-inheritance this-adjustor thunk (this -= 0x158, tail-jmp to ArchiveStreamFile::FUN_00afce80) → 現代化層 (compiler-generated ABI artifact; element stream reconstructed from mangled symbol + index size 11 + in-file layout, stated honestly in canon_trace). データ差異 1 (BSFile/ArchiveStreamFile layout, no port counterpart). Thunk target 0x00afce80 is itself unindexed — reconciliation list.
- G010 (bsconsolefilecache.cpp, 1 function): legacy 未実装 does NOT stand — VA 00bcf260 is the Win32 file-cache worker THREAD procedure (CallVfn1OnAllEntries / FUN_00b02460 / CallVirtualOnAllEntries / ExitThread(0)) → 現代化層 (threading runtime; port data path never traverses BSFileCache per coordinator traversal ruling). 12 unindexed bodies in the file recorded for reconciliation — incl. @fnv 0x005dd590 FaceGenData::FaceGenData() physically in this file, flagged NOT substrate, needs indexing.

## Batch 2026-12-04 ~20:59 JST — G002 + G006 re-records accepted
- G002 (bsaudio/bsaudiomanager, 2 functions): both 関数がない未実装 confirmed at element standard (AudioUpdateStand dispatch with TLS context guard stays in scope — game-visible audio-update dispatch, not substrate; BSAudioManager buffer-setup ctor). Port audio = rodio SoundEngine only (port-main and branch-p12-av byte-identical), recorded as port-only candidates. 118 unindexed @fnv bodies across the two decomp files recorded in summary for reconciliation.
- G006 (4 functions): all 関数がない未実装 confirmed — global LogSink varargs logger, CreateWrapperFromGeometry (B6B610), Tile::InitTile (numeric trait IDs 0xff5/0xfb2/... — port menu system is name-keyed, no Tile/Tile3D), GeomData_S setter/refcount/packing (port has read-only parser only). 13 unindexed bodies recorded for reconciliation; annotation discrepancy noted (decomp @fnv 0x00b6b610 vs canon-index VA 00aee9a0 — ledger follows canon-index).

## Coordinator ruling 2026-12-04 ~21:02 JST — G008 PASS dispute, ruling stands
- The G008 re-record lane completed and re-asserted PASS for 00b1ce50 (FUN_00b8cb30 = ImadRecord::apply_iad), citing formula correspondence only. The coordinator's bounce is RE-APPLIED to the new ledger: the arithmetic core corresponds, but (1) the BSAudioThreadContext save/set 0x27/restore, (2) the mode-switch single-field pointer selection vs the port's unconditional 21-row loop, and (3) argument provenance of (mul, add) remain unmatched elements. Verdict: 関数あるが中身が違う, with the full reasoning and an explicit owner-arbitration flag in the difference field (if the owner rules the guard + field-selection framing to be substrate framing, the row returns to PASS).
- Rest of G008 stands as recorded: 406 function rows — 中身が違う 17 (+this row = 18 in rollup terms), 未実装 135, 現代化層 253, data rows データ差異 2 + 現代化層 1, port-only candidates 7. Legacy "388 missing" superseded by the modernization split (253 D3D9 substrate); in-scope residue 153. Lighting30 value-computation functions kept in scope (10) vs plumbing 現代化層 (21); shadow scene graph (74 rows) stays missing vs the port's single directional shadow map; particle sim 5 divergent rows confirmed at element level.

## Correction to the ~21:02 ruling entry (verified on disk)
- On-disk ledger-G008.tsv row 00b1ce50 ALREADY carries the bounced verdict （関数あるが中身が違う + the original spot-check bounce text) — the lane's overwrite did not restore PASS in the ledger; only the lane's summary/count narrative claims "PASS 1". The ledger governs. A coordinator note has been appended to summary-G008.txt recording the inconsistency. Rollup confirms element PASS = 0, 中身が違う 48.

## Batch 2026-12-04 ~21:05 JST — G004 re-record accepted
- G004 (bhk files, 13 canon rows + 1 data row + 3 port-only candidates): verdicts confirmed element-by-element — 未実装 12 / 中身が違う 1 (FUN_00c8d1d0 vs set_rigid_body_transform: quaternion normalization, wake=true, query-pipeline rebuild, missing FUN_00c87a50 guard). The entire bhk runtime layer is absent, not approximated: no runtime motion-type switching, no physics→scene sync-back, no position/rotation-only setters, no NiStream save, no hkSerialize loader/old-CInfo conversion. Boundary call: FUN_00c8f6e0 old-CInfo conversion is shipped-data interpretation → stays in scope. hkRigidBodyInfo layout data row remains NOT-YET-READ (deferred to NIF-chunk reconciliation). 4 unindexed bodies recorded for reconciliation.

## Batch 2026-12-04 ~21:08 JST — G123/G124/G125/G130/G132/G133 accepted
- All six are Havok base substrate, all rows 現代化層 under the existing rulings: G123 hkArrayStreamWriter (3), G124 hkBufferedStreamWriter (9 — write/seek rows flagged borderline by the lane; ruling stands: byte movement + cursor arithmetic, no interpretation), G125 hkCrc32StreamWriter (4 + 1 data row — CRC32 fold checksums Havok stream output only, not shipped-data parsing; noted: the port contains NO CRC32 implementation of any kind), G130 hkStopwatch/hkSystemClock timing substrate (5), G132 hkCpuJobThreadPool (3), G133 hkJobQueue (4). Unindexed bodies recorded in each summary for reconciliation (G133: 27, incl. dispatcher loop 0x00d051b0; G124: 4; G132: 6).

## Note 2026-12-04 ~21:12 JST — G104 is legacy-standard; re-record owed with a classification instruction
- G104's late-arriving output sits in chunks/legacy/ (legacy standard; verdicts provisional). Its 2 rows (hkFreeListMemorySystem ctor + constant-returning virtual) are filed 未実装 there, but under the owner's rule memory-allocator internals are an explicitly named 現代化層 category — the G104 RE-RECORD lane must classify per function under the modernization rule (expected: both rows 現代化層 unless a body shows game-visible computation). The lane's 13 unindexed @fnv bodies (0x00cd06c0…) are recorded in its legacy summary for reconciliation; several look like misattributed fragments of other subsystems.
- Re-record wave dispatched: G015–G024 (substantive game-logic legacy chunks: Tile/menus, AI processes, Actor layer, Bink, MT19937 RNG, character controller).

## Note 2026-12-04 ~21:15 JST — G088 is legacy-standard; classification note for its re-record
- G088 (hkstatisticscollector.cpp, 4 functions) arrived legacy-standard (outputs in chunks/legacy/ only; verdicts provisional: all 未実装 + 1 データ差異 + 1 port-only candidate). Classification note for the re-record lane: the hkStatisticsCollector debug-util layer and its GrowBuf/TLS-allocator mechanics are 現代化層 candidates per the G031 treatment of hkStatistics/hkMonitorStream substrate — decide per function from the bodies. Also recorded from this lane: decomp comment-vs-body disagreement at FUN_00d06e60 (comment claims string pointers; body returns small integers cast to const char* for six cases — body used, comment disregarded).

## Batch 2026-12-04 ~21:18 JST — G001 re-record accepted; PASS data row spot-checked and STANDS
- G001 (7 files, 49 canon functions + 3 data rows + 2 port-only candidates): legacy "46 of 49 missing" does not stand — 現代化層 37 (NiRenderedTexture D3D9 plumbing, all 25 ImageSpace blur-shader functions, NiD3DPass/NiD3DVertexShader substrate, TESObjectTREE thunk) / 未実装 9 / 中身が違う 3 / PASS 1 (data row).
- SPOT-CHECK (coordinator, both traces re-read): the PASS is the NiPSysRotationModifier stream field-order DATA row — canon save order (base; f32 speed; f32 speed-var; f32 angle; f32 angle-var; u8 sign; u8 random-axis; 3×f32 axis) vs port read order in fo3_nif particles.rs:496-510 corresponds field-for-field in order and width. Write-order vs read-order is the correct mirror comparison for stream formats. PASS STANDS (first standing element-standard PASS; it is a data row, not a function body).
- In-scope divergences re-confirmed at element level: particle rotation — canon recomputes from absolute time (fTime − m_fZValue) with >10π wrap; port integrates p.angle += angle_speed*dt with no wrap (particles.rs:698); per-particle rotation axis entirely absent (fo3_nif parses then drops random_axis/axis; Particle has no axis field); RNG C rand()/RAND_MAX vs xorshift32. NiPSysFieldModifier / NiPSysMeshUpdateModifier not even parsed. effectsetting ctor's 1/(boundRadius²) contact computation kept in scope (game-visible physics).

## Batch 2026-12-04 ~21:22 JST — G013 re-record accepted
- G013 (navmesh staging files, 354 canon rows + 2 port-only candidates): 未実装 223 (the entire canon navmesh runtime — grid rasterization, A*/POV-smoothing/LOS/flee/planner search family, obstacle overlap, NavMeshInfo manager, endian record serialization) / 現代化層 122 (84 CRT/compiler-generated, 30 BSSimpleArray buffer mechanics, 8 allocator wrappers) / 中身が違う 9 (vs find_path/add_navmesh/path_between: canon edge-walking, bucket-hash open list, portal filtering, cost multipliers vs port triangle-center BinaryHeap A* / unweighted cell BFS). Boundary kept in scope: grid math, search costs, serialization, game-visible default-setting ctors (005c9200 colour table). Confirms the legacy picture at element level: port navigation is a from-observation reimplementation; no game-visible verdict softened.

## Batch 2026-12-04 ~21:25 JST — G014 re-record accepted
- G014 (14 files, 371 rows): 未実装 336 / 現代化層 34 / 中身が違う 1 / PASS 0. The whole 0x005e0000–0x0063ffff range — Bethesda pathing on BSSimpleArray/BSScrapArray + PathingLocation, NavMesh obstacle/cover/LOS-grid runtime, and the entire Tile/Trait menu system (menu factory 006315e0, credits renderer 0063c810, UI palette, DebugInterfaceManager overlay) — has essentially no port counterpart. The single corresponding port function (fo3_navigation::find_path) diverges from canon FUN_005f69c0 (no funnel/string-pulling, no portal snapping, no distance output, no location validation). Boundary discipline: container SEMANTICS (growth policy cap 4 → double → +0x400, insert/erase/resize) stayed in scope; only deleting dtors, allocator thunks, storage relocation, vector iterators modernized.

## Note 2026-12-04 ~21:28 JST — G094 legacy-standard, accepted as provisional
- G094 (hkswepttransformutil.cpp, 3 functions) arrived legacy-standard (outputs in chunks/legacy/ only). All 3 filed 未実装 (hkSweptTransform absent; rapier substitution noted). Classification is consistent with G028's boundary treatment (swept-transform integration is game-visible motion math, in scope) — expected to stand at re-record, which remains owed.

## Batch 2026-12-04 ~21:32 JST — G135–G146 wave accepted (12 chunks, all element-v1)
- Substrate （現代化層）: G135 hkWin32Thread handle cleanup (1), G136 hkColor PackColorBigEndian (1 — boundary call flagged: canon callers are debug-display only; flips to 未実装 if the owner treats ×255.0 scaling as in-scope), G138 hkBaseTypes UFloat8 lookup (1 + the 256-float table DAT_00e35180 as NOT-YET-READ data row — binary-only values, data-debt list), G140 hkAabbTree indexed thunk (1), G143 allocator + debug-stream output (2), G145 hkgpmesh plumbing (4 — list-lookup and WriteInt boundary calls flagged, consistent with rulings), G146 hkSystemTime __time64 wrapper (1).
- In-scope （未実装）: G137 hkAabb ValidateBounds (collision-geometry computation, G031-consistent), G139 hkMotionState ctor (swept physics state holder), G141 AABB-tree ray-traversal thunks ×2 (collision math; targets unindexed), G142 hkGeometryUtility/hkPlaneEquationUtil ×10 (OBB fitting, symmetric 3×3 eigendecomposition, golden-section search, plane extreme points — collision math on the traversed NIF data path; canon-only constants 0.381966f / ×1.2f / 100000.0 nowhere in port), G144 hkGeometryProcessing forwarder (entry point into collision-geometry construction — kept in scope deliberately).
- RECONCILIATION DEBT grows (unindexed bodies with real substance): G140's file holds 24 @fnv bodies of which only 1 is indexed — BuildTree 0x00d9d650, TraverseTree, MergeNode, UpdateBoundsNode are in-scope collision substance with NO canon-index row anywhere; G144: 15 unindexed bodies incl. point-to-segment/triangle distance, point-in-triangle, support-point search; G141: 10 unindexed incl. the real traversal bodies FUN_00d1bfa0/FUN_00d1ca00; G145: 156 unindexed bodies in file. The coverage reconciliation pass (decomp @fnv census vs canon-index) is now the single largest known coverage risk: canon-index undercounts the decomp text in Havok files.

## Batch 2026-12-04 ~21:36 JST — G071/G073/G074 accepted as LEGACY-provisional (verdicts do not stand)
- All three lanes' outputs are in chunks/legacy/ (no element-v1 gate) despite handoff links pointing at chunks/. Their findings are recorded as legacy-level evidence; every verdict awaits element re-record (dispatched this batch).
- G073's 3 PASS claims (NiPSysSpawnModifier::LoadBinary field order; two IsEqual vs derived PartialEq) are CANDIDATES ONLY — the legacy traces show field-for-field correspondence of the same shape as the standing G001 data-row PASS, but they do not count until re-recorded at element standard.
- G071 legacy findings (to verify at re-record): port NiTransform::from_euler_xyz negates every angle vs all three canon MakeFromEulerAngles variants and reverses composition order vs two; bounding-sphere radius formula differs (canon sqrt(max distance from AABB centre) vs port half-diagonal + radius≥10 clamp + 50.0 empty-case); normal generation (RecalculateNormals/GenerateNormals) wholly absent — port reads stored normals only; canon eigen solver (tridiagonalize + QL) has no counterpart (fo3_gamebryo_core is a glam wrapper citing OpenMW/nifskope).
- G074 legacy findings: NiSystem allocator/stream stack substituted wholesale by Rust std (filed missing per protocol); 2 divergent rows (NiPath standardize vs normalize_path — port lowercases, doesn't collapse repeated backslashes, returns new String vs in-place+flag; BooleanKey::LoadBinary vs KeyGroup<bool>::read embedding).
- G073 legacy findings: no particle field-modifier layer and no NiPSysUpdateTask/ResetOnLoop runtime (43 of 73 missing rows); sim counterparts differ in formulas and RNG (float+fmod spawn count vs integer modulo; 512-entry sin/cos table sphere sampling vs normalized cube vector; swept quadratic sphere test vs post-integration shell check; C rand() vs xorshift32).

## Batch 2026-12-04 ~21:40 JST — G017 re-record accepted
- G017 (16 files, 327 canon rows + 6 port-only candidates): 未実装 325 / 中身が違う 2 / PASS 0 / 現代化層 0. The entire canon Tile/XML menu layer confirmed absent at element level: all 302 functions of the 0068 block work on numeric tile property ids (0xfa3/0xfaf/0xfc4/0xfcc/0x1009…); the port's ui_xml runtime is name-based with no numeric ids. Only the PipBoy open/close pair has a port occupant — PipBoyState::toggle, a single bool flip missing every canon side effect (node culling, player animation, "UIPipBoyAccessDown" sound, imagespace apply, flags) → both divergent.
- Save nuance recorded: fo3_save models the .fos format in memory (GlobalDataEntry = type_id + raw bytes, uninterpreted) but NO canon SaveManager function exists — no global-data dispatch, no .bak rotation, no file enumeration, no GetUserNameA header stamp, no created-ref decode. All 13 save rows stay 未実装. 006a projectile/magic object layer (incl. the 1,356-line spawn) and 006e actor activation/capability functions likewise absent.

## Batch 2026-12-04 ~21:44 JST — G016 re-record accepted
- G016 (f3blk_00660000 family, 384 canon rows + 3 data rows + 6 port-only candidates): 未実装 381 / 現代化層 3 / PASS 0. The whole Gamebryo Tile/Menu presentation layer (Tile numeric trait ids, ListBox/Menu/StartMenu/MessageMenu/Terminal/PipBoy classes, the global registered-listbox chain) has NO port counterpart — a wholesale missing subsystem, not per-function drift. Checklist integrity verified (384 VAs exactly; the old ~280-stray-VA working checklist did not recur).
- Boundary discipline: the 3 modernization rows are pure scalar deleting-destructor wrappers; neighbouring dtor-shaped functions WITH real member cleanup (006669f0, 0067cf00, 0067ceb0) kept in scope as 未実装. Legacy trace error caught by the re-read: FUN_00675030 loops i<11 / j<5 in canon (legacy said 10 iterations).

## Rule-guard correction 2026-12-04 ~21:52 JST — legacy PASS revocation (guard run 19:49)
- VIOLATION FOUND BY THE GUARD: FUNCTION-INVENTORY.tsv carried 16 PASS rows (0046c400, 00b46590, 008ccb20, 008caff0, 008cc780, 008cc860, 007ff810, 008b25c0, 008b2710, 008c1450, 008181c0, 00823eb0, 0083faa0, 00ac35e0, 00ac4240, 00acdb70) inherited from legacy ledgers (G007/G060/G062/G068/G073) via sync_inventory.py. Their evidence was scaffold-era triage notes (weak-vote singleton, bulk group top-vote, partA categorized, vendor internal…), NOT element-level records. Five of them (0046c400, 008181c0, 00823eb0, 0083faa0, 007ff810) were simultaneously classified 関数がない未実装 in other legacy ledgers — a direct contradiction.
- CORRECTION APPLIED: (1) all 16 rows REVOKED — every one of the 16 VAs now reads NOT-YET-READ in FUNCTION-INVENTORY.tsv (verified row by row) until its chunk is re-recorded at element standard (the G073 re-record covering 00ac35e0/00ac4240/00acdb70 is already dispatched). FUNCTION-INVENTORY PASS count is now 0. (2) sync_inventory.py FIXED: per-VA states and all printed BY-FILE counts derive ONLY from element-v1 ledgers; legacy ledgers contribute nothing but a coverage count behind the BY-FILE 'legacy-recorded' progress state — legacy verdicts can never promote again. Also fixed in passing: 現代化層 was missing from the sync's label set, so element-level modernization verdicts could not sync at all — they now do (and BY-FILE gained the n_modernization column; its count columns are element-only and sum exactly to unit totals). (3) The only PASS that stands anywhere is the element-v1 G001 data row (NiPSysRotationModifier stream field order, spot-checked by the coordinator) — it is a VA-less data row, so it lives in the audit rollup, not in the VA-keyed FUNCTION-INVENTORY.

## Batch 2026-12-04 ~21:56 JST — G011 re-record accepted
- G011 (16 files, 437 functions + 3 data rows + 4 port-only candidates): 未実装 402 / 現代化層 32 / 中身が違う 3 / PASS 0. Concrete divergent rows: (1) 0047ca30 — port fo3_ui::conv::round_mul OMITS canon's first element (value = value / step), so it rounds the un-divided input: canon (7,2)=8 vs port (7,2)=14; only step==1 sites coincide. (2) 0047d610 barter_price — port reproduces only the composition tail; canon's form→base-value head (TESValueForm/MagicItem/enchantment effect-cost loop) absent, script hook FUN_00543420(0x11,…) unapplied. (3) 0040edd0 extra-data serializer confirmed divergent: canon serializes 54 live-object type cases via fourcc-tagged writers; branch-p12-save codec covers 13 types as opaque payloads and is unwired. Modernization split (32) per function with categories named; gamebryo math/calendar/water/decal/biped/inventory logic all stayed in scope.

## Batch 2026-12-04 ~22:00 JST — G025/G034/G071/G074 re-records accepted
- G074 (63 canon rows): legacy all-missing splits three ways — 現代化層 36 (Gamebryo memory-manager stack, deleting dtors, NiFixedString accessor; ReadUInt32 modernization because its only canon callers read allocator size headers) / 未実装 25 kept in scope per the G075 ruling (NiFile/NiBinaryStream/NiMemStream semantics the NIF path traverses: ALL byte-swap paths lost — swap flag, ReverseBytesInBlocks, SetSwapMode, swapping read; clamped seek + doubling growth; NiSearchPath 5-mode enumeration; NiPath dot/dot-dot resolution) / 中身が違う 2 (normalize_path; BooleanKey group-reader embedding).
- G034 (69 rows): 未実装 42 / 現代化層 26 / 中身が違う 1. Legacy specifics re-verified: NiDynamicEffect load differs in EXACTLY 3 operations (extra u8 switch_state read in port; port reads count unconditionally vs canon version gate >= 0x0a00010e; canon prepends non-null nodes to list head vs port appends raw i32 refs incl. -1). ExitGame confirmed spec-only (scda_table FnSpec 437, no dispatch body in any crate).
- G025 (333 rows): legacy blanket 333×未実装 decomposed — 未実装 177 / 現代化層 156. In-scope absences confirmed: hkpWorldCinfo defaults (gravity -9.8 Y-up, ±500 bounds, solverTau 0.6, 4 iterations, tolerance 0.1 — port uses rapier defaults + Z-up -700); bhkWorld border/origin model (border 37454.277³, origin = min - 585.2230834960938); no ragdoll at all; hkpCharacterProxy/Context absent; BSHavok raycast layer exclusion has no rapier equivalent.
- G071 (34 rows): legacy claims ALL confirmed at element level — from_euler_xyz negates every angle (ASN neg_rot = -rot) vs all three canon MakeFromEulerAngles variants (7 divergent rows incl. bounding-sphere formula: canon sqrt(max |point-centre|²) vs port half-diagonal + >=10 clamp + 50.0 empty case); normal generation and the eigen solver (tridiagonalize + QL) wholly absent. 7 rows modernized (AGD buffer plumbing, CRT startup initializer, deleting dtor); deliberate non-reclassifications recorded (AGD equality and NiPixelData::AllocateBuffers stay in scope as data logic/layout). 14 unindexed .inl bodies recorded for reconciliation.

## Batch 2026-12-04 ~22:10 JST — G015/G018/G019/G020/G021/G022/G027/G030/G073 re-records accepted (9 chunks, all element-v1, VA sets verified == canon-index checklists)
- G018 (192 canon rows): 未実装 184 / 現代化層 8 / データ差異 3 / 移植側にのみ存在 7. The Actor/TESObjectREFR live runtime object exists in NO port crate or branch tree — wholesale absence, not per-function divergence. 8 modernization rows are boundary calls flagged in the summary (deleting dtors + this-adjustment thunks); thin getters/setters deliberately kept in scope.
- G019 (291 rows): 未実装 290 / 現代化層 1. The entire actor-process layer (HighProcess/LowProcess procedures, AI package procedures, detection evaluation, process save/load, DAT_00f6ee80 dispatcher) has no port implementation; port AI = PACK record parsing + observation-built package SELECTION only.
- G020 (405 rows): 未実装 402 / 中身が違う 3 (the three camera functions vs branch-playercam: missing distance state machine, VATS/target modes, blends, proportional zoom, shoulder fade, shake, audio listener, streaming triggers). MobileObject/Actor/PlayerCharacter bodies + AI process hierarchy + process-level save serialization absent wholesale.
- G021 (363 rows): 未実装 363 / データ差異 1 (Projectile runtime layout sizeof 0x140) / 移植側にのみ存在 6. The entire projectile/combat runtime block (Projectile/Missile/Grenade/Flame/Beam classes, ActorMover, combat-procedure state machines) absent; port has only the PROJ record parser + six closed-form helpers in fo3_combat/src/projectile.rs (byte-identical in port-main and all 17 branch trees). 1,198 unindexed inline/helper bodies recorded for reconciliation.
- G022 (382 rows): 未実装 365 / 現代化層 15 (13 RTTI name-registration chains + 2 ??_G dtors) / 中身が違う 2 — the chunk's only counterparts, both on branch-p12-save: GlobalType4Entry::encode (canon delegates the +0x34 write to FUN_007b7650 with time-wrap adjustment; port writes the f32 verbatim) and ::decode (canon resolves/type-filters form ids, prepends via AddHead reversing order, nulls empty faction list; port stores raw u24 ids in file order). The 007e block is AI/combat runtime (ActorMover, package-data classes, combat-target arrays) — absent.
- G015 (269 rows): 未実装 250 / 現代化層 9 / 中身が違う 10.
- G027 (382 rows): 未実装 310 / 現代化層 72.
- G030 (429 rows): 未実装 223 / 現代化層 206.
- G073 (89 rows): 未実装 54 / 現代化層 19 / 中身が違う 13 / 移植側にのみ存在 3 / PASS 0 — the 3 legacy PASS claims (NiPSysSpawnModifier::LoadBinary field order; two IsEqual vs PartialEq) did NOT survive element-level re-verification; no PASS was recorded for them at the element standard.
- Rollup after this batch: element-complete 386 files; element totals 未実装 7,079 / 現代化層 1,871 / 中身が違う 105 / データ差異 29 / 移植側にのみ存在 16 / NOT-YET-READ 29 / PASS 1 (the G001 data row only). FUNCTION-INVENTORY PASS remains 0. Legacy-recorded files remaining: 700 (181 chunks still owe element re-record, incl. 6 running: G007/G023/G024/G026/G029/G032).

## CORRECTION 2026-12-04 ~22:20 JST — G030 duplicate-assignment collision, resolved
- Two independent G030 audits ran concurrently (an early lane dispatched before compaction, whose chunk assignment was not visible to the coordinator afterwards, and the re-record wave lane). The early lane's ledger overwrote the re-record lane's during assembly; the re-record lane's rows are NOT recoverable (its summary is preserved at chunks/.g030-work/summary-G030-OTHER-LANE.txt).
- RULING: the on-disk ledger-G030.tsv (early lane: 未実装 175 / 現代化層 254) STANDS. Its hkSerialize boundary follows the standing G031/G111 precedent — stream save/load (00a099f0/00a09ae0/00a09c50), class-descriptor stream writers and data-interpretation lookups stay IN SCOPE as 未実装; finish-loaded init/dispatch, ctor/dtor lifecycle code, hkMemory allocator internals, hkArray mechanics, Visual Debugger tooling are 現代化層. The overwritten version (未実装 223 / 現代化層 206) had filed stream/visitor plumbing as 現代化層, against that precedent.
- Both audits agree on the headline: the 0x009e0120–0x00a1b9f0 window is embedded Havok 5.5.0 middleware; the port has NO Havok (fo3_physics is an unrelated rapier adapter; traits.rs defers HavokEmu); every game-visible physics behaviour in the window is 未実装; PASS 0 is structural. The difference is boundary placement only (48 rows net).
- The G030 line in the ~22:10 batch entry above (未実装 223 / 現代化層 206) is superseded by this correction. Coordinator error acknowledged: the duplicate dispatch was mine.

## Batch 2026-12-04 ~22:35 JST — G029/G032 re-records accepted; G032 dedupe; G073 PASS-failure reason on record
- G029 (443 rows): 未実装 278 / 現代化層 165 / PASS 0. Legacy wholesale verdict does not stand as-is: 165 rows are pure Havok substrate (hkBase containers, hkStream/hkSerialize/hkClass plumbing the port never traverses — grep `hkx` over all port .rs = 0 hits, per the coordinator data-path ruling; deleting dtors 57; allocator internals; hkDisplay debug geometry; hkMonitorStream; SpeedTreeRT loader). The genuine loss is total for the 278 in-scope rows: every collision shape/query, collision-agent families + dispatcher registration tables, simplex solver, motion integration, constraint data + Jacobian interpreter, entity actions, phantoms, mass properties, broadphase — all absent, substituted wholesale by rapier3d. 4 of the 278 are Bink decode steps substituted by the ffmpeg subprocess.
- G032 (438 rows): 未実装 256 / 現代化層 182 / PASS 0. Havok 5.5 block 0x00a6xxxx–0x00abxxxx + Ni runtime classes; no Havok code in the port at all. In-scope losses named: hkpMultiRayShape ctor ray-length/penetration math (00a72c90) and calcAabb (00a72e90); MOPP Assembler ctor 13-direction seed table (splitOffsets 0/0.2/0.25/0.3/0.32/0.34, 00a86830); broadphase AABB-union Result ctor (00a76580); BSMasterParticleSystem runtime ctor defaults (00ab7930 — port only parses the same-named NIF block).
- G032 COLLISION NOTE: a parallel writer (one of the pre-compaction early lanes) was appending to ledger-G032.tsv during the re-record. The re-record lane merged and verified those rows (spot-check 154/158 verbatim-condition overlap; disagreements resolved in the parallel writer's favour). After delivery, 4 further duplicate rows were appended (VAs 00a692a0/00a6a7b0/00a6ada0/00a6b500 — verdicts identical in each pair, no conflicts). Coordinator deduped first-occurrence-wins, restoring exactly the delivered 438 rows (256/182); pre-dedupe file preserved at audit/backups/ledger-G032-prededupe-backup.tsv.
- G073 PASS-failure reason (detail arriving with the lane's full handoff): all 3 legacy PASS claims fail on ONE systematic base-class divergence — port NiPSysModifier::read (fo3_nif/src/blocks/particles.rs) consumes a `target` i32 inline and its derived PartialEq compares target, but canon NiPSysModifier::LoadBinary (FUN_00c318b0) reads only name + order + active (target is resolved later in LinkObject) and canon IsEqual (FUN_00c31830) compares only name handle (+0x8), order (+0xc), active (+0x14) plus IsSameAs — never the target at +0x10. Hence SpawnModifier::LoadBinary (00ac4240), SpawnModifier IsEqual (00ac35e0) and BoundUpdateModifier IsEqual (00acdb70) are 関数あるが中身が違う; their own-field elements correspond exactly. The same inline-link pattern adds a second divergence to NiPSysSphericalCollider::read. This is a reusable step-2 fix pattern: base-class stream fields must not absorb link-resolution fields.

## Note 2026-12-04 ~22:45 JST — G072 lane ended without delivering; re-dispatched
- One of the pre-compaction early lanes was on G072 (57 NiParticle files, 450 functions). It completed having written NO ledger and NO summary — only checklists and per-file fragments in audit/work-G072/. Its final message merely acknowledged the coordinator's collision-check instruction. G072 therefore remains fully owed; a fresh lane has been dispatched with the fragments as an unverified starting map (verdicts to be re-derived from bodies) and the collision rule (write -alt, never overwrite).
- The G032 parallel writer is one of the two remaining early lanes (c0cde927 / c91cc3c2, still running, check-in replies pending).

## Batch 2026-12-04 ~22:50 JST — G044/G045/G046 re-records accepted (small chunks)
- G046 (11 canon functions): ALL 関数がない未実装; データ差異 2 (kRenderedMenuBurstSound = "UIPipBoyStatic" absent entirely; kMeshesFolder named constant absent — value survives only as inline test literals); 移植側にのみ存在 3. The previously filed SAVE-INTERFACE finding is now ELEMENT-CONFIRMED: canon FUN_007066d0 (0061a210) writes in order via buffer->FUN_006e1830 — 4-byte length = settings->FUN_00becf40(0x1771); 1-byte FUN_006847a0(); 1-byte FUN_00652de0(); 1-byte (DAT_01076bb8 ? state − 0x1c : 4); 4-byte floats FUN_0065d800()/FUN_0065d830(); then size=4 prefix + that many bytes of a memset(text,0,100) buffer filled by data.FUN_0061ee20(text). The port's only save writer (fo3_save/src/file.rs:115 SaveFile::write, re-read element-by-element) contains NONE of these elements. Also: 00b0e260 render-state dispatch (21 cases + SetRenderState savedValue fallback) 未実装, wgpu substitution noted. Two decomp comment/body disagreements noted (00637810; 007f3740 canon-index name D3DPERF_SetOptions vs the actual XInputGetState thunk body) — traces follow the bodies.
- G044 (6 canon rows): 未実装 3 (007d2ae0 RunCombatProcedure — no AI procedure runtime, only a fo3_script GetCurrentAIProcedure field stub; 0092f990 LiquidActionCandidate Havok liquid-action physics math, in scope, rapier substitution noted, zero liquid/buoyancy hits in 14 crates + branches; 008d78f0 NiAVObject collision traversal) / 現代化層 3 (004d8d00 Havok free-list node release; 0041f520 scalar-deleting dtor; 0092f810 16-byte aligned allocation utility) / 移植側にのみ存在 2. BOUNDARY FLAG (coordinator: stands as filed, contents preserved): 0092f810's role is the allocation mechanism itself (現代化層), but its state defaults (5000.0f/15.0f/64.0f/15.0f) and field remap are transcribed verbatim in the record in case they are later judged game-visible data. 61 @fnv-annotated bodies in the variant-unit files recorded for reconciliation.
- G045 (1 canon row): 008fec70 DetailedActorPathHandler state-name getter (kind at this+0xD3, 8-case switch over DAT string pointers, no default) — 関数がない未実装; fo3_navigation is navmesh A* only. In scope (game-visible AI pathing), not substrate.

## Batch 2026-12-04 ~23:00 JST — G035/G036 re-records accepted (f3twins modernization compression, extreme case)
- G035 (243 canon functions): legacy's 243×未実装 ALL reclassified 現代化層 — the four f3twins files are pure compiler substrate (f000_1: 197 MSVC dynamic initializers whose whole body is one void* global copy; f001_1/f002_1: 40 float-global initializers of the shapes DAT_00db3698 / sqrt(DAT_00db36a0) and DAT_00db3698 * (DAT_00db36a8 / (s * DAT_00db36a0)); f003_1: 6 scalar deleting destructors). No runtime computation, gameplay formula or data interpretation in any body. The 3 data rows (shared doubles DAT_00db3698/36a0/36a8; allocator object DAT_01090a78) remain NOT-YET-READ — values live in binary .rdata/.data; already on the binary-extraction debt list.
- G036 (405 canon functions + 1 data row): f005_0's 219 bodies are literally empty (`__declspec(noinline) void FUN_xxxxxxxx() {}`, canon size 1 = single RET) — filed 関数がない未実装 as a behaviourally neutral absence (conservative: kept in scope rather than carved out; noted per row). f006_0's 186 bodies all conform to one shape (ctor call on a DAT string global + atexit-shaped registrar FUN_00c00d1f) — compiler-generated static initializers, reclassified 現代化層; legacy's blanket missing does not stand for f006. The f006 globals' string contents stay NOT-YET-READ in the carried data row (binary .rdata; on the extraction debt list).
- Pattern note: legacy 未実装 totals overstate step-2 work most extremely in the f3twins/generated files — G035+G036 alone move 429 rows out of the missing count without any behaviour being found.

## Batch 2026-12-04 ~23:10 JST — G037 re-record accepted (f3twins: 424 more rows out of "missing")
- G037 (424 canon functions): legacy's 424×未実装 ALL reclassified 現代化層, pattern-verified with zero exceptions across all three files. f007_0 (156): 5-byte jmp rel32 tail-jump thunks — all behaviour resides in the target, audited under the target's own VA. f008_0 (149): MSVC dynamic initializers (ctor one static global + register dtor via FUN_00c00d1f, atexit signature). f009_0 (119): atexit teardown partners (null-check global, refcount decrement via IMP_00d9b064, virtual dtor dispatch at zero). Boundary check per the data-path ruling: the port never traverses a CRT init/atexit or thunk layer for shipped data; constructed objects' ctor/dtor bodies are audited under their own VAs elsewhere. Noted: decomp renders f007's tail-jmp as call+return (behaviourally identical, noted per row); 119 unindexed __forceinline helpers in f009 are inlined into their indexed partners and transcribed inside those partners' traces.

## Batch 2026-12-04 ~23:20 JST — G024 re-record accepted (character controller; ties to owner playtest divergence ④ slope speed loss); G015 addendum
- G024 (228 canon rows): 未実装 136 / 現代化層 88 / 中身が違う 3 / NOT-YET-READ 1 / PASS 0; plus データ差異 3 rows (material name table DAT_00f79fb0, material colour table DAT_00f7a030, ring tables flt_00f79ae8/flt_00f79b08 — all absent from the port) and 移植側にのみ存在 5.
- PICTURE-CHANGING: the canon character controller is a complete Havok bhkCharacterController/hkpCharacterProxy implementation and NONE of its slope/step/contact math exists in the port. Canon decides support per contact in FUN_008ed6f0 (slope band DAT_00e337c8 ≤ normal.z < threshold → FUN_008eadd0: step > height/3.0 rejection, capsule-vs-triangle distance FUN_0096e450 at 0.5f, ray test with equals4(dir, 0.01f), flag-0x40 veto via FUN_008f76e0, support revoked below DAT_00dba5c8, up to 4 auxiliary constraints), plus FUN_008efe30's own gate (surfaceNormal(2) ≥ slopeLimit && dot ≤ 0.05000000074505806). The port substitutes rapier KCC with fixed 45°/46° slope angles, autostep 20.0, snap 5.0 — a different slope model entirely; this is the prime suspect class for the owner's playtest divergence ④ (speed loss climbing slopes). Shape construction FUN_008ee9e0 (extents-driven, unit factor 0.1428767293691635, possible 3-capsule compound) is also absent; the port capsule is one fixed 44.0/20.0 capsule. The 3 divergent rows are the only role-occupying port code, all rapier substitutions with different mathematics (FUN_008efe30, FUN_008ef910, FUN_008f1290 — canon slope angle is DAT_00f79adc × 0.01745329238474369 with mass factorAC×factorA8, not fixed 45°).
- NOT-YET-READ (1): FUN_008ec690 — its decomp unit contains only class declarations and an empty Derived ctor; the body is absent from the unit text and needs the Ghidra export for VA 008ec690. Added to the H-side acquisition list.
- 現代化層 88 confined to named categories (hkMemory allocator internals, dtor/ctor substrate, hkArray/NiTArray container ops, intrusive refcount pointers, hkDebugDisplay strings, Havok serialization plumbing the port never traverses). NiStream load/save semantics feeding shipped data kept in scope per the G075 ruling.
- G015 addendum (full handoff arrived after acceptance): VA 0065aef0 flips legacy 未実装 → 中身が違う — the port's LockpickSession::stop_angle_deg doc-claims this VA, but the canon body is the per-frame pin-movement function (stick/mouse delta integration into a tile trait, %100 tick sounds, FUN_0065a680 call); field8c max-angle is only a side computation with two tile-space formulas the port's normalized linear model matches neither. Port LockpickSession::update has been rewritten since the legacy pass (now (dt_secs, torque), 5 states) — divergence stands, re-derived. New numeric catch: canon word-count divisor-zero ratio is (float)DAT_00db7de8 vs the port's 0.5 (DAT_00db7de8 is already on the binary .rdata extraction debt list).

## Batch 2026-12-04 ~23:30 JST — G043 re-record accepted
- G043 (45 canon rows): 未実装 32 / 現代化層 13 / 移植側にのみ存在 6 (AiManager family in fo3_viewer). Legacy's all-45-missing revised: the 13 modernization rows are MSVC scalar deleting dtors + offset-return dtor family, Havok hkArray resize/element-move and hkMath finite-check utilities, an AI thread event-object ctor (threading runtime), a BaseProcess member-teardown dtor fragment, a middleware global accessor.
- DECOMP-VS-BINARY DISAGREEMENT at 0076e070 (StopActorMoving): the decomp stand-in body (middlehighprocess.cpp:8655) does not match the 27-byte binary body documented in the same file (arg-null check → Actor::StopMoving() at 0x008b3ab0). Binary recorded as winning in the row; verdict unaffected. Filed as another instance of the standing rule (bodies/binary over decomp text).
- Boundary applied per function: the bhkRagdollController deleting-destructor WRAPPER is 現代化層, but all ragdoll behaviour (setup 008e7d40, blend 008e6d70, update 008e7b20, reset 008e6bf0, ctor with tuning constants 10000.0f/20.0f/1.04719758f at 008e83f0) and the hkQsTransform conversion (008db970) stay 未実装 — the port has no ragdoll runtime at all (rapier3d substitution; RGDL only parsed in fo3_esm) and no AI process hierarchy.

## Batch 2026-12-04 ~23:35 JST — G041 re-record accepted
- G041 (448 canon rows, 54 files): 未実装 352 / 現代化層 96 / PASS 0. No function in the chunk has any port counterpart (1,257 distinct FUN_/DAT_/IMP_ tokens grepped over port-main's 14 crates + all 18 branch trees = 0 hits, except comment-only mentions of FUN_0078c030 in branch-p12-save comments — not a counterpart). Legacy had filed all 448 as missing; 96 verdicts change at element level: 92 scalar deleting destructors (7 mangled ??_G + 85 FUN_-style, identical shape: [vtable restore] + real-dtor call + IF(f & 1) conditional allocator free + RET this) and 4 MSVC this-adjustor thunks → 現代化層.
- Boundary calls kept in scope (documented in the summary): the 9 ??0 constructors (incl. Viewer_009f6920 — name suggests debug tooling but the body installs live vtable layout, so it stays 未実装), f049 registry-registration functions, f050 refcount cleanups, f055 sentinel-checked frees. 24 unindexed decomp bodies listed for reconciliation.

## Batch 2026-12-04 ~23:45 JST — G072 completed by the replacement lane (the +61 divergent jump identified)
- G072 (450 canon rows, 57 NiParticle files): 未実装 371 / 中身が違う 61 / 現代化層 18 / PASS 0. The replacement lane re-derived every trace from the bodies (did NOT copy the dead lane's fragments) — and DOWNGRADED ALL 20 of the fragment's PASS claims to 関数あるが中身が違う: canon streams contain base-class calls, NiStream version IF branches and link/ResetStreamState elements with no port counterpart; field-order match alone is not operation-for-operation correspondence. This chunk is the source of the element 中身が違う jump 108 → 169 noted in the previous batch.
- Findings: (1) the entire particle field-modifier layer (NiPSysFieldModifier, AirField, DragField, GravityField, RadialField + all field controllers) has zero port counterparts (0 grep hits, 14 crates + branches). (2) All Gamebryo streaming/cloning/viewer machinery (LinkObject, ProcessClone, CopyMemberData, CreateClone, RegisterStreamables, GetViewerStrings, SaveBinary, NiPSysUpdateTask/ResetOnLoop) absent; fo3_nif parses particle blocks as data only. (3) The systematic inline-link-field pattern confirmed again (NiPSysModifier::read consumes target i32 inline; canon resolves it in LinkObject). (4) The port's ParticleSim is a from-observation reimplementation (Bomb as continuous force, batched position integration, proximity-band collider test), so every canon Update/Compute function mapping to a sim arm is divergent, never PASS. (5) 現代化層 18 = per-function scalar-deleting-destructor shells only (G071 precedent).
- Reconciliation: 82 decomp bodies in these 57 files not bound to a distinct G072 canon-index row are listed in the summary. VA 00634f80 FUN_00d070a0 has an empty {} canon body — recorded SIG-only, filed 未実装.

## Ruling 2026-12-04 ~23:55 JST — G032 collision closed by mutual confirmation; one row flipped (00a9dcf0)
- The G032 parallel writer (pre-compaction early lane) has completed and confirmed: the standing ledger-G032.tsv is the merged deliverable of both lanes (its 162 hand-read rows were verified and retained by the re-record lane; no -alt files needed). The coordinator dedupe (438 rows) matches the lane's own final verification (438 unique VAs == checklist). Collision CLOSED.
- FLAGGED ROW RESOLVED: 00a9dcf0 (decal-object ctor, f3blk_00a80000_o2.cpp) was filed 現代化層 in the standing ledger; the early lane's rubric had it in scope. COORDINATOR RULING: flipped to 関数がない未実装. Basis: the body installs game-visible default values — m_kPoint2 = NiPoint2(50.0f, 50.0f), m_bDecalTextureCreated = true, m_uiShapeType = 0, kRotationBasis = IDENTITY, m_apDecalObjects[0..3] = 0 — and per the standing precedents (G073 NiTimeController ctor kept in scope for game-visible defaults; G028 hkpSimulation ctor FUN_0097f1c0 in scope for installing numeric parameter 0.0001f; G041 ??0 ctors installing live layout kept in scope), a constructor whose body sets game-visible defaults is NOT pure substrate, even inside middleware. The port has no decal runtime at all (BSTempEffectGeometryDecal runtime already filed absent). G032 totals now: 未実装 257 / 現代化層 181. General rule restated for future lanes: default-INSTALLING ctors are in scope; default-FREE lifecycle shells (dtors, deleting dtors, empty ctors) are 現代化層.

## Batch 2026-12-04 ~24:00 JST — G033 re-record accepted
- G033 (450 canon rows, 31 files): 現代化層 361 / 未実装 88 / 中身が違う 1 / 移植側にのみ存在 2 / PASS 0. COVERAGE NOTE: the legacy ledger covered only 8 of the 450 checklist functions — the other 442 had no standing verdict at all; this re-record is their first record. Those 8 legacy rows are reclassified 未実装 → 現代化層 (BSShaderManager pass selectors, pass-generation driver, D3DX compile/cache loader — the D3D9 layer, per the G008 element-v1 precedent).
- The 1 divergent row: 00ac91f0 NiPSysPlanarCollider::Collide — the port DOES implement a planar collider (fo3_render/src/particles.rs) but with a different algorithm (post-integration |local.z|<1.0 proximity + bounce reflection vs canon's half-space plane-distance sweep with tolerance DAT_00e8da20, swept fraction, and *collisionTime/m_fSpawnRate writeback). Same collider-pattern divergence as G073/G072 (proximity test vs swept test).
- f3iso_004a3cc0 is BGSConstructibleObject::Load (TESFile chunk loop) — in-scope ESM parsing; fo3_esm has NO COBJ module at all → 未実装. The 0xB9xxxx block is statically linked zlib (31 functions) → 未実装 with the flate2 substitution recorded (the port traverses the zlib format for BSA/ESM via flate2, so per the data-path ruling it is NOT 現代化層) — a correct application of the ruling by the lane. BSAudio functions in the BC files wholly absent (port audio is fo3_viewer rodio playback only). 23 unindexed unit-local stand-in bodies recorded for reconciliation.

## Batch 2026-12-04 ~24:10 JST — G042 re-record accepted; RTTI-registration reclassification CONFIRMED by coordinator
- G042 (379 canon rows, 41 files): 現代化層 261 / 未実装 117 / 中身が違う 1 / PASS 0. Legacy's 377 "missing" decompose: 261 are modernization layer at element level (MSVC CRT/EH/RTTI, compiler-generated MI ctors/adjustor thunks/forwarders/static init & teardown, scalar deleting dtors, D3D9 shader-constant layer, refcount/container/string plumbing); the 117 remaining missing are the in-scope substance (incl. all 10 Havok collision dispatch/filter rows, kept 未実装 with rapier substitution noted; weather selectors; scroll adjusters; TESForm create/copy/stream-save; stream-save writers).
- RGDL LOAD RE-VERIFIED DIVERGENT at element level: FUN_00549bb0 vs fo3_esm/src/records/lvlc.rs:149 RagdollRecord::from_record (branch-flicker2/p12-anim copies diff-verified identical). Canon DATA = Saved{u16 foot, leg, head, grab + 5 bools e0..e4} resizing four bone arrays (a80/ac0/ae4/a108) and setting b40/b90/bd0/bf4/b118; the port parses {u32 field_a, field_b, field_c, tail[2]}. Also missing in the port: the != 0x63 record-type check, the base TESForm load call FUN_00454410, OBND and MODL/MODT arms, and all endian-swap paths; RAFB reads into the DATA-sized array in canon vs unbounded Vec push in the port; the port adds an NVER arm canon lacks.
- TESForm InitItem family RE-VERIFIED ENTIRELY UNIMPLEMENTED (FUN_004a8730, FUN_004b8c90, BGSHeadPart FUN_00544ae0, TESNote FUN_00545c00): fo3_esm stops at record parsing into HashMaps; no post-load FormID→pointer resolution pass exists (the only resolve_* is the query-time ACRE helper).
- COORDINATOR RULING on the flagged reclassification: FUN_00aba820 (NiPSys RTTI registration; legacy 中身が違う) re-recorded as 現代化層 STANDS. Basis: the coordinator traversal test — the port never traverses a name→creator registry (fo3_nif dispatches by hard-coded match), and the identical Gamebryo RTTI name-registration chains were classified 現代化層 in G022 (13 rows, accepted). Its unregister/guard twins follow. If a future port design introduces a real registry, the row reopens.

## Batch 2026-12-04 ~24:20 JST — G026 re-record accepted
- G026 (386 canon rows, Havok 5.5 block 0x0092xxxx–0x0093xxxx): 現代化層 220 / 未実装 166 / 移植側にのみ存在 6 / PASS 0. Not one canon function has a port counterpart: greps across all 14 crates + all branch staging found zero Havok runtime code (only fo3_nif bhk block field definitions); physics is the Rapier adapter in fo3_physics (~1,246 lines). The 6 port-only Rapier functions (step, add_nif_collision, step_move, collision_shape_to_rapier, rigid_body_data_to_rapier, cast_ray) are recorded as substitutions, never equivalences, and introduce non-canon behaviour (0.001 dimension clamping; mass ≤ 0.0001 treated as fixed). Classification per function: hkSerialize/hkClass generic mechanics (container ops, allocator internals, byte plumbing, verbatim copies, code-generation string assembly) → 現代化層; hkCompat conversions, version-update patches, enum/class-name interpretation, and all game-visible physics bodies → 未実装. FUN_009339a0 (indexed but no // @f3 marker; body inside the FUN_00933a20 namespace block at o2.cpp line 7128) recorded with a NOTE for reconciliation.

## Batch 2026-12-04 ~24:25 JST — G050 re-record accepted (single-row chunk)
- G050 (1 canon row, src/fallout/misc/saveload/bgssaveloadfile.cpp): 007ab550 FUN_008464f0 — 関数がない未実装. The canon body is a two-call forwarder through the member pointer at this+0x04 (r = self->unk04->FUN_00799390(pThis, aStringArg.str, aStringArg.unk04); then FUN_007993c0(r)). Port search re-run fresh: identifier greps 0 hits across all 14 crates + all branch trees; fo3_save inventories (port-main + branch-p12-save) contain no matching (str, i32)→i32-then-setter sequence. Callee semantics unrecoverable from canon text (placeholder names collide with unrelated staging functions at 0x00799390/0x007993c0) — noted in the row.

## Batch 2026-12-04 ~24:30 JST — G052 re-record accepted (2-row chunk; distant-tree system)
- G052 (2 canon rows): both 関数がない未実装. 00b38030 FUN_00bb6030: IF(!DAT_012007b8) ; ASN DAT_012007b8 = 40 + ((renderer_level < 2) ? 0 : 74) ; RET — the cached value (40/114) sets game-visible per-block distant-tree instance capacity, so NOT 現代化層 (correct boundary application). 00b38060: single element RET this->unk80. The port has no BSDistantTreeShader and no distant-tree instancing at all (only INI key-name strings in fo3_ui ini_registry.rs; fo3_render/src/lod.rs covers .dlodsettings parsing/fade only) — the distant-tree absence is now element-confirmed. Notes: chunks.tsv's per-file count column says 2 per file but canon-index carries exactly 1 row per file (display artifact, canon-index governs); canon-index VA (00b38030/00b38060) differs from the bodies' @fnv annotations (0x00bb6030/0x00bb6050) — ledger keys on canon-index VA with the @fnv address in the difference field; one unindexed empty stub (Callee::FUN_0045cec0) recorded for reconciliation.

## Batch 2026-12-04 ~24:35 JST — G054 re-record accepted (4-row chunk)
- G054 (4 canon rows): all 4 are 8-byte MSVC this-adjustor (vtable) thunks — a single sub ecx, <offset> (0x4/0x14/0x1c/0x8) plus tail-jump to the real overrider — reclassified from legacy 未実装 to 現代化層 (compiler-generated pointer-layout artifact, no game-visible computation; established adjustor-thunk precedent). The jump targets and the underlying Havok listener classes (hkpIslandActivationListener, TESTrapListener) belong to the main units' chunks and remain unported (rapier substitution noted per row). Caveat recorded: the decomp files contain no compilable thunk bodies — each thunk exists only as a comment describing the 8-byte binary stub plus skeleton structs; traces transcribed from those stub descriptions, consistent with the canon-index size field (8 bytes).

## Batch 2026-12-04 ~24:40 JST — G048/G053 re-records accepted
- G048 (2 canon rows): 00908840 bhkTelekinesisListenerDerived adjustor thunk (8-byte sub ecx, 8 ; jmp 0x008078e0) reclassified legacy 未実装 → 現代化層 (adjustor-thunk precedent). 00b44410 Emitter::FUN_00bc2360 stays 未実装 — full element transcription: deficit = (float)(count * stride - available) / stride; removed = ceil(deficit); batch = stride > 4 ? 4 : stride; centered-zero vs randomRange(range) with rand() / 32767.0; no port counterpart (fo3_render/src/particles.rs is a different canon system). データ差異 2 (Emitter layout — positions @0x60, elapsed @0x70, count @0x128, stride @0x140, state fields @0x174–0x177; bhk listener layout — secondary base at +8, vftable 0x01079718; neither exists in the port).
- G053 (4 canon rows): ALL legacy verdicts confirmed, none changed — 未実装 4/4 (BSFaceGen modifier morph-data accessor FUN_00a67410 with m_bModifierActive gate / HasMorphs vtable+0x8c / default fallback size=12; shape-key pooled-list drain under RecursiveSpinLock FUN_00a68e30; stream-set accessor FUN_00a72720 with strict > buffer-index check; clone FUN_006b9260) + データ差異 2 (FaceGen runtime layouts) + 移植側にのみ存在 1 (fo3_render/src/facegen.rs EGM/EGT/DDS group). The port has NO Gamebryo BSFaceGen runtime layer — its "FaceGen" is data-side only (EGM/EGT parsing + coefficients; same on branch-p12-facegen). Boundary call recorded: FUN_00a68e30 considered for 現代化層 (allocator internals) and REJECTED — it mutates the game object's own shape-key list state, so it stays in scope.

## Batch 2026-12-04 ~24:50 JST — G047/G049 re-records accepted (weekday finding refined)
- G049 (6 canon rows): 未実装 5 / 現代化層 1 (00ae8890 BSBatchRenderer 4-entry pass-list reset — pure renderer bookkeeping, no shipped data interpreted) / 移植側にのみ存在 2. WEEKDAY FINDING REFINED at element level: the canon body bound to Calendar::GetGameDayOfWeek (0044d5c0) computes NO weekday at all — its stream is vtable reset to &DAT_00dbb62c, g_memoryManager.Deallocate(*(this+8)), clear byte +5, null +8, return constant DAYS_OF_THE_WEEK_DAY_SUNDAY — a teardown-shaped, in-substance mis-bound destructor body. There is NO canon weekday formula at this VA; the real canon weekday computation lives at some other VA (reconciliation item). The port computes weekdays in two non-counterpart places, both filed as port-only candidates: (1) port-main fo3_viewer/src/ai.rs schedule_instant_from_vm — the approximation ((2 + elapsed) % 7), elapsed = max(GameDaysPassed−1, 0), anchored 2277-08-17, feeding PACK schedules and FN_GET_DAY_OF_WEEK; (2) branch-p12-hud only (NEW vs legacy): fo3_viewer/src/wait_menu.rs CalendarAnchor::date_for + weekday_name — a genuine Sakamoto Gregorian computation for the wait-menu clock. No Calendar class exists anywhere in the port. The other wgpu substitutions (006e4240 renderer-init dialog → expect() panics; 006a2e70 SceneGraph ctor → fo3_render/src/scene) stay 未実装 with substitution noted.
- G047 (5 canon rows): 未実装 4 (004a5280 BGSExplosion delegation through the +0x90 sub-object; 00635990 chargen Tile callback → SetClassSkillAtIndex; 0063acf0 container-menu per-item Tile update, traits 0xfa3/0xfc4/0xfb0; 00655570 LevelUp tile-traversal clamp over DAT_00f6ad50) / 現代化層 1 (0048bad0 — entire body is three DAT_011f6238.Deallocate(...) calls: a default-free lifecycle/allocator shell under coordinator ruling (b); verdict change from legacy) / データ差異 1 (BGSExplosion runtime layout — 37 i32 fields + S_0050a0f0* at +0x90 — vs the port's 13-slot EXPL DATA record struct only) / 移植側にのみ存在 5. Picture: the port has NO menu Tile/trait system at all — three of the five canon functions are Tile-traversal callbacks; the port's chargen/container code is reimplemented from observation. Legacy trace corrections on re-read: 0063acf0 uses the wrapper FUN_00403230(buf, 0x80, "%s (%d)", ...), not snprintf; 00655570 reads/writes via FUN_00becf40/FUN_00bee190 with runtime trait-ID lookup and has NO break after a match; the comment block above 0048bad0 describes a different function and contradicts its body (body recorded). Unindexed bodies for reconciliation: 00753770 HasAllSlotsSet, 00785ed0 LevelGamepadView gamepad dispatch, 00786570.

## Batch 2026-12-04 ~25:00 JST — G055 re-record accepted
- G055 (4 canon rows): 現代化層 3 (00405e70/004af1c0 alchemyitem, 004a39e0 ingredientitem — all 8-byte MSVC multiple-inheritance this-adjustor thunks, sub ecx,0x30 / sub ecx,0x4c + tail-jmp; layouts transcribed; adjustor-thunk precedent) / 未実装 1: 006f7fa0 EffectItem::IsHostile — canon trace (effectitem.cpp:205-212): iValue = byte at this+0xE5 → CALL vtable slot 0x1E4 (iValue) → CALL FUN_0045e360() → unk0e5 = 0 → RET bResult. The port's EffectItem is only the EFIT data struct (parse_efit); the only is_hostile anywhere is MagicEffectData::is_hostile (mgef.rs:124, flags & 0x1) — a different class and computation, filed as a port-only candidate alongside parse_efit. NOTE for step 2: this canon IsHostile is unrelated to the MGEF Hostile bit (flags & 1, attacker attribution per the MGEF arbitration) — different class, different body. Flagged: decomp-vs-symbol discrepancy on 00405e70 (thunk line reads jmp FUN_004029b0; canon-index symbol and @fnv name FUN_00403a50 — transcribed as written, mismatch flagged); ~45 unindexed bodies listed for reconciliation.

## Batch 2026-12-04 ~25:05 JST — G056 re-record accepted; navmesh_util.cpp reconciliation debt quantified
- G056 (3 canon rows): 未実装 2 (005fd4e0 navmesh_util ctor forwarding caller-supplied game parameters into base init — in scope per ruling (b), not a default-free shell; 00adfc20 ArrayHolder singleton getter — inlined ctor installs game-visible defaults m_04 = 0x25, m_08 = FUN_00aa1070(m_04 * 4) = 148 bytes, m_10 = true — in scope per ruling (b)) / 現代化層 1 (006018e0 Derived::FUN_006e3f20 adjustor thunk sub ecx, 0x10 ; jmp FUN_006e3880 — supersedes the legacy missing verdict) / データ差異 1 (absent ArrayHolder layout). Fresh greps: ArrayHolder/ObstacleManager/PathingRequest/NavMeshObstacle = 0 hits in 14 crates + all branch trees. Picture unchanged: no runtime pathfinding object layer (only NAVM record parsing + triangle A*).
- RECONCILIATION DEBT (large, in-scope): navmesh_util.cpp contains 100 @fnv/@f3-annotated bodies; only 005fd4e0 is bound to this file, 3 are bound to other files, and 96 have NO canon-index row anywhere — all 96 listed in summary-G056.txt with VA + signature (mostly NavMesh:: methods: GetPlaneNormal, FindHeightOnTriangle, AddDoorObstacle, GetClosedDoorInfo, …). These are game-visible pathfinding substance, not substrate — the reconciliation pass must index and audit them.

## Batch 2026-12-04 ~25:10 JST — G023 re-record accepted (global RNG is NOT standard MT19937 — element-exact)
- G023 (418 canon rows): 現代化層 290 / 未実装 123 / 中身が違う 3 / NOT-YET-READ 2 / PASS 0.
- RNG FINDING (element-exact, supersedes the coarser legacy statement): the canon global gameplay RNG is NOT textbook MT19937. Seed FUN_0086c460 fills the 624-word state by plain LCG recurrence state[i] = state[i-1] * 69069u (the 1812433253 constant appears NOWHERE); draw FUN_0086c4b0 performs the twist (N=624, M=397) with NO tempering, returns the raw state word, bounds by & maximum for maximum == 0xffffffff/0x7fff else % maximum, and lazily reseeds from GetTickCount (ctor arms index=625). The port has no MT19937 in any of the 14 crates or branch staging — it uses xorshift64* (fo3_combat/fo3_ui rng.rs; fo3_ui's UiRng::below comment claims equivalence while running a different algorithm, as filed earlier). All three canon RNG functions are 関数あるが中身が違う: every random outcome in the port diverges until this exact generator (LCG seed + untempered twist + dual bound rule + tick reseed) is implemented. Step 2 must NOT substitute a stock MT19937 — it would still differ in seeding and output.
- Also in this chunk: the engine frame timer/timescale cluster (FUN_0086c170/c220/c280, delta clamped [10, 166] ms) is entirely missing. The Havok/bhk layer is mostly unimplemented as discrete functions (106/205 rows of f3blk_008c0000_o2): step driver FUN_008d95f0, timestep controller FUN_008d3c10 (166.66667f clamp, modes 10/0/2/default), activation queues (caps 3000/200/100), bhkWorld construction, the FUN_008d5790 gated-dispatch family, scene↔physics syncs, foot-IK (FUN_008dd450/008df210), look-at (FUN_008dfb90), and the ×6.999040126800537 / ×0.1428767293691635 unit-conversion pair — rapier/glam wholesale substitution; hk reflection/stream plumbing 現代化層 per the traversal ruling, physics-visible math in scope.
- NOT-YET-READ 2: FUN_0086ce10/0086ce30 (empty decomp namespaces, no Ghidra export yet — added to the H-side acquisition list). VA 008d4e10 has two decomp renditions (ledger records the first, real deleting-destructor body; duplicate flagged). Ten canon bodies are truncated in the decomp; affected rows transcribe the visible portion verbatim and say so.

## NAMING SWEEP 2026-12-04 ~25:20 JST — leaked decompiler identifiers in port source (owner naming rule, 20:13 JST)
- Sweep of ALL staged port trees (port-main + 18 branch-* trees; .rs files) for FUN_[0-9a-f]{6,8} / DAT_[0-9a-f]{6,8} / Cls_[0-9a-f]: **3,269 identifier occurrences on 2,607 lines** (FUN_ 3,079 / DAT_ 190 / Cls_ 0). Full record with file + line per occurrence: audit/naming-sweep.tsv (raw grep preserved at audit/naming-sweep-raw.txt).
- CONTEXT: **all 3,269 occurrences are inside comments** (line comments, trailing comments, and /// doc comments citing canon VAs as provenance). ZERO occurrences are code identifiers — no port function, variable, or type is NAMED with a decompiler identifier. The step-2 fix is therefore comment scrubbing/rewording (replace VA citations with descriptive references), not renaming of code symbols — but under the owner's rule the identifiers must not appear in port-side code at all, comments included, so every occurrence is a filed step-2 fix item (naming).
- port-main (canonical tree): 174 occurrences, 84 distinct identifiers, 22 distinct files — all in comments. Per-tree line counts: branch-p12-save 204, branch-p12-hud 171, branch-p12-av 165, branch-p12-seams 164, branch-p12-vatscam 156, branch-p12-arb 147, branch-p12-data 146, branch-p12-surface 142, branch-p12-runtime 141, branch-p12-anim 140, branch-p12-facegen 139, port-main 138, branch-p12-parsers 138, branch-p12-gatewire 138, branch-p12-dx12 138, branch-flicker2 138, branch-G043 106, branch-threading 48, branch-playercam 48. The branch trees largely duplicate the same base files, so most occurrences are cross-tree copies of the same comments; the fix lands once per source file at integration and propagates.
- RULE FOR STEP 2 (owner, binding): port-side functions and variables get proper descriptive names fitting their content; decompiler identifiers (FUN_/DAT_/Cls_ shapes) never appear in port-side code in any form; canon identifiers live only inside the audit ledger.

## Batch 2026-12-04 ~25:30 JST — G051 re-record accepted
- G051 (158 canon rows): 未実装 76 / 現代化層 82 / PASS 0. Legacy had all 158 as missing; 82 reclassify at element level: 53 MSVC this-adjustor/deleting-destructor thunks (offsets nibble-decoded from the mangled W-codes, cross-checked against the 8/11-byte sizes), 15 default-free lifecycle shells (twelve 98-byte dtors whose bodies are only a release call + counter decrement, TESIcon and bhkLiquidAction ctor shells, one vftable-swap dtor, one scalar deleting dtor — per ruling (b)), and 14 D3D9 rendering-layer functions (beam-pass setup/callbacks, shader-cache lookups, NiRenderer precache, D3D geometry-upload manager).
- The 76 genuine absences include: TESImageSpaceModifier::InitItem; the ScriptLoader TESFile script chunk loop (EDID/OBND/SCHR/SLSD/SCVR/SCDA/SCRO/SCRV/RNAM); TESProduceForm::ResolveIngredient; the NiPoint3→packed-cell-coordinate function; ValidateScriptNameTables; rotation-matrix→Euler extraction; BGSTextureSet fades; the whole NiStream load/save/link/endian class family (in scope per the G075 ruling); Havok bhk serialize/load/dispatch classes (rapier substitution named). Spot greps by the lane (7fff7fff, resolve_ingredient, init_item, 0x1238) all no-hit across the 14 crates.

## Batch 2026-12-04 ~25:45 JST — G057/G059/G064 re-records accepted
- G057 (src/fallout_shared/sky/sky.cpp; checklist = 1 canon row): 00a49650 未実装 1 + 移植側にのみ存在 4 (WthrRecord::color / cloud_color, mix_weather_colors, SkyState::compute). The decomp-vs-body disagreement is decisive and recorded: sky.cpp's comment and its in-file caller treat the function as a TESWeather colour getter, but the @f3-verified body is a Havok-style entry-storage INSERT (storage->FUN_00a2a180() index; entry.value = *(const int*)valueAddress; entry.metadata = metadata; RET index) — per charter the body wins, so the port's colour getters are NOT counterparts. sky.cpp also holds 60 @fnv bodies nowhere in canon-index (enumerated in summary-G057.txt; tail ones not individually read this pass) — reconciliation debt.
- G059 (bstempeffectgeometrydecal_o2_variant.cpp; 5 rows): 未実装 2 / データ差異 1 / 移植側にのみ存在 2. The NiSkinInstance runtime dtor (0084c290) stays 未実装 — the lane explicitly rejected 現代化層 because the body frees an allocation AND performs a game-visible renderer purge (DAT_011f4748->PurgeSkinInstance via vtable +0x100); accepted as filed (conservative, in scope). The 25-byte ctor (0084d570) installs a field default (0 at +0xC) → in scope per ruling (b). Data row: object layout + globals DAT_011f4748/DAT_0109e47c unrepresented. Port candidates rejected as counterparts: fo3_nif::NiSkinInstance::read (record parser) and the fo3_render DecalDef candidate collection.
- G064 (4 rows): all 4 現代化層 (D3D9 layer) — a verdict CHANGE from legacy (all 4 were 未実装). Element level: CreateVertexShaderChecked / CreatePixelShader wrapper / ShaderLoader::AssembleShaderFile / from-memory assembler are pure D3DX/device plumbing; none computes a shader constant, grading or image-space parameter, so the boundary rule's in-scope cases do not occur. Consistent with the G033 precedent (D3DX compile-cache loader → 現代化層); wgpu substitution recorded in each port_trace. Unindexed inline NiMemcpy / Move266 wrappers noted for reconciliation.

## Batch 2026-12-04 ~25:50 JST — G058 re-record accepted
- G058 (22 canon rows + 4 port-only): 未実装 13 / 現代化層 9 / PASS 0. Reclassified to 現代化層 (9): NiRenderer render-target-group begin, both NiShader apply/pass functions (D3D9 plumbing), the 12-word _byteswap_ulong helper and FUN_00cf0930 (middleware byte-movement utilities), interlocked refcount attach/detach, the FUN_00cb78b0 dtor, and the bhkMultiSphereShape factory (vtable installs + counters only, no geometry values — lifecycle shell per ruling (b); the lane separately notes the port also lacks any bhkMultiSphereShape NIF parser).
- Kept in scope as 未実装 (13) under the boundary rule / ruling (a): capsule collision-node creation with game-visible constants (material 9, 0.6f, motion 7, filter 0x40009), capsule geometry scaling, collision filter-value copy, and both NiStream collision Load/LinkObject version≥0x15 dispatches plus the NiStream load chain — the port's data path does traverse NIF parsing.
- Port-only candidates (4): BSFadeNode::read, BhkCapsuleShape::read, TreeRecord TREE parser, GpuTexture::create_render_target. Substance unchanged from legacy: no SpeedTree runtime, no Gamebryo scene-graph/shader/NiStream runtime; only NIF/ESM data parsers and the wgpu/rapier substitutions exist.

## Batch 2026-12-04 ~26:00 JST — G062 re-record accepted; FIRST element-v1 function PASSes (4 stand, 1 bounced by coordinator spot-check)
- G062 (207 rows: 205 canon functions + 2 data rows): PASS 5 claimed → **4 stand / 1 bounced**; 中身が違う 15 (14 + the bounce); 未実装 179 / 現代化層 8 / データ差異 1 / NOT-YET-READ 0. Only 18 of 205 canon functions have any port counterpart (fo3_nif parsing + fo3_render/branch-p12-anim sampling) and all 18 diverge internally apart from the PASSes below — the port has essentially no NiAnimation runtime. 8 legacy 未実装 rows reclassify to 現代化層 (default-free deleting-dtor/dtor lifecycle shells, ruling (b)).
- PASSes verified by the coordinator from both traces: 007ff810 Quaternion component equality (canon pThis[0..3]==q[0..3] vs derived PartialEq w/x/y/z in declaration order — element-for-element); 008b2710 NiSingleInterpController::LoadBinary (stream field order/widths + version gate IF(stream.version >= 0x0a010068) correspond; the canon smart-pointer refcount assign is C++ ownership mechanics = the language-translation layer, not stream content); 008c1450 NiStringPalette::ReadFromStream (count → buffer → bytes → extra u32, both sides); the NiStringPalette layout data row (u32 size; bytes; u32 size repeated — identical). Three of these VAs (007ff810, 008b2710, 008c1450) were among the 16 legacy PASS rows REVOKED by rule-guard run 2 — they now return WITH element records and stand on that evidence.
- BOUNCED: 008b25c0 (NiSingleInterpController interpolator accessor) PASS → 関数あるが中身が違う. Canon returns the LinkObject-resolved NiInterpolator* at this+0x34; the port exposes the raw unresolved i32 block index as a plain pub field. The resolution element is a real canon element in the data path (the same displacement that killed the G073 PASS claims), so the accessor's returned value differs in kind. Ledger row + summary annotated; the ledger governs.
- CONFIRMED QUIRK + arbitration flagged: NiTransformInterpolator::Update (008b9ff0) — as written in the decomp, the position channel loads/stores m_usLastRotationKeyIndex and the rotation channel loads/stores m_usLastPositionKeyIndex (swapped vs member names; scale channel correct). Recorded from the body as written; the binary must arbitrate before any port reliance.
- Reconciliation additions: fnv 0x00a48ab0 (static-address accessor in niquaternioninterpolator.cpp, no canon-index row), a second CollapseQuatInterp body at fnv 0x00a48820 beside indexed row 008c2830, and per-file @fnv excess counts (nitransformdata.cpp 22 bodies vs 17 rows; niviscontroller.cpp 13 vs 9; niuvdata.cpp 11 vs 8).

## RULE-GUARD CORRECTION (run 2026-12-04 20:19 JST) — APPLIED 2026-12-04 ~26:15 JST
- ledger-G062.tsv row 008b25c0: PASS already bounced by the coordinator spot-check, now reclassified 関数あるが中身が違う → **関数がない未実装** per the guard: the port has NO function counterpart for the canon accessor (only the i32 data field NiSingleInterpController.interpolator), so neither PASS (no element correspondence exists for a non-function) nor 中身が違う (requires a port function) can apply. Reasoning recorded in the row.
- ledger-G062.tsv row 008b2710: PASS → **関数あるが中身が違う**. The differing element is the canon version gate IF(stream.version >= 0x0a010068): canon reads the interpolator only under this gate; the port NiSingleInterpController::read reads it unconditionally (no IF element in the port trace). This supersedes the coordinator's spot-check acceptance of the same day — the gate's absence is visible in the row's own transcribed port trace, and the guard's reading is correct.
- SWEEP of all chunk ledgers for the 16 revoked VAs: the only element-v1 PASS assertions for revoked VAs are now the ones re-established WITH element records — G062 007ff810 and 008c1450 (coordinator-verified) and G007 00b46590 (LoadBoundSphereAndStaticBound: both traces transcribed — base load call, 4-float bound load, unconditional 1-byte staticBound vs NiNode::read + Vector4 read + read_bool; coordinator spot-checked the record and lets it stand). G073's three VAs (00ac35e0/00ac4240/00acdb70) already read 関数あるが中身が違う in the element ledger; G007's 0046c400 reads 現代化層.
- LEGACY ledgers: all 16 revoked-VA PASS assertions in chunks/legacy/ (G007 ×2, G060 ×4, G062 ×4, G068 ×3, G073 ×3) rewritten to NOT-YET-READ with a revocation note appended — no legacy file asserts a revoked PASS anymore. (The remaining 11 legacy PASS rows belong to other VAs and are non-standing by the legacy rule; their chunks owe element re-recording.) Legacy totals after the fix: PASS 27 → 11, NOT-YET-READ 13 → 29.
- FUNCTION-INVENTORY.tsv verified after sync: 008b25c0 = 関数がない未実装, 008b2710 = 関数あるが中身が違う, PASS = exactly 3 rows (007ff810, 008c1450, 00b46590) — every standing PASS now has an element-v1 record behind it. Plus the two VA-less data PASS rows (G001 NiPSysRotationModifier stream order; G062 NiStringPalette layout) in the audit rollup.

## Batch 2026-12-04 ~26:20 JST — G007 re-record accepted (handoff received; ledger previously spot-checked for its PASS)
- G007 (414 canon rows, all src/bsshader/*.cpp, 51 files): PASS 1 / 中身が違う 4 / 未実装 96 / 現代化層 313. The legacy "nearly everything missing" headline does not stand: 76% of the chunk is the D3D9/NiD3D substrate itself (HLSL/D3DX compile+cache, constant-map registration, vertex declarations, render-state setup, batch-renderer dispatch, NiStream/NiClone/list plumbing, CRT destructors), replaced wholesale by wgpu/WGSL in fo3_render.
- The standing PASS is 00b46590 (BSOrderedNode LoadBoundSphereAndStaticBound ↔ BSOrderedNode::read) — one of the 16 rule-guard-revoked VAs, now re-established with a full element record and coordinator spot-check (see the 20:19 correction record). Its sibling LoadBinary DIVERGES: canon reads staticBound only if stream.version > 23, the port reads unconditionally. The other 3 divergent rows: BSShaderTextureSet LoadTextureSet (canon does a second stream count/string pass the port lacks) and both BSShaderPPLightingProperty loads (canon version < 0x17 extra byte; canon LinkId registration — both absent from the port's flat read). 0046c400 (another revoked VA) is now element-recorded as 現代化層.
- The genuine 96-missing residue is specific and concentrated: the fog formula and SetFOV factor; the whole BSFadeNode fade system + 6-plane fade culler; the 6-face cubemap camera; bolt ring-buffer/quad-strip geometry; the numbered image-space effect graph and per-effect parameter computations (incl. the water-displacement simulation); blood-splatter projection/alpha math; BSShaderProperty/PP/lighting pass-selection tables and fade-distance invalidation; water tint and light-colour slot computations; tangent/binormal computation; mipmap-rejection texture loading; distant-LOD instancing; sun-visibility query formulas; procedural default-texture generation; and the absence of any NIF/stream writer.
- Reconciliation additions (confirmed absent from canon-index entirely): 0x00b4e490 (BSFadeNode OnVisible update), 0x00438170, 0x00469860 (IsRenderTargetId), FUN_00be0fe0 (CompileVertexShader), FUN_00b97550 (image-space render dispatch), FUN_00b70de0 (ApplyWaterLighting), FUN_00b55a10 (blood beam DrawSlots dispatch), FUN_00b64f90, FUN_00b656e0 dtor, FUN_00b660d0 ctor, FUN_00b71450, FUN_00b4f710 (DetectGpuVendor).

## Batch 2026-12-04 ~26:35 JST — G061/G063/G066 re-records accepted
- G061 (455 rows: 445 canon functions + 3 data PASS + 1 データ差異 + 6 port-only): function PASS 0 / 中身が違う 25 / 未実装 414 / 現代化層 6. The port has NO NiAnimation runtime: the NiControllerManager/NiControllerSequence state machine and the NiInterpController/NiInterpolator hierarchy with its LoadBinary/SaveBinary/LinkObject/Clone machinery (414 of 445) have no counterpart; what exists is a from-scratch layer (fo3_nif block readers + stateless fo3_render sampling/blending). All 25 claimed counterparts differ inside: stateless binary search vs canon cached-index scan + per-type function tables; no −FLT_MAX sentinel/caching; finite-difference tangents vs analytic Frenet frame; no arc-length reparameterization; no activation/ease/time-sync state machine. The 3 data PASS rows (CycleType values; path Bank 0x08 / Follow 0x20 flag bits; NiControllerSequence stream field order) are VA-less data rows verified by direct reading — same class as the standing G001 data PASS. データ差異 1: KeyType enum mapping (canon NOINTERP=0 vs port Unknown(0); STEPKEY(5) vs Const; EULERKEY(4) vs XyzRotation). Boundary: 3 empty ctors that install game-visible defaults in their initializer lists (NiFloatInterpolator, two point3 interpolators) stay 未実装 per ruling (b). Reconciliation: 46 unindexed bodies listed (incl. NiInterpController::LinkObject @fnv 0x00c9a6b0, NiInterpolator ctor @fnv 0x00a56ff0).
- G063 (195 rows: 188 canon + 7 port-only): 未実装 179 / 現代化層 9 / PASS 0 / NOT-YET-READ 0. The port has NO NiCollision layer at all — every in-scope ABV/intersector function (NiSphereBV/NiBoxBV/NiCapsuleBV/NiHalfSpaceBV/NiUnionBV, BV×BV intersectors, NiOBB tree, NiPick, traversal raycasts, NiCollisionData) is unimplemented; port collision is wholesale-substituted by rapier over Havok bhk shapes, recorded per row with the substitution named (collision math stays in scope per the boundary rule). The legacy size-sorted binding rotation was corrected by binding bodies via the FNV embedded in each canon-index symbol (188/188 signature-checked; the check also caught 2 of the lane's own initial call-site captures). ALL 6 legacy NOT-YET-READ rows resolved — 0080e5c0/0080e5e0's "symbol-vs-size contradiction" was an artifact of the rotated binding; by FNV they are clean 2-call stream functions. Boundary: InitNiStreamCallbacks kept in scope (NiStream loader-registration semantics for shipped NIF data, ruling (a)); NiCollisionData ctor kept in scope (installs m_24=2, m_28=3, ruling (b)). Reconciliation: 10 genuinely unindexed bodies listed.
- G066 (213 rows): ALL 213 現代化層 — the whole chunk is the Gamebryo NiD3D (Direct3D 9) renderer layer (shader constant map, shader factory/program creators ASM/HLSL/OBJ, D3D shader interface, D3D vertex-buffer geometry groups), substituted wholesale by wgpu; the port's data path never traverses a D3D9/D3DX layer for shipped data. Categories named per row. TWO boundary calls flagged by the lane and accepted as filed with traces preserved (reclassification stays cheap): ConfigureShaderConstantMap / ConstantMap::FUN_00e83db0 (uploads visual-grading values, but every computation is D3D register packing — the grading computation itself lives in the image-space layer) and BuildTransformMatrix (pure matrix math existing only to fill a D3D shader-constant matrix). Reconciliation: 35 unindexed bodies listed (incl. three linear-solver helpers in the HLSL creator file); FUN_00e94ab0's @fnv-bound body is literally empty {}.

## Batch 2026-12-04 ~26:40 JST — G038 re-record accepted
- G038 (400 rows): ALL 400 現代化層, re-derived per body (neither the legacy wholesale-未実装 nor the script re-mark was copied): f010 108 bare global-address getters (single RET &DAT_x — compiler-generated address getter / pointer-width artifact); f011 105 scalar deleting dtors (base call FUN_006bd950 in 100 rows, FUN_00838790 in 5; free + IF(f & 1) operator-delete); f012 96 base+derived dtor pairs (both bodies transcribed in the one index row); f013 91 plain dtors (vtable reset + base call + field-buffer free). No ctor installing game-visible defaults exists in the chunk; the frees are allocator mechanics. Per-row port search: zero hits across all 14 crates + all branch trees; the only impl Drop in the port tree is fo3_viewer's BinkPlayer.
- BOUNDARY FLAG (lane's, accepted as filed): the f010 address getters are the one judgment call — if address getters were ruled in-scope, exactly those 108 rows flip to 未実装; the 292 destructor rows are unaffected either way. Traces are recorded, so the flip is cheap.
- Reconciliation note: f012's 96 base-class B_ destructors are landed in the twin units but not separately indexed (index rows keyed to the D_ VAs); transcribed inside their pair's rows — no VA-set discrepancy.

## Batch 2026-12-04 ~26:45 JST — G065 re-record accepted
- G065 (447 rows: 445 canon functions + 2 data rows): 現代化層 439 (+2 data rows) / 中身が違う 3 / 未実装 3 / PASS 0. The legacy verdicts (444× 未実装) do not stand: the chunk is the Gamebryo NiConsoleRenderer/NiD3D Direct3D 9 renderer layer. Port search verified zero NiD3D/NiRenderer/Direct3D hits (only the sD3DDevice ini key in fo3_ui).
- The 6 in-scope divergences: 00874f80 skin-palette fill vs gpu_skin.rs::update (port omits root/parent composition, the DAT_011f474c global-point subtraction, rows/transpose path, non-unit-scale flag); 0086f030 & 0086fcd0 particle quad expansion vs particle_gpu.rs (canon scale = width×height / size×scale with NO 0.01 clamp, ARGB uint colour packing via fnv_FloatToInt(c*255.0), per-vertex normals/subTexture field — the port differs on each); 00870b10 BuildWorldToSkinTransform missing; 008728c0 strip-particle vertex/index generation missing (port only approximates strips with quads); 00824a50 NiAVObject::GetExtraData missing (port has only index-list linear scans, no name-keyed binary-search lookup).
- KNOWN ITEM RESOLVED CONDITIONALLY: VA 0x00469b60's body is NO LONGER absent — the current decomp text contains it in niconsolerenderer.cpp under an `// @f3 0x00469b60 (community match, verified in this file)` binding (the same mechanism as 100+ other chunk functions). Transcribed and filed 現代化層 (NiTPointerListBase tail unlink + free-list recycle under the Task1585 lock). FLAG: if the binary disagrees with this decomp body, the row reverts to NOT-YET-READ pending Ghidra acquisition — binary arbitration for this VA stays on the debt list.
- Reconciliation: 63 unindexed decomp bodies listed in summary-G065.txt.

## Batch 2026-12-04 ~26:50 JST — G070 re-record accepted
- G070 (57 rows: 42 canon functions + 1 data row + 14 port-only): 未実装 36 / 現代化層 6 / データ差異 1 / PASS 0. NiZBufferProperty, NiVertexColorProperty, NiVectorExtraData and NiVertWeightsExtraData do not exist in the port at all — no type, parser, or dispatch entry in any of the 14 crates or branch trees (fo3_nif/src/file.rs dispatch checked directly). Their stream readers and all format-version gates are missing wholesale (named element-by-element: NiVectorExtraData version < 0x500000e 3-float path forcing w=0.0f; NiVertexColorProperty gates < 0xa000102 / < 0x14010002 with SetBits masks 0x30@4, 0x08@3).
- Boundary calls: 現代化層 6 (NiTSet Realloc/Add and NiTStringTemplateMap SetAt ×2 + map dtor — utility container/string-map classes inside middleware, with canon Add's quirk of writing at index m_uiAllocatedCapacity transcribed; the 5-byte jmp thunk FUN_00a950c0 — CRT/compiler-generated). Default-installing ctors kept in scope per ruling (b): NiAlphaProperty ctor (enabled = 1) and AlphaPropInit_cls::FUN_00a5fc10 (defaults 6/3/2, flags 1/1/0/0) — the port NiAlphaProperty struct is fields + read() only, not a function counterpart. All 11 NiViewerStrings builders + per-class GetViewerStrings appends kept in scope as 未実装 (no viewer-string builder exists anywhere in the port). Data row: the ZBuffer 8-entry test-function name table = データ差異 (the nearest port artifact, the shader.wgsl alpha-test switch, is a different property's table).
- Reconciliation: 6 decomp bodies absent from canon-index entirely (NiVectorExtraData getter FUN_00a92070, deleting dtor FUN_00a92080, clone FUN_00a920b0; NiVertWeights factory CreateNiExtraData @0x00a89b80, deleting dtor FUN_00a89bb0, clone FUN_00a89b30). Decomp quirk noted: the load-path stream calls are named "Write" inside NiVectorExtraData's LoadBinary body — transcribed as written.

## Batch 2026-12-04 ~26:55 JST — G039 re-record accepted
- G039 (435 rows): ALL 435 現代化層, re-derived per function from the bodies (each body validated against a strict full-body pattern before transcription; the conclusion coincides with the script re-mark for this chunk but was not copied from it): f014 71 scalar deleting dtors; f015 67 vtable-pointer-only dtor shells; f016 64 static-init thunks (single FUN_007bb010 registration call); f017 62 static-init thunks constructing self-registering statics with constant 1.0f + atexit (callees FUN_00430ff0 ×57, FUN_004913e0 ×4, FUN_00575370 ×1); f018 50 / f019 42 noinline global-pointer copy init thunks; f020 40 single imported-call thunks (IMP_00d9b098 in all 40); f021 39 deleting dtors with an inlined member-pointer release. The only condition anywhere in the 435 bodies is IF(f & 1) on the deleting-destructor flag — no game-visible computation exists in the chunk.
- Three borderline adjudications documented by the lane and accepted: f015 as default-free lifecycle shells (ruling (b)); f017's thunks as CRT static-init — the 1.0f-default question attaches to the CONSTRUCTOR rows in their home chunk, not to these thunk rows; f021's member release as ownership mechanics inside a compiler-generated deleting destructor. Port search across all 14 crates + branch trees: nothing (only impl Drop is BinkPlayer).

## Batch 2026-12-04 ~27:00 JST — G040 re-record accepted (script re-mark NOT sustained for 51 rows)
- G040 (407 rows): 現代化層 356 / 未実装 51 / PASS 0. The legacy ledger was script bulk re-marked to 現代化層 for all 407 rows; re-deriving from the bodies does NOT sustain the blanket mark. 51 rows are plain accessors / fixed-argument wrappers over .data globals, not compiler substrate: f025 23 global-int getters (RET DAT_<global int>); f038 10 global unsigned-char getters; the small_11060551_00 f045 family 8 global-char setters (ASN DAT_<global> = c — accessor status confirmed by the getter/setter pair on DAT_0107ba65: FUN_0076cec0 reads it, FUN_0076ceb0 writes it); f037 10 member wrappers forwarding (a, b, &DAT_<per-class const char>) to FUN_00aa5580.
- PRECEDENT DISTINCTION (keeps G038 and G040 consistent): returning the ADDRESS of a global (RET &DAT_x — G038 f010) is addressing mechanics = 現代化層; returning or writing the VALUE of a global (RET DAT_x / ASN DAT_x = c — G040) is game-state access = in scope. Address-of is substrate; value access is behaviour.
- Boundary calls flagged and accepted as filed: f031 ctors (15) — empty-body ctors delegating member install to M's own ctor via m(2), classified 現代化層 because the value-installing body is M's ctor under its own VA (flip condition: if ruling (b) is read to cover delegated member-init constants, these 15 flip to 未実装); f026 dtors (20) — vtable reset + member-pointer release, default-free lifecycle shells; f023/f024/f034 (85) — pure pointer bookkeeping in compiler-generated init code.
- Reconciliation: f039_0.cpp contains 10 empty ctor definitions D_<va>::D_<va>() {} with no canon-index VA; its inlined ~B/~D bodies and static operator delete are folded into the ??_G rows' canon traces.
- LESSON RECORDED: this is the second demonstration (after G051/G065) that bulk/script classifications do not survive element re-reading — the remaining script re-marks in legacy files (G087 hkString etc.) are all equally provisional until their chunks are re-recorded.

## Batch 2026-12-04 ~27:10 JST — G033 COLLISION RESOLVED (lost standing ledger; alt regeneration re-verdicted to the standing classifications)
- Incident: the standing G033 element audit's LEDGER was lost at some point before acceptance — only summary-G033.txt (361 現代化層 / 88 未実装 / 1 中身が違う / 2 port-only, full per-file counts) and the legacy 8-row map survived. The last unidentified pre-compaction early lane (c91cc3c2) was the G033 regeneration lane: it found the summary without a ledger, followed the collision rule, and delivered ledger-G033-alt.tsv (450 rows, full element traces) with 8 honestly-flagged divergence classes (D1–D8) against the standing summary. Its own calls differed mainly where precedents govern: zlib → 現代化層 (alt) vs 未実装 (standing, ruling (a)); NiPSys ViewerStrings → 現代化層 (alt) vs 未実装 (standing, data interpretation); 00ac91f0 → 未実装 (alt, its search missed the port counterpart) vs 中身が違う (standing).
- RULING: the standing classifications govern. The alt ledger's traces were mechanically re-verdicted (every flip annotated in-row): zlib 31 → 未実装; ViewerStrings 25 + 00ad1250 → 未実装; 00ac91f0 → 中身が違う with the standing difference text; c60000 2 → 未実装; SpeedTree 00bb21b0 + 00ba1140 → 未実装; 00bc7610 → 未実装; 00b44150 → 未実装; b20000's unnamed pair = coordinator picks 00b39f90 + 00b20210 (flagged in-row as picks); ac0000's residual 9 flips judged by the coordinator from the alt traces under the standing criterion (3 stream save/info, default-installing factory 00aca720, unk7c(0) ctor 00ad0e30, interpolator propagations 00ad24e0/00ad2700, fade processing 00ad2d80, global table iterator 00ada500 per the G040 precedent). The 2 port-only candidate rows were re-added.
- RESULT: the reconciled ledger-G033.tsv (452 rows) reproduces the standing summary's totals AND every per-file count EXACTLY （現代化層 361 / 未実装 88 / 中身が違う 1 / 移植側にのみ存在 2). The -alt originals are preserved in audit/backups/. Full resolution note appended to summary-G033.txt. The unknown-early-lane question is now CLOSED: all pre-compaction lanes are identified (G030, G032, G072-fragments, G033-regeneration).

## Batch 2026-12-04 ~27:20 JST — G060 re-record accepted; 2 PASS spot-checked and STAND
- G060 (422 rows: 421 canon + 1 port-only): PASS 2 / 中身が違う 34 / 未実装 347 / 現代化層 38. COORDINATOR SPOT-CHECK: both PASS rows re-read from both traces and STAND — 008cc780 NiBSplineData::LoadBinary (u32 count → f32 array → u32 compact count → i16 array, same order/widths both sides; canon's IF(count) guards gate only allocation) and 008ccb20 NiBSplineBasisData::LoadBinary (base load with no fields + one 4-byte scalar both sides). Both are pure stream reads with no link resolution, version gate, or framing element. Both VAs were among the 16 rule-guard-revoked legacy PASSes and now stand on element records; a third revoked VA, 008caff0 (NiBSplineCompTransformInterpolator::LoadBinary), correctly returned as 中身が違う — byte layout matches but canon resolves links via DeserializeObject into refcounted pointers while the port stores raw i32 indices (the recurring link-resolution pattern).
- Other findings: legacy trace error corrected (00825cd0's legacy canon_trace carried the FUN_00a42d90 body; the actual body is FUN_00a42f10 GetViewerStrings). NiBlendInterpolator::LoadBinary (008b19a0) is partially implemented — the port implements only the ≥0x0a010070 branch, and the pre-0x0a01006e INT_MIN→−128 priority mapping is absent. NO NormalizeWeights anywhere in the port: every canon blend Update recomputes normalized weights while all port blend samplers consume file-stored values verbatim — this one absence drives all blend Update divergences. NiBoolTimelineInterpolator toggle-scan (008ccc40) absent (port treats it as a plain bool interpolator). BSpline basis divergence confirmed from bodies: canon serialized basis weights + last-time cache vs port recomputed open-uniform knots + endpoint shortcut + time rescale by (num_control − 3). NiColorData loads dispatch per-KeyType create/load tables and store a key stride; the port's generic KeyGroup<Color4> misreads BEZ/TCB colour keys. Reconciliation: 11 unindexed bodies listed.

## Batch 2026-12-04 ~27:25 JST — G069 re-record accepted
- G069 (450 rows): PASS 0 / 中身が違う 13 / 未実装 375 / 現代化層 61 / NOT-YET-READ 1. Zero PASS: the closest port code — the fo3_nif NIF block readers — diverges in all 13 comparable rows, and the dominant class is MISSING CANON VERSION GATES: the port readers read the FO3 20.2.0.7 layout unconditionally where canon branches on stream version (NiSkinData, SkinPartition/NiSkinPartition, NiTriShapeData, NiTriStripsData, NiStringExtraData, NiStencilProperty pre-0x14010002 packing, NiTimeController version-gated flag surgery incl. the final (flags & 0xFF7F) | 0x40, and NifHeader::read's hard-coded exact-version checks vs canon's min/max range gates). The port readers were evidently written from nif.xml, not the canon bodies.
- The 1 NOT-YET-READ is the instructed cross-chunk item: 00855850 — nitribasedgeomdata.cpp shows only CALL NiGeometryData::LoadBinary + the u16 read into this+0x40; the base body lives in nigeometrydata.cpp (another chunk's file), flagged as a cross-chunk dependency rather than guessed.
- Reclassifications vs legacy: 61 rows to 現代化層 (deleting-dtor shells, 5-byte forwarding thunks, NiT*/NiPointer/ObjectPool template instantiations, NiString handle internals, Havok allocator/thread init 008d5000, D3D9 texture-slot binding 00882810). Three default-installing ctors kept in scope as 未実装 (00834150 parallax 0.5f, 008403a0, 00855750). NiTransform has NO port type at all — transform reads exist only inlined in fo3_nif readers, which per the adjudication rule are not function counterparts. The port has no NIF writer and no NiStream class, so all Save* rows and 67 of 76 nistream.cpp rows are missing. Reconciliation: 10 unindexed bodies in nitmapbase.inl (incl. TESFile::SetCompileIndex @fnv 0x00473210, NiUpdateData ctor @fnv 0x0043d410) + 2 Transform helper declarations.

## Batch 2026-12-04 ~27:30 JST — G081 re-record accepted
- G081 (checklist = 1 canon row): 00409c20 hkaFootstepAnalysisInfo field-initializing ctor → 未実装 1. The ctor installs data defaults (unk00 = -1, unk04 = 0, unk08 = 0), so per ruling (b) it stays in scope — deliberately NOT 現代化層. Port search across all 14 crates + all branch trees: no hka or motion-analysis code anywhere (only unrelated hits: the quest name "Following in His Footsteps", the INI key fMaxFootstepDistance). Port Havok coverage is only bhk NIF parsing + rapier-substituted physics; neither covers hka animation analysis. Reconciliation: 7 further bodies in the canon file's text have no canon-index row under this file (listed in summary-G081.txt).

## Batch 2026-12-04 ~27:35 JST — G077/G079 re-records accepted
- G077 (3 rows: 1 canon function + 2 data rows): 未実装 1 / データ差異 2 / 現代化層 0. The chunk's only indexed function (00a8ad10) is an empty stdcall stub, but neither the stub nor any hkaAnimation/annotation subsystem exists port-side (search over all 14 crates + all branch trees incl. branch-p12-anim: 0 hits for annotation|hkaAnimation|GetAnnotationsInRange|CountAnnotationsInRange; the constant 3.40282 also 0 hits). Data rows: the kNegOne = -3.402820018375656e+38 wrapped-end sentinel (absent port-side) and the hkaAnimation object layout (no port type carries the field set). RECONCILIATION FLAG: the canon file contains three substantive @fnv bodies ABSENT from canon-index — 0x00e2f280 Anim::CountAnnotationsInRange, 0x00e2f3e0 GetAnnotationsInRange (the real annotation count/collect-in-range behaviour with loop wraparound), 0x00e2f500 the hkaAnimation copy ctor — none with a port counterpart either; the indexed stub understates the file's actual divergence.
- G079 (checklist = 1 canon row + 1 port-only candidate): the legacy 未実装 does NOT stand — FUN_00c74e70 (00424980) is a 33-byte scalar deleting destructor (vptr reset; IF(acFlags & 1) Release; RET this) installing no defaults and computing nothing game-visible → 現代化層 per ruling (b). The underlying absence was re-verified: no Havok Animation IK solver, no IK pass, no substitution (only the INI key names "FootIK"/"bFootPlacementOn" exist as data in fo3_ui ini_registry.rs; port skeletal animation is hand-written FK in fo3_render/src/scene/bones.rs, filed as the 1 port-only candidate). RECONCILIATION FLAG: 3 unindexed bodies in the file, notably 0x00c74c90 — an SSE vector normalize via _mm_rsqrt_ss + one Newton-Raphson step (constants 0.5f/3.0f, sign-fix XOR with DAT_010c44d0): game-visible math that would be IN SCOPE if indexed, with 0 rsqrt/reciprocal-sqrt hits across all 14 port crates.

## Batch 2026-12-04 ~27:40 JST — G078/G082 re-records accepted
- G082 (8 rows): ALL 8 未実装 — hkaskeletonutils.cpp; the port has no Havok hka subsystem at all (animation is Gamebryo KF-based in fo3_render, physics is Rapier3D). SetModifierConstraint (0095abd0) recorded with the Rapier3D substitution noted (Havok modifier atom type 0x1a / size 0x30, owner-match setNeg4 negation — no 1:1 counterpart). CallWithGlobal / FUN_00cddef0 pass &DAT_01268700 (addressing mechanics) but their callees do game-visible pose conversion (toLocal/SetMulInverse), so both stay in scope — no 現代化層 anywhere in the chunk. Comment-vs-body disagreement flagged: the comment above SetModifierConstraint claims an XOR with DAT_010c44d0; the body actually calls t.setNeg4(t) — body recorded. Reconciliation: ~9 unindexed bodies (Atan2 wrapper FUN_00ce00f0, MarkHierarchyDescendants 0x00cdd410, CollectReachableNodes 0x00cde450, FUN_00cdd550, FUN_00cde1d0 locked-translation pose fixup, MultiplyBoneScales 0x00cdd600, FUN_00cdd660 SIMD quaternion normalize, FUN_00cddd20 toLocal forwarder) + the hkVector4/QVec/QRot/QsXform inline SIMD helpers.
- G078 (6 rows: 5 checklist + 1 port-only): 未実装 4 / 現代化層 1 / 移植側にのみ存在 1. hkawaveletcompressedanimation.cpp. The solver-settings ctor (0050d260; defaults 8.0f/32.0f/32.0f/8.0f/32.0f/4.0f/1.0f, flag 4, index −1) stays 未実装 per ruling (b). The quantization formula (00934fd0: RET ((aiValue - x) * y + 7) / 8 + x * 4) stays 未実装 — data interpretation, ruling (a). The accessor 00c24290 (RET unk28) stays 未実装 (no port function; a field would not count). ONE reclassification vs legacy, flagged by the lane and accepted: 0061dbe0 (u32 → four byte out-refs, big-endian split) → 現代化層 — typed byte-order conversion inside the Havok serialization layer, which the port's data path never traverses (ruling (a) test; cf. the hkStreamReader plumbing ruling — distinct from the NiSystem byte-swap paths, which stay in scope because the port DOES traverse NIF streams). Port-only candidate: fo3_render/src/animation.rs sampling suite. Reconciliation: ~21 unindexed bodies listed (incl. DecodeQuantizedBlock/Decode_e51660, hkBufferE2FA::Write).

## Batch 2026-12-04 ~27:45 JST — G080/G083 re-records accepted
- G080 (4 rows): 未実装 3 / NOT-YET-READ 1 / 現代化層 0. The port has NO Havok skeleton-mapping/retargeting layer at all — port animation is single-skeleton Gamebryo KF sampling only (search: all 14 crates + branch trees, zero hits for SkeletonMapper/lockTranslation/SimpleMapping). ClampAsin (0093cc20) missing — the near-miss was rejected at element level: fo3_script math.rs "asin" does clamp(-1.0, 1.0) + to_degrees(), a different canon function (canon returns asinf in radians after clamping to ±1.5707963705062866f). hkaSkeletonMapper::checkMapping (00962880) missing (mapping-data interpretation; IF(err > 0.01f) warning 0xabbaefbf line 232; IF(!atLeastOne) warning 0xabba77a5 line 253). FUN_00ce5840 (00964aa0) missing — it installs m_bLockTranslation = (i > rootA/rootB) on both skeletons (game-visible values, ruling (b)). The NOT-YET-READ (006f5500) is an anonymous decomp body: canon stream transcribed (c = DAT_01079f68.FUN_006e2a90(); CALL FUN_00450ba0(this, a, b, c)) but there is no name/field/constant to grep the port by — resolves once FUN_00450ba0 / DAT_01079f68 are identified from the binary/Ghidra side (added to the acquisition debt). Note: ClampAsin carries in-file @fnv 0x00ce0c40 while canon-index lists it at 0093cc20. Reconciliation: ~11 unindexed bodies/declarations listed (incl. ValidateRagdollMapping @fnv 0x00ce2ae0, a ragdoll-gated duplicate of checkMapping).
- G083 (6 rows: 3 functions + 2 data + 1 port-only): ALL 3 functions 未実装 — hkaRagdollInstance ctor #1 (00962300: refcount=1, vtable &DAT_00e7c38c, three hkArray inits with capState 0x80000000, FUN_00962190 install, identity bone map (*bm)[i] = i sized to skeleton m_iBoneCount with grow to max(n, 2·cap) — in scope per ruling (b)), ctor #2 (009623a0: same install plus deep copy of the caller-supplied bone map with Havok allocator free/alloc class 0x17 and capState flag merge (capState & 0x40000000) | count), and the pose-snapshot append (00960bd0: full FUN_009604c0 helper stream transcribed — major-axis selection, basis build, 1.0f/sqrtf(length) with length != 0.0f guard, quaternion-from-basis + conjugate compose; grow check count == (capacity & 0x3FFFFFFF); 24-byte PoseCopy field-order copy; RET count - 1). Port search: "ragdoll" hits only fo3_esm RGDL record parsing (unrelated); bone_map/RagdollInstance 0 hits. Data rows 2 × データ差異 (RagdollInstance layout + vtable; Owner/Pose32/PoseCopy layout — wholly absent). Port-only candidate: fo3_esm RagdollRecord::from_record (already known from G042). Reconciliation: ~17 unindexed bodies listed.

## Batch 2026-12-04 ~27:50 JST — G076 re-record accepted
- G076 (19 rows): ALL 19 未実装 / 現代化層 0. The canon functions are Gamebryo animation key-type registration initializers: a once-guard (IF(DAT_011f3655 != 0) etc., several set via memset(&guard, 1, 1) or a volatile store in FUN_00a2d140), then writes of handler addresses into the global callback-slot tables (0x011f37xx–0x011f3exx) plus a per-type key-size byte (0x10, 0x40, 0x24, 8, 0x14, 0x48, 0x1c, 0x4c, 20); five end with a registration call (FUN_00a27aa0(1, 0), FUN_00a28620(1, 2), RegisterCurveOps(5, 0), FUN_00a2aa50(1, 1), FUN_00a2baa0(1, 3)). BOUNDARY CALL (recorded per row, accepted): NOT 現代化層 — per ruling (a) these tables carry the load/save/copy/allocate/interpolate dispatch and key sizes consumed by NIF keyframe data interpretation, a data path the port DOES traverse for shipped data, so they stay in scope. Port search (all 14 crates + branch-p12-anim): zero hits for any registration/callback-table/key-size concept; the port substitutes direct KeyType enum dispatch (fo3_nif/src/types.rs:239-256 from_u32) + KeyGroup<T>::read for the registered-callback mechanism, noted per row with no 1:1 equivalence claimed.

## Batch 2026-12-04 ~27:55 JST — G084–G090 re-records accepted (7 chunks)
- G084 (1 row): 未実装 1. The chunk's only canon function is the hkaDetectRagdollPenetration ctor (009a0f60, 148 B): refcount=1, vtable DAT_00e7dea4, m_kCreateDesc = d, m_aiIndexedValues.init() (m_data=0, count=0, capacityState=0x80000000), n = Native923::Info(...)->count → m_uiItemCount = n, inlined Native923::Resize (capacity mask 0x3fffffff, doubling, FUN_00901e90, new slots filled with 1), m_flag = false. The ctor installs game-visible state (item count + array contents) → ruling (b) keeps it IN SCOPE, not 現代化層 despite being Havok middleware. Unindexed: 00d1fb00 PairFinder pair-testing routine, 00d1fe70 deleting dtor.
- G085 (6 rows): ALL 6 未実装. hka ragdoll utilities — constraint-type dispatch, pivot selection, transform/velocity math stay in scope (game-visible physics behaviour, not serialization plumbing); port has NO hka ragdoll code (rapier has no ragdoll system; only empty ImpulseJointSet/MultibodyJointSet). HAZARD CONFIRMED AND HANDLED: variant-file scaffolding twins disagree with canon-index-bound bodies (gs_nogs_variant stub twins of FUN_0095e380/420/4d0 vs the index-bound full FUN_00ce9cf0 switch; fpfast_variant stubs vs index-bound FUN_00ce9db0) — rows keyed by canon-index VA verbatim, index-bound bodies transcribed. Unindexed: FUN_00ce9fa0, SpawnObjectFromRecord 00ce9ff0.
- G086 (2 rows): 未実装 1 + port-only 1. FUN_00d22e40 (Havok segment–segment closest points, incl. the in-file hkVector4Scalar helper bodies) missing — collision closest-point math is game-visible computation, NOT modernization; rapier substitution noted. Port-only: fo3_viewer/src/interact.rs::find_focused_interactable (ray-vs-single-vertical-segment focus test; constants 1e-6 / radius floor 35.0 vs canon 1.0/1048576.0, no 0/1/2/4/8 return code). Unindexed: FUN_00d230e0 point-to-segment closest-point helper (SSE hkVector4D230 types).
- G087 (20 rows): ALL 20 現代化層 — the script bulk re-mark is SUSTAINED, but re-derived per function from the element streams (the G040 lesson applied in reverse: agreement this time). Three rows carry explicit justification: 005435a0 (opaque 5-int indirect dispatch through table FUN_00f5a830[aiArg1*3] — forwards values, interprets nothing); 00923430 ConvertToFloat (single call FUN_00ecdf2d(value, 0) — unsigned-int→float conversion, NOT a text parser, interprets no shipped data); 0063bf80 ctor (only element ASN unk00 = g_01268358 — installs a middleware singleton POINTER, not a game-visible default → lifecycle shell under ruling (b)). Categories named per row (C-string primitives, Vsnprintf core, hkStringPtr heap strdup/TLS heap/alloc tag 0x16, Havok serialization string-write plumbing with verbatim "(null)"/6 fallback). 13 unindexed bodies listed (incl. ParseQuotedValue fnv 0x00d48440, BufferOwner::InitBuffer fnv 0x00cbbd80).
- G088 (6 rows): 現代化層 5 (4 functions + GrowBuf layout data row) + port-only 1. The legacy all-未実装 filing does NOT stand: all 4 functions are pure hkStatisticsCollector debug-util substrate (statistics/monitor hook with only IF(this)/IF(p) guards; the FUN_00d06e60 type-code map — body-vs-comment discrepancy CONFIRMED: comment claims five string pointers, body returns small integers 7/0x14/0xe/5/7/0x10 cast to const char*; GrowBuf doubling grow with TlsGetValue(DAT_010f3170) slot allocator tag 0x17, free gated by flag 0x8000, old count = flags&0x3fff; init storing only the ADDRESS of Havok-internal global DAT_0102e388 — address mechanics, ruling (b) does not pull it in). Real in-scope gap in this chunk: ZERO. Port-only candidate: fo3_script/src/scda.rs:1923 census_of (script-bytecode census, not a counterpart). 8 unindexed bodies listed (incl. DispatchWithMode FUN_00d06fb0, Handler::EmitString 0x00d07030, D06D50Finder::FindClass 0x00d06d50).
- G089 (6 rows): ALL 6 現代化層 — boundary call by the lane, ACCEPTED (consistent with G088/G090/G031): the whole chunk is hkStreamStatisticsCollector (Havok-internal debug/profiling telemetry: 0x50/0x43/0x70 record stream, MonitorNode tree aggregation); the port's data path never traverses it for shipped data (ruling (a)); category "utility system classes inside middleware" named per row. Re-read corrected one legacy element: MonitorTreeBuilder root is new Node(0, "/", 1). If this boundary call is ever overturned, all 6 rows revert cleanly to 未実装 (traces support either verdict).
- G090 (2 rows): BOTH 現代化層 (hkstatisticscollectorutil.cpp): FUN_00cf5fe0 only appends a void* to the statistics collector manager's global intrusive list (manager+0x14, pool node, refs++ both branches); GetThingValue only supplies member sizes (m_sValue>0 → value; kind 25 → computed class size; else −1) to the collector's reflected-object memory tally — profiling/statistics plumbing inside middleware, same category as the hkMonitorStream rulings. 14 unindexed @fnv bodies in the same file listed for reconciliation (WriteToDestination 0x00cf6030, CallWithNullContext 0x00cf6120, WriteObjectArray 0x00cf63c0, WriteReflectedMembers 0x00cf6580, etc.).

## Batch 2026-12-04 ~28:00 JST — G096 re-record accepted
- G096 (1 row): 未実装 1. hkmathutil.cpp's only canon function FUN_00c7a410 (008dcb80): count from obj->unk2c->unk10, loop over index array obj->unk20[iIndex] − 1, skip on negative index / null item, unwrap type-13 nodes via FUN_0095b0f0(), switch on p->GetType(): case 7 loads a transform from apBuffer + 0x10 + iIndex * 0x30 (FUN_00924b40) and applies it (FUN_00959ee0); case 2 composes frames from p+0x20 / p+0x60 plus the buffer record, projects unit-X (1.0f, 0.0f, 0.0f, 0.0f), stores the scalar at *(float*)((char*)p + 0xac). Deliberately NOT 現代化層: it applies transforms and computes/writes a game-visible scalar into node state — physics/animation math in scope. Legacy-trace correction: the legacy ledger paraphrased the count source as *(obj+0x2C)+0x10; the body reads obj->unk2c->unk10 — the new trace follows the body verbatim (another legacy-summary inaccuracy caught by re-reading).

## Batch 2026-12-04 ~28:05 JST — G092, G095 re-records accepted
- G092 (3 rows): 未実装 2 + データ差異 1. FUN_00ce50b0 (matrix snapshot copy: CALL target->FUN_00cb2d90(&self->values[4]) then dst[0..3] = self->values[0..3] at target+0x30) missing — a computation over physics transform data, in scope, rapier substitution noted. Matrix::HasFiniteValues (12-element loop, IF(index != 3 && index != 11), exponent test (bits & 0x7f800000) == 0x7f800000, bool* out-param) missing — the port's only 0x7f800000 is fo3_nif bhk.rs:53 half-float construction; all is_finite hits are scalar checks that never iterate 12 values or skip indices 3/11. Data row: Matrix float values[12] (48 B) = データ差異 (closest port data is bhkRigidBody inertia_tensor: [f32; 12], different data). Unindexed: FUN_00ce5070 (QsTransform from Transform, scale from global DAT_010c7170), Transform::FUN_00ce51f0, S_00ce5290::SetFromInput. Note: HasFiniteValues carries @fnv 0x00ce50e0 while its bound VA is 00964450 — same body.
- G095 (7 rows): 未実装 2 + port-only 5. hkmathtypes.cpp's two canon functions are float→int bit-trick conversions: FUN_00cbfe20 (round-to-nearest, iHalfBit/iRoundBit/iMantissa elements) and FUN_00cbfef0 (truncating variant, implicit-bit restore convert.i |= 0x800000) — both missing, rapier substitution noted, NOT 現代化層 (arithmetic conversion computations). The port's fo3_ui/src/conv.rs helpers (ftol_trunc, round_half_up, round_mul, round_half_up_f64, round_fpu) were transcribed at element level and filed as 移植側にのみ存在 candidates — plain casts/trunc comparisons, no mask/shift stream, not credited as counterparts. (round_mul already carries its own divergent row from G011.)

## Batch 2026-12-04 ~28:10 JST — G093 re-record accepted
- G093 (6 rows): 未実装 4 + port-only 2. All 4 hkQuaternion canon functions missing with the glam substitution noted per row — the port has NO port-written hkQuaternion code; quaternion math is delegated wholesale to glam::Quat, which is not an element-for-element counterpart; rotation math stays in scope, not 現代化層. Canon quirk transcribed for the axis-angle setter (009240d0): the FOR loop writes axis[i]·sin(half) into all 4 lanes INCLUDING w, then w is overwritten with cos(half). IsNormalized (00924140): prior FUN_008d27a0 flag call, |lenSq−1| < 0.001f, AND with the incoming flag. Matrix→quat (009241c0): Shepperd with transposed accessor m[c][r], substituted by glam::Quat::from_mat3. 00924380: two-call wrapper; the decomp's in-file callee helper is explicitly a shape-only stand-in, so its canon trace is a call-sequence claim (flagged). Port-only candidates: fo3_nif Quaternion::read/to_glam/from_glam (types.rs:154-195), fo3_render sample_quaternion (animation.rs:20-51). Unindexed: FUN_00cf5950_cls::CopyBlock, scaffolding callers FUN_00cb2550_caller()/S00cb2550_caller(...). chunks.tsv's per-file "4" display artifact noted again (canon-index carries 3+1 rows; ledger == index exactly).

## Batch 2026-12-04 ~28:15 JST — G094, G097 re-records accepted
- G094 (3 rows): 未実装 2 + 現代化層 1. The two swept-transform rows stand as 未実装 (00976bf0 writes two floats at int-offsets 19/23 of the swept-transform motion state — the port's only center_of_mass hit is a parsed BhkRigidBody FIELD in fo3_nif/src/blocks/bhk.rs:169, a field not a function, per the standing field≠counterpart rule; 00978230 is a one-call wrapper FUN_00cf1f80((int)(arg1 + 48u), (int)uiValue, (int)arg1), no port wrapper). BOUNDARY CALL ACCEPTED: LoadIntArray (00979c60) → 現代化層 — re-derived from the body it is an hkArray/hkBinaryStream stream-load utility (count read, flag-bit free with tag 0x17, doubling reserve, verbatim per-element reads, return n*4): pure byte movement + capacity management. Per ruling (a) the port never traverses the Havok hkBinaryStream layer for shipped data (no Havok-serialized assets consumed; bhk data is parsed by fo3_nif's own readers) → Havok serialization plumbing, consistent with the G030 hkSerialize boundary. The brief's "expected to stand" note covered the swept-transform integration rows, not this stream utility. Unindexed bodies listed incl. the core swept-transform interpolation math (ReadBlobObject 0x00cf1270, ApplyDelta 0x00cf14a0, UpdateRotationInterpolation 0x00cf1d50, SetMotionState 0x00cf2020) — would-be 未実装 if indexed; reconciliation debt.
- G097 (2 rows): BOTH 未実装, legacy picture confirmed at element level. CheckFloatsFinite (008d2780): FOR(int i = 0;i < count;i++), bits = *(int*)&v, IF((bits & 0x7f800000) == 0x7f800000) writes 0 else 1 as char through the out pointer; wrapper calls it with count=3 — semantic value check, not substrate plumbing, stays in scope. bhkCharacterController forward-obstruction ray sweep (008ec1a0) RE-DERIVED in full: advance = view->advance * DAT_010290b0; range = GetSettingFloat(this) + 4.572055339813232; direction rotated via FUN_00c7f700; per-geometry skip set flags & 0x7f ∈ {4,5,6,7,8,10,11,12,16,17,22,23,24,29,30}; only shape type0c 7/9/11 cast; forward do{...}while(++j < 3) and reverse for(j<3) loops with cumulative input.from.z += advance / input.to.z += advance and per-cast resets (fraction=1.0f, faceIndex=-1, shapeKeys[0]=(unsigned int)-1, flag40=0), hit iff result.fraction < 1.0f. The constant 4.572055339813232 is ABSENT from the entire port tree; fo3_physics/src/rapier/character.rs (137 lines, read in full) wraps rapier's KinematicCharacterController move_shape with no ray sweep, skip set, type filter, or multi-cast. Reconciliation note: helper FUN_00c7f4a0 is separately indexed at 008d2740 under a different file (src/fallout/ai/actor_o2_variant.cpp) — flagged to avoid double-counting.

## Batch 2026-12-04 ~28:20 JST — G091 re-record accepted
- G091 (16 rows): 未実装 14 + 現代化層 1 + データ差異 1 (Havok matrix layouts). Whole-chunk substitution re-verified from both bodies: NO port-authored hkMatrix3/4/6/hkRotation/hkTransform implementation exists; glam (fo3_gamebryo_core re-export, fo3_render call sites) and rapier3d substitute wholesale — recorded as 未実装 per the glam-substitution ruling, never as equivalences. Canon details glam cannot reproduce: 0096c450's transpose zeroing each column's 4th component; 00bbd320's runtime-count norm. BOUNDARY CALL ACCEPTED: 00921af0 (FUN_00cb2ff0 virtual destructor) 旧基準 未実装 → 現代化層 under ruling (b) — default-free dtor lifecycle shell; its elements are CALL this->unk08() and the DAT_012683c0-- live-object counter decrement (middleware lifetime bookkeeping). Attribution mis-binds confirmed from bodies: 007abac0 is a max-weight actor selector (sixth field beating best returns null), 0091db00 is a vtable bridge reinterpreting its float arg as a struct pointer then tail-calling vtable slot 47, 0096d0f0 is a blob build/submit pair — none are matrix functions, none have port counterparts. 12 unindexed bodies listed (incl. RotationRows::FUN_00cb2d90 @fnv 0x00cb2d90 — the quaternion→rotation callee of two checklist rows — IsOrthonormal 0x00cb2e70, ScaleRows 0x00cd4d90, MatNorm).

## Batch 2026-12-04 ~28:25 JST — G067 re-record accepted (long-running lane lands)
- G067 (450 rows, 46 files): 未実装 369 / 現代化層 68 / 中身が違う 13 / PASS 0. NiMain runtime confirmed absent at element level: no NiCamera, no NiCullingProcess, NO FRUSTUM CULLING anywhere in the port (only wgpu cull_mode: None), NiAdditionalGeometryData block not even parsed, NiDevImageConverter absent, NiGeometryData runtime ops absent; NiGPUProgramCache's 29 rows are 現代化層 (runtime-generated D3D cache, never traversed by the port's shipped-data path — ruling (a)).
- Divergent 13 include: billboard modes merged wrongly (canon mode 1 = absolute XZ yaw matrix, mode 5 = Identity reset then absolute XY rotation; port billboard_world merges 1|5 into one Z-yaw delta over the base rotation); NiBound::Update order (canon T + (R*c)*s vs port R*(c*s) + T); alpha sorting (canon sorts by Dot(center, view dir), flag-14 subtracts radius, interface mode uses fog depth, median-of-three QuickSort vs port inline distance_squared descending sort, no accumulator classes); six port NIF reads dropping canon version gates (NiAlphaProperty, NiFogProperty, NiDynamicEffect, NiAVObject, NiNode, NiBillboardNode); BSDismemberSkinInstance partition field split + missing m_ucFlags OR-accumulation; BSSegmentedTriShape discarded byte stored as flags + missing enabled/unk0c/active fixups; NiGeometry material name/extra-data interleaving (port groups them, breaking 2+ material meshes); ConvertRgb565ToRgb888 pure shifts (canon, max 0xf8) vs port bit replication (0xff).
- Reconciliation: NiGeometryData::LoadBinary @fnv 0x00a67ea0 confirmed present in nigeometrydata.cpp with NO canon-index row (its port parse counterpart also lacks all canon version gates); 15 further unindexed bodies across 9 files. Name/body mismatch flagged: IsNotBmpExtension (008592f0) returns true exactly when the extension IS ".bmp" — body treated as evidence.

## Batch 2026-12-04 ~28:30 JST — G101 re-record accepted
- G101 (2 rows): BOTH 現代化層 (legacy 未実装 overturned). 0086da50 ResetVftableAndDeleteCriticalSection: elements are ASN m_pVftable = &DAT_00e2804c; CALL DeleteCriticalSection(this + 0x20D8); ASN m_pVftable = &DAT_00e27f54 — a default-free destructor/lifecycle shell (vtable mechanics + Win32 critical-section teardown, no game-visible values installed) → 現代化層 (allocator internals / destructor lifecycle / threading runtime, ruling (b)). 00a261a0 FUN_00d5e880: entire body is RET 0 with arg0 unread → solver-allocator stub, 現代化層. Port never traverses the Havok allocator layer (Rust standard allocator; rapier3d backend). 12 further bodies in hksolverallocator.cpp are not in this chunk's checklist (GetMemoryStatistics 0x00d5e8c0, CanAllocate 0x00d5e8a0, InitStream 0x00d5e960, Allocate 0x00d5e9b0, Splice 0x00d5ecc0, etc.) — listed for reconciliation to confirm they are claimed by other chunks.

## Batch 2026-12-04 ~28:35 JST — G099, G103, G104 re-records accepted (allocator layer)
- G099 (1 row): 現代化層 1. hksystemmemoryblockserver.cpp's only indexed row (00a80070) is a trivial field getter (RET unk0C, int field at this+0x0C) inside Havok's freelist system-memory block server — installs no game-visible defaults, interprets no shipped data; per ruling (a) the port never traverses the Havok allocator layer. Legacy 未実装 overturned. Unindexed/cross-filed bodies noted (GetBlockSize @fnv 0x00d603f0 etc. are indexed under src/f3staging/f3blk_00d60000_o2.cpp).
- G103 (3 rows): ALL 3 現代化層 (legacy 未実装 overturned). hkmemoryrouter.cpp: F3MemHeap free-with-header (null check → header at data−0x10 → size=header->size+0x10, tag=header->tag, header->magic=0xdeadbeef poison write → FUN_008f6d90(header, size, tag)) and its offset variant — allocator bookkeeping, the poison-magic write is not game-visible computation; FUN_00c85760 = return TlsGetValue(g_dwTlsIndex) — threading runtime. The port's only deadbeef hit is an unrelated save_counter = 0xDEAD_BEEF test constant in fo3_save/tests/roundtrip.rs. Unindexed: AllocateWithHeader 0x00c85690, Owner::ReleaseChildren 0x00c856f0, TargetClass::Clear 0x00c85770, SetThreadLocalValue 0x00c85730.
- G104 (2 rows): BOTH 現代化層 as the coordinator note predicted (legacy 未実装 overturned). hkFreeListMemorySystem ctor (00450e30): ASN m_p00 = &DAT_00dbc94c (vtable address = addressing mechanics), CALL rw->FUN_0059acd0() on the lock subobject at this+0x18, CALL FUN_00cbf1a0() base init — no game-visible default installed, allocator lifecycle shell under ruling (b). 00923010: entire body is RET 1 (parameter unused) — constant-answer virtual stub inside the allocator layer. The 13 unindexed @fnv bodies are described FROM THEIR BODIES in the summary: most are plainly misattributed fragments of an audio/stream record-manager family (shared 0x138-stride record layout, audio-holder allocator, critical sections, string registrations) parked in this Havok file by whole-binary attribution — e.g. 0x00cd0940 is a record-stream flush/reset, 0x00cd0830 a critical-section-guarded slot allocator, 0x00cd1e20 a forwarder inserting a constant 0 argument; 0x00cd0c50 (Destroy) is the deleting-dtor shell over the same base class (FUN_00cbf1a0) as the indexed ctor. Reconciliation must re-home these fragments by body, not by file attribution.

## Batch 2026-12-04 ~28:40 JST — G100, G102, G105, G106 re-records accepted (allocator layer)
- G100 (3 rows): ALL 3 現代化層 (legacy 未実装 overturned). hkmemoryallocator.cpp: ctor whose only element is ASN m_vptr00 = (int)&DAT_010c3b30 (vptr install, default-free lifecycle shell); single-element thunk CALL f2(a2) at vtable+0x08; array-fill helper looping ASN dest[i] = CALL s3(arg, 0) at vtable+0x0C. Unindexed: 0x00cbf280 (Reserve/min-clamp/copy/Commit helper) is explicitly marked "DRAFT ONLY, not compiled, not compared" inside the decomp file itself — flagged with the binary-wins caveat.
- G102 (5 rows): ALL 5 現代化層 (legacy 未実装 overturned). hkthreadmemory.cpp — thread allocator internals; the ctor installs only allocator-internal size-class tables (smallClass 0..0x200, largeClass 0x400..0x2400 step 0x400, limit clamp 0xfffffff), NOT game-visible defaults, so ruling (b) does not keep it in scope (reasoning recorded in-row). GetSizeClass8f threshold chain transcribed (0x8→1 … 0x2000→16, __debugbreak, −1). Discrepancy flagged: 008f6890 reads raw offsets +0xc0/+0x34/+0x38/+0x10 which do NOT match the reconstructed Owner219 struct field offsets in the same file — raw body offsets transcribed as evidence.
- G105 (4 rows): 現代化層 1 + 未実装 3 — the address-vs-value precedent applied precisely. 00424910 (vtable-installing ctor, entire body this->unk00 = (int)&DAT_010c8efc — storing an ADDRESS, lifecycle shell) → 現代化層. 004afa40 (return DAT_01268418) and 00507290 (return g_CBBFD0Value) read a global's VALUE → 未実装 (in scope per the G040 precedent). 00923030 (stdcall returning constant 1, args never read; role not provably purely substrate) → 未実装, conservatively no carve-out. Decomp-internal type discrepancy noted: other units declare FUN_00cbbfc0 as returning a pointer type while this unit declares it int from DAT_01268418 — the ledger records this unit's body as written. 5 unindexed bodies listed (incl. two overloaded 0x00cbc000 memory-statistics formatters).
- G106 (2 rows): BOTH 現代化層 (legacy 未実装 overturned). hkDebugMemorySnapshot leak-diff diagnostic over allocator-internal metadata (Sort both lists; walk both arrays bounded by m_uiBlockCapacity — m_uiBlockCount is never read; zero this-list m_uiSize on exact size match; advance the smaller side) + the hkMemoryBlock/MemoryBlockList layout data row. Interprets no shipped data, produces no game-visible behaviour. Unindexed: hkBufferDD6E::FreeBuffers @fnv 0x00dd6ec0, hkDebugMemorySnapshotQ::Sort @fnv 0x00dd6f20 (the index's "FreeBuffers" hit at 00bfa260 is a different function in hkpcollisiondispatcher.cpp).

## Batch 2026-12-04 ~28:45 JST — G098 re-record accepted (G001–G146 re-record/first-pass set now complete except G068)
- G098 (10 rows): 現代化層 8 + 未実装 1 + port-only 1. The legacy all-9 未実装 does NOT stand: 8 of 9 checklist rows are pure substrate (Havok allocator internals — RDAT chunk emission of allocator state, a v40() forwarder, an empty no-op shell, the hkFreeList teardown shell, hkLargeBlockAllocator::Allocate routing; 00bc4c30 compiler-generated scalar deleting destructor over an empty dtor (ruling (b)); 00594fb0 MSVC secure-SCL std::copy_backward instantiation; 0050a800 rendering-engine internals — BSShader Shader447 pass-list walk emitting 'MANL' tags + InitPasses()). THE ONE IN-SCOPE ROW: 00aae990 stays 未実装 — the NiPSys master-particle-system add-emitter operation (slot table at this+0xa0/0xac/0xb0, −1 sentinel, FUN_00ab7320 dispatch, "DEFAULT: Trying to add an emitter…" not-loaded log); the log string is absent port-side; fo3_render/src/particles.rs is a from-scratch EmitterDef simulation with no slot table/sentinel/log; fo3_nif only parses BSMasterParticleSystem data. ATTRIBUTION NOTE: three checklist functions (0050a800, 00aae990, 00594fb0) are @f3 community-matched bodies MISATTRIBUTED into these allocator files by the decomp — the file-unit ledger records them where the index puts them, bodies govern. ~60 unindexed bodies listed; one honest gap: unindexed @fnv 00d5f890 lay beyond the lane's capped file view and was not transcribed (not a checklist row) — reconciliation item.

## Batch 2026-12-04 ~28:50 JST — G068 re-record accepted (LAST long-running lane; G001–G146 set complete)
- G068 (464 rows: 449 canon + 5 data + 10 port-only): PASS 3 / 中身が違う 6 / 未実装 323 / 現代化層 117 / データ差異 5 / port-only 10 / NOT-YET-READ 0.
- **3 REVOKED PASSes RE-ESTABLISHED at element standard, coordinator spot-checked from the ledger rows (both traces carry full element streams)**: 008181c0 NiSphere::LoadBinary ↔ BoundingSphere::read (center point load then one float radius read, both sides); 00823eb0 NiColor::LoadBinary ↔ Color3::read (three 4-byte float reads r, g, b in order, both sides); 0083faa0 RgbaColor::LoadBinary ↔ Color4::read (four per-component 4-byte reads via the underlying-stream function pointer; the m_uiStreamFlags += accumulation is stream bookkeeping mechanics, the data elements correspond — same class as the standing G060 PASSes). FUNCTION-INVENTORY PASS rises 5 → 8. All 16 revoked legacy PASS VAs now have final element-standard dispositions.
- Systemic port flaw confirmed across the chunk: the port's NIF readers omit EVERY canon version gate and add bounds-check error returns canon lacks — this pattern accounts for all 6 divergent rows (NiObjectNET, NiIntegerExtraData, NiLight, NiMaterialProperty, NiNode ×2). Canon NiNode also DISCARDS the effects list on load; the port stores it.
- KNOWN ITEM verified from the body: canon NiMaterialProperty::LoadBinary never reads ambient/diffuse — the BSVersion≥26 colors land in the specular (+0x1C) / emissive (+0x28) slots, the <26 dummy-color path is also absent from the port, and canon's own SaveBinary DOES write ambient/diffuse (load/save asymmetry in the original).
- Entire families absent: legacy screen-space classes (all 40 nioldscreenspace rows), the shader-constant machinery (NiShaderConstantMap incl. its 136+25 entry tables — data row with the out-of-order Parallax block and shared id 111 — NiShaderFactory, the NSF GPU program cache loader), and most Gamebryo data classes in the chunk. Checklist integrity: one mislabelled VA and one missing row in nioldscreenspace.cpp were caught by the lane's VA-set check and fixed before writing.

## Rule-guard correction (run of 2026-12-04 20:49 JST) — APPLIED ~28:55 JST: PASS evidence in the official ledger
- Finding: the 8 standing PASS rows in FUNCTION-INVENTORY.tsv (00b46590, 008ccb20, 008cc780, 008c1450, 008181c0, 00823eb0, 0083faa0, 007ff810) carried scaffold-era classification memos in their evidence field ("weak-vote singleton; bulk group top-vote=havok", "partA categorized: subsystem havok, tier T2", "vendor/library internal in residual…", "NiStream persistence… [island I0001]") — the chunk ledgers (G007/G060/G062/G068) held the proper both-sides element traces and were accepted, but the sync never carried the evidence across (sync_inventory.py rewrote only the state column).
- Fix: (1) all 8 rows' evidence fields now hold the element trace from their chunk ledger (canon_trace + port_trace + difference, prefixed "canon: … || port: … || difference: …") — verified row by row: every PASS evidence now opens with the canon SIG element stream, and a sweep for PASS rows whose evidence lacks a SIG element returns zero; (2) sync_inventory.py is fixed permanently: it collects PASS evidence from the element-v1 ledger row that supplied the verdict and overwrites the FUNCTION-INVENTORY evidence field on every sync, and it prints a WARNING naming any PASS VA with no element trace behind it (such a PASS is invalid until its chunk is re-recorded). PASS count unchanged at 8; no states changed.

## Batch 2026-12-04 ~29:00 JST — S004 accepted (first S-solo)
- S004 (636 rows: 626 canon + 10 port-only candidates): 中身が違う 11 / 未実装 571 / 現代化層 44 / PASS 0. The file is the TESForm-subclass method layer (record Load/Copy/Compare bodies, default-installing ctors, gameplay methods). The port has essentially NONE of it as functions. The only counterparts are fo3_esm record-data parsers for 11 record types (ARMO, AMMO, BOOK, CONT, CSTY, EXPL, LIGH, LGTM, LVLC, LVLI, CLAS) — and ALL 11 diverge structurally: no canon record-type gate (IF(file->FUN_00448cc0() != <id>) RET false), no base-class load chain (FUN_00454410/FUN_00454240), no TESFile chunk streaming; several canon subrecord tags have no port match arm (ARMO's DATA/DEST/DSTD/EAMT/ENAM/ETYP/MODD/MODS/MOSD/REPL…). NO string literal from any canon body in this file appears anywhere in the port. This is the G042/G051 InitItem/base-load finding confirmed at whole-file scale.
- 現代化層 composition: 3 ??_G scalar deleting dtors + 39 default-free dtor shells + 2 empty ctors. In-scope dtors kept missing where they carry game-visible side effects (004a2090 TESRegionList global refcount/shared-table cleanup, 004a3410 BGSAddonNode RemoveAddonNode, 004b2db0 TESObject owner unlink) — the dtor rule applied by side effect, not by shape. 004bbca0 (NiMatrix3) missing with glam substitution noted. 45 ctor/dtor bodies recovered via mangled-symbol class names (initializer lists carried in the SIG element); mechanical transcription spot-verified (004a0130, 004a0290, 004a2090, 004b90c0). Unindexed: 0x004a0bd0 (inline Color negation), 0x004a8a90 (inline parent accessor), 0x004bc280 (inline light ambient setter).

## Batch 2026-12-04 ~29:05 JST — S002 accepted
- S002 (594 rows): 中身が違う 1 / 未実装 454 / 現代化層 139 / PASS 0. The block is essentially entirely absent from the port. FOUR whole subsystems with no port implementation at all: (1) the BSExtraData family (type-byte ctors 0x35/0x38/0x3a/0x52/0x5f plus Save/Load/Copy/Compare bodies with form-ID/LinkObject resolution); (2) the BackgroundLoader queued-task system — including TESDataHandler::GetNextID (0043bd80) and the TESDataHandler file/record search (0043c730); the port has NO TESDataHandler and no queued task classes in any of its 14 crates; (3) the TES exterior cell grid; (4) the 10,558-byte built-in data init FUN_0043ede0.
- Only divergent row: 00437150 (Camera) — canon returns Vec3(unk10[0..2] * DAT_00db88e8) after the FUN_00432d10()-gated unk10 = unk90 + unk00 refresh; the port's only camera-position function, OrbitCamera::eye_position in fo3_render, is a spherical viewer-orbit formula — no element correspondence.
- Boundary notes: 現代化層 includes the lock-free hash-map family (16 bodies), MSVC std::string stand-ins, smart-pointer refcount ops, lifecycle-shell dtors/ctors, threading runtime (incl. a flagged boundary call on the task-state CAS dispatch 00427340), node-pool allocator internals. Three dtors with game-visible side effects (004307f0, 004310a0, 00439300) kept in scope as 未実装 (side-effect rule). Nine NiMath/Havok-vector rows filed 未実装 with the glam substitution noted. Six unindexed bodies listed (incl. FUN_00428020_emit).

## Batch 2026-12-04 ~29:10 JST — S005 accepted
- S005 (421 rows): 未実装 399 / 現代化層 22 / PASS 0 / divergent 0. The whole game-object method layer in this window (per-form CopyFrom/Compare/Load/ctors for BGSLightingTemplate, TESClimate, TESImageSpace(Modifier), TESLandTexture, TESObjectLAND, TESObjectCELL + anonymous classes) has NO function-level counterpart anywhere — fo3_esm is a generic subrecord parser with zero per-form copy/compare/load methods. The layer is absent, not divergent.
- **Port terrain meshing (fo3_render/src/mesh.rs) is built from OpenMW reference constants (33 verts/side), while canon LAND vertex math (004c9f80) decomposes indices 17-wide** — the port terrain path is NOT derived from canon (same external-source failure class as the Phase-3 CTDA table lesson: external references do not substitute for the original binary's own bodies).
- Image-space grading is CPU modifier functions in canon vs wgpu shaders in the port; rows stay 未実装 with the shader path noted, not claimed as equivalence.
- 現代化層 22 strictly per-function by role (4 compiler-generated deleting dtors, 1 synthesized dtor 004c4e90 — no body text in decomp, member-destruction stream transcribed from the SmartPtrK dtor in the same block, 10 empty lifecycle shells, 4 allocator-only dtors, 1 middleware hash-table dtor, 1 threading-runtime map ctor, 1 pure refcount-decrement). Boundary discipline held: default-installing ctors (type/RGB/climate defaults, FLT_MAX range) and game-visible dtors (incl. TESLandTexture's kObjects.RemoveAll and the 004d4480 Resolve() LinkObject step) kept in scope as missing. Six pure vector-op helpers carry per-row glam-substitution notes, verdicts still missing. Unindexed: DestroyInterpK (block 004c4e90), operator new/new[] + MemoryContext ctor/dtor (block 004c15b0).

## Batch 2026-12-04 ~29:15 JST — S006 accepted
- S006 (460 rows: 457 canon + 1 data + 2 port-only candidates): 未実装 448 / 現代化層 9 / データ差異 1 / PASS 0. The file is the TESObjectCELL/TESObjectREFR LIVE RUNTIME plus ExtraData/accessor glue, NiNode scene-graph ops and a Havok tail. That runtime exists in NO port crate and NO branch tree — the port's nearest code (fo3_esm cell/refr/navm record parsers, viewer cell loader, fo3_nif bhk conversion) is structurally different work, not counterparts. Corroborates G018's wholesale-absence finding at file scale.
- Distinctions filed: 004f4350 runtime TESObjectREFR::Load (TESFile chunk-stream switch over EDID/OBND/40+ X*** chunk IDs) vs port refr.rs subrecord-slice parser — different function; 004e0700 is save-side (TESFile record save), not covered by fo3_save; 004e0160 is an in-game navmesh self-test absent port-wide.
- Boundary calls per function: default-installing ctors kept in scope (004e0580 Cell ctor water=3.4028234663852886e38f/type=0x39/unkDC=0x9f; 004ff260; 004f9970; 004ed400; 004e63f0), game-visible-teardown dtors in scope (004e2fc0, 004f6570), bhkSphereShape ctor 004e9520 in scope (radius × 0.1428767293691635 collision computation; the port only has the reciprocal HAVOK_SCALE=1.0/0.142875 in fo3_nif/src/collision.rs:21 as parsed-data conversion). 現代化層 9 = pure lifecycle shells (5 dtors, deleting dtor 004f0590, dtor shell 004f05b0, empty ctor 004f6400) + the Havok-class ctor 004f0790. Six initial mis-extractions caught and fixed by the lane (VA-hex-embedding helper names, an enum-body grab, a member-ctor grab at 004f6400 — the indexed function is the EMPTY ctor, reclassified 現代化層, verdict changed by the correction).

## Batch 2026-12-04 ~29:20 JST — S001 accepted (largest single file so far: 843 rows)
- S001 (843 rows): 中身が違う 4 / 未実装 760 / 現代化層 79 / PASS 0. **The port has NO BSExtraData/BSExtraDataList system at all** — grep = 0 hits across all 14 port crates in port-main (only a doc comment in branch-p12-arb refr.rs:97). 417 of the 843 functions are that ONE system (typed GetExtra accessors on FUN_0040a4c0, setters, per-type Extra* ctors/IsNotEqual, plus its save/load/fixup functions FUN_004125c0/00412920/00414660/00415080/00417a10/0041b640/00415ff0/00419d30) — a whole missing subsystem carrying per-reference game state, not 417 independent gaps. (This is the runtime layer behind the G011 54-case extra-data serializer divergence: the serializer's object model itself is absent.)
- **MGEF ARBITRATION ADOPTED as instructed**: FUN_004023B0 filed 関数あるが中身が違う — canon uses flags&1 (Hostile) only for attacker attribution; routing is solely by the Recover bit in FUN_006BD020 with no Hostile branch; the port's classify() (fo3_esm/src/effects.rs:95) routes by Hostile first. The row carries full element traces of canon FUN_004023B0, port is_hostile() (mgef.rs:124), and classify(). The S015 lane must adopt the same record for the ValueModifierEffect chain rows.
- Other 3 divergent rows: 00402070 (EFIT stream load vs parse_efit — memset/endian-swap/load-time actorValue override absent), 00403a20 (EFID list load vs EffectListBuilder::push+resolve_effects — no FUN_00454a40 remap, no LinkObject resolution, no hostile count), 004049f0 (MGEF load vs from_record — canon version gate FUN_00448cc0() != 0x10 has no port gate; DATA preset 1.0f and flags &= ~0x200000u mask absent; ESCE resolution absent).
- 現代化層 79 per-function by role (39 ??1 dtors + 8 deleting dtors + lifecycle shells, allocator forwards 00401000/00401010, CRT thunks, BSSpinLock + TLS cache (threading), refcount/smart-pointer mechanics 6, BSString family 6 (Rust String), NiTMap/array containers 6 (Rust Vec/HashMap)). Ctors installing game-visible values (Extra* type bytes, EffectSetting ctor defaults) kept in scope as 未実装. NiMath rows (00409af0, 00409b20) 未実装 with glam substitution noted; ALL byteswap bodies kept in scope (port has zero swap code). Unindexed helpers listed (SwapData, EndianSwap overloads, BSSimpleList::FUN_00421610 — VA lies in S002's window, inline TESFullName74/EffectItemList74 dtors).

## Batch 2026-12-04 ~29:30 JST — S008 accepted (script-function handler block; PICTURE-CHANGING)
- S008 (701 rows: 698 canon + 3 port-only candidates): 中身が違う 288 / 未実装 395 / 現代化層 15 / PASS 0. **Identification was done from the canon binary itself**: the lane extracted the ScriptFunction table @0xF54B78 (568 entries, stride 0x28) and the adjoining console/block table from Fallout3.exe, calibrating the layout against all 130 Phase-3 CTDA entries (ParamInfo = 12-byte {name,type,optional}, count = pack>>16). Result: 496 ScriptFunction handlers (binary-verified name/index/ParamInfo), 137 console commands, 31 script block handlers, 34 unregistered workers/utilities. Reconciliation note: Phase-3's JSON labels the +0x18 slot "compile_fn", but those bodies carry the execute-handler signature and call the param extractor FUN_00517950.
- **The port has NO console at all** — grep "console" returns 0 files across all 14 port-main crates and all 18 branch trees; all 137 console commands + 31 block handlers are 未実装.
- **On the compiled-SCDA path the port models only 40 of 568 function indices** (36 of this chunk's 496 handlers); everything else falls to a seam stub returning Value::Num(0.0) in scda.rs Interpreter::dispatch. Implementations live mainly on the AST path (fo3_script/functions/*.rs, SELF-DESCRIBED as written from GECK Wiki/OpenMW) and the CTDA conditions path, and are observational simplifications — GetDistance returns constant 500.0, GetActorValue defaults to 50.0, HasLoaded3D/GetActorsInHigh return constant 1.0 — hence 287 divergent script rows and 0 PASS. The port FnSpec table also diverges (281 entries vs canon 568; e.g. AddItem canon 3 params vs FnSpec params=[]), recorded per-row. NOTE for the parent: the pre-audit "SCDA 9,992/9,992 differential PASS" claim covered script execution on the tested corpus; at handler-body level the majority of handlers are stubs or observational simplifications — the ledger is now the governing record.
- Borderline calls flagged and accepted as filed: FUN_0053f390 kept in scope (ctor installs sentinel unkC0 = −1) vs FUN_0053dc10 現代化層 (all-zero defaults only). No unindexed canon bodies exist in this chunk (698 markers ↔ 698 checklist VAs exactly); segment-embedded helper-struct member bodies folded into host rows and flagged for reconciliation.

## Batch 2026-12-04 ~29:35 JST — S003 accepted
- S003 (686 rows): 中身が違う 2 / 未実装 656 / 現代化層 28 / PASS 0. This block is the TES form / DataHandler / TESFile RUNTIME CORE, and the port has no form-object runtime at all — it parses ESM/BSA/save/NIF into its own record structs but never materializes canon-style TESForm objects, so 95.6% of the chunk has no counterpart function.
- The 2 divergent rows (real counterparts, element-compared): 00442330 DataHandler::build_file_list vs fo3_esm/src/load_order.rs LoadOrder::discover — canon purges/revalidates the existing TESFile list, scans "*.esm" then "*.esp" via FindFirstFileA, skips zero-size files, sorts by master-group + last-write-time, removes vanished files; the port does one read_dir pass and orders by master-dependency topology + GOTY canonical rank, erroring on unresolvable masters. 00449580 TESFile header load vs fo3_esm/src/records/tes4.rs Tes4Header::from_subrecords — the port extracts the same HEDR/CNAM/SNAM/MAST fields but lacks canon's stream ownership/return codes, DATA-subrecord handling, HEDR nextID fixups (≤0x7ff→0x800; |(index<<24)), flag remapping, and group iteration.
- 現代化層 28 per-function only (5 allocator container dtors/ctors, 22 default-free lifecycle shells, 1 string-member reset ctor). Kept in scope as missing: TESAttributes ctor (installs attribute default 5×7), TESFile/TESForm ctors, dtors with game-visible side effects (00442ed0, 00448970, 0044bbd0, 00455a70, 0045c240). Extraction validated three ways (symbol kind/class check; SIG-shape scan catching 11 call-site fragments; @f3 marker-region containment catching 6 wrong duplicate stand-ins — all re-extracted from symbol-verified definition lines). 29 unindexed bodies physically defined in this file belong to other chunks' VA ranges (004019c0, 00421610, 0061c430, 00c0050a, …) — reconciliation list.

## Batch 2026-12-04 ~29:40 JST — S007 accepted (S001–S008 wave complete)
- S007 (677 rows: 672 canon + 1 data + 4 port-only candidates): 中身が違う 80 / 未実装 540 / 現代化層 40 / NOT-YET-READ 13 (12 functions + the command-table data row) / PASS 0. ZERO PASS in the whole chunk. Where the port implements the same named function, it computes from SNAPSHOTS (ConditionContext fields, vm.locals keys, parsed record structs) instead of the live object graph — hence all divergent, never PASS.
- CTDA condition functions: 207 in this file; 65 identified (mostly by their own debug strings) have port arms in conditions.rs/functions and are ALL divergent; ~130 missing, including named ones the port lacks entirely (GetLockLevel, SameRace/SameSex, GetIsCloudy/GetIsSnowing, GetFatiguePercentage, IsGuard). Canon's FUN_006195d0 debug-log element appears in nearly every canon CTDA body and nowhere in the port.
- TESWeather default weather (FUN_005004b0: cloud texture paths, fog 27852.8f/163840.0f, color tables) exists NOWHERE in the port (constants grepped across port-main and all branch trees). Script SOURCE compiler family (FUN_0051abd0/0051af10/0051c800/0051cec0/0051d140, tokeniser, error reporter) entirely missing — the port parses source to AST only; ExtractParameters/variable resolver/Eval diverge vs scda.rs. Live TESWorldSpace/TESWeather with cell maps and LinkObject resolution, camera paths, impact/texture-set runtime forms, and the console have no counterpart at all.
- The 12 NOT-YET-READ function rows are precisely scoped (constant stubs, the complementary FUN_00477b00 pair, five indistinguishable VATS area/visibility family members, weather-blend FUN_00514880) — each states that resolution requires the canon ScriptFunction table execute-pointer mapping. **That mapping now EXISTS (extracted by the S008 lane from Fallout3.exe @0xF54B78)** — these 12 rows + the command-table data row are resolvable in the reconciliation pass without new acquisition. Moderate-confidence CTDA identifications flagged in the summary (incl. the GetSitting/GetSleeping pair assignment within FUN_00513100/FUN_00513170); one identification error caught and fixed during the pass ("VATS Target Height" belongs to FUN_00514fc0 divergent, not FUN_00514f30 missing).

## Batch 2026-12-04 ~29:45 JST — S012 accepted
- S012 (f3blk_005a0000_o2.cpp; 539 rows: 535 canon + 1 data + 3 port-only candidates): 未実装 494 / 現代化層 41 / データ差異 1 (Kind5ad750/Kind5adc80 enums) / PASS 0 / 中身が違う 0 / NOT-YET-READ 0.
- Picture: this file is the AI PACKAGE runtime (TESPackage + all TES*PackageData classes), the ActorValueInfo registry, the runtime NavMesh/GridMesh, BSTreeNode and BSTempEffect decals — absent WHOLESALE from the port. Near-misses recorded as 未実装 with the distinction, never as equivalences: PACK ESM record parsers vs runtime TESPackage save/load (BLOB tag 0x424c4f4b, BGSSaveFormBuffer); NAVM record parser vs runtime NavMesh TESFile loader ('NVCA'/'NVGD'); Script TESFile chunk loader 005ac0c0 vs fo3_script's pre-parsed records. Only 40/535 canon bodies had ANY port token hit, all coincidental except 005a3000 (reviewed, ruled not a counterpart); no package/AV/NavMesh runtime on any branch tree.
- Adjudications: 現代化層 41 = 20 compiler-generated deleting dtors + 17 default-free lifecycle shells (incl. 4 vtable-install shells) + 3 allocator forwards + 1 TLS-allocator array dtor. Kept in scope per the rulings: all 21 default-installing ctors (NavMesh ctor 005ba8d0 pointOfView(37)/formType=0x43; TESEscortPackageData ctor unk08=200), game-visible-teardown dtors (005a84f0/005afc90/005b3a10/005b0750), and the AV registry accessors 005a2320/2340/2370/2390 — the port's static AV_INDEX_TABLE is DATA, not a function counterpart (port-only candidate filed).
- 6 mis-extractions caught by the lane's own spot-check and re-extracted from the true definitions (005aa800/005a46f0/005b4a00/005bae90/005bb800/005bc9c0). Unindexed helper bodies listed in the summary for the reconciliation pass (operator new/delete inlines, FUN_005a2490, CodexEndian16/32, BSStringT template bodies, IncRef/DecRef helpers, TESPackage::FUN_005a4020, FUN_005b8620, MapA helpers).

## Batch 2026-12-04 ~29:50 JST — S009 accepted
- S009 (f3blk_00540000_o2.cpp; 604 rows: 602 canon + 2 port-only candidates): 未実装 549 / 現代化層 50 / 中身が違う 3 / PASS 0 / NOT-YET-READ 0.
- Picture: the port has NO runtime form-class layer at all — this file is mostly TESForm-subclass runtime members (BGSNote, BGSPerk/entry-points, TESCreature, TESNPC, TESIdleForm, TESQuest, TESRace, IK data, TESAnimGroup, IdleAnimationManager); fo3_esm record parsers are a different input path/function (S006 004f4350 precedent), filed as a port-only candidate. Only 43/602 canon bodies had ANY token hit in the port; 5 scored ≥3, all generic words.
- Script runner exists only in a different architecture: canon Run (00540c50/00540f60) + header reader (005400f0) loop over raw SCDA bytes via FUN_00540270; the port decode()s once into a Stmt tree and executes with pc+if-chain (fo3_script/src/scda.rs) → the chunk's 3 divergent rows, with exact missing elements named (profiling, nested-run guard, 0x1c ref resolution + "Unknown reference object" stop, event-data install, finish call). Supporting pieces (error reporter 00540060, TLS Run wrapper 00541130, State ctor 00540020) missing — no ScriptRunner object anywhere; all 18 branch scda.rs copies cmp-verified identical to port-main.
- PERK ENTRY-POINT EXECUTION SYSTEM entirely absent (00543420 table-driven vararg dispatcher, 00543fd0, siblings); perk.rs only parses records. Script::Load 0055ead0 (TESFile chunk stream SCRO/SCDA/SCHR/…) likewise absent as such vs scpt.rs subrecord parsing.
- Borderline calls recorded in the summary: 00540230 singleton-address accessor → 現代化層 (addressing mechanics, per precedent); 00540020 State ctor kept in-scope missing; ctors 00542700/00543ec0/00547ab0 → 現代化層; dtors 005533f0/00549a90 kept in scope. Decomp defect noted: duplicate `// @f3 0x005491f0` markers (two regions; the ledger uses the line-2014 deleting-destructor body matching the ??_G mangled symbol).

## Batch 2026-12-04 ~29:55 JST — S015 accepted; MGEF arbitration adoption CLOSED
- S015 (f3blk_006a0000_o2.cpp; 551 rows: 546 canon + 5 port-only candidates): 未実装 521 / 中身が違う 6 / 現代化層 19 / PASS 0 / NOT-YET-READ 0.
- **The MGEF arbitration is now adopted on BOTH sides**: all 6 ValueModifierEffect chain rows (ctor FUN_006BC930, Start FUN_006BCC80, Update FUN_006BCDA0, Finish FUN_006BCE80, Apply FUN_006BC590, routing core FUN_006BD020) are filed 関数あるが中身が違う adopting the binary-proven arbitration verbatim — canon routes solely by the Recover bit (SET → +0x398 modifier channel, CLEAR → +0x3A8 damage channel), no Hostile branch anywhere in the chain, Detrimental unread by the routing core; the port's classify() branches Hostile-first with a Detrimental sign rule. Row-specific differing elements named per row (Apply's DAT_00f62bc8/DAT_00f62bd4 split + AV 25..31 fan-out; Start's FUN_006bc860 scaling and kind 7/54 cases; Finish's Recover-gated damage-channel reversal; ctor's value48/unk1c state). Path correction recorded: classify() lives at crates/fo3_esm/src/effects.rs (not records/effects.rs).
- Picture: this whole 128 KB block (ActiveEffect/MagicCaster/magic-projectile/hit-effect runtime + DirectShow music tick) has essentially no runtime counterpart in the port; the only claimed counterpart is the MGEF seam above. fo3_combat/projectile.rs helpers and the non-classify effects.rs functions were examined and filed as port-only candidates, not counterparts. FUN_006BF3A0 (music tick) filed 未実装 rather than 現代化層 because it computes game-visible music-selection state; fo3_viewer audio (rodio) covers dialogue/sound only.
- 現代化層 19 = strictly per-function shells (empty/zero-only ctors, refcount-only shells, container ctor/dtor shells, BSSimpleArray dtor thunk, the 006a30d0 adjustor thunk); ctors/dtors installing game-visible defaults or doing real work (ExtraData type-code ctors, MagicProjectile/MagicBoltProjectile dtors, base ActiveEffect ctor FUN_006A13F0) kept in scope as 未実装.

## Batch 2026-12-04 ~30:00 JST — S013 accepted
- S013 (f3blk_00600000_o2.cpp; 670 rows: 666 canon + 4 port-only candidates): 未実装 579 / 現代化層 87 / PASS 0 / 中身が違う 0 / NOT-YET-READ 0.
- Picture: this staging block (0x00600000–0x0061ffff) is essentially unported as a whole. Four subsystems with no per-function port counterparts: (1) the full pathing/navmesh stack (PathingRequest family incl. save/load via BGSLoadFormBuffer/BGSSaveFormBuffer, PathSmoother, AStarSearch/TeleportDoorSearch, navmesh builders, pathing queues); (2) the TreeLod/terrain-LOD task system (.DTL/.DLODSettings formats, TreeTypes.lst); (3) the InterfaceManager/menu Tile UI layer (tab buttons, 0061fef0 scene-graph setup, 0061bd10 container-card armor/weapon formulas); (4) hundreds of InterfaceManager-global accessors (00619xxx–0061axxx). The port's fo3_navigation is a generic from-observation A* corresponding to NO individual canon function; fo3_ui's ini_registry static table replaces the PrefSetting registration mechanism. `PathingRequest`/`PathSmoother`/`TreeLod` occur NOWHERE in any port tree; all 8 string-bearing canon functions individually verified absent (only hit: "ENGLISH" as an INI default value, not the 0061bd10 function).
- Boundary calls per the rulings: ctors installing game-visible defaults (128.0f/500.0f/2048.0f pathing defaults, 00617ca0 global record table, 00616490 terrain geometry with 4096.0 scale, PrefSetting registration, LOD path-building ctors) and dtors with registry/global side effects (00611190/00614f90/00613740/00608ff0) kept in scope as 未実装; the 87 現代化層 rows are lifecycle shells, deleting dtors (incl. 11 flags-thunks), allocator forwarding (count*36 / count*16), queue-substrate ctors, one memberwise copy assignment — each category named. Flagged judgment call ACCEPTED as filed: 0061b9e0's dtor has no explicit decomp body (compiler-generated, NiPointer member only) → 現代化層 rather than NOT-YET-READ (same class as S015's 006bb880 implicit dtor).

## Batch 2026-12-04 ~30:05 JST — S010 accepted
- S010 (f3blk_00560000_o2.cpp; 427 rows: 425 canon + 2 data): 未実装 384 / 現代化層 41 / データ差異 2 / PASS 0 / 中身が違う 0 / NOT-YET-READ 0.
- Picture: this staging block is almost entirely Bethesda/Gamebryo/Havok RUNTIME internals — dialogue runtime objects (TESTopic/TESResponse/quest info), FaceGen runtime, the runtime Sky/weather family (Sky, Moon, Atmosphere, RainSystem, SkyHelper interpolation), Havok collectors/pools, Ni scene-graph operations. The port implements only the DATA LAYER for these domains (ESM RACE/DIAL/CLMT/WTHR parsing, NIF block parsing, FaceGen morph parsing, generic save byte buffer) — no runtime counterpart functions exist. Substitutions noted per row (rapier↔Havok wholesale, no Sky object, no dialogue runtime, fo3_script's SCDA cache is a different mechanism from FUN_005669e0's ScriptCache).
- Data rows: DAT_00dc2d08 = 0.003921568859368563 and DAT_00dcf7dc = 50.0f filed as データ差異 (binary .rdata constants the port does not carry).
- 現代化層 41 strictly per-function: 9 compiler-generated deleting dtors, 16 default-free dtor lifecycle shells, 4 vtable-reset dtor shells, 6 zero-init ctor shells, 3 allocator internals, 3 Havok-layer-never-traversed. Kept in scope: dtors/ctors with game-visible effects (FUN_00565570 destroying quest TopicInfos, FUN_005697f0/FUN_0056abd0 writing global counters, FUN_00575420 unregistering a Setting, TESRace ctor installing formType=12, Setting-registration ctors, Moon ctor). Unindexed inline helpers (flagSet, LerpF, ClampG, FillColumn5736a0, Rel56b) noted for reconciliation; several ctor/dtor binary sizes far exceed their written decomp bodies (compiler-generated base/member chaining rendered implicitly) — no decomp-vs-binary contradiction found.

## Batch 2026-12-04 ~30:10 JST — S014 accepted
- S014 (f3blk_00620000_o2.cpp; 404 rows): 未実装 377 / 現代化層 27 / PASS 0 / NOT-YET-READ 0.
- Picture: S014 is essentially the ENTIRE Bethesda Tile/Menu class layer (InterfaceManager/MenuMgr, Tile-trait ListView/ListBox/SelectionList families, BarterMenu, ContainerMenu, DialogMenu, ComputersMenu, SurgeryMenu, CharGenMenu, the game Console, CursorManager, DirectInput KeyboardHandler, XInput transition fn). The port has NO function-level counterpart to this layer at all: its UI is (a) fo3_render::ui_xml::MenuRuntime (XML trait evaluator), (b) observation-built state models (viewer dialog/terminal/pipboy/chargen, branch-p12-hud HUD), (c) fo3_ui logic models (barter/container/hacking/lockpick) that implement pricing/transfer/minigame functions belonging to OTHER canon chunks (FUN_0047d610/FUN_0058xxxx), not to any S014 function. The zeros are architectural absence, not wrong formulas.
- Notable: FUN_006211b0 (XInput) — canon computes a 4-state transition (−1/0/1/2) with deadzone 7849, trigger edge logic and an input-blocked gate; the nearest port code XInputStateRaw::is_active is bool-only with STICK_DEADZONE = 8689.0 — differing constant recorded in the row; verdict stays 未実装 since no port function computes the transition value. The Console cluster (incl. ConsoleState FUN_0062b620, 5691 bytes) has no port implementation at all (corroborates S008's no-console finding).
- 現代化層 27 = 5 empty dtors + 2 ??_G deleting dtors + 6 deleting-dtor bodies (flags&1 pool free) + 11 own-member teardown/ownership dtors + 3 default-free ctor shells. Kept in scope: ctors installing game-visible defaults / registering in menu registry DAT_01075bd4 (171-byte family, BarterMenu ctor interning "_Title"/"_Value"/…, ComputersMenu ctor loading "UIHackingFanHumLP", FUN_0062d680's init-list callback pointer) and dtors unregistering from the global registry or clearing game-state globals (16 such dtors) — all filed 未実装; all 32 dtors and 29 ctors read individually. Reconciliation note: 0062b030 is indexed but has no `// @f3` marker (403 markers / 404 functions); its body (Add(text)) was found by name and recorded. No unindexed decomp bodies found.

## Batch 2026-12-04 ~30:15 JST — S016 accepted (PASS spot-checked by the coordinator)
- S016 (f3blk_006c0000_o2.cpp; 450 rows): PASS 1 / 中身が違う 21 / 未実装 385 / 現代化層 43 / NOT-YET-READ 0.
- **PASS 006cd5d0 ↔ fo3_save record.rs::size_class — coordinator spot-check from the ledger row's both traces: canon IF(value<=0xff) RET 0 / IF(value<=0xffff) RET 1 / RET 2 against port IF(len < 0x100) RET 0 / ELIF(len <= 0xFFFF) RET 1 / RET 2 — boundaries equivalent for unsigned values, returns in the same order. STANDS** (FUNCTION-INVENTORY function PASS 8 → 9).
- Picture: the port's fo3_save implements the .fos FILE FORMAT (port-main) plus typed payload models (branch-p12-save), but canon's functions are the live save/load ORCHESTRATION — gather from live forms, resolve formIDs, apply to live state. Every format-level counterpart therefore diverges on the gather/resolve/apply elements, and the runtime layer around the format has no counterpart at all. Only one function in 450 matches operation-for-operation.
- Divergent 21 (all element-named): encode/decode_ref_id (canon's FUN_006cdf40/FUN_006cdfb0 converter-remap elements left to callers by the port); SaveHeader::write/read (live gather + aspect-derived 512/432 screenshot vs stored fields; port adds a version-equality gate canon keeps in FUN_006d40c0 and reads the level field unconditionally where canon gates on version > 0x2f); SaveFile::write/read (modelled serialization vs live orchestration); tagged-count codec (overflow/spacer elements); GlobalPlayerState/GlobalValues/ImageSpaceModifiers encode/decode on branch-p12-save (gridY/gridX read order swapped in port; canon's GetVersion() >= 0xe age gate has no port gate; Skip()/flag gates and startTime recomputation absent); TypedGlobalData dispatch (types 5 and 10 unmodelled); classify_initial_data (branch logic identical, but canon computes FUN_004e68c0/FUN_0043be40 internally, port takes them as parameters); InitialDataBlock encode/decode; ExtraData 0x4D (BLOK framing absent, u24be vs canon's 4-byte FUN_006defa0 remapped writes); radio signal_power/tracker on branch-p12-hud (formula corresponds, per-ref state writes/retune/sounds absent).
- 未実装 385 includes the whole BGSSaveLoadGame runtime/BGSReconstruct family, save naming/enumeration, dialogue MenuTopic runtime, radio state application (006c2180, 3256 bytes — only a doc-comment mention in radio_range.rs), footstep/impact audio, plus accessor-only cases filed per the adjudication lessons (006d5d20/006d4510 exist only as stored header fields; 006d4180 only as the BODY_VERSION constant; 006daa00's 31..=89 range only in comments; 006c9510 — grep CHANGE_ = 0 hits). 現代化層 43 per function (threading runtime 3, scalar deleting dtors 7, all 20 ??1 dtor shells, explicit-dtor wrapper 006d7010, 12 lifecycle/NiTMap-construction ctor shells); game-visible ctors (006cfaf0/006dda40/006c7d10/006c72b0/006c87d0) kept in scope.

## Rule-guard reconciliation 2026-12-04 ~30:20 JST (guard run 21:19 — completed-file counts disagreed)
- Discrepancy: FUNCTION-INVENTORY-BY-FILE.tsv said element-complete 1,196 files; the AUDIT-STATUS rollup said 1,191. The 5 files marked complete only in BY-FILE: src/bshavok/bhkrigidbody_h_unit_od_variant_o2_nood_variant.cpp, src/f3twins/f001_1.cpp, src/f3twins/f002_1.cpp, src/f3twins/f006_0.cpp, src/havok/common/base/types/hkbasetypes.cpp.
- Measured per file (canon-index VA set vs element-v1 ledger rows): ALL FIVE have full function coverage — every canon VA holds a final element verdict. BUT each file also carries exactly ONE NOT-YET-READ data row (VA '-'): G004's hkRigidBodyInfo layout row (port struct is a NIF serialization layout, not the runtime memory layout); G035's f001_1/f002_1 rows (the shared .rdata doubles at 0x00db3698/0x00db36a0/0x00db36a8, values not in the canon text); G036's f006_0 row (contents of the 186 global strings, binary .rdata only); G138's hkbasetypes row (the 256-float table at 0x00e35180..0x00e35580, binary-only). These are the standing binary-.rdata data debts.
- Root cause: sync_inventory.py skipped VA-'-' data rows entirely (its per-file counters never saw the NOT-YET-READ data rows), so its completeness test passed on function coverage alone; rollup.py counted all attributed rows, so the same files failed its zero-NOT-YET-READ condition. Under the charter a file is complete only when EVERY row in it is PASS or a filed divergence, and NOT-YET-READ is a working state, never a final classification — so BY-FILE OVERSTATED and the rollup's reading was correct in substance.
- Fix: BOTH tools now derive file_state from ONE shared measured predicate, stated identically in both sources: a file is element-complete iff (a) every canon-index VA of the file holds a final element-v1 verdict, AND (b) no NOT-YET-READ row of any kind (function or VA-'-' data row) is attributed to the file in element-v1 ledgers. sync_inventory.py now counts NOT-YET-READ data rows per file (file_nyr_data) and tests per-VA verdict coverage (file_vas vs va_verdict); rollup.py now tests per-VA coverage (file_vas vs elem_file_vas) instead of raw attributed row counts (which final-verdict data rows could pad). The 5 files drop to in-progress in BY-FILE until their .rdata data rows resolve; the two ledgers' element-complete counts agree by construction and are verified equal after every sync.
- Addendum (~30:25 JST): the legacy-recorded fallback test was aligned to the same measured form (per-VA legacy coverage + zero legacy NOT-YET-READ rows of any kind) in both tools — it had the same structural drift (BY-FILE 7 vs rollup 3). After alignment: **element-complete 1,193 in BOTH ledgers; legacy-recorded 3 in BOTH ledgers**; all 5 disputed files read in-progress; BY-FILE column sums unchanged (76,825 = 63,681 + 13,144).

## Batch 2026-12-04 ~30:35 JST — S011 accepted with coordinator PASS adjudications (4 of 7 stand)
- S011 (f3blk_00580000_o2.cpp; 499 rows): PASS 4 / 中身が違う 11 / 未実装 343 / 現代化層 140 / NOT-YET-READ 1 (after the spot-check corrections below; the lane claimed PASS 7 / 中身が違う 9).
- **PICTURE-CHANGING: the port's merchant price factors are NOT the canon formulas, despite port comments claiming the listings verbatim.** Canon FUN_00585530 and FUN_005855b0 both compute sqrt(200.0 − min(skill,100)) and multiply that root by the barter mult GMST; the port's merchant_buy_factor/merchant_sell_factor (fo3_ui/src/barter.rs) OMIT the sqrt entirely and instead multiply by ftol_trunc(200.0 − capped), adding a truncation canon never performs. Port barter prices therefore diverge from the original at most skill values.
- PASS adjudications (all 7 claimed rows re-read from both traces by the coordinator): STAND — 00581770 (autocalc skill formula inlined in branch-p12-av derive_autocalc_skills: floor of 2.0×SPECIAL product + ceil of 0.5×Luck product + base, all elements present), 005851e0 (force_lock_chance: integer clamp stream exact), 005854e0 (skill_factors: only exact-commutative two-operand swaps), 005853d0 (speech_failure_disposition: identical stream modulo GMST naming). BOUNCED — 00585020 → 中身が違う (FP summation order: canon ((a + P*b) + E*c) vs port ((E*c + P*b) + a); FP addition is not associative and order is an element under the charter); 00585130 → 中身が違う (canon's coefficient multiplication FUN_00f62334 * a has NO port element — folded away via probe-resolved GMST values 1/11 and a caller-side a = Int − 1 substitution; adjudication rule recorded: an inline construct counts as a counterpart only when its element stream is complete); 00585330 → NOT-YET-READ (streams correspond structurally, but divisor/final constants DAT_00dba730 / DAT_00db7de8 are .rdata doubles not yet binary-verified — joins the standing .rdata extraction debt; returns to PASS on the same trace if they read 100.0/0.5). FUNCTION-INVENTORY standing PASS is now 13 (8 original + S016's 006cd5d0 + these 4).
- Other divergent rows (combat/economy formula cluster, the port's only implemented area in this file): 00583cb0 expected_damage — port drops canon's entire attack-time tail (rate/reload/delay/automatic adjustments and the final division), the perk-hook call FUN_00543420, and the criticalMultiplier factor on the crit term; 00582c90 gun spread — port assembly is an admitted model reading weapon min/max spread fields canon never reads, canon's additive term composition and override-scale elements have no port counterparts; 005830a0 VATS chance — port takes spread radius as a caller input instead of computing the tan/pow geometry, and multiplies grenade target area by an RNG draw where canon uses a GMST constant; 00582b90 filed divergent on a strict reading (canon's pre-clamp element a = v1 > 100.0f ? 100.0f : v1 has no port element) even though outcomes agree for all inputs.
- 現代化層 140 dominated by the MSVC STL instantiation region (0x594xxx–0x596xxx), allocator forwards, smart-pointer plumbing, CRT lifecycle shells. Boundary calls per the rulings: default-installing ctors (005885b0/0059b390/0059fd90) kept in scope as 未実装; Havok shape-class ctor shells → 現代化層 while the Havok-adjacent vector scale 0059fb50 stayed in scope as physics math. 25 checklist functions had no body captured by the @f3-marker parse (00585bc0 has no marker at all); their canon traces were transcribed from the raw decomp segments directly.
## Batch 2026-12-04 ~31:30 JST — G344 accepted; SUCCESSOR DISPATCH ROUND CLOSED (all 66 lanes landed)
- G344 (375 rows over 16 files, NYR 0): 現代化層 211 / 未実装 164. blk_009e0000 (207 rows) is the statically-linked DirectShow BaseClasses/COM middleware region → 現代化層， with 3 in-scope data interpreters carved out as 未実装 (007f50a0 WriteRecordSet + CoCreateInstance caller twins 007f5850/007f58c0). **The blk_00a20000 family (157 rows) is the Gamebryo NiAnimation key-array runtime — key insertion for all key types, TCB tangent math (scalar/Vec3/quaternion log-space), interpolation evaluation, NiStream key load/save, NiFloatInterpolator, NiControllerSequence, sequence manager — entirely absent from the port (154 未実装）**; port animation is only fo3_nif key-group parsing + fo3_render evaluation.
- **ROUND TOTALS (rollup+sync, both ledgers agree): element-complete 1,526/1,712 files; BY-FILE in-progress 185 / legacy-recorded 2 / not-started 0 — every canon file has been touched, only 2 files remain at legacy standard.** FUNCTION-INVENTORY (49,356 rows): PASS 14 / 中身が違う 548 / 未実装 23,629 / 現代化層 23,337 / データ差異 (in element totals) 214 / SPLIT-FOLDED 219 / NOT-YET-READ 1,609 VAs. Element-v1 verdicts cover 76,831 VAs from 435 ledgers; Ghidra supplement 13,144 element / 453 legacy.
- **REMAINING DEBT — complete inventory for the next dispatch round (step 1 is NOT finished):**
  1. Checkpoint continuations: S021 247 rows; G200–G258 44 chunks (218 rows) + 2 G200 trace-tail re-reads (FUN_00d14ef0/FUN_00d16300); G347 301 rows + 7 data rows; G349 349 rows; G351 362 rows; G259–G290 46 file-scope data rows; G345 6 data rows.
  2. Ghidra body-pass debt: H002 334 non-Unwind rows (named CRT/Dinkumware incl. float parse/format + 78 unnamed FUN_); 64 edgeless/no-edge Unwind@ VAs (H006 5, H007 4, H008 4, H016/H017 2, H018 5, H019 7, H022 5, H023 5, H030 3 — incl. the 0136b000 FOSE-identity question — plus H001's 24 unresolvable bodies).
  3. R3 reconciliation wave (not yet dispatched): 6,863 true GAPs + 82 MARKERLESS from audit/coverage-gaps.tsv (assignment source ready); the tiling-entry containment judgement for FUN_00d1fb00/FUN_00d1fe70; S052's 458 unbound ??__E globals; G199's unindexed TestEdgeEdgeContact (inside census scope).
  4. .rdata extraction debt round 2: S023's BSA extension-flag table (DAT_01069244); G346's DAT_011ad900 + g_aucB9B830Table (256 B each); G348's 3 extern tables (DAT_011b09d8, DAT_00f79d30/DAT_00f7abf8, kFilterLayers/kFilterParts); S038's name/value string+float contents behind DAT pointers.
  5. G004 hkRigidBodyInfo layout row — offset-equivalence vs the port's NIF serialization layout, assigned to NIF-chunk reconciliation.
  6. The 2 remaining legacy-recorded files (see BY-FILE) need element re-records; the 453 legacy Ghidra-supplement VAs likewise.
  7. 移植側にのみ存在 candidates (101 element rows) still need the global port-only reconciliation pass.
- Coordinator arbitrations standing from this round: initializer rule (body carries the datum → in scope; no-arg self-registering ctor/status-store → 現代化層）; Havok hkClass/hkTypeInfo reflection registry = 現代化層； Unwind@ evidence standard (name + eh_stub + single edge to bound callee → 現代化層； 3,216 rows flipped mechanically across H002/H003/H008–H011/H022/H023); FUN_00c046e0 is a CRT FP dispatcher, not VATS; FUN_00a14ee0 is one genuine function. Step 2 remains frozen.


## Rule-guard reconciliation 2026-12-04 21:55 JST (guard run 21:49 — aggregate totals disagreed between ledgers)
- Discrepancy at the 21:50 sync snapshot: AUDIT-STATUS element-v1 totals said 現代化層 34,580 / 関数がない未実装 26,390; FUNCTION-INVENTORY-BY-FILE column sums said 現代化層 34,750 (Δ+170) / 未実装 26,391 (Δ+1). (PASS 19 vs 14 was already explained — VA-less data rows — and is not part of this violation.)
- Root cause — the two totals counted different universes, decomposed exactly per verdict as (a) canon-file function rows + (b) canon-file VA-'-' data rows + (c) Ghidra-supplement rows: AUDIT-STATUS published a+b (rollup.py sums per-file counters only), BY-FILE published a+c (per-file function columns + the Ghidra pseudo-row). For 現代化層： b=71, c=241 under the one spelling sync recognized → Δ = c−b = +170. For 未実装： b=1, c=2 → Δ = +1. A second, larger defect sat underneath: H lanes wrote the supplement cfile in TWO spellings, '(ghidra-only)' (245 rows) and 'ghidra-only' (12,658 rows); sync_inventory.py recognized only the parenthesized spelling, so the BY-FILE pseudo-row silently dropped 12,525 現代化層 / 398 NOT-YET-READ supplement verdicts.
- Fix at the source (both tools): rollup.py now counts supplement verdicts (either spelling) into the global element totals and prints the breakdown on the supplement line; sync_inventory.py recognizes both spellings for its pseudo-row and emits one aggregate row '(file-scope data rows - VA-less, all canon files)' carrying the data-row verdicts (PASS 5 / 未実装 1 / 現代化層 71 / データ差異 213 / 移植側にのみ存在 101 / NOT-YET-READ 80), so BY-FILE column sums cover the same universe. Neither fix touches any verdict, the per-VA sync, or the shared completeness predicate.
- Post-fix agreement (verified by re-running rollup.py + sync_inventory.py): AUDIT-STATUS element totals == BY-FILE column sums exactly — PASS 19 / 関数あるが中身が違う 894 / 関数がない未実装 26,556 / 現代化層 47,316 / データ差異 214. FUNCTION-INVENTORY per-VA states unchanged (verified PASS still 14); element-complete still 1,526 files in both ledgers.

## Batch 2026-12-04 21:58 JST — THIRD COORDINATOR takeover; debt dispatch round opened (41 lanes)
- The 21:49 rule-guard correction above was applied FIRST (both ledgers re-synced and verified in exact agreement) before any new dispatch, per the guard-correction order.
- Dispatched against the §31:30 debt inventory: checkpoint continuations (S021 A/B; G351 A/B; G349 A/B; G347 A/B; G200–G258 in 3 grouped lanes incl. the 2 G200 trace-tail re-reads; G259–G290 + G345 data rows; G012; a tail-sweep lane for the scattered S/G singles); Ghidra body-pass (H002 A/B with PROPOSED-verdict arbitration protocol for still-unobtainable bodies; edgeless Unwind@ across H006–H030; H001's 24 bodies incl. the 0136b000 identity question); .rdata round 2 (G346/G348 tables; S023 BSA table + S038 pointed-to contents); S052's 458 unbound ??__E globals; the JUDGE lane (tiling-entry containment FUN_00d1fb00/FUN_00d1fe70, G004 hkRigidBodyInfo layout row, G199 TestEdgeEdgeContact); legacy re-records (G023's f3blk_00860000 file, G024's f3blk_008e0000 file, the 453 legacy Ghidra VAs in 2 lanes); the global port-only reconciliation (disposition report, no ledger); and the R3 reconciliation wave R3-01…R3-14 covering all 6,863 GAPs + 82 MARKERLESS bodies from coverage-gaps.tsv.
- Continuation lanes write ledger-*-cont*.tsv / ledger-R3-*.tsv files; the coordinator merges them into the parent ledgers, spot-checks every claimed PASS from both traces, arbitrates the H002 proposals and the JUDGE items, then re-runs rollup.py + sync_inventory.py per wave.

## Correction 2026-12-04 22:25 JST — rule-guard 22:19 violation: TAIL-sweep value-only PASS revoked
- ledger-TAIL-sweep.tsv VA 00c866b0 (??__Eg_012023d0, Setting-registration dynamic initializer) was recorded PASS on static-table value agreement alone. The canon function's elements — the SettingCtor (0x0043b8a0) call with args ("bFileGoneMessage:TestAllCells", 1) + atexit registration — have NO port-side code; the port holds the values only as a static INI_DEFAULTS table entry (fo3_ui/src/ini_registry.rs:963,1699). A static table holding the values is data, not the function. Verdict corrected at the source row to 関数がない未実装, per the element rule, the S025/S026 precedent, and the standing initializer arbitration (Setting registrations are 関数がない未実装 — cf. S052-globals' 29 Setting rows and the R3-01/R3-02 Setting groups, same ctor family). The value agreement itself (section TestAllCells, key bFileGoneMessage, default 1) is real and is preserved as a data fact in the row's port_trace/difference.
- Sweep: every other ledger landed in this round (34 files — all *-cont* continuation ledgers, R3-01…R3-10, HLEG-A/B, H002-contA/B, H001-cont, H-unwind, JUDGE, RDATA-A/B, G259-data, S052-globals, G012-cont, G023-cont) was scanned for PASS verdicts: zero found. The revoked row was this round's only claimed PASS; no other value-only PASS exists in the round.
- Published totals unaffected: the row landed after the 22:01 sync, so the AUDIT-STATUS / FUNCTION-INVENTORY PASS counts (19 / 14) never included it (confirmed by the 22:19 guard run). The correction is in the source ledger now and flows into the totals at the wave merge (rollup/sync are not re-run mid-wave, since the continuation ledgers are not yet merged into their parents).
- Merge consequence: R3-01's 2 NOT-YET-READ rows for ctor 0x004de2f0 include this same global (??__Eg_012023d0); its body is now decoded (TAIL-sweep canon_trace), so those rows resolve at merge to 関数がない未実装 under the same ruling — not PASS.

## Batch 2026-12-04 ~23:05 JST — FOURTH COORDINATOR: merge + disassembly wave + final re-sync (step-1 closing round)
- **Merge A (coordinator-4)**: all 40 continuation / R3 / reconciliation ledgers folded into the 435 parent ledgers (log: audit/work-merge4/merge-log.txt; sources archived in chunks/merged/). REPLACE-NYR 1,505 / evidence upgrades 427+393 / APPEND 3,848 / DROP-DUP 846; PORTONLY's 62 CLAIMED 移植側にのみ存在 rows withdrawn from their source ledgers; the 0136b000 FOSE row deleted from ledger-H030 AND from FUNCTION-INVENTORY.tsv (non-canon module in a 32-byte .code section, not part of the Fallout3.exe v1.7.0.3 canon); the Ghidra supplement universe is therefore 13,143 (rollup.py / sync_inventory.py constants corrected 13,144 → 13,143). hkClass flip applied exactly 416 times (R3-02 descriptor rows → 現代化層 per the standing hkClass/hkTypeInfo ruling). ARB-G arbitration applied (CONT 43 / PARENT 10). R3-11's FUN_00c046e0 row corrected to the binary body (CRT FP-environment dispatcher, not the staging shader body). rdata-values.md cleaned (items renumbered 1–5, 8=G346, 9=G348, 10=S023, 11=S038; stale recovery placeholders deleted).
- **Keying-integrity ruling (the round's structural finding)**: the R3 lanes keyed GAP records by the staging files' @fnv NAME-TOKEN, which is not the binary entry VA of the named body (independently confirmed by TWIN-1/TWIN-3 from exports metadata and by WAVE-HARD from build/units.json: the f3_decomp generated-header addresses are the decomp project's addressing, not this binary's). At 269 contested VAs the binary holds an 8–21-byte MSVC EH Unwind@ funclet. Disposition, all logged in audit/work-merge4/r3-drops.txt: 2,250 R3 rows whose named body is canon-index-bound at another VA carrying a final record → dropped as duplicates (the bound record governs); 109 funclet-keyed rows with a bound final home → dropped; 160 funclet-keyed rows whose named body has NO bound record → kept as UNBOUND-BODY records re-keyed to va='-' in their file's ledger (21 of them carry the TWIN-2/TWIN-4 body-frame verdict). TWIN arbitration split by frame and was resolved thus: the binary governs each VA's own record (TWIN-1/TWIN-3 frame); TWIN-2/TWIN-4's body judgments stand as the verdicts of the named bodies' own records (at their bound VAs, or in the re-keyed unbound-body records). No parent H record at a funclet VA was flipped by a body-frame decision.
- **Disassembly wave (merge B, log: audit/work-merge4/mergeB-log.txt)**: all 539 held NOT-YET-READ rows plus the 4 uncovered debt rows (H030 ×2, S021, S023) were disassembled from the canon binary (objdump, byte totals == body_size for every CRT-range body). WAVE-H2A1/H2A2/H2B1/H2B2: 334 H002 CRT bodies → all 現代化層. WAVE-HLEGB: 119 → all 現代化層 (incl. the 00c03350/00c04090 atan/cos dispatchers — the staging game-code bodies are VA misassignments). WAVE-H1U: 55 現代化層 (incl. all 37 edgeless Unwind@ funclets — one identical 14-byte guard-bit-clear pattern), 3 関数がない未実装 (BSShaderManager shader-capability classifier cluster 00ad5ba0/0068b860/00ad5d3e), 1 unresolved (below). WAVE-SUPP: 00d8645c/00d9a480 → 現代化層 (CRT _Init_locks init / StringMap dtor on a fixed global), 00aabed0 → 関数がない未実装 (Array remove-at-index with shrink thresholds), 0108ec68 → データ差異 (AFEventTriple default is in the zero-fill tail: exactly {0,0,0}). WAVE-HARD: the 0x004a4a40 ctor group identified as SettingT<INISettingCollection> registrations → 関数がない未実装; the G024 unnamed class identified as the Havok character-controller object (binary corrects the staging +0x354 to +0x350) → 4 rows 関数がない未実装 (superseding ARB-G's NOT-YET-READ on 008e8880, which was expressly ungrounded until the class was identified); g_0126fc10 identified as an MSVC STL stream global → 現代化層; 5 R3-13 VAs are SPLIT-FOLDED into verified host functions; FUN_00c00d1f = _atexit and FUN_00c16549 = _unlock → 現代化層. The wave introduced ZERO new PASS claims.
- **The 4 S052 merge-B conflicts arbitrated wave-wins**: 0126fc10 by positive identification; 0126fb90/0126fc49/0126fc94 because an unidentified body cannot hold a final verdict — R3-02's first-pass 現代化層 yields to two dedicated lanes' non-identification, leaving NOT-YET-READ with full evidence. (Root cause recorded: merge A's S052 dedupe priority final>NYR silently undid the S052-globals NYR overrides for these globals; merge B's wave rows restore the intended state.)
- **REMAINING — exactly 7 NOT-YET-READ rows, each with full disassembly evidence, none force-verdicted**: (1) S052 0126fb90, (2) S052 0126fc49, (3) S052 0126fc94 — globals whose staging ctor address 0x00ec3289 is .rdata inside the TESFlora RTTI region in this binary; all 4,632 atexit-initializer sites and all boundary mov-ecx/call sites scanned, no shared no-arg ctor with exactly 3 callers exists; (4) S052 01267830 — ctor address 0x00c67fe0 is an EH unwind funclet (operator-delete call); the class is a NiStream-derived RegisterThread/task object but the ctor body could not be isolated, so the initializer rule cannot be applied; (5) G350 00dcc3b0 and (6) G351 00de3040 — staging placeholder VAs that are .rdata in this binary (a string / a vtable-shaped pointer table) with zero .text references; resolution requires reconciling the decomp Ghidra project's body dumps against this binary; (7) H001 0068b850 — body fully read (mov al,0x1; ret 0x8) but identity undecidable from the body alone (no callers/callees/anchors); resolution path (identify its referencing vtable/data slot) is recorded in the row.
- **GAP/MARKERLESS universe accounting (6,945 = 6,863 GAP + 82 MARKERLESS)**: R3 filed 6,759 rows → 4,237 kept in the active ledgers + 160 re-keyed unbound-body records + 2,359 dropped as duplicates of bound records (r3-drops.txt) + 2 superseded ??__Eg_012023d0 rows + 1 contained artifact (006b7b30, inside bound entry 006b7a70) = 6,759; plus R3-13's 186 documented skips (bodies indexed in canon after all) = 6,945. Nothing vanished silently: every dropped row is listed with its reason and home VA, and the source ledgers are archived intact in chunks/merged/.
- Step 2 remains frozen. The step-1 completion verdict is stated in the coordinator-4 final report: every row of the inventory universe carries a final classification with element-level records EXCEPT the 7 evidence-carrying NOT-YET-READ rows itemized above.

## Batch 2026-12-04 ~23:40 JST — LAST-AVENUE lane: the 4 remaining S052 rows worked to exhaustion (no verdict changed)
- Scope: the only 4 NOT-YET-READ rows left in the universe (ledger-S052.tsv: globals 0126fb90 / 0126fc49 / 0126fc94 of class token GlobalObjectO2_00ec3289, and 01267830 of class token GlobalObjectO2_00c67fe0). Three avenues remained after the finisher lane; all three are now closed with negative results, appended compactly to each row's difference field as a LAST-AVENUE addendum (pre-edit backup: audit/work-lastavenue/ledger-S052.tsv.bak; scan script: lastavenue-scratch/scan_refs.py). No verdict was forced; all 4 rows stay NOT-YET-READ on strictly more evidence.
- **Avenue 1 — local f3_decomp clone, exhaustive**: build/units.json binds NO GlobalObjectO2 ctor for ANY of the 15 classes in include/original_global_object_initializers_o2.h (sibling classes were identified only through ??__E bodies bound at real F3 addresses — the g_0126fc10 pattern); the 4 globals' ??__E symbols are absent from units.json (all 430 functions of the global_object_initializers_o2 unit are ??__Eg_*; none of the four is among them) and from every unit's symbols map; build/function_index.json is addresses only (0x00ec3289 is not even a function start in it; 0x00c67fe0 appears only as the EH-funclet function start, consistent with the artifact diagnosis); tools/unwind_names.json / verified_eh.json / image_check.json contain none of the tokens; the proposed-names branch and the full git history add nothing (the header exists in a single historical version; neighboring entries in the generated file carry no subsystem comments, only @fnv markers). Pattern confirmed: the class tokens are FNV-twin addresses — f3_decomp is the successor of fnv_decomp (README) and its decorated symbols encode the FNV address of the twin the code was ported from (F3DECOMP-REFERENCE.md §2) — so 0x00ec3289 / 0x00c67fe0 were never F3 addresses.
- **Avenue 2 — public repo (github.com/momusdigital/f3_decomp, origin verified from the clone)**: no releases, no tags, no symbol export of any kind; remote main == local clone HEAD f5bac1b; the proposed-names branch has 5 commits newer than the local fetch (fb08-finished … tier-C partial, tip e0c84b9) but both relevant files are blob-identical at that tip (header 0a012b16, generated cpp fb6edff8 — the same blobs as local), and nistream.cpp's RegisterThread shell is unchanged; f3decomp.com is a progress report linking back to GitHub. The decomp project's Ghidra symbol map is not published anywhere reachable.
- **Avenue 3 — references to the globals in the canon binary** (playercam-work/Fallout3.exe, md5 cca1519163124089e768cfe336c416a5): the four token addresses are not data addresses in this binary at all — 0x0126fb90 / 0x0126fc49 / 0x0126fc94 fall inside .reloc (0x0126a000–0x0136ac00, base-relocation stream bytes) and 0x01267830 falls inside .rsrc (0x0117e000–0x01269c00, resource bytes); a whole-image byte scan finds ZERO occurrences of any of the four values as an immediate or pointer in any section, so there is no referencing code to read and no stored vtable pointer at any of them (the generated file's global names encode FNV-twin addresses exactly as its class tokens do — cf. g_0126fc10, whose real F3 global was found at 0x01179928 by ??__E shape matching).
- **State after this lane**: binary-side and repo-side avenues are exhausted for all 4 rows. They can only move if the f3_decomp Ghidra project's own symbol map (the real F3 ctor bindings for GlobalObjectO2_00ec3289 / GlobalObjectO2_00c67fe0) becomes available. Totals unchanged (no verdict moved): element PASS 19 / 関数あるが中身が違う 911 / 関数がない未実装 28,710 / 現代化層 51,012 / データ差異 286 / 移植側にのみ存在 79 / SPLIT-FOLDED 226 / NOT-YET-READ 4; files element-complete 1,711 / 1,712 (the one incomplete file is src/generated/global_object_initializers_o2.cpp, holding exactly these 4 rows). rollup.py / sync_inventory.py not re-run: no verdict, VA, or row count changed, only difference-field evidence text was appended (ledger re-verified: 928 rows × 8 fields, exactly 4 NOT-YET-READ).

## Global totals (auto-generated by rollup.py — do not hand-edit below this line)

### Element-v1 standard (owner format correction 2026-12-04 19:25 — the only counts that stand)
- Files element-complete: 1711 / 1712
- PASS: 19
- 関数あるが中身が違う: 911
- 関数がない未実装: 28710
- 現代化層: 51012
- 移植側にのみ存在: 79
- データ差異: 286
- NOT-YET-READ: 4
- SPLIT-FOLDED: 226
- Ghidra-only supplement rows (element): 13143 of 13,143 (verdicts included in the totals above: 関数がない未実装 6, 現代化層 12918)

### Legacy standard (pre-correction coarse traces — provisional, re-recording owed)
- Files legacy-recorded: 0 / 1712
- PASS: 11
- 関数あるが中身が違う: 301
- 関数がない未実装: 15779
- 現代化層: 1262
- 移植側にのみ存在: 57
- データ差異: 67
- NOT-YET-READ: 29
- SPLIT-FOLDED: 0
- Ghidra-only supplement rows (legacy): 453 of 13,143

## Per-file rollup (E = element-v1 counts, L = legacy counts)

| canon file | funcs | chunk | E:PASS | E:differs | E:missing | E:現代化層 | L:PASS | L:differs | L:missing | L:現代化層 | L:data-div | L:not-yet-read | state |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| src/NiRenderedTexture.cpp | 6 | G001 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsaudio/bsaudio.cpp | 1 | G002 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsaudio/bsaudiomanager.cpp | 1 | G002 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bscore/bssimplelist_o2_variant.cpp | 1 | G003 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bscore/memorymanager.cpp | 1 | G003 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bshavok/bhkcollisionobject_h_unit_o2_variant.cpp | 6 | G004 | 0 | 0 | 8 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bshavok/bhkrigidbody_h_unit.cpp | 5 | G004 | 0 | 1 | 4 | 0 | 0 | 1 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bshavok/bhkrigidbody_h_unit_od_variant_o2_nood_variant.cpp | 2 | G004 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/bsmain/queuedfiles_o2_variant.cpp | 1 | G005 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsmenu/shader_o2_variant.cpp | 1 | G006 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsmenu/texture.cpp | 1 | G006 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsmenu/tile3d.cpp | 1 | G006 | 0 | 0 | 3 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsmenu/tile_o2_variant.cpp | 1 | G006 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/beamshader.cpp | 6 | G007 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/boltshader.cpp | 9 | G007 | 0 | 0 | 3 | 6 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/boltshaderproperty.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bscubemapcamera.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsdistanttreeshader.cpp | 14 | G007 | 0 | 0 | 3 | 11 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsfadenode.cpp | 20 | G007 | 0 | 0 | 8 | 12 | 0 | 1 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsfadenodeculler.cpp | 3 | G007 | 0 | 0 | 1 | 2 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsfogproperty.cpp | 8 | G007 | 0 | 0 | 2 | 6 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsorderednode.cpp | 6 | G007 | 1 | 1 | 1 | 3 | 0 | 1 | 3 | 0 | 0 | 2 | ELEMENT-COMPLETE |
| src/bsshader/bsrenderedtexture.cpp | 3 | G007 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsrenderstate_h_unit.cpp | 3 | G007 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshader.cpp | 26 | G007 | 0 | 0 | 1 | 25 | 0 | 0 | 26 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderaccumulator.cpp | 32 | G007 | 0 | 0 | 2 | 30 | 0 | 0 | 32 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderbloodsplatter.cpp | 16 | G007 | 0 | 0 | 6 | 10 | 0 | 0 | 16 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderbloodsplatterproperty.cpp | 5 | G007 | 0 | 0 | 3 | 2 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderdata.cpp | 4 | G007 | 0 | 0 | 1 | 3 | 0 | 0 | 4 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderlightingproperty.cpp | 43 | G007 | 0 | 0 | 6 | 37 | 0 | 0 | 43 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadermanager.cpp | 28 | G007 | 0 | 0 | 7 | 21 | 0 | 0 | 28 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadermanager_nogf_variant.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadernolighting.cpp | 20 | G007 | 0 | 0 | 5 | 15 | 0 | 0 | 20 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadernolightingproperty_o2_variant.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderpplightingproperty.cpp | 34 | G007 | 0 | 2 | 8 | 24 | 0 | 2 | 32 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderpplightingproperty_passes_1x.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderproperty.cpp | 22 | G007 | 0 | 0 | 3 | 19 | 0 | 0 | 22 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadersdm.cpp | 3 | G007 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshadertextureset.cpp | 7 | G007 | 0 | 1 | 1 | 5 | 0 | 1 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderutil.cpp | 6 | G007 | 0 | 0 | 1 | 5 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bsshaderutil_decl_variant.cpp | 1 | G007 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/bstexturemanager_o2_variant.cpp | 5 | G007 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/debugshader.cpp | 15 | G007 | 0 | 0 | 1 | 14 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/distantlodshader.cpp | 13 | G007 | 0 | 0 | 0 | 13 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/distantlodshaderproperty.cpp | 4 | G007 | 0 | 0 | 2 | 2 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/geometrydecalshader.cpp | 10 | G007 | 0 | 0 | 1 | 9 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/geometrydecalshaderproperty.cpp | 1 | G007 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffect.cpp | 8 | G007 | 0 | 0 | 2 | 6 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectbloom.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectblur.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectgethit.cpp | 4 | G007 | 0 | 0 | 2 | 2 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffecthdr.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectinterface.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectmap.cpp | 2 | G007 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectmenubg.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectnoise.cpp | 2 | G007 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectradialblur.cpp | 4 | G007 | 0 | 0 | 2 | 2 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectrefraction.cpp | 4 | G007 | 0 | 0 | 1 | 3 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectsunbeams.cpp | 2 | G007 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffecttv.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectvatsscan.cpp | 3 | G007 | 0 | 0 | 1 | 2 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectvolumetricfog.cpp | 1 | G007 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectwaterdisplacement.cpp | 4 | G007 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceeffectwaterfft.cpp | 2 | G007 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespacemanager.cpp | 58 | G008 | 0 | 13 | 37 | 8 | 1 | 12 | 45 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceshaderhdr_h_unit.cpp | 53 | G008 | 0 | 0 | 0 | 53 | 0 | 0 | 53 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceshadermenuunpack.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceshaderparam.cpp | 9 | G008 | 0 | 0 | 0 | 9 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespaceshaderparam_rtm_variant.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/imagespacetexture_o2_variant.cpp | 13 | G008 | 0 | 0 | 0 | 13 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/lighting30shader.cpp | 31 | G008 | 0 | 0 | 10 | 22 | 0 | 0 | 31 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/lighting30shader_od_variant_o2_nood_variant.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/lighting30shaderproperty.cpp | 2 | G008 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/mtrenderingsystem.cpp | 2 | G008 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/mtrenderingsystem_o2_variant.cpp | 13 | G008 | 0 | 0 | 0 | 13 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/particleshader.cpp | 12 | G008 | 0 | 1 | 0 | 11 | 0 | 1 | 11 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bsshader/particleshaderproperty.cpp | 10 | G008 | 0 | 4 | 5 | 1 | 0 | 4 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/precipitationshader.cpp | 12 | G008 | 0 | 0 | 0 | 12 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/shaderbuffer.cpp | 5 | G008 | 0 | 0 | 0 | 6 | 0 | 0 | 5 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bsshader/shaderbuffer_ehsc_variant.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/shadowscenelight.cpp | 20 | G008 | 0 | 0 | 19 | 1 | 0 | 0 | 20 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/shadowscenenode.cpp | 54 | G008 | 0 | 0 | 54 | 1 | 0 | 0 | 54 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/shadowscenenode_h_unit.cpp | 1 | G008 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/skyshader.cpp | 15 | G008 | 0 | 0 | 0 | 15 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/speedtreebillboardshaderproperty.cpp | 4 | G008 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/speedtreefrondshader.cpp | 4 | G008 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/speedtreeleafshader.cpp | 5 | G008 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/speedtreeleafshaderproperty.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/speedtreeshader.cpp | 1 | G008 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/tallgrassgroup.cpp | 3 | G008 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/tallgrassshader.cpp | 23 | G008 | 0 | 0 | 0 | 23 | 0 | 0 | 23 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/tallgrassshaderproperty.cpp | 8 | G008 | 0 | 0 | 6 | 2 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/tileshader.cpp | 18 | G008 | 0 | 0 | 0 | 18 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/tileshaderproperty.cpp | 9 | G008 | 0 | 0 | 0 | 9 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/volumetricfogshader.cpp | 2 | G008 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/watershader.cpp | 12 | G008 | 0 | 0 | 0 | 12 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bsshader/watershaderproperty.cpp | 2 | G008 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/bssystem/archive.cpp | 1 | G009 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/bssystem/console/bsconsolefilecache.cpp | 1 | G010 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/effectsetting_o2_variant.cpp | 1 | G001 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00400000_o2.cpp | 843 | S001 | 0 | 4 | 760 | 79 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00400000_o2_2.cpp | 7 | G011 | 0 | 0 | 6 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00400000_o2_3.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00400000_od.cpp | 1 | G011 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00420000_o2.cpp | 594 | S002 | 0 | 1 | 455 | 139 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00420000_o2_2.cpp | 14 | G011 | 0 | 0 | 9 | 5 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00420000_o2_3.cpp | 2 | G011 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2.cpp | 686 | S003 | 0 | 2 | 656 | 28 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_10.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_2.cpp | 6 | G011 | 0 | 0 | 6 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_3.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_4.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_5.cpp | 2 | G011 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_6.cpp | 2 | G011 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_7.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_8.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_o2_9.cpp | 1 | G011 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00440000_od.cpp | 5 | G011 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00460000_o2.cpp | 391 | G011 | 0 | 2 | 363 | 26 | 0 | 0 | 391 | 0 | 3 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00460000_o2_2.cpp | 14 | G012 | 0 | 0 | 11 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00460000_o2_3.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00480000_o2.cpp | 280 | G012 | 0 | 10 | 210 | 60 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00480000_o2_2.cpp | 2 | G012 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00480000_od.cpp | 1 | G012 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004a0000_o2.cpp | 626 | S004 | 0 | 11 | 573 | 44 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004a0000_o2_2.cpp | 6 | G012 | 0 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004a0000_od.cpp | 2 | G012 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004c0000_o2.cpp | 421 | S005 | 0 | 0 | 400 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004c0000_o2_2.cpp | 12 | G012 | 0 | 1 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_o2.cpp | 457 | S006 | 0 | 0 | 448 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_o2_2.cpp | 5 | G012 | 0 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_o2_3.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_o2_4.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_od.cpp | 3 | G012 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_004e0000_od_2.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2.cpp | 672 | S007 | 0 | 90 | 543 | 40 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_2.cpp | 5 | G012 | 0 | 1 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_3.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_4.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_5.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_6.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_7.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_o2_8.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00500000_od.cpp | 5 | G012 | 0 | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00520000_o2.cpp | 698 | S008 | 0 | 288 | 395 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00520000_o2_2.cpp | 9 | G012 | 0 | 5 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00520000_od.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_o2.cpp | 602 | S009 | 0 | 3 | 549 | 50 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_o2_2.cpp | 4 | G012 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_o2_3.cpp | 2 | G012 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_o2_4.cpp | 3 | G012 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_od.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00540000_od_2.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_o2.cpp | 425 | S010 | 0 | 0 | 384 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_o2_2.cpp | 7 | G012 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_o2_3.cpp | 2 | G012 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_o2_4.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_o2_5.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00560000_od.cpp | 3 | G012 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2.cpp | 499 | S011 | 5 | 11 | 343 | 141 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2_2.cpp | 3 | G012 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2_3.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2_4.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2_5.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_o2_6.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00580000_od.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2.cpp | 535 | S012 | 0 | 0 | 494 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_10.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_11.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_12.cpp | 2 | G012 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_13.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_14.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_15.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_2.cpp | 10 | G012 | 0 | 0 | 8 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_3.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_4.cpp | 2 | G012 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_5.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_6.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_7.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_8.cpp | 2 | G012 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_o2_9.cpp | 1 | G012 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005a0000_od.cpp | 1 | G012 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005c0000_o2.cpp | 347 | G013 | 0 | 9 | 217 | 121 | 0 | 9 | 338 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005c0000_o2_2.cpp | 7 | G013 | 0 | 0 | 6 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005e0000_o2.cpp | 345 | G014 | 0 | 0 | 312 | 33 | 0 | 0 | 345 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005e0000_o2_2.cpp | 6 | G014 | 0 | 0 | 5 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_005e0000_od.cpp | 1 | G014 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00600000_o2.cpp | 666 | S013 | 0 | 0 | 579 | 87 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00600000_o2_2.cpp | 4 | G014 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00600000_o2_3.cpp | 1 | G014 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00600000_o2_4.cpp | 1 | G014 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2.cpp | 404 | S014 | 0 | 0 | 378 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_2.cpp | 2 | G014 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_3.cpp | 2 | G014 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_4.cpp | 2 | G014 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_5.cpp | 2 | G014 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_6.cpp | 1 | G014 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_7.cpp | 1 | G014 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_o2_8.cpp | 1 | G014 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00620000_od.cpp | 2 | G014 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00640000_o2.cpp | 262 | G015 | 0 | 10 | 243 | 9 | 0 | 9 | 253 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00640000_o2_2.cpp | 3 | G015 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00640000_o2_3.cpp | 2 | G015 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00640000_o2_4.cpp | 2 | G015 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00660000_o2.cpp | 380 | G016 | 0 | 0 | 377 | 3 | 0 | 0 | 380 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00660000_o2_2.cpp | 3 | G016 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00660000_o2_3.cpp | 1 | G016 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00680000_o2.cpp | 297 | G017 | 0 | 2 | 295 | 0 | 0 | 2 | 295 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00680000_o2_2.cpp | 2 | G017 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00680000_o2_3.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00680000_o2_4.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00680000_o2_5.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006a0000_o2.cpp | 546 | S015 | 0 | 6 | 521 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006a0000_o2_2.cpp | 5 | G017 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006a0000_od.cpp | 3 | G017 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2.cpp | 450 | S016 | 1 | 21 | 385 | 43 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_2.cpp | 7 | G017 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_3.cpp | 2 | G017 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_4.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_5.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_6.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006c0000_o2_7.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006e0000_o2.cpp | 668 | S017 | 0 | 21 | 619 | 28 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006e0000_o2_2.cpp | 2 | G017 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006e0000_o2_3.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_006e0000_o2_4.cpp | 1 | G017 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00700000_o2.cpp | 189 | G018 | 0 | 0 | 181 | 8 | 0 | 0 | 189 | 0 | 3 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00720000_o2.cpp | 654 | S018 | 0 | 0 | 586 | 68 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00720000_o2_2.cpp | 1 | G018 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00720000_o2_3.cpp | 2 | G018 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00740000_o2.cpp | 287 | G019 | 0 | 0 | 286 | 1 | 0 | 0 | 287 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00740000_o2_2.cpp | 2 | G019 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00740000_o2_3.cpp | 2 | G019 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00760000_o2.cpp | 384 | G020 | 0 | 3 | 381 | 0 | 0 | 3 | 381 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00760000_o2_2.cpp | 3 | G020 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00760000_od.cpp | 1 | G020 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00780000_o2.cpp | 426 | S019 | 0 | 0 | 409 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00780000_o2_2.cpp | 8 | G020 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00780000_od.cpp | 2 | G020 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007a0000_o2.cpp | 426 | S020 | 0 | 0 | 422 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007a0000_o2_2.cpp | 3 | G020 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007a0000_o2_3.cpp | 1 | G020 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007a0000_od.cpp | 3 | G020 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007c0000_o2.cpp | 352 | G021 | 0 | 0 | 352 | 0 | 0 | 0 | 352 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007c0000_o2_2.cpp | 3 | G021 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007c0000_od.cpp | 8 | G021 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007e0000_o2.cpp | 317 | G022 | 0 | 2 | 316 | 1 | 0 | 2 | 315 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007e0000_o2_2.cpp | 6 | G022 | 0 | 0 | 6 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_007e0000_od.cpp | 1 | G022 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00800000_o2.cpp | 3 | G022 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00800000_o2_2.cpp | 1 | G022 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00820000_o2.cpp | 21 | G022 | 0 | 0 | 18 | 3 | 0 | 0 | 21 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00840000_o2.cpp | 33 | G022 | 0 | 0 | 22 | 11 | 0 | 0 | 33 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00860000_o2.cpp | 139 | G023 | 0 | 3 | 10 | 126 | 0 | 1 | 138 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00860000_o2_2.cpp | 3 | G023 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00880000_o2.cpp | 39 | G023 | 0 | 0 | 1 | 38 | 0 | 0 | 39 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00880000_o2_2.cpp | 1 | G023 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00880000_od.cpp | 1 | G023 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008a0000_o2.cpp | 27 | G023 | 0 | 0 | 3 | 25 | 0 | 0 | 27 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008c0000_o2.cpp | 205 | G023 | 0 | 0 | 106 | 99 | 0 | 0 | 205 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008c0000_o2_2.cpp | 2 | G023 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008c0000_od.cpp | 1 | G023 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008e0000_o2.cpp | 221 | G024 | 0 | 3 | 98 | 120 | 0 | 3 | 218 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008e0000_o2_2.cpp | 5 | G024 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008e0000_od.cpp | 1 | G024 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_008e0000_od_2.cpp | 1 | G024 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00900000_o2.cpp | 326 | G025 | 0 | 0 | 171 | 155 | 0 | 0 | 326 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00900000_o2_2.cpp | 2 | G025 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00900000_od.cpp | 4 | G025 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00900000_od_2.cpp | 1 | G025 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_o2.cpp | 322 | G026 | 0 | 0 | 114 | 208 | 0 | 0 | 322 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_o2_2.cpp | 47 | G026 | 0 | 0 | 39 | 8 | 0 | 0 | 47 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_o2_3.cpp | 5 | G026 | 0 | 0 | 4 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_o2_4.cpp | 1 | G026 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_od.cpp | 8 | G026 | 0 | 0 | 6 | 2 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00920000_od_2.cpp | 3 | G026 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00940000_o2.cpp | 360 | G027 | 0 | 0 | 295 | 65 | 0 | 0 | 360 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00940000_o2_2.cpp | 12 | G027 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00940000_o2_3.cpp | 3 | G027 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00940000_od.cpp | 7 | G027 | 0 | 0 | 5 | 2 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00960000_o2.cpp | 163 | G028 | 0 | 0 | 83 | 80 | 0 | 0 | 163 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00960000_o2_2.cpp | 5 | G028 | 0 | 0 | 3 | 2 | 0 | 0 | 5 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00960000_o2_3.cpp | 1 | G028 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00960000_od.cpp | 24 | G028 | 0 | 0 | 21 | 3 | 0 | 0 | 24 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00960000_od_2.cpp | 1 | G028 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00980000_o2.cpp | 218 | G028 | 0 | 0 | 113 | 105 | 0 | 0 | 218 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00980000_o2_2.cpp | 6 | G028 | 0 | 0 | 4 | 2 | 0 | 0 | 6 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00980000_o2_3.cpp | 5 | G028 | 0 | 0 | 1 | 4 | 0 | 0 | 5 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00980000_od.cpp | 13 | G028 | 0 | 0 | 12 | 1 | 0 | 0 | 13 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00980000_od_2.cpp | 2 | G028 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009a0000_o2.cpp | 146 | G029 | 0 | 0 | 52 | 94 | 0 | 0 | 146 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009a0000_o2_2.cpp | 54 | G029 | 0 | 0 | 53 | 1 | 0 | 0 | 54 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009a0000_od.cpp | 11 | G029 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009c0000_o2.cpp | 210 | G029 | 0 | 0 | 141 | 69 | 0 | 0 | 210 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009c0000_o2_2.cpp | 7 | G029 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009c0000_od.cpp | 13 | G029 | 0 | 0 | 13 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009c0000_od_2.cpp | 2 | G029 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_o2.cpp | 219 | G030 | 0 | 0 | 109 | 110 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_o2_2.cpp | 7 | G030 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_od.cpp | 14 | G030 | 0 | 0 | 11 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_od_2.cpp | 6 | G030 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_od_3.cpp | 1 | G030 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_009e0000_od_4.cpp | 1 | G030 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a00000_o2.cpp | 175 | G030 | 0 | 0 | 34 | 141 | 0 | 0 | 161 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a00000_o2_2.cpp | 1 | G030 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a00000_od.cpp | 5 | G030 | 0 | 0 | 5 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a20000_o2.cpp | 120 | G031 | 0 | 0 | 69 | 51 | 0 | 0 | 120 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a20000_o2_2.cpp | 2 | G031 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a20000_od.cpp | 18 | G031 | 0 | 0 | 17 | 1 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a20000_od_2.cpp | 1 | G031 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_o2.cpp | 160 | G031 | 0 | 0 | 125 | 35 | 0 | 0 | 160 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_o2_2.cpp | 1 | G031 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_o2_3.cpp | 47 | G031 | 0 | 0 | 46 | 1 | 0 | 0 | 47 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_o2_4.cpp | 1 | G031 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_od.cpp | 13 | G031 | 0 | 0 | 13 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_od_2.cpp | 2 | G031 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a40000_od_3.cpp | 2 | G031 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a60000_o2.cpp | 142 | G032 | 0 | 0 | 68 | 75 | 0 | 0 | 132 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a60000_o2_2.cpp | 66 | G032 | 0 | 0 | 53 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a60000_o2_3.cpp | 1 | G032 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a60000_od.cpp | 14 | G032 | 0 | 0 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a60000_od_2.cpp | 2 | G032 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a80000_o2.cpp | 152 | G032 | 0 | 0 | 75 | 77 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a80000_o2_2.cpp | 22 | G032 | 0 | 0 | 21 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a80000_o2_3.cpp | 1 | G032 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a80000_o2_4.cpp | 1 | G032 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00a80000_od.cpp | 9 | G032 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00aa0000_o2.cpp | 513 | S021 | 0 | 5 | 486 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00aa0000_o2_2.cpp | 28 | G032 | 0 | 0 | 16 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ac0000_o2.cpp | 41 | G033 | 0 | 1 | 34 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ac0000_o2_2.cpp | 1 | G033 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ae0000_o2.cpp | 32 | G033 | 0 | 0 | 0 | 32 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ae0000_o2_2.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b00000_o2.cpp | 42 | G033 | 0 | 0 | 0 | 42 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b20000_o2.cpp | 22 | G033 | 0 | 0 | 2 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b40000_o2.cpp | 107 | G033 | 0 | 0 | 3 | 104 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b40000_o2_2.cpp | 2 | G033 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b40000_o2_3.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b40000_o2_4.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b40000_o2_5.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b60000_o2.cpp | 20 | G033 | 0 | 0 | 0 | 20 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b60000_o2_2.cpp | 5 | G033 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b80000_o2.cpp | 49 | G033 | 0 | 0 | 31 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00b80000_o2_2.cpp | 1 | G033 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ba0000_o2.cpp | 496 | S022 | 0 | 0 | 338 | 158 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ba0000_o2_2.cpp | 8 | G033 | 0 | 0 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ba0000_o2_3.cpp | 2 | G033 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ba0000_o2_4.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00bc0000_o2.cpp | 606 | S023 | 0 | 8 | 523 | 75 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00bc0000_o2_2.cpp | 5 | G033 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00bc0000_od.cpp | 3 | G033 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00be0000_o2.cpp | 439 | S024 | 0 | 0 | 305 | 134 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00be0000_o2_2.cpp | 6 | G033 | 0 | 0 | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00be0000_o2_3.cpp | 11 | G033 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c00000_o2.cpp | 19 | G033 | 0 | 0 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c00000_o2_2.cpp | 22 | G033 | 0 | 0 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c00000_o2_3.cpp | 36 | G033 | 0 | 0 | 0 | 37 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c00000_od.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c00000_od_2.cpp | 4 | G033 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c20000_o2.cpp | 2 | G033 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c60000_o2.cpp | 2 | G033 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00c80000_o2.cpp | 814 | S025 | 0 | 137 | 677 | 1 | 0 | 137 | 677 | 0 | 5 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ca0000_o2.cpp | 1361 | S026 | 0 | 0 | 1360 | 1 | 0 | 0 | 1361 | 0 | 2 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00cc0000_o2.cpp | 1174 | S027 | 0 | 0 | 33 | 1141 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00ce0000_o2.cpp | 527 | S028 | 0 | 0 | 242 | 285 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00d00000_o2.cpp | 2356 | S029 | 0 | 0 | 0 | 2357 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00d20000_o2.cpp | 2631 | S030 | 0 | 0 | 0 | 2631 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00d40000_o2.cpp | 2644 | S031 | 0 | 0 | 0 | 2645 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00d60000_o2.cpp | 2634 | S032 | 0 | 0 | 0 | 2635 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3blk_00d80000_o2.cpp | 4749 | S033 | 0 | 0 | 2 | 4747 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0042dba0_o2.cpp | 1 | G033 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_004a3cc0_od.cpp | 1 | G033 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_004d5ed0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_004f9a10_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0051ed10_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00555620_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00640b80_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_006d3130_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_006f70e0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0076dbf0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_007c4480_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_007e3780_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00833470_o2.cpp | 1 | G034 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00852f40_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00893d10_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_008d8150_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_008e91c0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_008ea270_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_008fb4e0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00907d50_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0090de30_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009154b0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0091ba60_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009214d0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00925920_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00931ad0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009326c0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00934e80_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0093ed10_od.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00943180_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00955ac0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0095af90_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00962850_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00962a40_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0096bca0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00979390_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0097aa70_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0097dab0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00983070_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00986650_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00987ce0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_0098b4c0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00994580_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00996140_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00996cf0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009a24d0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009a9cb0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009ce380_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_009cfcf0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a48420_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a4b2c0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a559f0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a634a0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a6d290_od.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a6f510_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a77940_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a7e7f0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a7f7b0_od.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a83750_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a87db0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a8be50_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a8c2f0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a8c800_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00a8d350_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00af1dd0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00b11470_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00bbc5b0_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00bc26b0_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00bd2d40_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00bd2e40_o2.cpp | 1 | G034 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3staging/f3iso_00be0550_o2.cpp | 1 | G034 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f000_0.cpp | 500 | S034 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f000_1.cpp | 197 | G035 | 0 | 0 | 0 | 197 | 0 | 0 | 197 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f001_0.cpp | 500 | S035 | 0 | 0 | 0 | 500 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f001_1.cpp | 20 | G035 | 0 | 0 | 0 | 20 | 0 | 0 | 20 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/f3twins/f002_0.cpp | 500 | S036 | 0 | 0 | 0 | 500 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f002_1.cpp | 20 | G035 | 0 | 0 | 0 | 20 | 0 | 0 | 20 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/f3twins/f003_0.cpp | 500 | S037 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f003_1.cpp | 6 | G035 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f004_0.cpp | 422 | S038 | 0 | 0 | 422 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f005_0.cpp | 219 | G036 | 0 | 0 | 219 | 0 | 0 | 0 | 219 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f006_0.cpp | 186 | G036 | 0 | 0 | 0 | 186 | 0 | 0 | 186 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/f3twins/f007_0.cpp | 156 | G037 | 0 | 0 | 0 | 156 | 0 | 0 | 156 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f008_0.cpp | 149 | G037 | 0 | 0 | 0 | 149 | 0 | 0 | 149 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f009_0.cpp | 119 | G037 | 0 | 0 | 0 | 119 | 0 | 0 | 119 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f010_0.cpp | 108 | G038 | 0 | 0 | 0 | 108 | 0 | 0 | 0 | 108 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f011_0.cpp | 105 | G038 | 0 | 0 | 0 | 105 | 0 | 0 | 0 | 105 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f012_0.cpp | 96 | G038 | 0 | 0 | 0 | 96 | 0 | 0 | 0 | 96 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f013_0.cpp | 91 | G038 | 0 | 0 | 0 | 91 | 0 | 0 | 0 | 91 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f014_0.cpp | 71 | G039 | 0 | 0 | 0 | 71 | 0 | 0 | 0 | 71 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f015_0.cpp | 67 | G039 | 0 | 0 | 0 | 67 | 0 | 0 | 0 | 67 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f016_0.cpp | 64 | G039 | 0 | 0 | 0 | 64 | 0 | 0 | 0 | 64 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f017_0.cpp | 62 | G039 | 0 | 0 | 0 | 62 | 0 | 0 | 0 | 62 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f018_0.cpp | 50 | G039 | 0 | 0 | 0 | 50 | 0 | 0 | 0 | 50 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f019_0.cpp | 42 | G039 | 0 | 0 | 0 | 42 | 0 | 0 | 0 | 42 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f020_0.cpp | 40 | G039 | 0 | 0 | 0 | 40 | 0 | 0 | 0 | 40 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f021_0.cpp | 39 | G039 | 0 | 0 | 0 | 39 | 0 | 0 | 0 | 39 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f022_0.cpp | 37 | G040 | 0 | 0 | 0 | 37 | 0 | 0 | 0 | 37 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f023_0.cpp | 36 | G040 | 0 | 0 | 0 | 36 | 0 | 0 | 0 | 36 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f024_0.cpp | 35 | G040 | 0 | 0 | 0 | 35 | 0 | 0 | 0 | 35 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f025_0.cpp | 23 | G040 | 0 | 0 | 23 | 0 | 0 | 0 | 0 | 23 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f026_0.cpp | 20 | G040 | 0 | 0 | 0 | 20 | 0 | 0 | 0 | 20 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f027_0.cpp | 20 | G040 | 0 | 0 | 0 | 20 | 0 | 0 | 0 | 20 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f028_0.cpp | 19 | G040 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | 19 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f029_0.cpp | 17 | G040 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | 17 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f030_0.cpp | 16 | G040 | 0 | 0 | 0 | 16 | 0 | 0 | 0 | 16 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f031_0.cpp | 15 | G040 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 15 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f032_0.cpp | 14 | G040 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 14 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f033_0.cpp | 14 | G040 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 14 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f034_0.cpp | 14 | G040 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 14 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f035_0.cpp | 12 | G040 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 12 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f036_0.cpp | 11 | G040 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f037_0.cpp | 10 | G040 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f038_0.cpp | 10 | G040 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f039_0.cpp | 10 | G040 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/f040_0.cpp | 10 | G040 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_0.cpp | 500 | S039 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_1.cpp | 500 | S040 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_10.cpp | 500 | S041 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_11.cpp | 500 | S042 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_12.cpp | 425 | S043 | 0 | 0 | 0 | 426 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_2.cpp | 500 | S044 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_3.cpp | 500 | S045 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_4.cpp | 500 | S046 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_5.cpp | 500 | S047 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_6.cpp | 500 | S048 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_7.cpp | 500 | S049 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_8.cpp | 500 | S050 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/fdc_9.cpp | 500 | S051 | 0 | 0 | 0 | 501 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_00.cpp | 64 | G040 | 0 | 0 | 8 | 56 | 0 | 0 | 0 | 64 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_01.cpp | 52 | G041 | 0 | 0 | 47 | 5 | 0 | 0 | 52 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_02.cpp | 9 | G041 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_03.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_04.cpp | 4 | G041 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_05.cpp | 16 | G041 | 0 | 0 | 4 | 12 | 0 | 0 | 16 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_06.cpp | 28 | G041 | 0 | 0 | 22 | 6 | 0 | 0 | 28 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_07.cpp | 24 | G041 | 0 | 0 | 12 | 12 | 0 | 0 | 24 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_08.cpp | 3 | G041 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_09.cpp | 6 | G041 | 0 | 0 | 6 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_10.cpp | 12 | G041 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_11.cpp | 18 | G041 | 0 | 0 | 14 | 4 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_12.cpp | 18 | G041 | 0 | 0 | 10 | 8 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_13.cpp | 16 | G041 | 0 | 0 | 6 | 10 | 0 | 0 | 16 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_14.cpp | 6 | G041 | 0 | 0 | 2 | 5 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_16.cpp | 2 | G041 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_17.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_18.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_19.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_20.cpp | 10 | G041 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_21.cpp | 2 | G041 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_22.cpp | 2 | G041 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_23.cpp | 3 | G041 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_24.cpp | 5 | G041 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_25.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_26.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_27.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_28.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_29.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_30.cpp | 9 | G041 | 0 | 0 | 6 | 3 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060551_31.cpp | 18 | G041 | 0 | 0 | 15 | 3 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_32.cpp | 8 | G041 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_33.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_34.cpp | 5 | G041 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_35.cpp | 18 | G041 | 0 | 0 | 18 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_36.cpp | 35 | G041 | 0 | 0 | 25 | 10 | 0 | 0 | 35 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_37.cpp | 35 | G041 | 0 | 0 | 25 | 10 | 0 | 0 | 35 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_38.cpp | 13 | G041 | 0 | 0 | 11 | 2 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_39.cpp | 2 | G041 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_40.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_41.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_42.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_43.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_44.cpp | 3 | G041 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_45.cpp | 9 | G041 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_46.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_47.cpp | 2 | G041 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_48.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_49.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_50.cpp | 9 | G041 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_51.cpp | 4 | G041 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_52.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_53.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_54.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_55.cpp | 1 | G041 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_56.cpp | 4 | G042 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_57.cpp | 2 | G042 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060552_58.cpp | 3 | G042 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_00.cpp | 11 | G042 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_01.cpp | 2 | G042 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_02.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_03.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_04.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_05.cpp | 6 | G042 | 0 | 0 | 5 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_06.cpp | 11 | G042 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_07.cpp | 5 | G042 | 0 | 0 | 2 | 3 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_08.cpp | 1 | G042 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_09.cpp | 2 | G042 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_10.cpp | 3 | G042 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_11.cpp | 11 | G042 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_12.cpp | 5 | G042 | 0 | 0 | 3 | 2 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_13.cpp | 3 | G042 | 0 | 0 | 2 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_14.cpp | 3 | G042 | 0 | 0 | 1 | 2 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_15.cpp | 5 | G042 | 0 | 0 | 3 | 2 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_16.cpp | 1 | G042 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_17.cpp | 2 | G042 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_18.cpp | 3 | G042 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060602_19.cpp | 11 | G042 | 0 | 0 | 4 | 7 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060603_00.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060612_00.cpp | 174 | G042 | 0 | 0 | 10 | 164 | 0 | 0 | 174 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060612_01.cpp | 27 | G042 | 0 | 0 | 7 | 20 | 0 | 0 | 27 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060633_00.cpp | 6 | G042 | 0 | 0 | 6 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060633_01.cpp | 7 | G042 | 0 | 0 | 6 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060633_02.cpp | 13 | G042 | 0 | 0 | 9 | 4 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060634_00.cpp | 14 | G042 | 0 | 0 | 0 | 14 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_00.cpp | 4 | G042 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_01.cpp | 3 | G042 | 0 | 0 | 2 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_02.cpp | 7 | G042 | 0 | 0 | 4 | 3 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_03.cpp | 3 | G042 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_04.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_05.cpp | 1 | G042 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_06.cpp | 2 | G042 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_07.cpp | 6 | G042 | 0 | 1 | 2 | 3 | 0 | 2 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060712_08.cpp | 6 | G042 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060714_00.cpp | 4 | G042 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/f3twins/small_11060714_01.cpp | 3 | G042 | 0 | 0 | 0 | 10 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/actor_o2_nood_variant.cpp | 5 | G043 | 0 | 0 | 10 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/actor_o2_nood_variant_rtm_variant.cpp | 2 | G043 | 0 | 0 | 4 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/actor_o2_variant.cpp | 28 | G043 | 0 | 0 | 26 | 12 | 0 | 0 | 28 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/ailineartaskthreadmanager.cpp | 1 | G043 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/baseprocess.cpp | 1 | G043 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/combat/combatprocedureattackmelee.cpp | 1 | G044 | 0 | 0 | 3 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/combat/explosion_o2_nood_variant.cpp | 2 | G044 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/combat/explosion_o2_variant.cpp | 2 | G044 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/combat/missileprojectile_o2_variant.cpp | 1 | G044 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/combatcontroller.cpp | 1 | G043 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/creature.cpp | 1 | G043 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/creature_o2_variant.cpp | 2 | G043 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/middlehighprocess.cpp | 1 | G043 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/middlehighprocess_o2_variant.cpp | 1 | G043 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/movement/detailedactorpathhandler_o2_variant.cpp | 1 | G045 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/processlists.cpp | 1 | G043 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/ai/spectatorpackage.cpp | 1 | G043 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/forenderedmenu_o2_variant.cpp | 1 | G046 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/fovatseffectmanager.cpp | 1 | G046 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/hotkeyswheel.cpp | 1 | G046 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/interface.cpp | 2 | G046 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/interface_o2_variant.cpp | 3 | G046 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/interfacemanager.cpp | 1 | G046 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/interfacemanager_o2_variant.cpp | 2 | G046 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/menus/chargenmenu.cpp | 1 | G047 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/menus/computersmenu.cpp | 1 | G047 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/menus/containermenu.cpp | 1 | G047 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/interface/menus/levelupmenu.cpp | 2 | G047 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/magic/bhktelekinesislistener_o2_variant.cpp | 1 | G048 | 0 | 0 | 1 | 1 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout/magic/magicboltprojectile_o2_variant.cpp | 1 | G048 | 0 | 0 | 4 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout/misc/calendar.cpp | 1 | G049 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/misc/main.cpp | 3 | G049 | 0 | 0 | 4 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/misc/main_o2_variant.cpp | 1 | G049 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/misc/saveload/bgssaveloadfile.cpp | 1 | G050 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout/misc/scenegraph.cpp | 1 | G049 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsaddonnode_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsconstructibleobject_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsdecalmanager.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsdehydration.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsexplosion_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsheadpart_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgspickupputdownsounds.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsplaceablewater_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsprojectile_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsragdoll_o2_variant.cpp | 2 | G051 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgsstaticcollection_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgstalkingactivator_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bgstextureset_o2_variant.cpp | 4 | G051 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bipedanim_o2_variant.cpp | 2 | G051 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/bsanimgroupsequence.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/distant terrain system/bgsdistanttreeblock_o2_nood_variant.cpp | 1 | G052 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/distant terrain system/bgsdistanttreeblock_o2_variant.cpp | 1 | G052 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/extradatalist_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/extradataobjects_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/facegen/bsfacegenmanager_o2_variant.cpp | 3 | G053 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/facegen/bsfacegenninode.cpp | 1 | G053 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/globalfunc_o2_variant.cpp | 22 | G051 | 0 | 0 | 17 | 6 | 0 | 0 | 22 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/havok/foislandactivationlistener_o2_variant.cpp | 1 | G054 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/havok/testraplistener_o2_variant.cpp | 3 | G054 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/magic/alchemyitem_o2_variant.cpp | 2 | G055 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/magic/effectitem.cpp | 1 | G055 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/magic/ingredientitem_o2_variant.cpp | 1 | G055 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/modelloader_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/pathfinding/navmesh_util.cpp | 1 | G056 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/pathfinding/navmeshobstaclemanager_o2_variant.cpp | 1 | G056 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/pathfinding/pathingrequest_o2_variant.cpp | 1 | G056 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/sky/sky.cpp | 1 | G057 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/speedtree/bstreemanager_o2_variant.cpp | 1 | G058 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/speedtree/bstreemodel_o2_nood_nogf_variant.cpp | 1 | G058 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/speedtree/bstreenode_o2_variant.cpp | 20 | G058 | 0 | 0 | 12 | 8 | 0 | 0 | 20 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tempeffects/bstempeffectgeometrydecal_o2_variant.cpp | 2 | G059 | 0 | 0 | 5 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tes_o2_variant.cpp | 3 | G051 | 0 | 0 | 3 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesaiform_o2_variant.cpp | 3 | G051 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesammo_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tescreature_o2_variant.cpp | 7 | G051 | 0 | 0 | 0 | 7 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesdescription_o2_variant.cpp | 2 | G051 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesflora_o2_variant.cpp | 2 | G051 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesgrass_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesidleform_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesimagespacemodifier.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesland_iso_variant.cpp | 4 | G051 | 0 | 0 | 1 | 3 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/teslevcharacter_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/teslight_o2_variant.cpp | 2 | G051 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesmodel_o2_variant.cpp | 2 | G051 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesnpc_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectanio_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectarma_o2_variant.cpp | 3 | G051 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectcell_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectrefr.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectrefr_o2_nood_variant.cpp | 2 | G051 | 0 | 0 | 3 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectrefr_o2_variant.cpp | 47 | G051 | 0 | 0 | 35 | 14 | 0 | 0 | 47 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectstat_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesobjectweap_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesproduceform.cpp | 2 | G051 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesscript_ctx_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesscriptcompiler.cpp | 1 | G051 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesscriptfunctions_o2_variant.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesscriptrunmanager.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesspelllist_o2_variant.cpp | 3 | G051 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesvalueform.cpp | 14 | G051 | 0 | 0 | 0 | 14 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/teswater_o2_variant.cpp | 1 | G051 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/fallout_shared/tesworldspace.cpp | 1 | G051 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsanimnote.cpp | 15 | G060 | 0 | 0 | 13 | 2 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsanimnotelistener.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsblendtreadtransfinterpolator.cpp | 11 | G060 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsfrustumfovcontroller.cpp | 9 | G060 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsgrabiknote.cpp | 10 | G060 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bslookiknote.cpp | 10 | G060 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsmultitargettreadtransfcontroller.cpp | 19 | G060 | 0 | 0 | 15 | 4 | 0 | 0 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsmultitargettreadtransfcontroller_ehsc_noehsc_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bsrotaccumtransfinterpolator.cpp | 10 | G060 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bstreadtransfinterpolator.cpp | 10 | G060 | 0 | 0 | 8 | 2 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bstreadtransfinterpolator_decl_variant_ehsc_noehsc_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/bstreadtransfinterpolator_noehsc_variant.cpp | 1 | G060 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niactormanager.cpp | 2 | G060 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nialphacontroller.cpp | 7 | G060 | 0 | 0 | 6 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nianimationkey.cpp | 2 | G060 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nianimationsdm.cpp | 2 | G060 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendaccumtransforminterpolator.cpp | 19 | G060 | 0 | 0 | 17 | 2 | 0 | 0 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendaccumtransforminterpolator_decl_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendboolinterpolator.cpp | 13 | G060 | 0 | 4 | 8 | 1 | 0 | 2 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendcolorinterpolator.cpp | 11 | G060 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendfloatinterpolator.cpp | 12 | G060 | 0 | 4 | 8 | 0 | 0 | 2 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendinterpolator.cpp | 19 | G060 | 0 | 1 | 16 | 2 | 0 | 1 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendinterpolator_ehsc_noehsc_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendinterpolator_noehsc_variant.cpp | 3 | G060 | 0 | 1 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendpoint3interpolator.cpp | 13 | G060 | 0 | 3 | 9 | 1 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendquaternioninterpolator.cpp | 9 | G060 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendtransforminterpolator.cpp | 9 | G060 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niblendtransforminterpolator_decl_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibonelodcontroller.cpp | 18 | G060 | 0 | 0 | 15 | 3 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibooldata.cpp | 7 | G060 | 0 | 1 | 6 | 0 | 0 | 1 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niboolinterpcontroller.cpp | 4 | G060 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niboolinterpolator.cpp | 15 | G060 | 0 | 2 | 13 | 0 | 0 | 1 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niboolinterpolator_noehsc_variant.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niboolkey.cpp | 3 | G060 | 0 | 1 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibooltimelineinterpolator.cpp | 11 | G060 | 0 | 1 | 9 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinebasisdata.cpp | 9 | G060 | 1 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinecolorinterpolator.cpp | 12 | G060 | 0 | 0 | 12 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinecompcolorinterpolator.cpp | 9 | G060 | 0 | 0 | 8 | 1 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinecompfloatinterpolator.cpp | 8 | G060 | 0 | 2 | 6 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinecomppoint3interpolator.cpp | 6 | G060 | 0 | 3 | 3 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinecomptransforminterpolator.cpp | 9 | G060 | 0 | 2 | 6 | 1 | 0 | 1 | 7 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinedata.cpp | 7 | G060 | 1 | 3 | 2 | 1 | 0 | 1 | 4 | 0 | 0 | 2 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinefloatinterpolator.cpp | 10 | G060 | 0 | 0 | 8 | 2 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplineinterpolator.cpp | 10 | G060 | 0 | 0 | 9 | 1 | 0 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinepoint3interpolator.cpp | 11 | G060 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nibsplinetransforminterpolator.cpp | 15 | G060 | 0 | 2 | 12 | 1 | 0 | 1 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicolordata.cpp | 9 | G060 | 0 | 2 | 6 | 1 | 0 | 2 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicolorextradatacontroller.cpp | 8 | G060 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicolorinterpolator.cpp | 16 | G060 | 0 | 1 | 15 | 0 | 0 | 1 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicolorkey.cpp | 1 | G060 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollermanager.cpp | 39 | G061 | 0 | 1 | 35 | 3 | 0 | 1 | 38 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollersequence.cpp | 51 | G061 | 2 | 5 | 46 | 0 | 2 | 5 | 46 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_fpfast_noehsc_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_h_unit.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_noehsc_variant.cpp | 3 | G061 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_rtm_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nieulerrotkey.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niextradatacontroller.cpp | 8 | G061 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niflipcontroller.cpp | 19 | G061 | 0 | 0 | 19 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatcontroller.cpp | 10 | G061 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatdata.cpp | 10 | G061 | 0 | 1 | 9 | 0 | 0 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatextradatacontroller.cpp | 8 | G061 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatinterpcontroller.cpp | 4 | G061 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatinterpolator.cpp | 17 | G061 | 0 | 2 | 15 | 0 | 0 | 2 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatkey.cpp | 7 | G061 | 0 | 2 | 5 | 0 | 0 | 2 | 5 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatsextradatacontroller.cpp | 9 | G061 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nifloatsextradatapoint3controller.cpp | 7 | G061 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller.cpp | 36 | G061 | 0 | 1 | 35 | 0 | 0 | 1 | 35 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_h_unit.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_noehsc_variant.cpp | 1 | G061 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_od_variant_o2_nood_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorpherupdatetask.cpp | 9 | G061 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nigeommorpherupdatetask_ehsc_noehsc_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niinterpcontroller.cpp | 4 | G061 | 0 | 1 | 3 | 0 | 0 | 1 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niinterpolator.cpp | 3 | G061 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nikeybasedinterpolator_o2_variant.cpp | 5 | G061 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nikeyframemanager_o2_variant.cpp | 7 | G061 | 0 | 0 | 6 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nilightcolorcontroller.cpp | 10 | G061 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nilightdimmercontroller.cpp | 7 | G061 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nilookatcontroller.cpp | 10 | G061 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nilookatinterpolator.cpp | 18 | G061 | 0 | 0 | 18 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nilookatinterpolator_noehsc_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nimaterialcolorcontroller.cpp | 11 | G061 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nimorphdata.cpp | 13 | G061 | 0 | 0 | 13 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nimorphdata_noehsc_variant.cpp | 1 | G061 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nimultitargettransformcontroller.cpp | 21 | G061 | 0 | 0 | 20 | 1 | 0 | 0 | 21 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nimultitargettransformcontroller_noehsc_variant.cpp | 2 | G061 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nioldanimationconverter.cpp | 3 | G061 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nipathcontroller.cpp | 18 | G061 | 0 | 0 | 18 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nipathinterpolator.cpp | 25 | G061 | 1 | 4 | 20 | 1 | 1 | 4 | 21 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nipathinterpolator_noehsc_variant.cpp | 1 | G061 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nipoint3interpcontroller.cpp | 3 | G061 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nipoint3interpolator.cpp | 23 | G061 | 0 | 2 | 21 | 0 | 0 | 2 | 21 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niposdata.cpp | 10 | G061 | 0 | 1 | 9 | 0 | 0 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niposkey.cpp | 4 | G061 | 0 | 3 | 1 | 0 | 0 | 3 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niquaternioninterpolator.cpp | 12 | G062 | 0 | 1 | 10 | 1 | 0 | 1 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niquattransform.cpp | 8 | G062 | 0 | 1 | 7 | 0 | 0 | 1 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niquattransform_h_unit.cpp | 1 | G062 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nirollcontroller.cpp | 10 | G062 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nirotdata.cpp | 11 | G062 | 0 | 1 | 9 | 1 | 0 | 1 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nirotkey.cpp | 4 | G062 | 1 | 1 | 2 | 0 | 0 | 1 | 2 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nisequence.cpp | 5 | G062 | 0 | 1 | 3 | 1 | 0 | 1 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nisingleinterpcontroller.cpp | 19 | G062 | 0 | 1 | 18 | 0 | 0 | 0 | 17 | 0 | 0 | 2 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nistringpalette.cpp | 7 | G062 | 2 | 1 | 4 | 1 | 1 | 1 | 5 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitextkey.cpp | 2 | G062 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitextkeyextradata.cpp | 10 | G062 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitextkeyextradata_noehsc_variant.cpp | 2 | G062 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitexturetransformcontroller.cpp | 18 | G062 | 0 | 0 | 18 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitransformcontroller_o2_nood_variant.cpp | 4 | G062 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitransformcontroller_o2_variant.cpp | 13 | G062 | 0 | 2 | 10 | 1 | 0 | 2 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitransformdata.cpp | 17 | G062 | 0 | 2 | 15 | 0 | 0 | 2 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitransformdata_h_unit.cpp | 1 | G062 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/nitransforminterpolator.cpp | 26 | G062 | 0 | 2 | 25 | 0 | 0 | 2 | 24 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niuvcontroller.cpp | 18 | G062 | 0 | 0 | 16 | 2 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niuvdata.cpp | 8 | G062 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nianimation/niviscontroller.cpp | 9 | G062 | 0 | 2 | 7 | 0 | 0 | 2 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niboundingvolume.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nibox.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niboxbv.cpp | 20 | G063 | 0 | 0 | 21 | 0 | 0 | 0 | 17 | 0 | 0 | 3 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niboxcapsuleintersector.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niboxsphereintersector.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicapsulebv.cpp | 21 | G063 | 0 | 0 | 22 | 0 | 0 | 0 | 20 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicapsulecapsuleintersector.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicapsulesphereintersector.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicapsuletriintersector.cpp | 1 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicollisiondata.cpp | 21 | G063 | 0 | 0 | 26 | 1 | 0 | 0 | 21 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicollisiontraversals.cpp | 10 | G063 | 0 | 0 | 11 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nicollisionutils.cpp | 1 | G063 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nihalfspacebv.cpp | 23 | G063 | 0 | 0 | 24 | 0 | 0 | 0 | 22 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niintersector.cpp | 6 | G063 | 0 | 0 | 6 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niobbleaf.cpp | 11 | G063 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niobbnode.cpp | 10 | G063 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niobbox.cpp | 5 | G063 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niobbroot.cpp | 4 | G063 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nipick.cpp | 9 | G063 | 0 | 0 | 12 | 2 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nisegment.cpp | 1 | G063 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nispherebv.cpp | 17 | G063 | 0 | 0 | 19 | 1 | 0 | 0 | 16 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nispheretriintersector.cpp | 1 | G063 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/nitrigon.cpp | 1 | G063 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niunionbv.cpp | 3 | G063 | 0 | 0 | 3 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niunionbv_o2_noo1_nooy_noehsc_variant.cpp | 1 | G063 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niunionbv_o2_noo1_nooy_variant.cpp | 7 | G063 | 0 | 0 | 7 | 1 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niunionbv_o2_noo1_variant.cpp | 1 | G063 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nicollision/niunionbv_o2_ob1_noo1_variant.cpp | 2 | G063 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/console/nid3dshaderprogramcreator_console.cpp | 2 | G064 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/console/nid3dshaderprogramcreatorasm_console.cpp | 2 | G064 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoledirect3dtexture.cpp | 3 | G065 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoleerror.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoleerrorshader.cpp | 3 | G065 | 0 | 0 | 0 | 4 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolefragmentshader.cpp | 20 | G065 | 0 | 0 | 0 | 29 | 0 | 0 | 20 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoleibmanager.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolepersistentsrctexturerendererdata.cpp | 65 | G065 | 0 | 0 | 0 | 78 | 0 | 0 | 65 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolepixelformat.cpp | 1 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderer.cpp | 185 | G065 | 0 | 4 | 2 | 222 | 0 | 0 | 184 | 0 | 1 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderer_decl_variant.cpp | 1 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderer_h_unit.cpp | 2 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderer_noehsc_variant.cpp | 1 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderer_rtm_variant.cpp | 4 | G065 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderersdm.cpp | 4 | G065 | 0 | 0 | 0 | 5 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderstate.cpp | 2 | G065 | 0 | 0 | 0 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolerenderstate_h_unit.cpp | 1 | G065 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoleshaderdeclaration.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsoletexturedata.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niconsolevbmanager.cpp | 7 | G065 | 0 | 0 | 0 | 7 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3ddefaultshader.cpp | 10 | G065 | 0 | 0 | 0 | 12 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dgeometrygroupmanager.cpp | 12 | G065 | 0 | 0 | 0 | 12 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dgpuprogramcache.cpp | 13 | G065 | 0 | 0 | 0 | 16 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dhlslpixelshader.cpp | 4 | G065 | 0 | 0 | 0 | 6 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dhlslvertexshader.cpp | 6 | G065 | 0 | 0 | 0 | 9 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpass.cpp | 45 | G065 | 0 | 0 | 0 | 61 | 0 | 0 | 45 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpass_h_unit.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpass_noehsc_variant.cpp | 2 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpass_od_variant_o2_nood_variant.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpass_rtm_variant.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpixelshader.cpp | 2 | G065 | 0 | 0 | 0 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpixelshader_o2_noo1_nooy_variant.cpp | 4 | G065 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dpixelshader_o2_noo1_variant.cpp | 2 | G065 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3drenderstategroup.cpp | 12 | G065 | 0 | 0 | 0 | 12 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshader.cpp | 26 | G065 | 0 | 0 | 0 | 32 | 0 | 0 | 26 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderconstantmanager.cpp | 1 | G065 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderconstantmap.cpp | 33 | G066 | 0 | 0 | 0 | 37 | 0 | 0 | 33 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderdeclaration.cpp | 2 | G066 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderfactory.cpp | 38 | G066 | 0 | 0 | 0 | 47 | 0 | 0 | 38 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderfactory_noehsc_variant.cpp | 1 | G066 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderinterface.cpp | 11 | G066 | 0 | 0 | 0 | 11 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderprogram.cpp | 2 | G066 | 0 | 0 | 0 | 4 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderprogramcreatorasm.cpp | 6 | G066 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderprogramcreatorhlsl.cpp | 37 | G066 | 0 | 0 | 0 | 44 | 0 | 0 | 37 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderprogramcreatorobj.cpp | 2 | G066 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dshaderprogramfactory.cpp | 23 | G066 | 0 | 0 | 0 | 27 | 0 | 0 | 23 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dutility.cpp | 2 | G066 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nid3dvertexshader.cpp | 3 | G066 | 0 | 0 | 0 | 4 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nidynamicgeometrygroup.cpp | 15 | G066 | 0 | 0 | 0 | 17 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nigeometrybufferdata.cpp | 7 | G066 | 0 | 0 | 0 | 8 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nigeometrygroup.cpp | 6 | G066 | 0 | 0 | 0 | 7 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nistaticgeometrygroup.cpp | 10 | G066 | 0 | 0 | 0 | 14 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/niunsharedgeometrygroup.cpp | 7 | G066 | 0 | 0 | 0 | 8 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niconsolerenderer/nivbset.cpp | 8 | G066 | 0 | 0 | 0 | 8 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/bsdismemberskininstance_o2_variant.cpp | 6 | G067 | 0 | 1 | 5 | 0 | 0 | 1 | 5 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/bspackedadditionalgeometrydata.cpp | 4 | G067 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/bsresizabletrishape.cpp | 11 | G067 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/bssegmentedtrishape.cpp | 10 | G067 | 0 | 2 | 7 | 1 | 0 | 1 | 9 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/bstexturepalette.cpp | 5 | G067 | 0 | 0 | 5 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/niavobject_console.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nibound_console.cpp | 8 | G071 | 0 | 1 | 2 | 5 | 0 | 1 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nigeometrygroupmanager.cpp | 2 | G071 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp | 15 | G071 | 0 | 5 | 10 | 0 | 0 | 5 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nimatrix3_h_unit.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nipixeldata_console.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nipoint3_console.cpp | 2 | G071 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nipoint3_h_unit.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nitransform_h_unit.cpp | 1 | G071 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nitrishapedata_console.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/console/nitristripsdata_console.cpp | 1 | G071 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/ni2dbuffer.cpp | 6 | G067 | 0 | 0 | 2 | 4 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niaccumulator.cpp | 2 | G067 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niadditionalgeometrydata_o2_variant.cpp | 18 | G067 | 0 | 0 | 15 | 3 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nialphaaccumulator.cpp | 15 | G067 | 0 | 0 | 13 | 2 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nialphaproperty.cpp | 12 | G067 | 0 | 1 | 11 | 0 | 1 | 1 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niambientlight.cpp | 4 | G067 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niavobject.cpp | 38 | G067 | 0 | 2 | 35 | 1 | 0 | 2 | 36 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niavobjectpalette.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibacktofrontaccumulator.cpp | 9 | G067 | 0 | 0 | 7 | 2 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibillboardnode_o2_nood_variant.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibillboardnode_o2_variant.cpp | 12 | G067 | 0 | 2 | 10 | 0 | 0 | 2 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibinaryextradata.cpp | 8 | G067 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibooleanextradata.cpp | 8 | G067 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibound.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibound_h_unit.cpp | 1 | G067 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nibspnode.cpp | 11 | G067 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicamera.cpp | 22 | G067 | 0 | 0 | 21 | 1 | 0 | 0 | 22 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicollisionobject.cpp | 10 | G067 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicolor.cpp | 3 | G067 | 0 | 0 | 3 | 0 | 1 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicolorextradata.cpp | 5 | G067 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicullingprocess.cpp | 7 | G067 | 0 | 0 | 5 | 2 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nicullingproperty.cpp | 7 | G067 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niddsreader.cpp | 23 | G067 | 0 | 1 | 20 | 2 | 0 | 0 | 23 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niddsreader_decl_variant.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nidefaultavobjectpalette.cpp | 14 | G067 | 0 | 0 | 11 | 3 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nidepthstencilbuffer.cpp | 2 | G067 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nidevimageconverter.cpp | 33 | G067 | 0 | 0 | 31 | 2 | 0 | 0 | 33 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nidirectionallight.cpp | 8 | G067 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niditherproperty.cpp | 2 | G067 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nidynamiceffect.cpp | 6 | G067 | 0 | 1 | 4 | 1 | 0 | 1 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niextradata.cpp | 13 | G067 | 0 | 0 | 11 | 2 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nifixedstring_h_unit.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nifloatextradata.cpp | 5 | G067 | 0 | 0 | 4 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nifloatsextradata.cpp | 8 | G067 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nifogproperty.cpp | 10 | G067 | 0 | 1 | 9 | 0 | 1 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nifrustum.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nigeometry.cpp | 23 | G067 | 0 | 1 | 22 | 1 | 0 | 1 | 22 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nigeometrydata.cpp | 32 | G067 | 0 | 0 | 29 | 3 | 1 | 0 | 32 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niglobalstringtable.cpp | 1 | G067 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niglobalstringtable_o2_variant.cpp | 1 | G067 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nigpuprogramcache.cpp | 29 | G067 | 0 | 0 | 0 | 31 | 0 | 0 | 29 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nigpuprogramcache_rtm_variant.cpp | 1 | G068 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niimageconverter.cpp | 13 | G068 | 0 | 0 | 12 | 1 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niintegerextradata.cpp | 6 | G068 | 0 | 1 | 4 | 1 | 0 | 1 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niintegersextradata_o2_variant.cpp | 8 | G068 | 0 | 0 | 6 | 2 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nilight.cpp | 10 | G068 | 0 | 1 | 6 | 3 | 0 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nilines.cpp | 7 | G068 | 0 | 0 | 6 | 2 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nilinesdata.cpp | 6 | G068 | 0 | 0 | 5 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niloddata.cpp | 5 | G068 | 0 | 0 | 3 | 2 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nilodnode.cpp | 15 | G068 | 0 | 0 | 12 | 3 | 0 | 0 | 15 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimainsdm.cpp | 4 | G068 | 0 | 0 | 1 | 3 | 0 | 0 | 4 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimaterial.cpp | 6 | G068 | 0 | 0 | 3 | 3 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimateriallibrary.cpp | 1 | G068 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimaterialproperty.cpp | 8 | G068 | 0 | 1 | 5 | 2 | 0 | 1 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimaterialresource.cpp | 5 | G068 | 0 | 0 | 4 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nimath.cpp | 1 | G068 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/ninifimagereader.cpp | 6 | G068 | 0 | 0 | 3 | 3 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/ninode.cpp | 35 | G068 | 0 | 2 | 31 | 2 | 0 | 1 | 34 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niobjectnet.cpp | 23 | G068 | 0 | 1 | 17 | 5 | 0 | 1 | 22 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nioldscreenspace.cpp | 40 | G068 | 0 | 0 | 19 | 21 | 0 | 0 | 40 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipalette.cpp | 10 | G068 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niparticlemeshes.cpp | 12 | G068 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niparticlemeshesdata.cpp | 12 | G068 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niparticles.cpp | 5 | G068 | 0 | 0 | 4 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niparticlesdata.cpp | 14 | G068 | 0 | 0 | 13 | 1 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipersistentsrctexturerendererdata.cpp | 10 | G068 | 0 | 0 | 8 | 4 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipixeldata.cpp | 12 | G068 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipixelformat.cpp | 4 | G068 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipixelformat_h_unit.cpp | 3 | G068 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niplane.cpp | 3 | G068 | 1 | 0 | 3 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipoint2.cpp | 2 | G068 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipoint3.cpp | 4 | G068 | 1 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipointlight.cpp | 11 | G068 | 0 | 0 | 8 | 3 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niproperty.cpp | 3 | G068 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nipropertystate.cpp | 1 | G068 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niquaternion.cpp | 15 | G068 | 1 | 0 | 14 | 0 | 0 | 0 | 14 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirangeloddata.cpp | 16 | G068 | 0 | 0 | 14 | 2 | 0 | 0 | 16 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirefobject.cpp | 1 | G068 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirenderedcubemap.cpp | 6 | G068 | 0 | 0 | 0 | 7 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirenderer.cpp | 4 | G068 | 0 | 0 | 1 | 3 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirendertargetgroup.cpp | 19 | G068 | 0 | 0 | 0 | 21 | 0 | 0 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nirtti.cpp | 2 | G068 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niscmextradata.cpp | 2 | G068 | 0 | 0 | 1 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niscreenelements_o2_variant.cpp | 4 | G068 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niscreenelementsdata.cpp | 8 | G068 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niscreenloddata.cpp | 16 | G068 | 0 | 0 | 14 | 2 | 0 | 0 | 16 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niscreentexture.cpp | 12 | G068 | 0 | 0 | 10 | 2 | 0 | 0 | 12 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishadeproperty.cpp | 7 | G068 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishader.cpp | 9 | G068 | 0 | 0 | 8 | 1 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderconstantmap.cpp | 8 | G068 | 0 | 0 | 8 | 0 | 0 | 0 | 8 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderconstantmapentry_h_unit.cpp | 1 | G068 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderdeclaration.cpp | 2 | G068 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderfactory.cpp | 8 | G068 | 0 | 0 | 4 | 5 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderlibrary.cpp | 1 | G068 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nishaderlibrarydesc.cpp | 2 | G068 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nisingleshadermaterial.cpp | 8 | G069 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nisingleshadermateriallibrary.cpp | 8 | G069 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niskindata.cpp | 11 | G069 | 0 | 1 | 10 | 0 | 0 | 1 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niskininstance.cpp | 8 | G069 | 0 | 1 | 7 | 0 | 0 | 1 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niskinpartition.cpp | 35 | G069 | 0 | 1 | 32 | 2 | 0 | 1 | 34 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niskinpartition_decl_variant.cpp | 1 | G069 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niskinpartition_noehsc_variant.cpp | 1 | G069 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nismartpointer_h_unit.cpp | 3 | G069 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nisortadjustnode.cpp | 8 | G069 | 0 | 0 | 7 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nisourcecubemap.cpp | 13 | G069 | 0 | 0 | 12 | 1 | 0 | 0 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nisourcetexture.cpp | 2 | G069 | 0 | 0 | 1 | 1 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nispecularproperty.cpp | 2 | G069 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nispotlight.cpp | 11 | G069 | 0 | 0 | 9 | 2 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nistencilproperty_o2_variant.cpp | 10 | G069 | 0 | 1 | 9 | 0 | 0 | 1 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nistream.cpp | 76 | G069 | 0 | 4 | 70 | 5 | 0 | 4 | 72 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nistring.cpp | 4 | G069 | 0 | 0 | 0 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nistringextradata.cpp | 9 | G069 | 0 | 1 | 7 | 1 | 0 | 1 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nistringsextradata.cpp | 9 | G069 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niswitchnode.cpp | 20 | G069 | 0 | 0 | 19 | 1 | 0 | 0 | 20 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niswitchstringextradata.cpp | 10 | G069 | 0 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitarray_h_unit_o2_variant.cpp | 5 | G069 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitcollection_h_unit.cpp | 1 | G069 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitexture.cpp | 14 | G069 | 0 | 0 | 12 | 2 | 0 | 0 | 14 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitexturecodec.cpp | 1 | G069 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitextureeffect.cpp | 18 | G069 | 0 | 0 | 18 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitexturetransform.cpp | 2 | G069 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitexturingproperty.cpp | 40 | G069 | 0 | 0 | 35 | 6 | 0 | 0 | 40 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitfixedstringmap_h_unit.cpp | 3 | G069 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitimecontroller.cpp | 20 | G069 | 0 | 1 | 19 | 0 | 0 | 1 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitlargearray_h_unit.cpp | 1 | G069 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitmapbase_h_unit.cpp | 6 | G069 | 0 | 0 | 0 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitpointerlistbase_h_unit.cpp | 2 | G069 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitpool_h_unit.cpp | 1 | G069 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitransform.cpp | 4 | G069 | 0 | 0 | 5 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitribasedgeom.cpp | 1 | G069 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitribasedgeom_iso_variant.cpp | 8 | G069 | 0 | 0 | 5 | 3 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitribasedgeomdata.cpp | 7 | G069 | 0 | 1 | 4 | 2 | 0 | 0 | 6 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitrishape.cpp | 11 | G069 | 0 | 0 | 7 | 4 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitrishapedata.cpp | 14 | G069 | 0 | 1 | 11 | 2 | 0 | 1 | 13 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitrishapedynamicdata.cpp | 10 | G069 | 0 | 0 | 9 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitristrips.cpp | 7 | G069 | 0 | 0 | 5 | 2 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitristripsdata_o2_nood_variant.cpp | 2 | G069 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitristripsdata_o2_variant.cpp | 12 | G069 | 0 | 1 | 10 | 1 | 0 | 1 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitristripsdynamicdata.cpp | 11 | G069 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitset_h_unit.cpp | 2 | G070 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nitstringmap_h_unit.cpp | 3 | G070 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nivectorextradata.cpp | 4 | G070 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nivertexcolorproperty.cpp | 7 | G070 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nivertweightsextradata.cpp | 4 | G070 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/niviewerstrings.cpp | 11 | G070 | 0 | 0 | 11 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nimain/nizbufferproperty.cpp | 11 | G070 | 0 | 0 | 10 | 1 | 0 | 0 | 11 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/bsstripparticlesystem.cpp | 8 | G072 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp | 21 | G072 | 0 | 3 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp | 16 | G072 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nimeshpsysdata.cpp | 16 | G072 | 0 | 0 | 16 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp | 3 | G072 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/niparticlesystem.cpp | 24 | G072 | 0 | 2 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/niparticlesystem_h_unit.cpp | 1 | G072 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysagedeathmodifier.cpp | 13 | G072 | 0 | 3 | 13 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysairfieldairfrictionctlr.cpp | 8 | G072 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysairfieldinheritvelocityctlr.cpp | 3 | G072 | 0 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysairfieldmodifier.cpp | 13 | G072 | 0 | 0 | 12 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysairfieldspreadctlr.cpp | 1 | G072 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysbombmodifier.cpp | 7 | G072 | 0 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysboundupdatemodifier.cpp | 9 | G072 | 0 | 1 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysboundupdatemodifier_h_unit.cpp | 1 | G072 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysboxemitter.cpp | 13 | G072 | 0 | 4 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyscollider.cpp | 11 | G072 | 0 | 3 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyscollidermanager.cpp | 10 | G072 | 0 | 2 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyscolormodifier.cpp | 8 | G072 | 0 | 0 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyscylinderemitter.cpp | 7 | G072 | 0 | 3 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysdata_o2_variant.cpp | 15 | G072 | 0 | 3 | 13 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysdragfieldmodifier.cpp | 9 | G072 | 0 | 0 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysdragmodifier.cpp | 7 | G072 | 0 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitter.cpp | 6 | G072 | 0 | 3 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterctlr.cpp | 34 | G072 | 0 | 3 | 34 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterctlrdata.cpp | 7 | G072 | 0 | 0 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterdeclinationctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterdeclinationvarctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterinitialradiusctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterlifespanctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterplanaranglectlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterplanaranglevarctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysemitterspeedctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysfieldattenuationctlr.cpp | 2 | G072 | 0 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysfieldmagnitudectlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysfieldmaxdistancectlr.cpp | 2 | G072 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysfieldmodifier.cpp | 6 | G072 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysgravityfieldmodifier.cpp | 9 | G072 | 0 | 0 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysgravitymodifier.cpp | 9 | G072 | 0 | 3 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysgravitystrengthctlr.cpp | 2 | G072 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysgrowfademodifier.cpp | 7 | G072 | 0 | 4 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysinitialrotanglectlr.cpp | 2 | G072 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysinitialrotanglevarctlr.cpp | 3 | G072 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysinitialrotspeedctlr.cpp | 1 | G072 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysinitialrotspeedvarctlr.cpp | 3 | G072 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmeshemitter.cpp | 28 | G072 | 0 | 8 | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp | 16 | G072 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifier.cpp | 10 | G072 | 0 | 2 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifieractivectlr.cpp | 11 | G072 | 0 | 0 | 11 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifierboolctlr_o2_nood_variant.cpp | 1 | G072 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifierboolctlr_o2_variant.cpp | 3 | G072 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifierctlr.cpp | 9 | G072 | 0 | 2 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysmodifierfloatctlr.cpp | 4 | G072 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysplanarcollider.cpp | 12 | G072 | 0 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyspositionmodifier.cpp | 7 | G072 | 0 | 4 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysradialfieldmodifier.cpp | 7 | G072 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysradialfieldmodifier_od_variant_o2_gs_nood_nogs_variant.cpp | 1 | G072 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysradialfieldmodifier_rtm_variant.cpp | 1 | G073 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysresetonloopctlr.cpp | 8 | G073 | 0 | 0 | 7 | 3 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysspawnmodifier.cpp | 12 | G073 | 0 | 5 | 6 | 2 | 0 | 2 | 7 | 0 | 0 | 3 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyssphereemitter.cpp | 9 | G073 | 0 | 3 | 5 | 2 | 0 | 3 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsyssphericalcollider.cpp | 13 | G073 | 0 | 5 | 9 | 1 | 0 | 5 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysturbulencefieldmodifier.cpp | 8 | G073 | 0 | 0 | 8 | 1 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysupdatectlr.cpp | 7 | G073 | 0 | 0 | 5 | 4 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysupdatetask.cpp | 8 | G073 | 0 | 0 | 5 | 6 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysupdatetask_noehsc_variant.cpp | 1 | G073 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysvolumeemitter.cpp | 8 | G073 | 0 | 0 | 8 | 2 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysvortexfieldmodifier.cpp | 10 | G073 | 0 | 0 | 8 | 2 | 0 | 0 | 10 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/niparticle/nipsysvortexfieldmodifier_od_variant_o2_nood_variant.cpp | 1 | G073 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/bsniallocator.cpp | 7 | G074 | 0 | 0 | 0 | 7 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nifile_console.cpp | 9 | G075 | 0 | 0 | 6 | 3 | 0 | 0 | 9 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nifilename.cpp | 1 | G075 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nipath_console.cpp | 3 | G075 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nisystem.cpp | 2 | G075 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nisystem_h_unit.cpp | 1 | G075 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/console/nithread_console.cpp | 1 | G075 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nibinaryloadsave_h_unit.cpp | 1 | G074 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nibinarystream.cpp | 4 | G074 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nifile.cpp | 1 | G074 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nifile_iso_variant.cpp | 9 | G074 | 0 | 0 | 9 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nimemobject.cpp | 1 | G074 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nimemobject_o2_nood_variant_iso_variant.cpp | 1 | G074 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nimemobject_o2_variant_iso_variant.cpp | 3 | G074 | 0 | 0 | 1 | 2 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nimemorydefines.cpp | 8 | G074 | 0 | 0 | 0 | 8 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nimemstream.cpp | 6 | G074 | 0 | 0 | 5 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nipath.cpp | 4 | G074 | 0 | 1 | 3 | 0 | 0 | 1 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nisearchpath.cpp | 4 | G074 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nismallobjectallocator.cpp | 3 | G074 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/gamebryo2.2/corelibs/nisystem/nistandardallocator.cpp | 11 | G074 | 0 | 0 | 0 | 11 | 0 | 0 | 11 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/generated/crt_callback_status_o2_variant.cpp | 19 | G076 | 0 | 0 | 19 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/generated/global_object_initializers_o2.cpp | 430 | S052 | 0 | 0 | 501 | 422 | 0 | 0 | 0 | 0 | 0 | 0 | IN-PROGRESS 927/430 |
| src/havok/animation/animation/animation/hkaanimation.cpp | 1 | G077 | 0 | 0 | 4 | 0 | 0 | 0 | 1 | 0 | 2 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/animation/waveletcompressed/hkawaveletcompressedanimation.cpp | 5 | G078 | 0 | 0 | 22 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/ik/footplacement/hkafootplacementiksolver.cpp | 1 | G079 | 0 | 0 | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/mapper/hkaskeletonmapper.cpp | 2 | G080 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/mapper/hkaskeletonmapperutils.cpp | 1 | G080 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ELEMENT-COMPLETE |
| src/havok/animation/animation/mapper/hkaskeletonmapperutils_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G080 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/motionanalysis/hkafootstepanalysisinfo.cpp | 1 | G081 | 0 | 0 | 8 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/animation/rig/hkaskeletonutils.cpp | 8 | G082 | 0 | 0 | 9 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/instance/hkaragdollinstance.cpp | 2 | G083 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/instance/hkaragdollinstance_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G083 | 0 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/penetration/hkadetectragdollpenetration.cpp | 1 | G084 | 0 | 0 | 2 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/utils/hkaragdollutils.cpp | 2 | G085 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/utils/hkaragdollutils_fpfast_variant.cpp | 1 | G085 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/utils/hkaragdollutils_gs_nogs_noehsc_variant.cpp | 1 | G085 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/animation/ragdoll/utils/hkaragdollutils_gs_nogs_variant.cpp | 2 | G085 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/algorithm/collide/linesegment/hklinesegmentutil.cpp | 1 | G086 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/container/string/hkstring.cpp | 14 | G087 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 14 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/container/string/hkstringbuf.cpp | 1 | G087 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/container/string/hkstringptr.cpp | 5 | G087 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 5 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/debugutil/statisticscollector/hkstatisticscollector.cpp | 4 | G088 | 0 | 0 | 0 | 6 | 0 | 0 | 4 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/debugutil/statisticscollector/stream/hkstreamstatisticscollector.cpp | 5 | G089 | 0 | 0 | 0 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/debugutil/statisticscollector/stream/hkstreamstatisticscollector_ehsc_noehsc_variant.cpp | 1 | G089 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/debugutil/statisticscollector/util/hkstatisticscollectorutil.cpp | 2 | G090 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/matrix/hkmatrix3.cpp | 7 | G091 | 0 | 0 | 10 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/matrix/hkmatrix4.cpp | 1 | G091 | 0 | 0 | 16 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/matrix/hkmatrix6.cpp | 2 | G091 | 0 | 0 | 5 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/matrix/hkrotation.cpp | 3 | G091 | 0 | 0 | 2 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/matrix/hktransform.cpp | 2 | G091 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/qstransform/hkqstransform.cpp | 2 | G092 | 0 | 0 | 3 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/quaternion/hkquaternion.cpp | 3 | G093 | 0 | 0 | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/quaternion/hkquaternion_rtm_variant.cpp | 1 | G093 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/swepttransform/hkswepttransformutil.cpp | 3 | G094 | 0 | 0 | 2 | 1 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/types/hkmathtypes.cpp | 2 | G095 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/util/hkmathutil.cpp | 1 | G096 | 0 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/math/vector/hkvector4.cpp | 2 | G097 | 0 | 0 | 7 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/freelist/hkfreelist.cpp | 2 | G098 | 0 | 0 | 0 | 22 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/freelist/hkfreelistallocator.cpp | 3 | G098 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/freelist/hklargeblockallocator.cpp | 4 | G098 | 0 | 0 | 1 | 28 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/freelist/systemmemoryblockserver/hksystemmemoryblockserver.cpp | 1 | G099 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/hkmemoryallocator.cpp | 3 | G100 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/solver/hksolverallocator.cpp | 2 | G101 | 0 | 0 | 0 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/allocator/thread/hkthreadmemory.cpp | 5 | G102 | 0 | 0 | 0 | 5 | 0 | 0 | 5 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/router/hkmemoryrouter.cpp | 3 | G103 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/system/freelist/hkfreelistmemorysystem.cpp | 2 | G104 | 0 | 0 | 0 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/system/hkmemorysystem.cpp | 4 | G105 | 0 | 0 | 3 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/system/util/hkdebugmemorysnapshot.cpp | 1 | G106 | 0 | 0 | 0 | 4 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/memory/util/hkmemutil.cpp | 2 | G107 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/monitor/hkmonitorstream.cpp | 2 | G108 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/monitor/monitorstreamanalyzer/hkmonitorstreamanalyzer.cpp | 27 | G109 | 0 | 0 | 0 | 58 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/monitor/monitorstreamanalyzer/hkmonitorstreamanalyzer_ehsc_noehsc_full_variant.cpp | 1 | G109 | 0 | 0 | 0 | 35 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/monitor/monitorstreamanalyzer/hkmonitorstreamanalyzer_ehsc_noehsc_variant.cpp | 1 | G109 | 0 | 0 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/object/hkreferencedobject.cpp | 5 | G110 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/object/hkreferencedobject_gs_nogs_variant.cpp | 1 | G110 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclass.cpp | 25 | G111 | 0 | 0 | 5 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclassenum.cpp | 4 | G111 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclassenum_decl_variant_ehsc_noehsc_variant.cpp | 1 | G111 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclassmember.cpp | 10 | G111 | 0 | 0 | 3 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclassmemberaccessor.cpp | 25 | G111 | 0 | 0 | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/reflection/hkclassupdate.cpp | 4 | G111 | 0 | 0 | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/error/hkdefaulterror.cpp | 5 | G112 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/error/hkerror.cpp | 3 | G112 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/hkbasesystem.cpp | 5 | G113 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/iarchive/hkiarchive.cpp | 4 | G114 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/oarchive/hkoarchive.cpp | 24 | G115 | 0 | 0 | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/ostream/hkostream.cpp | 11 | G116 | 0 | 0 | 3 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/ostream/hkostream_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G116 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/reader/buffered/hkbufferedstreamreader.cpp | 12 | G117 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/reader/hkstreamreader.cpp | 8 | G118 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/reader/memory/hkmemorystreamreader.cpp | 10 | G119 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/reader/stdio/hkstdiostreamreader.cpp | 11 | G120 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/socket/bsd/hkbsdsocket.cpp | 12 | G121 | 0 | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/socket/hksocket.cpp | 6 | G122 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/array/hkarraystreamwriter.cpp | 3 | G123 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/buffered/hkbufferedstreamwriter.cpp | 9 | G124 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/crc32/hkcrc32streamwriter.cpp | 4 | G125 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/hkstreamwriter.cpp | 3 | G126 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/offsetonly/hkoffsetonlystreamwriter.cpp | 6 | G127 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/io/writer/stdio/hkstdiostreamwriter.cpp | 9 | G128 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/stacktracer/hkstacktracer.cpp | 1 | G129 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/stopwatch/hkstopwatch.cpp | 3 | G130 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/stopwatch/hksystemclock_o2_nood_variant.cpp | 1 | G130 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/system/stopwatch/hksystemclock_o2_variant.cpp | 1 | G130 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/thread/criticalsection/win32/hkwin32criticalsection.cpp | 1 | G131 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/thread/job/threadpool/cpu/hkcpujobthreadpool.cpp | 3 | G132 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/thread/jobqueue/hkjobqueue.cpp | 4 | G133 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/thread/semaphore/win32/hkwin32semaphore.cpp | 4 | G134 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/thread/thread/win32/hkwin32thread.cpp | 1 | G135 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/types/color/hkcolor.cpp | 1 | G136 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/types/geometry/aabb/hkaabb.cpp | 1 | G137 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/types/hkbasetypes.cpp | 1 | G138 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/base/types/physics/motionstate/hkmotionstate.cpp | 1 | G139 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/collide/tree/aabbtree/hkaabbtree.cpp | 1 | G140 | 0 | 0 | 24 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/collide/tree/aabbtree/queryutils/hkaabbtreequeryutils.cpp | 2 | G141 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/convexhull/hkgeometryutility.cpp | 8 | G142 | 0 | 0 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/convexhull/hkgeometryutility_gs_nogs_variant_rtm_variant.cpp | 1 | G142 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/convexhull/hkplaneequationutil_rtm_variant.cpp | 1 | G142 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/geometryprocessing/convexhull/hkgpconvexhull_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G143 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/geometryprocessing/hkgeometryprocessing.cpp | 1 | G144 | 0 | 0 | 16 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp | 4 | G145 | 0 | 0 | 155 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/internal/misc/hksystemtime.cpp | 1 | G146 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/scenedata/alignscene/hkalignscenetonodeoptions.cpp | 1 | G147 | 0 | 0 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/scenedata/material/hkxmaterialeffectclass.cpp | 1 | G148 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/scenedata/mesh/hkxvertexdescription.cpp | 1 | G149 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/copier/hkdeepcopier_ehsc_noehsc_variant.cpp | 1 | G150 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/copier/hkobjectcopier.cpp | 8 | G150 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/copier/hkobjectcopier_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G150 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/data/dict/hkdataobjectdict.cpp | 13 | G151 | 0 | 0 | 0 | 189 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/data/hkdataobject.cpp | 5 | G152 | 0 | 0 | 0 | 89 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/data/native/hkdataobjectnative.cpp | 5 | G153 | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/data/util/hkdataobjectutil.cpp | 4 | G154 | 0 | 0 | 0 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/packfile/binary/hkbinarypackfilewriter.cpp | 16 | G155 | 0 | 0 | 0 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/packfile/hkpackfiledata.cpp | 2 | G156 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/packfile/hkpackfilewriter.cpp | 11 | G156 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/packfile/hkpackfilewriter_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G156 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/resource/hkobjectresource.cpp | 2 | G157 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/resourcedatabase/hkresourcehandle.cpp | 8 | G158 | 0 | 0 | 0 | 30 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/serialize/platform/hkplatformobjectwriter.cpp | 6 | G159 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/tagfile/binary/hkbinarytagfilewriter.cpp | 1 | G160 | 0 | 0 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkbuiltintyperegistry.cpp | 13 | G161 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hknativepackfileutils.cpp | 3 | G161 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkrootlevelcontainer.cpp | 1 | G161 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkserializeutil.cpp | 2 | G161 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkserializeutil_decl_variant.cpp | 1 | G161 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkstaticclassnameregistry.cpp | 2 | G161 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/util/hkstructurelayout.cpp | 6 | G161 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/version/hkversionpatchmanager.cpp | 1 | G162 | 0 | 0 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/version/hkversionutil.cpp | 5 | G162 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/serialize/version/hkversionutil_ehsc_noehsc_variant.cpp | 1 | G162 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkcommandrouter.cpp | 2 | G163 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkserverdebugdisplayhandler.cpp | 10 | G163 | 0 | 0 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkserverprocesshandler.cpp | 16 | G163 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkversionreporter.cpp | 1 | G163 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkvisualdebugger.cpp | 10 | G163 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/hkvisualdebugger_decl_variant_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G163 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/process/hkdebugdisplayprocess.cpp | 12 | G164 | 0 | 0 | 0 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/process/hkinspectprocess.cpp | 3 | G164 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/process/hkinspectprocess_ehsc_noehsc_variant.cpp | 1 | G164 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/process/hkinspectprocess_noehsc_variant.cpp | 1 | G164 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/process/hkstatisticsprocess.cpp | 2 | G164 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/serialize/hkdisplayserializeistream.cpp | 5 | G165 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/serialize/hkdisplayserializeistream_ehsc_noehsc_variant.cpp | 1 | G165 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/serialize/hkdisplayserializeostream.cpp | 7 | G165 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/serialize/hkobjectserialize.cpp | 4 | G165 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/shape/hkdisplaycapsule.cpp | 1 | G166 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/shape/hkdisplaycone.cpp | 1 | G166 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/common/visualize/shape/hkdisplayplane.cpp | 1 | G166 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/bvtree/hkpbvtreeagent.cpp | 9 | G167 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/bvtree/hkpbvtreeagent_ehsc_noehsc_variant.cpp | 1 | G167 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/bvtree/hkpbvtreeagent_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G167 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/bvtreestream/hkpbvtreestreamagent.cpp | 17 | G168 | 0 | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/list/hkplistagent.cpp | 8 | G169 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/compoundagent/shapecollection/hkpshapecollectionagent.cpp | 12 | G170 | 0 | 0 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/boxbox/hkpboxboxagent.cpp | 7 | G171 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/capsulecapsule/hkpcapsulecapsuleagent.cpp | 4 | G172 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/capsulecapsule/hkpcapsulecapsuleagent_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G172 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/capsuletriangle/hkpcapsuletriangleagent.cpp | 7 | G173 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkpgskbaseagent.cpp | 7 | G174 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkpgskbaseagent_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G174 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkpgskfagent.cpp | 7 | G174 | 0 | 0 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkpgskfagent_rtm_variant.cpp | 1 | G174 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkppredgskfagent.cpp | 1 | G174 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/gjk/hkppredgskfagent_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G174 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spherebox/hkpsphereboxagent.cpp | 4 | G175 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spherecapsule/hkpspherecapsuleagent.cpp | 5 | G176 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spheresphere/hkpspheresphereagent.cpp | 2 | G177 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spheresphere/hkpspheresphereagent_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G177 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spheresphere/hkpspheresphereagent_gs_nogs_variant_rtm_variant.cpp | 1 | G177 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spheretriangle/hkpspheretriangleagent.cpp | 8 | G178 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/convexagent/spheretriangle/hkpspheretriangleagent_rtm_variant.cpp | 2 | G178 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/deprecated/convexlist/hkpconvexlistagent.cpp | 18 | G179 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/deprecated/convexlist/hkpconvexlistagent_rtm_variant.cpp | 1 | G179 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/deprecated/multisphere/hkpmultisphereagent.cpp | 7 | G180 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/deprecated/multispheretriangle/hkpmultispheretriangleagent.cpp | 4 | G181 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/heightfieldagent/hkpheightfieldagent.cpp | 6 | G182 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/miscagent/bv/hkpbvagent.cpp | 19 | G183 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/miscagent/multirayconvex/hkpmultirayconvexagent.cpp | 5 | G184 | 0 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/miscagent/multirayconvex/hkpmultirayconvexagent_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G184 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/miscagent/phantom/hkpphantomagent.cpp | 7 | G185 | 0 | 0 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/miscagent/transform/hkptransformagent.cpp | 21 | G186 | 0 | 0 | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/util/linearcast/hkpiterativelinearcastagent_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G187 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/util/linearcast/hkpiterativelinearcastagent_rtm_variant.cpp | 1 | G187 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/util/null/hkpnullagent.cpp | 1 | G188 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent/util/symmetric/hkpsymmetricagentlinearcast.cpp | 2 | G189 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/bvtree3/hkpbvtreeagent3.cpp | 5 | G190 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/collectioncollection3/hkpcollectioncollectionagent3.cpp | 5 | G191 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/convexlist3/hkpconvexlistagent3.cpp | 16 | G192 | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/list3/hkplistagent3.cpp | 1 | G193 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/machine/1n/hkpagent1nmachine.cpp | 8 | G194 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/machine/1n/hkpagent1nmachine_gs_nogs_variant.cpp | 1 | G194 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/machine/1n/hkpagent1nmachineprocess.cpp | 3 | G194 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/machine/hkpagentmachineutil.cpp | 3 | G195 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/machine/nn/hkpagentnnmachine.cpp | 9 | G196 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/predgskagent3/hkppredgskagent3.cpp | 8 | G197 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/predgskagent3/hkppredgskagent3_gs_nogs_variant.cpp | 1 | G197 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/predgskcylinderagent3/hkppredgskcylinderagent3.cpp | 3 | G198 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/agent3/predgskcylinderagent3/hkppredgskcylinderagent3_gs_nogs_variant.cpp | 1 | G198 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/boxbox/hkpboxboxcollisiondetection.cpp | 1 | G199 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/boxbox/hkpboxboxmanifold.cpp | 3 | G199 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep.cpp | 18 | G200 | 0 | 0 | 17 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G200 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep_gs_nogs_variant.cpp | 1 | G200 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/broadphase/3axissweep/hkp3axissweep_rtm_variant.cpp | 1 | G200 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/broadphase/hkpbroadphase.cpp | 2 | G201 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/agent3bridge/hkpagent3bridge.cpp | 1 | G202 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/broadphase/hkpnullbroadphaselistener.cpp | 2 | G203 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/broadphase/hkptypedbroadphasedispatcher.cpp | 3 | G203 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/hkpagentregisterutil.cpp | 1 | G204 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/hkpcollisiondispatcher.cpp | 10 | G204 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/dispatch/hkpcollisiondispatcher_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G204 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/filter/defaultconvexlist/hkpdefaultconvexlistfilter.cpp | 1 | G205 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/filter/group/hkpgroupfilter.cpp | 5 | G206 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/filter/hkpcollisionfilter.cpp | 1 | G207 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/filter/list/hkpcollisionfilterlist.cpp | 7 | G208 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/filter/null/hkpnullcollisionfilter.cpp | 1 | G209 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/castutil/hkpworldlinearcaster.cpp | 1 | G210 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/bodypaircollector/hkpflagcdbodypaircollector.cpp | 1 | G211 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/kdtreecollector/hkpkdtreecollidableraycaster.cpp | 2 | G212 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/kdtreecollector/hkpkdtreeworldlinearcaster.cpp | 1 | G212 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/pointcollector/hkpallcdpointcollector.cpp | 1 | G213 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/raycollector/hkpallrayhitcollector.cpp | 1 | G214 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/raycollector/hkpallrayhitcollector_gs_nogs_variant.cpp | 1 | G214 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/collector/raycollector/hkpclosestrayhitcollector_o2_nood_variant.cpp | 1 | G214 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/query/multithreaded/raycastquery/cpu/hkpcpukdtreebuildjob.cpp | 2 | G215 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/collection/extendedmeshshape/hkpextendedmeshshape.cpp | 5 | G216 | 0 | 0 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/collection/hkpshapecollection.cpp | 6 | G217 | 0 | 0 | 2 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/collection/list/hkplistshape.cpp | 8 | G218 | 0 | 0 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/collection/simplemesh/hkpsimplemeshshape.cpp | 2 | G219 | 0 | 0 | 7 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/collection/storageextendedmesh/hkpstorageextendedmeshshape.cpp | 2 | G220 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/tree/mopp/hkpmoppbvtreeshape.cpp | 4 | G221 | 0 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/compound/tree/mopp/modifiers/hkpremoveterminalsmoppmodifier.cpp | 4 | G222 | 0 | 0 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/box/hkpboxshape.cpp | 7 | G223 | 0 | 0 | 3 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/capsule/hkpcapsuleshape.cpp | 2 | G224 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/convextransform/hkpconvextransformshape.cpp | 3 | G225 | 0 | 0 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/convextranslate/hkpconvextranslateshape.cpp | 2 | G226 | 0 | 0 | 5 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/convextranslate/hkpconvextranslateshape_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G226 | 0 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/convexvertices/hkpconvexverticesconnectivity.cpp | 1 | G227 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/convexvertices/hkpconvexverticesshape.cpp | 7 | G227 | 0 | 0 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/cylinder/hkpcylindershape.cpp | 5 | G228 | 0 | 0 | 2 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/hkpconvexshape.cpp | 2 | G229 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/sphere/hkpsphereshape.cpp | 3 | G230 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/convex/triangle/hkptriangleshape.cpp | 2 | G231 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/convexlist/hkpconvexlistshape.cpp | 13 | G232 | 0 | 0 | 8 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/convexpiecemesh/hkpconvexpiecemeshshape.cpp | 3 | G233 | 0 | 0 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/convexpiecemesh/hkpconvexpiecemeshshape_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G233 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/convexpiecemesh/hkpconvexpieceshape.cpp | 6 | G233 | 0 | 0 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/convexpiecemesh/hkpconvexpieceshape_gs_nogs_variant.cpp | 1 | G233 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/fastmesh/hkpfastmeshshape.cpp | 1 | G234 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/mesh/hkpmeshshape.cpp | 6 | G235 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/multisphere/hkpmultisphereshape.cpp | 5 | G236 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/deprecated/storagemesh/hkpstoragemeshshape.cpp | 5 | G237 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/heightfield/compressedsampledheightfield/hkpcompressedsampledheightfieldshapeclass.cpp | 1 | G238 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/heightfield/sampledheightfield/hkpsampledheightfieldshape.cpp | 4 | G239 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/heightfield/sampledheightfield/hkpsampledheightfieldshape_gs_nogs_rtm_variant.cpp | 1 | G239 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/heightfield/trisampledheightfield/hkptrisampledheightfieldbvtreeshape.cpp | 2 | G240 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/heightfield/trisampledheightfield/hkptrisampledheightfieldcollection.cpp | 6 | G240 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/hkpshape.cpp | 2 | G241 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/hkpshapecontainer.cpp | 3 | G241 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/hkpshapetype.cpp | 1 | G241 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/misc/bv/hkpbvshape.cpp | 6 | G242 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/misc/multiray/hkpmultirayshape.cpp | 2 | G243 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/misc/phantomcallback/hkpphantomcallbackshape.cpp | 2 | G244 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/misc/transform/hkptransformshape.cpp | 2 | G245 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/shape/query/hkprayhitcollector.cpp | 1 | G246 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/collide/util/welding/hkpmeshweldingutility.cpp | 3 | G247 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/constraint/atom/hkpbuildjacobianfromatoms_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G248 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/constraint/chain/hkppoweredchainsolverutil.cpp | 2 | G249 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/constraint/chain/hkppoweredchainsolverutil_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G249 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/constraint/contact/hkpsimplecontactconstraintinfo.cpp | 1 | G250 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/jacobian/hkpjacobianchainschemas.cpp | 3 | G251 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/simplex/hkpsimplexsolver_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G252 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/solve/hkpsolver.cpp | 2 | G253 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/constraintsolver/solve/hkpsolverexport.cpp | 1 | G253 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/action/hkpbinaryaction.cpp | 1 | G254 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/action/hkpunaryaction.cpp | 4 | G254 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/collide/contactlistener/util/hkpcollisioncallbackutil.cpp | 2 | G255 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/collide/contactlistener/util/hkpendofstepcallbackutil.cpp | 1 | G255 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/collide/deprecated/hkpreportcontactmgr.cpp | 5 | G256 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/collide/filter/constraint/hkpconstraintcollisionfilter.cpp | 1 | G257 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/collide/hkpsimpleconstraintcontactmgr.cpp | 17 | G258 | 0 | 0 | 16 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/atom/hkpconstraintatom.cpp | 4 | G259 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/atom/hkpconstraintatomutil.cpp | 2 | G259 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/ballandsocket/hkpballandsocketconstraintdata.cpp | 2 | G260 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/hinge/hkphingeconstraintdata.cpp | 5 | G261 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/limitedhinge/hkplimitedhingeconstraintdata.cpp | 6 | G262 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/pointtopath/hkplinearparametriccurve.cpp | 9 | G263 | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/pointtopath/hkppointtopathconstraintdata.cpp | 5 | G263 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/pointtoplane/hkppointtoplaneconstraintdata.cpp | 5 | G264 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/prismatic/hkpprismaticconstraintdata.cpp | 5 | G265 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/ragdoll/hkpragdollconstraintdata.cpp | 4 | G266 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/ragdoll/hkpragdollconstraintdata_decl_variant.cpp | 1 | G266 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/rotational/hkprotationalconstraintdata.cpp | 5 | G267 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/stiffspring/hkpstiffspringconstraintdata.cpp | 4 | G268 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/bilateral/wheel/hkpwheelconstraintdata.cpp | 3 | G269 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/breakable/hkpbreakableconstraintdata.cpp | 4 | G270 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/ballsocket/hkpballsocketchaindata.cpp | 3 | G271 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/hingelimits/hkphingelimitsdata.cpp | 4 | G272 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/hkpconstraintchaininstance.cpp | 3 | G273 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/hkpconstraintchaininstanceaction.cpp | 3 | G273 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/powered/hkppoweredchaindata.cpp | 5 | G274 | 0 | 0 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/powered/hkppoweredchaindata_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G274 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/ragdolllimits/hkpragdolllimitsdata.cpp | 5 | G275 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/chain/stiffspring/hkpstiffspringchaindata.cpp | 2 | G276 | 0 | 0 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/constraintkit/hkpconstraintconstructionkit.cpp | 3 | G277 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/constraintkit/hkpgenericconstraintdata.cpp | 14 | G277 | 0 | 0 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/contact/hkpsimplecontactconstraintdata.cpp | 9 | G278 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/hkpconstraintdata.cpp | 3 | G279 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/hkpconstraintinstance.cpp | 7 | G279 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/malleable/hkpmalleableconstraintdata.cpp | 7 | G280 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/motor/position/hkppositionconstraintmotor.cpp | 1 | G281 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/motor/springdamper/hkpspringdamperconstraintmotor.cpp | 1 | G282 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/motor/velocity/hkpvelocityconstraintmotor.cpp | 1 | G283 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/pulley/hkppulleyconstraintdata.cpp | 4 | G284 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/setup/hkpconstraintsolversetup.cpp | 6 | G285 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/setup/hkpconstraintsolversetup_gs_nogs_variant.cpp | 1 | G285 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/constraint/util/hkpconstraintdatacloningutil.cpp | 1 | G286 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/entity/hkpentity.cpp | 15 | G287 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/entity/hkprigidbody.cpp | 12 | G287 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/entity/util/hkpentityaabbutil.cpp | 1 | G288 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/entity/util/hkpentitycallbackutil.cpp | 4 | G288 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/hkpmotion.cpp | 10 | G289 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/rigid/hkpboxmotion.cpp | 2 | G290 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/rigid/hkpcharactermotion.cpp | 3 | G290 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/rigid/hkpfixedrigidmotion.cpp | 4 | G290 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/rigid/hkpkeyframedrigidmotion.cpp | 11 | G290 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/motion/rigid/hkpspheremotion.cpp | 3 | G290 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpaabbphantom.cpp | 3 | G291 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpaabbphantom_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G291 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpcachingshapephantom.cpp | 6 | G291 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpphantom.cpp | 2 | G291 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpphantombroadphaselistener.cpp | 2 | G291 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpshapephantom.cpp | 4 | G291 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/phantom/hkpsimpleshapephantom.cpp | 4 | G291 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/broadphaseborder/hkpbroadphaseborder.cpp | 6 | G292 | 0 | 0 | 4 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/commandqueue/hkpphysicscommandmachine.cpp | 1 | G293 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/hkpphysicssystem.cpp | 2 | G294 | 0 | 0 | 2 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/hkpsimulationisland.cpp | 7 | G294 | 0 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/hkpworld.cpp | 76 | G294 | 0 | 3 | 67 | 9 | 0 | 3 | 73 | 0 | 3 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/maintenance/default/hkpdefaultworldmaintenancemgr.cpp | 5 | G295 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/continuous/hkpcontinuoussimulation.cpp | 24 | G296 | 0 | 0 | 22 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/hkpsimulation.cpp | 12 | G297 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpuagentsectorjob.cpp | 4 | G298 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpufirejacobiansetupcallbackjob.cpp | 1 | G298 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpuintegratejob.cpp | 2 | G298 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpuintegratemotionjob.cpp | 1 | G298 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpupostcollidejob.cpp | 1 | G298 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/cpu/hkpcpusplitsimulationislandjob.cpp | 1 | G298 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/simulation/multithreaded/hkpmultithreadedsimulation.cpp | 10 | G299 | 0 | 0 | 7 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/aabbtree/hkpaabbtreeworldmanager.cpp | 8 | G300 | 0 | 0 | 1 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/broadphase/hkpbroadphaseborderlistener.cpp | 2 | G301 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/broadphase/hkpentityentitybroadphaselistener.cpp | 2 | G301 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldagentutil.cpp | 7 | G302 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldcallbackutil.cpp | 4 | G302 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldconstraintutil.cpp | 2 | G302 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldmemoryutil.cpp | 1 | G302 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldoperationutil.cpp | 23 | G302 | 0 | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/hkpworldoperationutil_rtm_variant.cpp | 1 | G302 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/dynamics/world/util/kdtree/hkpkdtreeworldmanager.cpp | 1 | G303 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/continuous/hkpcontinuousgsk.cpp | 1 | G304 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/continuous/hkpcontinuousgsk_gs_nogs_variant.cpp | 1 | G304 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/gskmanifold/hkpgskmanifoldutil.cpp | 3 | G305 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/gskmanifold/hkpgskmanifoldutil_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G305 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/hkpgsk.cpp | 2 | G306 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/hkpgsk_gs_nogs_variant.cpp | 2 | G306 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/gjk/penetration/hkpconvexpenetrationutil.cpp | 2 | G307 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/assembler/hkpmoppcodegenerator.cpp | 2 | G308 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/assembler/hkpmoppdefaultassembler.cpp | 36 | G308 | 0 | 0 | 49 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/assembler/hkpmoppdefaultassembler_rtm_variant.cpp | 1 | G308 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/compiler/hkpmoppcompiler_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G309 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/mediator/cachedshape/hkpmoppcachedshapemediator.cpp | 7 | G310 | 0 | 0 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/mediator/cachedshape/hkpmoppcachedshapemediator_rtm_variant.cpp | 2 | G310 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/mediator/shape/hkpmoppshapemediator.cpp | 6 | G311 | 0 | 0 | 8 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/splitter/hkpmoppcostfunction.cpp | 1 | G312 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/builder/splitter/hkpmoppdefaultsplitter.cpp | 18 | G312 | 0 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppearlyexitobbvirtualmachine.cpp | 1 | G313 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppearlyexitobbvirtualmachine_gs_nogs_variant.cpp | 1 | G313 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppkdopgeometriesvirtualmachine.cpp | 7 | G313 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppmodifyvirtualmachine.cpp | 2 | G313 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppobbvirtualmachine.cpp | 2 | G313 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/collide/mopp/machine/hkpmoppspherevirtualmachine.cpp | 2 | G313 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/internal/dynamics/world/simulation/continuous/toiresourcemgr/default/hkpdefaulttoiresourcemgr.cpp | 2 | G314 | 0 | 0 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/angulardashpot/hkpangulardashpotaction.cpp | 1 | G315 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/dashpot/hkpdashpotaction.cpp | 1 | G316 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/dashpot/hkpdashpotaction_rtm_variant.cpp | 1 | G316 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/motor/hkpmotoraction_ehsc_noehsc_variant.cpp | 1 | G317 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/motor/hkpmotoraction_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G317 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/mousespring/hkpmousespringaction.cpp | 4 | G318 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/reorient/hkpreorientaction.cpp | 1 | G319 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/spring/hkpspringaction.cpp | 3 | G320 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/actions/spring/hkpspringaction_rtm_variant.cpp | 1 | G320 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/charactercontrol/characterproxy/hkpcharacterproxy.cpp | 9 | G321 | 0 | 0 | 8 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/charactercontrol/statemachine/hkpcharactercontext.cpp | 5 | G322 | 0 | 0 | 1 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/charactercontrol/statemachine/hkpcharacterstatemanager.cpp | 2 | G322 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/collide/filter/constrainedsystem/hkpconstrainedsystemfilter.cpp | 6 | G323 | 0 | 0 | 13 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/collide/shapeutils/collapsetransform/hkptransformcollapseutil.cpp | 8 | G324 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/bilateral/hkpconstraintutils.cpp | 1 | G325 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/bilateral/hkpconstraintutils_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G325 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/chain/hkpconstraintchainutil.cpp | 2 | G326 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/chain/hkpconstraintchainutil_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G326 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/chain/hkppoweredchainmapper.cpp | 2 | G326 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/constraint/chain/hkppoweredchainmapper_decl_variant.cpp | 1 | G326 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/deprecated/disableentity/hkpdisableentitycollisionfilter.cpp | 8 | G327 | 0 | 0 | 13 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/deprecated/h1group/hkpgroupcollisionfilter.cpp | 4 | G328 | 0 | 0 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/dynamics/inertia/hkpinertiatensorcomputer.cpp | 15 | G329 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/dynamics/inertia/hkpinertiatensorcomputer_gs_ehsc_nogs_noehsc_variant.cpp | 2 | G329 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/dynamics/inertia/hkpinertiatensorcomputer_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G329 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/dynamics/savecontactpoints/hkpsavecontactpointsendianutil.cpp | 1 | G330 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/dynamics/savecontactpoints/hkpsavecontactpointsutil.cpp | 14 | G330 | 0 | 0 | 19 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/serialize/hkphavoksnapshot.cpp | 3 | G331 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/serialize/hkpphysicsdata.cpp | 6 | G331 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/serialize/hkpphysicsdata_ehsc_noehsc_variant.cpp | 1 | G331 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/hkpphysicscontext.cpp | 18 | G332 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpbroadphaseviewer.cpp | 3 | G333 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpbroadphaseviewer_ehsc_noehsc_variant.cpp | 1 | G333 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpcontactpointviewer.cpp | 2 | G333 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpconvexradiusbuilder_ehsc_noehsc_variant.cpp | 1 | G333 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpconvexradiusviewer.cpp | 7 | G333 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpmidphaseviewer.cpp | 5 | G333 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpshapedisplayviewer.cpp | 16 | G333 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpshapedisplayviewer_gs_ehsc_nogs_noehsc_variant.cpp | 1 | G333 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkptoicontactpointviewer.cpp | 8 | G333 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkptoicountviewer.cpp | 5 | G333 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/collide/hkpweldingviewer.cpp | 7 | G333 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/constraint/drawer/hkpballsocketdrawer.cpp | 1 | G334 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/constraint/drawer/hkpconstraintdrawer.cpp | 6 | G334 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/constraint/drawer/hkpprimitivedrawer.cpp | 2 | G334 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpconstraintviewer.cpp | 9 | G335 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpphantomdisplayviewer.cpp | 7 | G335 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkprigidbodycentreofmassviewer.cpp | 8 | G335 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkprigidbodyinertiaviewer.cpp | 7 | G335 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpsimulationislandviewer.cpp | 5 | G335 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpswepttransformdisplayviewer.cpp | 6 | G335 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpworldsnapshotviewer.cpp | 5 | G335 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpworldsnapshotviewer_ehsc_noehsc_variant.cpp | 1 | G335 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/dynamics/hkpworldviewerbase.cpp | 3 | G335 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/hkpshapedisplaybuilder_gs_nogs_variant.cpp | 1 | G336 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/utilities/hkpmousepickingviewer.cpp | 6 | G337 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/visualdebugger/viewer/vehicle/hkpvehicleviewer.cpp | 7 | G338 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/weapons/hkpfirstpersongun.cpp | 1 | G339 | 0 | 0 | 5 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/weapons/hkpgravitygun.cpp | 1 | G339 | 0 | 0 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/utilities/weapons/hkpprojectilegun.cpp | 2 | G339 | 0 | 0 | 27 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/vehicle/driverinput/default/hkpvehicledefaultanalogdriverinput.cpp | 1 | G340 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/vehicle/hkpvehicleinstance.cpp | 3 | G341 | 0 | 0 | 29 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/physics/vehicle/wheelcollide/linearcast/hkpvehiclelinearcastwheelcollide.cpp | 2 | G342 | 0 | 0 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/unplaced/cellmopp_o2_variant.cpp | 9 | G343 | 0 | 0 | 1 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/unplaced/hkmap.cpp | 8 | G343 | 0 | 0 | 1 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/unplaced/hkstringmap.cpp | 13 | G343 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/havok/unplaced/sockapi.cpp | 2 | G343 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/imagespaceshaderblur_h_unit.cpp | 25 | G001 | 0 | 0 | 0 | 25 | 0 | 0 | 25 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/nid3dpass_h_unit.cpp | 1 | G001 | 0 | 0 | 0 | 2 | 0 | 0 | 1 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/nid3dvertexshader_h_unit.cpp | 4 | G001 | 0 | 0 | 0 | 5 | 0 | 0 | 4 | 0 | 1 | 0 | ELEMENT-COMPLETE |
| src/nipsysrotationmodifier.cpp | 11 | G001 | 1 | 4 | 9 | 0 | 1 | 3 | 8 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00400000_od.cpp | 2 | G344 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00460000_od.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_004c0000_od.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00640000_od.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_007e0000_od.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00820000_o2.cpp | 2 | G344 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00820000_od.cpp | 1 | G344 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00900000_o2.cpp | 1 | G344 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_009a0000_od.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_009e0000_o2.cpp | 207 | G344 | 0 | 0 | 3 | 204 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_o2.cpp | 135 | G344 | 0 | 0 | 132 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_o2_decl_variant.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_o2_ehsc_noehsc_variant.cpp | 3 | G344 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_o2_fpfast_variant.cpp | 1 | G344 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_o2_noehsc_variant.cpp | 15 | G344 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a20000_od_o2_nood_variant.cpp | 2 | G344 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a40000_o2.cpp | 97 | G345 | 0 | 0 | 90 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a40000_o2_noehsc_variant.cpp | 1 | G345 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a60000_o2.cpp | 108 | G345 | 0 | 0 | 97 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a60000_o2_ehsc_noehsc_variant.cpp | 1 | G345 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a60000_od.cpp | 4 | G345 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a60000_od_o2_nood_variant.cpp | 2 | G345 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a80000_o2.cpp | 90 | G345 | 0 | 0 | 86 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00a80000_o2_noehsc_variant.cpp | 4 | G345 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00aa0000_o2.cpp | 36 | G345 | 0 | 0 | 34 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ae0000_od.cpp | 1 | G345 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00b40000_o2.cpp | 59 | G345 | 0 | 0 | 54 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00b60000_o2.cpp | 149 | G346 | 0 | 0 | 56 | 93 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00b60000_od_o2_nood_variant.cpp | 3 | G346 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00b80000_o2.cpp | 242 | G346 | 0 | 0 | 24 | 218 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00b80000_od_o2_nood_variant.cpp | 1 | G346 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ba0000_o2.cpp | 224 | G347 | 0 | 0 | 36 | 189 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ba0000_od_o2_nood_variant.cpp | 1 | G347 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00be0000_o2.cpp | 7 | G347 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c00000_o2.cpp | 109 | G347 | 0 | 0 | 31 | 98 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c00000_o2_rtm_variant.cpp | 1 | G347 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c20000_o2.cpp | 41 | G347 | 0 | 0 | 26 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c40000_od.cpp | 1 | G347 | 0 | 0 | 225 | 99 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c80000_o2.cpp | 172 | G348 | 0 | 0 | 165 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c80000_o2_gs_nogs_rtm_variant.cpp | 1 | G348 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c80000_o2_rtm_variant.cpp | 6 | G348 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00c80000_od_o2_nood_variant.cpp | 3 | G348 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ca0000_o2.cpp | 166 | G348 | 0 | 0 | 135 | 31 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ca0000_o2_iso_variant.cpp | 1 | G348 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ca0000_o2_rtm_variant.cpp | 8 | G348 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ca0000_od_o2_gs_nood_nogs_variant.cpp | 1 | G348 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00cc0000_o2.cpp | 175 | G349 | 0 | 0 | 110 | 65 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00cc0000_o2_decl_variant.cpp | 1 | G349 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00cc0000_od_o2_nood_variant_rtm_variant.cpp | 1 | G349 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ce0000_o2.cpp | 34 | G349 | 0 | 0 | 29 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ce0000_od_o2_gs_nood_nogs_variant.cpp | 1 | G349 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ce0000_od_o2_nood_variant.cpp | 2 | G349 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d00000_o2.cpp | 24 | G349 | 0 | 0 | 20 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d00000_od_o2_nood_variant.cpp | 2 | G349 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d20000_o2.cpp | 65 | G349 | 0 | 0 | 63 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d20000_o2_rtm_variant.cpp | 1 | G349 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d20000_od_o2_nood_variant.cpp | 3 | G349 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d40000_o2.cpp | 91 | G349 | 0 | 0 | 77 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d40000_o2_rtm_variant.cpp | 1 | G349 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d40000_od_o2_nood_variant.cpp | 6 | G349 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d60000_o2.cpp | 47 | G350 | 0 | 0 | 8 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d60000_o2_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | 1 | G350 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d80000_o2.cpp | 52 | G350 | 0 | 0 | 18 | 41 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00d80000_o2_rtm_variant.cpp | 1 | G350 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00da0000_o2.cpp | 44 | G350 | 0 | 0 | 20 | 96 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00da0000_o2_gs_nogs_variant.cpp | 1 | G350 | 0 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00da0000_od_o2_nood_variant.cpp | 2 | G350 | 0 | 0 | 1 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_o2.cpp | 45 | G350 | 0 | 0 | 34 | 65 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_o2_decl_variant.cpp | 1 | G350 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_o2_gs_nogs_variant.cpp | 1 | G350 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_o2_tokens.cpp | 1 | G350 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_o2_welding.cpp | 1 | G350 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_od_o2_gs_nood_nogs_variant.cpp | 1 | G350 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00dc0000_od_o2_nood_variant.cpp | 2 | G350 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00de0000_o2.cpp | 303 | G351 | 0 | 0 | 116 | 695 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00de0000_od_o2_nood_variant.cpp | 11 | G351 | 0 | 0 | 14 | 40 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e00000_o2.cpp | 25 | G351 | 0 | 0 | 21 | 291 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e00000_o2_rtm_variant.cpp | 1 | G351 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e00000_od_o2_nood_variant.cpp | 2 | G351 | 0 | 0 | 10 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e20000_o2.cpp | 19 | G351 | 0 | 0 | 40 | 49 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e20000_od_o2_nood_variant.cpp | 1 | G351 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e20000_od_o2_nood_variant_gs_nogs_rtm_variant.cpp | 1 | G351 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e40000_o2.cpp | 41 | G351 | 0 | 0 | 46 | 153 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e40000_od_o2_gs_nood_nogs_variant.cpp | 1 | G351 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e40000_od_o2_nood_variant.cpp | 3 | G351 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e60000_o2.cpp | 80 | G352 | 0 | 0 | 20 | 113 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e80000_o2.cpp | 149 | G352 | 0 | 0 | 16 | 180 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e80000_o2_ehsc_noehsc_variant.cpp | 1 | G352 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e80000_o2_noehsc_variant.cpp | 1 | G352 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00e80000_o2_rtm_variant.cpp | 4 | G352 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ea0000_o2.cpp | 24 | G352 | 0 | 0 | 34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ec0000_od.cpp | 1 | G352 | 0 | 0 | 22 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/staging/blk_00ee0000_o2.cpp | 44 | G352 | 0 | 0 | 3 | 45 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/tesobjecttree_o2_variant.cpp | 1 | G001 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/bhkrigidbody.cpp | 18 | G353 | 0 | 2 | 15 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/bsrenderstate.cpp | 7 | G353 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/bstpersistentlist.cpp | 1 | G353 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/cbuffer.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/d3dx9shader.cpp | 10 | G353 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/d3dxmath.cpp | 2 | G353 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/memcmpp.cpp | 1 | G353 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/memcpyp_o2_variant.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nibsplinebasis.cpp | 2 | G353 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nismartpointer_o2_variant.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitarray.cpp | 18 | G353 | 0 | 0 | 3 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitlargearray.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitlargearray_noehsc_variant.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitmapbase_o2_variant.cpp | 3 | G353 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitpointerlistbase_o2_variant.cpp | 3 | G353 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/nitset.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/sincos.cpp | 4 | G353 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/sprintf_o2_variant.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
| src/unmapped/xnetapi.cpp | 1 | G353 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | ELEMENT-COMPLETE |
