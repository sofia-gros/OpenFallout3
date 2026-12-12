# S2-GEN-F4-1A-FIN STATUS
Lane: S2-GEN-F4-1A-FIN (PC finisher, w68, branch port/s2-w68). Slice F4-1a = 22 rows SET[0..21].
Owner pre-authorization applied (git/build/test on project PC worktrees pre-authorized 2026-11-26 / 2026-12-04; the execution-risk flag on the project's own git output did not stop this lane).

## Worktree verification (re-done by this lane)
A:\Project\openfo3-s2-w68: HEAD = ef78ff4d69ce22d07aa782f6fdbbe59c89181615 ✓, branch port/s2-w68 ✓, git status --porcelain empty (clean) ✓ before and after the census, identity Muse / muse@local ✓.

## Outcome: ALL 22 ROWS HELD — no port model in the current int6 tree
The per-row census below was run against the CURRENT tree (ef78ff4) with git grep over crates/. Every row's owner class has no port model (no type definition, Drop impl, or teardown function for the owner). Per the brief, held rows are the correct outcome; no type models were invented. NO crate was edited, NO tests were run (no edits to test), and NO commit was made — the census record is the deliverable.

## Per-row census (SET idx | ledger:line | VA | owner | census result)
| idx | ledger:line | VA | owner (RTTI, identification only) | result |
|---|---|---|---|---|
| 0 | G011:55 | 00460e20 | AnimIdle | NO MODEL — zero hits for AnimIdle in crates/; IDLE ESM record parsing (fo3_esm/records/idle.rs) and animation runtime (fo3_render/animation.rs, sequence.rs) contain no AnimIdle class. HOLD |
| 1 | G011:362 | 0047bbc0 | GridCellArray | NO MODEL — zero hits for GridCellArray / GridCellArray owner anywhere (only unrelated registry element names). HOLD |
| 2 | G012:4 | 00469140 | BSCullingProcess | NO MODEL for the owner — adjacent only: geometry.rs:496 `CullingProcess` is the base culling state (appended Vec<usize> only, no refcounted member), scene_graph.rs:280 `trait CullingProcess`, and rtti_objects.rs:1051 BS_CULLING_PROCESS_RTTI descriptor. No BSCullingProcess type and no member matching the canon +0xC4 refcounted pointer whose count the dtor decrements (deleting at zero). HOLD |
| 3 | G012:215 | 0049c490 | BGSDecalNode | NO MODEL — only rtti_objects.rs:55 BGS_DECAL_NODE_RTTI descriptor; no decal-node object model and no queued-object drain structure matching the trace's unkAC list walk. HOLD |
| 4 | G012:267 | 0049ead0 | TESRegionDataGrass | NO MODEL — fo3_esm/records/region.rs holds plain REGN parse structs only (RegionArea/RegionObject/RegionSound/RegionWeather/RegionGrass/RegionDataEntry/RegnRecord); no TESRegionData class model, no m_pkHelper member to delete. HOLD |
| 5 | G012:275 | 0049f0f0 | TESRegionDataLandscape | NO MODEL — same evidence as idx 4; no userData member model. HOLD |
| 6 | G012:308 | 004c1f50 | ImageSpaceModifierInstance | NO MODEL — zero hits for ImageSpaceModifierInstance; fo3_render/image_space_manager.rs models the manager, effect params and globals, post.rs models ImageSpaceState/ActiveImad — no instance class with a transformData member to zero. HOLD |
| 7 | G013:234 | 005d3de0 | BSScrapArray<AStarNode<PathSmootherPOVNode, PathSmootherPOVLink>*> | NO MODEL — zero hits for ScrapArray/Scrap in crates/; no scrap-array container (canon dtor calls the array's own Free, then zeroes data/capacity/size). HOLD |
| 8 | G014:74 | 005e6ef0 | ReferenceObstacleArray | NO MODEL — zero hits for ReferenceObstacle; obstacle hits are only simple-array registry element names and ini settings. HOLD |
| 9 | G014:96 | 005e9570 | LockFreeQueue<bhkRigidBody*> | NO MODEL — zero hits for LockFreeQueue in crates/. HOLD |
| 10 | G014:345 | 005ffac0 | PathingLOSGridMap | NO MODEL — no PathingLOSGridMap type; only a bs_simple_array_dtors.rs registry element entry for PathingLOSGridCell* (a different owner) and navm record parsing. HOLD |
| 11 | G015:151 | 00656760 | ListBox<BGSPerk*> | NO MODEL — zero hits for ListBox in crates/; no ListBox class system at all. HOLD |
| 12 | G016:35 | 00662d40 | ListBox<BGSNote*> | NO MODEL — same ListBox evidence as idx 11. HOLD |
| 13 | G016:39 | 00663170 | ListBox<TESObjectREFR*> | NO MODEL — same ListBox evidence as idx 11. HOLD |
| 14 | G016:43 | 006635a0 | ListBox<BGSQuestObjective*> | NO MODEL — same ListBox evidence as idx 11. HOLD |
| 15 | G016:55 | 00664750 | ListBox<TESQuest*> | NO MODEL — same ListBox evidence as idx 11. HOLD |
| 16 | G016:64 | 006669b0 | BSSimpleArray<BSStringT<char>> | NO MODEL for this instantiation — the generic BSSimpleArray<T> model exists (fo3_gamebryo_core/bs_simple_array_dtors.rs) but there is no BSStringT element model anywhere in crates/, the port array has no Clear() teardown, the canon dtor body is exactly a Clear() call (element-destroying), which is a different shape from the shared destroy_buffer body, and the destructor registry in that file has no BSStringT entry. HOLD |
| 17 | G016:87 | 00668bb0 | MessageMenu | NO MODEL — fo3_ui/menu_accessors.rs:304 MessageMenuState is a zero-sized marker whose only proven member is a constant return (1001); no fields, and no port model of the menu-manager globals the canon dtor writes (sets a global flag true, zeroes a global, conditionally sets another global flag). HOLD |
| 18 | G016:186 | 006729a0 | RepairMenu | NO MODEL — menu_accessors.rs:326 RepairMenuState is the same zero-sized constant-only marker (1035); no fade-control member and no global cell matching the canon dtor (fade-control teardown call with code 0xfa9, then zeroing a global). HOLD |
| 19 | G016:205 | 006743d0 | RepairServicesMenu | NO MODEL — menu_accessors.rs:337 RepairServicesMenuState is the same zero-sized constant-only marker (1058); no member at offset 0x68 and no global cell matching the canon dtor (zero a global, then teardown-call on the member). HOLD |
| 20 | G016:357 | 0067e7d0 | ListBox<BGSSaveLoadFileEntry*> | NO MODEL — same ListBox evidence as idx 11 (zero ListBox hits). HOLD |
| 21 | G016:369 | 0067f130 | ListBox<StartMenu::Option*> | NO MODEL — same ListBox evidence as idx 11; StartMenuState marker (menu_accessors.rs) belongs to StartMenu itself, not to this ListBox owner. HOLD |

## Disclosed seams (for the RA)
- Idx 2, 16, 17–19, 21 have ADJACENT port material (base-class state, generic container, zero-sized menu markers, RTTI descriptors) that documents the owner exists in the port's awareness but carries none of the members/globals the canon destructors act on; each was ruled NO MODEL rather than stretching the adjacent material into a teardown it cannot express in trace order.
- Idx 16 is the nearest miss: if a BSStringT port model and a Clear() teardown for the generic array land later, this row becomes implementable against bs_simple_array_dtors.rs.
- ListBox rows (11–15, 20, 21) all unblock together if a ListBox class model is ever ported; menu rows (17–19) unblock with a menu-manager globals model.

## Bookkeeping
- Files changed: none. Crates edited: none. Baselines/post-edit test counts: not applicable (no edits; pre-stating counts would be vacuous).
- Commit: NONE (explicit no-commit outcome per the brief — all rows held).
- Worktree left clean at ef78ff4 on port/s2-w68.
