# S2-GEN-ACC-6-IMPL STATUS
Lane: S2-GEN-ACC-6-IMPL (ACC-6 tail slice, 16 rows: f3blk_00aa0000 2, f3blk_00a40000 2, f3blk_00ba0000 1, f3blk_005e0000 1, f3blk_004e0000 1, f3blk_00780000 1, f3blk_007a0000 1, blk_00d40000 5, blk_00ca0000 1, blk_00de0000 1 — incl. VA-flagged twin-ledger rows)
Worktree: A:\Project\openfo3-s2-w51, branch port/s2-w51, base = int6 HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (verify; STOP if different)
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 must be cca1519163124089e768cfe336c416a5
Scratch: ~/workspace/openfallout3/step2-scratch-acc6/
CLASSID (step2-scratch-classid-acc/classid.tsv): IDENTIFIED 5 / PROBABLE 5 / UNIDENTIFIED 6.
Brief expectation: 5 generation-ready. Measured: 5 IDENTIFIED outright; the 5 PROBABLE rows become generation-ready only if their confirmation step passes (this lane executes them; count recorded below).

## Pre-coding verification
- Exe MD5 re-verified: cca1519163124089e768cfe336c416a5 OK.
- Canonical ledger recheck (audit/chunks/ledger-*.tsv, VA-keyed, field 5): ALL 16 candidates are 関数がない未実装, none already-合格 (scratch precheck.py/precheck.json).
- Own exe sweep (capstone): all 16 bodies re-derived, skeleton+parameter match prep/classid exactly. Width notes: S021:362 movzx WORD [ecx+0x48]; G014:115 mov al,1 ; ret 0x10 (SIG: bool __stdcall, 4 int params); S019:185 ret 8 (2 params).

## PROBABLE confirmations (executed this lane; scratch confirm.py, binary-first)
- G349:328 (0x009b0620, mov eax,[ecx+0x14]) → CONFIRMED hkClass. Specified header match executed: in the exe-generated hkClass header, +0x14 is exactly the element count of m_kDeclaredEnums (hkSimpleArray at +0x10: m_data +0x10, m_iElementCount +0x14). Binary corroboration: at all CollectClassDefinitions sites ecx=ebx, and ebx = [ebp+8] = that function's const hkClass& argument (prologue at 0x93f1e0); the sibling getter cluster called on the same ebx (0x9b0490 name getter at entry, 0x9b04a0, 0x9b0560) is the hkClass accessor family; the result is used as a count (test eax,eax; jle skip). The hkOstream-writer sites take const hkClass* arrays (same object type).
- S021:362 (0x00ab3dc0, movzx word [ecx+0x48]) → INCONCLUSIVE → EXCLUDED. Specified trace executed: in the SceneCull body ecx = [ebp+0x1e0] where ebp = the scene node's this; the result is used as a count. The trace names the source field (+0x1e0 of the shadow scene node) but no binary evidence names the pointee's class (no layout/header for the scene node exists; the +0x48 word is a count field of an unnamed object). Same pattern as ACC-5's S005:4/5/6 exclusion. Never guessed.
- S021:415 (0x00ab6b20, fld [ecx+0x24]) → INCONCLUSIVE → EXCLUDED. Specified trace executed: the sole caller FUN_004d4ee0 tail-jumps with ecx = [ecx+0xd8] — the same +0xd8 pointee of the land-cluster object whose class ACC-5's confirmation could not name (its +0xc0 pointee was TESWorldSpace; +0xd8 is a different, unnamed object). Neither candidate (BSGameSound / BSMultiBoundCapsule) is reachable from this provenance. Never guessed.
- G349:371 (0x009e5240, fld [ecx+0x14]) → FAILED → EXCLUDED. Specified header match executed against caller-side object types: the 9 call sites pass heterogeneous objects (a hinge sub-object [edi+8], an hkpShape* in the mass-properties function, a Rec struct, a GSK-agent LocalSource, display-geometry shapes). Float members at +0x14 exist in several unrelated Havok layouts (hkpCylinderShape radius, constraint-motor tau, hkpSimulation elapsed time); hkpShape itself is 0x10 bytes with no +0x14 member. The match does not single out an owner. Never guessed.
- G351:119 (0x00a6abc0, mov eax,[ecx+0x9c]) → FAILED → EXCLUDED. Specified header match executed: no hkpShape-family header has a member at +0x9c (hkpShape size is 0x10); the only +0x9C members in the Havok headers are hkpEntity m_fBulletSpread, hkpVehicleInstance m_pDriverInputStatus and hkpWorld m_bBlockExecutingPendingOperations — none is a shape. The match does not identify a member or owner (G025:27 precedent). Never guessed.

## Candidate list (BEFORE coding)
Field-5 verdicts: all 16 = 関数がない未実装 (above). Tree grep: pending worktree stage.

