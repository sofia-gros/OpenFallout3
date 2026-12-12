# S2-F4-N4D-IMPL STATUS — COMPLETE
Lane: implementation BSTempEffect 3 dtors (005afc90 Debris, 005b0750 GeometryDecal, 005b3a10 Particle)
Worktree: PC A:\Project\openfo3-s2-w102 branch port/s2-w102 base b16892b (w93 local clone)
Commit: d04cf84 "Port N4-D BSTempEffect destructors (3 rows)" — LOCAL ONLY, no push
Rows: (S012,330) 005afc90 BSTempEffectDebris; (S012,341) 005b0750 BSTempEffectGeometryDecal; (S012,351) 005b3a10 BSTempEffectParticle

## Verified state
- [x] SPEC §0/§5 read; ledger rows confirmed field5 == 関数がない未実装 (anchored grep + census.json)
- [x] Own disassembly verified: all 3 prep dumps re-read instruction-by-instruction, agree with SPEC §5
- [x] Worktree created as local clone from w93, origin re-pointed, git identity set, base = b16892b
- [x] Implementation: new crates/fo3_gamebryo_core/src/bs_temp_effect_dtors.rs (1226 lines incl. lib.rs mod line)
  - destroy_bs_temp_effect_debris / destroy_bs_temp_effect_geometry_decal / destroy_bs_temp_effect_particle
  - Shared local helpers: checked_ref_release (decrement target member+0x04, deleting call on ==0), detach_scene_object (parent at obj+0x18, detach slot +0xe8 modelled as hook)
  - lib.rs: + pub mod bs_temp_effect_dtors;
- [x] cargo test -p fo3_gamebryo_core on PC (windowless, private CARGO_TARGET_DIR target-w102): **572 passed / 0 failed** (base 555/0, +17 exactly as SPEC estimate; second run EXIT=0). No warnings from the new file.
- [x] Commit d04cf84 recorded. Ledger rows NOT flipped; STEP2-STATUS.md NOT edited.

## Remaining work
- None for this lane. RA + CK lanes follow from coordinator.

## SPEC corrections / binary-vs-SPEC notes
- No SPEC error. One wording nuance clarified from the binary: in D-1/D-2/D-3 the zero store after a checked decref sits INSIDE the non-null path (a null member skips both the decref and the clear); SPEC D-1 called it "unconditional position" — implemented per the binary (inside non-null), matching SPEC D-2/D-3 phrasing. No trace difference for any reachable state beyond that reading.
- D-2 GeometryDecal: scene-object step reloads [+0x1c] after the detach call before the decref (binary 0x5b07ab reload) — modelled.
- D-1 Debris: scene object reloaded from [+0x18] before the mode branch and again between the two mode-one calls (binary 0x5afd00 / 0x5afd0f reloads) — modelled and pinned by the mutating-hook test.

## Test-pin notes
- Every conditional store/call is pinned in a non-no-op state: registry remove (args manager/raw/0/1), detach (parent+object), parent-null gates, mode branch both ways (mode==1 and mode==2, plus ungated null-object mode calls), flag-byte member teardown (set and clear), buffer free, all checked decrefs (delete on reaching zero, no delete on nonzero, slot cleared vs retained per body), member-teardown-first ordering (Particle), base tail call ordering.
- Dead repeated decrefs (D-1 step 7, D-2 step 7, D-3 step 7): impossible to pin as firing — the slot is provably always null when reached (cleared inside the preceding non-null path, or originally null). Pinned instead as observable no-ops: full-object tests assert each counted object is decremented EXACTLY once. RA to judge.
- Mode reload pin: debris_full_object_mode_one_with_slot_replacement — first mode call replaces the scene slot via a static owner pointer; second mode call and the checked release then act on the replacement, proving both reloads.
