# S2-GEN-F4-CENSUS STATUS — DONE (VM read-only census)
Lane: S2-GEN-F4-CENSUS, 2026-12-05. Family #4 remaining-row census by port-model existence.
Deliverable table: ~/workspace/openfallout3/step2-scratch-f4-census/f4_census.tsv (+ .json) — 260 rows, one per remaining family-#4 row. Scratch: grep_all.txt (raw census output), classify.py, all_rows.json, census_traces.json.

## Method (F4-1a method, recorded per brief)
- No local VM clone of the int6 tree exists (~/workspace/openfallout3/int6* are script dirs, not the repo), so the census ran via ssh-pc.sh `git grep` in A:\Project\openfo3-int6 on the PC, HEAD verified = ef78ff4d69ce22d07aa782f6fdbbe59c89181615, tree clean (0 porcelain lines) before the census.
- One batched repo-wide `git grep -n -E <152 owner base names> -- crates/` at that commit (4,969 hit lines, saved as grep_all.txt), plus `git show` of the 9 candidate model files (menu_accessors.rs, tile_accessors.rs, form_accessors.rs, ai_process.rs, mobile_object.rs, archive_accessors.rs, path_handler.rs, tes_form.rs, bs_simple_array_dtors.rs) for member-level rulings.
- Rulings follow F4-1a precedent exactly: zero-sized constant-only marker states (menu_accessors/tile_accessors pattern) = NO-MODEL; RTTI descriptor only = NO-MODEL; BSSimpleArray registry element-name entry only = NO-MODEL; ESM record parse structs only = NO-MODEL; a substantive port type whose proven/modelled members do not include the canon dtor's teardown members (from the prep fam4_core.json trace) = MODEL-PARTIAL with the trace's member names listed as missing.

## Row accounting (303 total, complete — no sampling)
- Excluded per brief: F4-1a SET[0..21] = 22 (all NO-MODEL, per S2-GEN-F4-1A-FIN-STATUS.md); F4-1b SET[22..42] = 21 (in flight, own census).
- Remaining 260 rows, classified:
  - **MODEL-EXISTS-READY: 0**
  - **MODEL-PARTIAL: 24**
  - **NO-MODEL: 152**
  - **IDENTIFICATION-GATED: 68** (rtti_owner empty; not censused, listed in the TSV)
  - **KEYING-DEFECT: 14** (prep §4 list; all 14 also have empty rtti_owner — counted here, not in identification-gated; not censused)
  - **D-SEH: 2** (G014:5, G014:234; route to the D-SEH family; not censused)
- Censused rows = 176 (24 partial + 152 no-model). 22+21+260 = 303 ✓.