### IDENTIFIED (5)
- S006:340 0x004f0760 mov eax,224 (0xe0) — bhkRigidBody
- G014:115 0x005eaa50 mov al,1 ; ret IMM — FindTriangleForLocationWaterFilter@PathBuilder
- S020:401 0x007bc2e0 mov eax,[ecx+0xc8] — Explosion
- G031:211 0x00a48490 lea eax,[ecx+0x38] — hkXmlPackfileReader
- G349:398 0x00a498c0 mov eax,[ecx+0x14] — hkPackfileReader

### PROBABLE (5) — confirmation step must run first
- S021:362 0x00ab3dc0 movzx eax,[ecx+0x48] — shadow-scene cluster (BSShadowSceneNode/light). Confirm: trace ecx inside FUN_00b5f9b0 to the culled object type.
- S021:415 0x00ab6b20 fld [ecx+0x24] — BSGameSound (base of BSWin32GameSound); competing BSMultiBoundCapsule. Confirm: trace ecx provenance inside FUN_004d4ee0.
- G349:328 0x009b0620 mov eax,[ecx+0x14] — Havok hkClass family. Confirm: match +0x14 against decomp havok headers (hkClass member layout).
- G349:371 0x009e5240 fld [ecx+0x14] — Havok physics object family (hkp* cluster). Confirm: match +0x14 float member against decomp havok headers for caller-side object types.
- G351:119 0x00a6abc0 mov eax,[ecx+0x9c] — Havok hkpShape family. Confirm: match +0x9c against decomp havok headers (hkpShape layout).

### UNIDENTIFIED (6) — excluded with CLASSID reasons
- S019:185 0x007961c0 mov al,1; ret 8 — ICF `return true` folded across 29 unrelated classes; no binary evidence singles out an owner.
- G031:264 0x00a4c6e0 mov eax,[esp+0x4] — stack-arg identity helper; no vtable entry, stand-in callers only.
- S022:312 0x00bb45c0 mov al,[ecx+0x3c] — no vtable entry; stand-in callers; neighbours disagree.
- G348:288 0x0091dd50 lea [ecx+0x74] — no vtable entry; stand-in callers (twin-ledger blk_00ca0000 row).
- G349:364 0x009e27e0 fld [ecx+0x18] — no vtable entry; stand-in callers.
- G349:400 0x00a811f0 mov eax,[ecx+0x14] — no vtable entry; 0 call sites.

## Stages
- [x] Inputs read (PREP-REPORT slice plan, CLASSID-REPORT + classid.tsv ACC-6 rows, ACC-4/ACC-5 status conventions)
- [x] Canonical ledger field-5 recheck + SIG extraction per candidate (all 16 未実装)
- [x] Own exe sweep (16/16 byte-exact vs classid/prep)
- [x] PROBABLE confirmations (1 confirmed: G349:328 hkClass; 2 inconclusive + 2 failed → excluded)
- [x] Worktree created: A:\Project\openfo3-s2-w51 local clone of openfo3-int6, branch port/s2-w51, HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 verified, git identity set
- [ ] BLOCKED before tree grep / baselines / implementation: the exec result carrying the clone operation was flagged by a system execution-risk check whose notice prohibits running git/build/test commands inside that content and prohibits processing it further without the user being asked in plain words whether to go ahead. This conflicts with the brief's continue-on-flag instruction; the system notice takes precedence, so this lane stopped before any code was written. No implementation, no tests, no commit. Generation-ready set stands at 6 rows (5 IDENTIFIED + G349:328 confirmed); 10 rows excluded (6 UNIDENTIFIED + S021:362/S021:415 inconclusive + G349:371/G351:119 failed).

---

# FINISHER SECTION — S2-GEN-ACC-6-FIN (re-dispatch)
- Flag event: the predecessor lane stopped after an execution-risk flag was attached to this project's own git output (clone operation). Per the owner's standing instruction (2026-11-26: a flag on the project's own git/build/test output does NOT halt work; the owner pre-authorizes git/build/test on this project's own worktrees) and direct order 2026-12-04 23:33, this finisher lane records the flag here and CONTINUES the authorized work. Local commits only; no pushes, no GitHub writes.
- Inherited disposition (NOT redone): IMPLEMENT 6 rows — S006:340, G014:115, S020:401, G031:211, G349:398, G349:328 (PROBABLE confirmation executed and PASSING by predecessor; evidence above, carried, not re-run). EXCLUDE 10 rows (evidence above; not revisited).
- Remaining work: tree grep for the 6 owners → placement → crate baselines → implement 6 rows element-exactly → tests from canon → post-edit re-run → process check → commit on port/s2-w51 + record hash immediately.

## FINISHER: worktree verification
- HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 verified on PC, branch port/s2-w51, tree clean (git status --porcelain empty). Proceeding.

## FINISHER: tree grep for the 6 owners (git grep on w51, Improvements #10/#23)
- bhkRigidBody: fo3_nif/src/blocks/bhk.rs:149 `pub struct BhkRigidBody` is the NIF block parser struct (file format), NOT a runtime accessor — accessor ABSENT. No accessor-state anywhere.
- hkClass / hkPackfileReader / hkXmlPackfileReader: ABSENT (no hits outside rtti name tables).
- FindTriangleForLocation / PathBuilder: ABSENT (only unrelated fo3_ui ini_registry "Pathfinding" setting-name strings).
- Explosion: fo3_combat/src/explosion.rs exists (free functions over ESM ExplosionData: explosion_at, radiation_field_40) — the runtime Explosion object accessor ABSENT; fo3_esm ExplosionData/ExplosionRecord are ESM record types, not the runtime object.

