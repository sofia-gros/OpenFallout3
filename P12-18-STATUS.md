# OpenFallout3 — P12-18 VATS camera data lane (oversight O4) — STATUS

Lane started 2026-12-04 (JST). Base: port/main @ 710d30f (A:\Project\OpenFallout3).
Working copy: A:\Project\openfo3-p12-vatscam, branch port/p12-vats-camera. Local commits only, no push.
Owner pre-authorization in force (git/cargo/edits in this project's own worktrees pre-authorized).

## Scope (from OVERSIGHT-AUDIT O4)
CAMS 230 + CPTH 308 records: no parser anywhere in fo3_esm. PHASE12-PLAN 12-K assumed
"Phase 7's CAMS/CPTH data" existed — it does not; Phase 7 consumed only WEAP-DNAM VATS
fields. VATS and cinematic camera shots have no data path.
Fix shape: CAMS/CPTH typed parsers (layouts from the binary's readers — NO self-interpretation)
+ wire into the VATS/combat camera path so VATS plays the original's camera shots.

## Verification bar
- Full-population census: all CAMS/CPTH records in all 6 ESMs parse 0 errors / 0 drops.
- Every VATS camera reference resolves, or is proven dangling in the original data.
- Full workspace cargo test green.

## Log
- Read OVERSIGHT-AUDIT.md O4 + PHASE7-STATUS.md. Lane setup in progress.
- Clone ready: A:\Project\openfo3-p12-vatscam @ 710d30f, branch port/p12-vats-camera, clean.

## Layouts pinned from the binary's readers (f3_decomp cross-check, byte-matching source)

### CAMS — BGSCameraShot::Load = FUN_00507890 (form type 0x5B = 91)
Subrecords handled: EDID (zstring), OBND (bounds), MODL/MODT (model loader
FUN_00458210), MNAM (u32 FormID -> image-space modifier, stored on the model base),
DATA. DATA:
- size == 32 -> LEGACY struct {i32 action, location, target, flags; f32 playerMult,
  globalMult, maxTime, minTime}, mapped: minTime<-playerMult, mult<-globalMult,
  maxTime<-maxTime, cam<-minTime.
- else -> current 40-byte struct {i32 action @0, location @4, target @8, flags @12;
  f32 minTime @16, unk14 @20, mult @24, maxTime @28, cam @32, unk24 @36}
  (buffer memset 0, then chunk-bounded read — short chunks zero-fill the tail).

### CPTH — BGSCameraPath::Load = FUN_005066c0
Subrecords: EDID, OBND, DATA (PATH_DATA = 1 byte cFlags), CIDA->conditions,
SNAM (u32 CAMS FormID, repeatable, appended to the shot list in order),
ANAM (PATH_PARENT_IDS {u32 parent, u32 prev}).
NOTE on CIDA: the decomp labels the condition case "CIDA" and its helper
TESCondition::FUN_005ae230 checks the CURRENT chunk == "CTDA" (0x41445443) and
loads ONE condition per call. Shipped data carries bare CTDA subrecords (no CIDA
marker anywhere) — data + helper body agree: one CTDA subrecord = one condition.
Port parses bare CTDAs into Vec<TargetCondition> (same as INFO).

### Selection mechanism — BGSCameraPath::FUN_00506860(subject, target), byte-exact
- If record flags & 0x20 (Deleted; IsDisabled = (form_flags >> 5) & 1) -> no match.
- If own conditions (TESCondition::FUN_005ae140(actor, targetRef) — the Phase-3
  CTDA evaluator) fail -> no match.
- Self is a candidate iff (DATA cFlags & 0x80) != 0 OR shot list non-empty
  (list head fields @0x20/0x24 non-null).
- Children are tried in child-array order, depth-first; the first descendant
  match replaces self (deepest match wins). Caller iterates the manager's
  root array in order.
### Link step — FUN_00507020 (post-load), byte-exact semantics
ANAM parent/prev FormIDs resolved after load. Dangling parent/prev logs
"DEFAULT: Could not find parent path (%08X) for %s." and the path is STILL
inserted (root list if no parent; position: after prev if found, head if no
prev, end if prev missing or record deleted-flagged). FUN_00506c90 keeps
children grouped after parents in the manager array.

## Real-data census (Python probe, all 6 ESMs — Rust census will re-prove on the merged context)
- CAMS 230 (229 Fallout3.esm + 1 Zeta), CPTH 308 (307 + 1). Matches audit counts.
- CAMS subrecords: EDID 230, MODL 230 (226 + 4 with MODB also present), MNAM 228,
  DATA 230 = 40 bytes x226 + 36 bytes x4 (36 = current layout minus final f32,
  zero-filled by the loader's memset). No OBND in shipped CAMS.
- CPTH subrecords: EDID 308, DATA 308 (all 1 byte), ANAM 308, SNAM 384, CTDA 376.
- Reference resolution (raw ids): SNAM->CAMS 384/384, ANAM parent/prev->CPTH all
  resolve or 0, CAMS MNAM->IMAD 228/228. WEAP DNAM contains NO CAMS/CPTH FormID
  at any aligned offset (Phase 7's "VATS-camera fields" are not FormID refs) —
  no other record type references CAMS/CPTH by FormID in shipped data.

## Named seam (not invented here)
The per-frame playback composition (how a shot's action/location/target and
min/max time drive the actual camera transform, and the root-iteration call
site) is not pinned by the decomp reconstructions read for this lane. This
lane delivers: parsers + maps + the byte-exact selection/forest machinery in
fo3_combat::vats_camera with shot DATA exposed; the viewer has no VATS
playback mode yet (12-K in flight) to improvise against.

## CORRECTION to the seam note above (later same lane)
The selection mechanism WAS pinned byte-exact after all: FUN_00506860
(see "Selection mechanism" above) plus the FUN_00507020 link step and
IsDisabled = record flags bit 0x20. What remains unpinned is only the
per-frame playback composition of a single shot (registered as seam S13
in fo3_combat's ledger).

## Tree facts from the data probe (Fallout3.esm + Zeta)
14 root paths (DefaultHits, DefaultMissCams, MeleeWeaponAttack, FatManCams,
MysteriousStrangerCameras, PlayerDeath, ...), max depth 5, 189/308 paths
carry shots, CPTH DATA byte histogram {0: 36, 1: 270, 2: 2} (0x80 bit never
set in shipped data), no deleted-flagged CPTH, exactly one sibling group
with a branching prev (insertion order decides there — the port reproduces
FUN_00507020's insertion faithfully with the recorded load order).

## Implementation (branch port/p12-vats-camera)
- fo3_esm: records/camera.rs (CamsRecord / CpthRecord / CameraShotData,
  from the binary layouts above; unit tests incl. legacy-32 mapping and
  36-byte zero-fill), types REC_CAMS/REC_CPTH, reader::read_camera_maps
  (also returns CPTH load order), master: camera_shot_map /
  camera_path_map / camera_path_order + globalize_camera_refs
  (SNAM/ANAM/MNAM globalized like the Phase-8 package graph; CTDA
  params untouched, same rule as packages).
- fo3_combat: vats_camera.rs — CameraPathForest::build (FUN_00507020,
  dangling links -> CameraLinkWarning, insertion still happens),
  select / select_subtree (FUN_00506860; condition evaluation is a
  caller-supplied closure over &[TargetCondition] semantics — the viewer
  plugs fo3_script::evaluate_conditions in), shot_sequence.
  9 synthetic unit tests cover prev-chain order, dangling parent,
  deepest-wins, condition fallback, candidate rules (shots / 0x80),
  disabled pruning, root order.
- Tests: fo3_esm/tests/real_camera_test.rs (census: totals, strict
  subrecord accounting — unknown signature fails, DATA histograms,
  CTDA function indices < 130; merged-context resolution 384/384 SNAM,
  ANAM, 228/228 MNAM; MeleeDocuCamGunSet exemplars) and
  fo3_combat/tests/real_vats_camera_test.rs (forest: 14 roots, 0
  warnings, all 308 reachable, 189 shot-bearing; sibling order;
  open-condition selection reaches a shot-bearing path from every root).

## Verification state (2026-12-04, interrupted by PC connection loss)
- fo3_combat unit tests: **32 passed / 0 failed** (incl. all 9 new
  vats_camera tests). fo3_esm lib + fo3_combat lib compile (only
  pre-existing warnings).
- The `cargo test -p fo3_esm -p fo3_combat` run was interrupted when
  the SSH/Tailscale connection to the PC died mid-run ("server
  100.72.9.100 not responding", then proxy-closed on retries) while
  fo3_combat's golden_real_data suite was executing. The real-data
  suites (golden_real_data, real_camera_test, real_vats_camera_test,
  the other fo3_esm real_* suites) are therefore NOT yet verified,
  and the full workspace test + commit are still owed.
- Recovery when the PC is reachable again: re-run the suites with
  output Tee'd to a PC-side log (A:\Project\openfo3-re\staging\
  p12-18-test.log) so results survive another drop, then
  `cargo test --workspace`, then commit on port/p12-vats-camera.