## MODEL-PARTIAL (24 rows — dispatchable only after the named members land on the existing type)
| rows | owner base | port type (file) | what is missing |
|---|---|---|---|
| 8 | BSSimpleArray<T> (instantiations: TESObjectREFR*, char, NavMeshPtr, uint, GroupMemberData, CombatGroupCluster*, BSCompoundFrustum::FunctionOp, ButtonIcon) | BSSimpleArray<T> + destroy_buffer, crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs | These rows' canon bodies are NOT the shared destroy_buffer shape (same seam as F4-1a idx 16): they are containing-object teardowns acting on members the array model does not carry (m_cells element deletes G014:336; m_items/m_uiItemCount/m_pRayCursor G348:185; arr08/arr18/arr138 S020:60; parent/last S013:341; globals+file buffer S024:339; two RemoveAll members S021:169; location/bounds G013:266; empty trace S020:33 — shape unverified). Registry entries exist only for GroupMemberData, CombatGroupCluster*, ButtonIcon elements. Per-row missing members are in the TSV. |
| 1 | Actor | ActorState, fo3_combat/src/ai_process.rs:1422 | dtor acts on members beyond the proven fields (0x138/0x139/0x13c/0x194..0x19c) |
| 1 | HighProcess | HighProcessState, ai_process.rs:434 | dtor (300 insn, cap) tears down DetectList/lip/healthBar etc., not modelled |
| 1 | MiddleHighProcess | MiddleHighProcessState, ai_process.rs:97 | dtor (300 insn, cap) member lists not modelled |
| 1 | PlayerCharacter | PlayerCharacterState, ai_process.rs:1512 | dtor (296 insn) members beyond proven scalar fields not modelled |
| 1 | Creature | CreatureState, ai_process.rs:819 | trace records no named members on the state; teardown members not modelled |
| 1 | DetailedActorPathHandler | DetailedActorPathHandlerState, fo3_navigation/src/path_handler.rs | only fields 0x60/0xde proven; dtor's unk0C/unk10/unk58 structures not modelled |
| 1 | Projectile | ProjectileState, fo3_gamebryo_core/src/mobile_object.rs:50 | only field 0x118 proven; dtor (300 insn, cap) resource/command members not modelled |
| 1 | ArchiveFile | ArchiveFileState, fo3_bsa/src/archive_accessors.rs | only field 0x154 proven; dtor's buffer/loaded members not modelled |
| 1 | MagicHitEffect | MagicHitEffectState, fo3_esm/src/form_accessors.rs:561 | only field 0x1c proven; dtor's list/owner members not modelled |
| 1 | TESNPC | TesNpcState, form_accessors.rs:378 | only field 0x1b4 proven; dtor members not modelled |
| 1 | TESForm | TesFormBase, fo3_gamebryo_core/src/tes_form.rs:29 | base fields exist; dtor's unk10/list-removal semantics not modelled |
| 1 | BSStripPSysData | BSStripPSysData (NIF block), fo3_nif/src/blocks/particles.rs:1134 | NIF parse struct is not a teardown home; dtor's m_usVertices/strip-point frees not modelled as teardown |
| 1 | NiSkinInstance | NiSkinInstance (NIF block), fo3_nif/src/blocks/skin.rs:148 | dtor (284 insn) refcounted-object teardown (m_pObject/m_uiRefCount seam) not modelled |
| 1 | NiTimeController | NiTimeController (NIF block), fo3_nif/src/blocks/particles.rs:38 | dtor (104 insn) controller-chain teardown not modelled |
| 1 | bhkConvexListShape | BhkConvexListShape (NIF block), fo3_nif/src/blocks/bhk.rs | NIF parse struct only; runtime-class teardown not modelled |
| 1 | bhkMoppBvTreeShape | BhkMoppBvTreeShape (NIF block), fo3_nif/src/blocks/bhk.rs | NIF parse struct only; runtime-class teardown not modelled |

## NO-MODEL (152 rows) — unblock groups (full per-row groups in the TSV)
Largest groups (rows):
- **ListBox<T> class model: 8** (S014:184/186/188/190/192/232 + 2 more in TSV) — zero ListBox hits in crates/, same as F4-1a's 7 ListBox rows; one ListBox model unblocks 15 rows across 1a+this census.
- **NiTMap/NiTStringTemplateMap container models: 6** — zero hits for both container names.
- **Tile class models: 5** (Tile, TileText, Tile3D, TileMenu, Tile::Extra) — only zero-sized constant markers in tile_accessors.rs.
- **LockFree container models: 4** (LockFreeMap, LockFreeQueue, LockFreePriorityQueue, LockFreeStringMapIterator) — zero hits (extends F4-1a idx 9).
- **SettingT<T>/setting-collection model: 3** — zero hits.
- **BSTempEffect subclass models: 3** (Debris/GeometryDecal/Particle) — RTTI descriptors only; base BsTempEffectState carries no subclass members.
- **BST message-queue/task-manager models: 3**; **BSScrapArray<T> container model: 3** (zero ScrapArray hits, extends F4-1a idx 7).
- **Menu class models: 14 singletons** (BarterMenu, CharGenMenu, ComputersMenu, CreditsMenu, DialogMenu, HackingMenu, HUDMainMenu, LockPickMenu, MapMenu, RaceSexMenu, StartMenu, StatsMenu, SurgeryMenu, Menu itself) — every one is a zero-sized constant-only marker in menu_accessors.rs (the F4-1a MessageMenu/RepairMenu pattern); unblocks with a real menu-class + menu-manager-globals model.
- **Havok class models: 21 singletons** (bhk*/hkp*/hkProcessContext, per TSV group count) — RTTI-only or zero hits; note bhkConvexListShape/bhkMoppBvTreeShape are the only bhk owners with any port type (PARTIAL, above).
- **Gamebryo Ni* class models: ~15 singletons** (NiRefObject ×2 rows, NiFile, NiOBBNode, NiSequence, NiShader, NiPathController, NiPathInterpolator, NiFlipController, NiFloatController, NiLookAtInterpolator, NiExtraDataController, NiBSBoneLODController, NiMeshPSysData, NiScreenGeometryData, NiMultiTargetTransformController) — RTTI descriptors only or zero hits.
- **BS* class models: ~12 singletons** (BSFile, BSAudioManager, BSWin32AudioListener, BSWin32GameSound, BSWin32TaskletData, BSMultiBoundRoom, BSNodeReferences, BSPortal, BSPortalGraph, BSPortalSharedNode, BSParticleSystemManager, BSReference) — RTTI only or zero hits.
- **TES form/class models: 16 singletons** (TES, TESClimate, TESIdleForm, TESImageSpaceModifier, TESLandTexture, TESModelTree, TESObject, TESObjectCELL, TESObjectLAND, TESObjectREFR, TESPackage, TESQuest, TESRegion, TESRegionList, TESTopic, TESWaterListener) — zero hits, registry-element-only, or save-payload-only (TESQuest).
- **Combat/AI class models**: CombatAction, CombatController, CombatCoverMap, CombatGoal, CombatPlanner, CombatTargetMap, ActorMover, PatrolActorPackageData, SpectatorPackage, PathingLocation — all zero hits.
- **Magic/projectile class models**: AbsorbEffect, ActiveEffect, BoundItemEffect, MagicBallProjectile, MagicBoltProjectile, MagicProjectile, MagicModelHitEffect, MagicShaderHitEffect, MissileProjectile, NonActorMagicCaster — zero hits or RTTI-only (the two HitEffect subclasses).
- Remaining singletons (zero hits unless noted): AnimSequenceMultiple, Archive (INI strings + ArchiveFileState only), BGSAddonNode ×2, BGSPrimitive, BGSRagdoll, CellMopp, DebugText (registry element entries only), Explosion (unrelated comment only), FOCollisionListener, FutBinaryFileC, IOManager, LoadedReferenceMap, MessageHandler, Moon, NavMesh (ESM NAVM parse structs only), Sky (ESM texture-path strings only), std::runtime_error.