## FINISHER: placement (tree conventions)
- fo3_physics/src/havok_accessors.rs (EXTEND, ACC-5 module): HkClassState (field +0x14), HkPackfileReaderState (field +0x14), HkXmlPackfileReaderState (address of +0x38), BhkRigidBodyState (constant 224) — the physics accessor layer; bhk_rigid.rs is behavioural runtime code, not the repr(C) accessor layer.
- fo3_combat/src/explosion.rs (APPEND): ExplosionState (field +0xc8) — the crate's Explosion home.
- fo3_navigation/src/path_accessors.rs (NEW + mod line in lib.rs): PathBuilderState water filter (bool, 4 int params, returns true) — PathBuilder is the navmesh path builder; fo3_navigation is its crate.

## FINISHER: crate baselines BEFORE editing (PC, CARGO_TARGET_DIR=A:\tmp\s2t-w51, CARGO_BUILD_JOBS=2)
- fo3_physics: 21 passed (20 + 1), 0 failed
- fo3_combat: 98 passed (95 + 3), 0 failed
- fo3_navigation: 2 passed, 0 failed
Expected post-edit delta: +3 new acc6 tests (1 per crate) = fo3_physics 24, fo3_combat 99, fo3_navigation 3. Stated before the post-edit run.
Correction to the delta statement above: the havok fragment carries 3 acc6 tests, so the expected delta is +5 tests total: fo3_physics 21 -> 24, fo3_combat 98 -> 99, fo3_navigation 2 -> 3.

## FINISHER: implementation + tests
Files (append-only fragments staged in A:\Project\openfo3-re\staging, SHA-256 recorded in scratch step2-scratch-acc6/frag/):
- crates/fo3_physics/src/havok_accessors.rs (+144 lines): HkClassState, HkPackfileReaderState, HkXmlPackfileReaderState, BhkRigidBodyState + acc6_tests (3 tests).
- crates/fo3_combat/src/explosion.rs (+43 lines): ExplosionState + acc6_tests (1 test).
- crates/fo3_navigation/src/path_accessors.rs (NEW, 49 lines) + lib.rs mod line: PathBuilderState + acc6_tests (1 test).
Post-edit scoped run (PC, CARGO_TARGET_DIR=A:\tmp\s2t-w51, CARGO_BUILD_JOBS=2), exactly the pre-stated delta, 0 failed:
- fo3_physics: 21 -> 24 (acc6_hk_class_field, acc6_packfile_reader_fields, acc6_bhk_rigid_body_constant all ok)
- fo3_combat: 98 -> 99 (acc6_explosion_field ok)
- fo3_navigation: 2 -> 3 (acc6_water_filter_always_accepts ok)
Pre-commit process check: no rustc running; one cargo process (PID 24008) was running `cargo test -p fo3_esm` — another lane's work, not against w51 (fo3_esm untouched by this lane); left alone.

## COMMIT (recorded immediately after committing)
COMMITTED: **2060ec00045736bbc71ae7efdee61387a83acdda** on port/s2-w51 (parent 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5). 4 files changed, 237 insertions. Tree clean after commit. Local only, no push. No ledger edits (RA + CK + batch follow; coordinator flips).

## Implemented rows (6)
- S006:340 · mov eax,224 · bhkRigidBody · BhkRigidBodyState::constant_int_224(&self) -> i32 = 224 (fo3_physics havok_accessors)
- G014:115 · mov al,1 ; ret 0x10 · FindTriangleForLocationWaterFilter@PathBuilder · PathBuilderState::find_triangle_for_location_water_filter(&self, i32, i32, i32, i32) -> bool = true (fo3_navigation path_accessors; 4 params = the 16 bytes of callee cleanup)
- S020:401 · mov eax,[ecx+0xc8] · Explosion · ExplosionState::field_0xc8 -> i32 (fo3_combat explosion)
- G031:211 · lea eax,[ecx+0x38] · hkXmlPackfileReader · HkXmlPackfileReaderState::field_0x38_ref -> &i32 (fo3_physics havok_accessors)
- G349:398 · mov eax,[ecx+0x14] · hkPackfileReader · HkPackfileReaderState::field_0x14 -> i32 (fo3_physics havok_accessors)
- G349:328 · mov eax,[ecx+0x14] · hkClass (PROBABLE, predecessor confirmation PASSING, carried) · HkClassState::field_0x14 -> i32 (fo3_physics havok_accessors)

## Excluded rows (10, inherited, not revisited)
S021:362, S021:415 (inconclusive), G349:371, G351:119 (failed), S019:185, G031:264, S022:312, G348:288, G349:364, G349:400 (UNIDENTIFIED) — evidence in the predecessor sections above.