## F4-0 (4 deleting wrappers) — core-dtor census results
None of the 4 core dtors is MODEL-EXISTS-READY (READY total = 0), so **F4-0 cannot run yet**:
- G016:209 wrapper (VA 00674500) → core 0x00bfd0f0 = S024:421, owner **Menu** → NO-MODEL. (Prep §3 labels this wrapper "SleepWaitMenu scalar-deleting"; the core VA's own ledger row is keyed Menu — discrepancy recorded, not resolved.)
- G022:80 wrapper (007e8f40) → core 0x007dfab0 = G021:363, owner ActorMover → NO-MODEL.
- G061:26 wrapper (005b4800) → core 0x005b3a10 = S012:351, owner BSTempEffectParticle → NO-MODEL. (Prep §3 labels the wrapper NiControllerSequence; the core row's RTTI owner is BSTempEffectParticle — recorded as-is.)
- S004:622 wrapper (004bfd50) → core 0x00455a70 = S003:436, owner TESForm → **MODEL-PARTIAL** (TesFormBase exists; dtor list-removal semantics not modelled). This is the closest F4-0 prerequisite: F4-0's RegisteredEntry wrapper unblocks only after the TESForm dtor lands.

## Dispatch guidance (from this census)
- Do NOT dispatch further F4 transcription slices against the current tree expecting implementations: 0 READY, and the 24 PARTIAL rows each need their named members modelled on the existing type first (smallest first: TESForm, ArchiveFile, TESNPC, MagicHitEffect, DetailedActorPathHandler state structs).
- The NO-MODEL bulk (152) is subsystem-model work, sized by the groups above: ListBox (8 here + 7 in 1a), menu classes (14 here + 3 in 1a), NiTMap containers (6), LockFree containers (4+1 in 1a), BSScrapArray (3+1 in 1a), Havok classes (21), Ni*/BS* classes (~27).
- 68 identification-gated rows need the #28 identification pass before any census is possible; 14 keying-defect rows need the repair pass; 2 D-SEH rows belong to the D-SEH family.

## Caveats
- Twin/staging traces: several BSSimpleArray-named rows' traces describe containing-object teardowns — the census reports the trace as recorded in fam4_core.json; per-row binary re-verification remains each implementation slice's RA duty (prep §7).
- 13 cap-300 rows (incl. HighProcess, MiddleHighProcess, Projectile partials) have lower-bound traces; their PARTIAL rulings rest on the type existing + trace members beyond the proven fields, which the cap does not affect.
- Read-only lane: no code, ledger, or PC-tree changes (git grep / git show only).
