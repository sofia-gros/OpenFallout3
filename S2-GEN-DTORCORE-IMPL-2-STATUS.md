# S2-GEN-DTORCORE-IMPL-2 STATUS

- Lane: S2-GEN-DTORCORE-IMPL-2 (PC implementation, GEN-DTORCORE slice 2)
- Worktree (assigned): A:\Project\openfo3-s2-w62, branch port/s2-w62, base = slice-1 commit 16f12ef9a4335e5eaf11c7ee33322d97e1bd4048 (port/s2-w59)
- Owner pre-authorization noted: git/builds/tests on this project's own worktrees pre-authorized (2026-11-26 standing + 2026-12-04 23:33). Local commits only, NO pushes, NO ledger edits.
- Scratch: ~/workspace/openfallout3/step2-scratch-gen-dtorcore-impl2/

## Derived slice-2 set (stated BEFORE coding, from family_table.tsv myself)

Method: distinct true-VA functions in family_table.tsv whose function was NOT implemented in slice 1 (slice 1 = ledgers S020+G014+S012+S013 = 61 distinct functions / 64 ledger rows incl. 3 duplicate-VA offset rows), minus the brief's exclusions.

- Total family: 103 ledger rows / 99 distinct functions.
- Remaining ledger rows after slice 1: 103 - 64 = 39 rows.
- Of those 39: G041:245 (OFFSET-B, UNIDENTIFIED, no COL/TypeDescriptor) is EXCLUDED per brief; G041:18 is a duplicate-VA offset row whose true function (UNavMeshClosedDoorInfo, A) was already implemented in slice 1 (twin S012:426) — no new code.
- **Slice-2 implementable set: 37 distinct functions / 37 ledger rows / 28 distinct owners (22 plain destructor bodies A + 15 scalar-deleting destructors B; the offset-only bhkRagdollController::BoneTransf A is counted in the 22 as variant OFFSET-A in the table).**

### Discrepancy vs brief expectation (recorded per brief instruction)
Brief expected "99 - 61 = 38 distinct". That arithmetic includes the UNIDENTIFIED G041:245 function, which the same brief explicitly excludes; 99 - 61 - 1 (excluded) = 37. Ledger-row expectation "~39" = the 39 remaining rows, of which 1 is the excluded row and 1 is the already-implemented duplicate twin, leaving 37 new rows. No other material difference.

### Slice-2 rows (ledger:line, element identity, variant)
- G008:2 PAVTESBoundObject@@ A
- G015:76 PAUSubtitleData@HUDMainMenu@@ A
- G015:182 PAVTESLoadScreen@@ A
- G016:79 PAUMessageMenuEntry@MessageMenu@@ B
- G016:334 PAVOption@StartMenu@@ B
- G016:335 PAVUserOption@StartMenu@@ B
- G018:102 PAVActor@@ A
- G019:17 PAVTESIdleForm@@ A
- G019:18 PAVTESIdleForm@@ B
- G020:367 PAVItemChange@@ A
- G020:368 PAVItemChange@@ B
- G021:37 PAVBGSBodyPart@@ A
- G021:40 PAVBGSBodyPart@@ B
- G022:58 UActorAvoidanceData@DetailedActorPathHandler@@ A
- G022:59 UActorAvoidanceData@DetailedActorPathHandler@@ B
- G022:200 VSandBoxChoiceListItem@@ A
- S009:195 PBD A
- S009:200 PBD B
- S009:201 F B
- S009:203 ULookIK_Head_DATA@LookIK_DATA@@ B
- S009:499 PAVBGSHeadPart@@ A
- S014:158 PAVSpecialBookTextItem@SPECIALBookMenu@@ A
- S014:159 PAVSpecialBookButton@SPECIALBookMenu@@ A
- S015:542 PAD A
- S015:71 PAD B
- S016:144 UReconstructFormData@@ A
- S016:145 UOffsetData@@ A
- S016:263 PAVBGSLoadFormBuffer@@ A
- S019:341 VCoverReservation@@ A
- S019:342 VCoverReservation@@ B
- S021:163 VNiFrustumPlanes@@ A
- S023:199 PAVBSHash@@ B
- S024:332 UButtonIcon@@ A
- S024:333 UButtonIcon@@ B
- S024:380 PAUsPrintData@DebugText@@ A
- S024:381 PAUsPrintData@DebugText@@ B
- G041:129 UBoneTransf@bhkRagdollController@@ A (offset-only; ledger VA points at preceding function, true start after pad)

Owners (28): TESBoundObject*, HUDMainMenu::SubtitleData*, TESLoadScreen*, MessageMenu::MessageMenuEntry* (B-only), StartMenu::Option* (B-only), StartMenu::UserOption* (B-only), Actor*, TESIdleForm*, ItemChange*, BGSBodyPart*, DetailedActorPathHandler::ActorAvoidanceData, SandBoxChoiceListItem, const char* (PBD), short (F, B-only), LookIK_DATA::LookIK_Head_DATA (B-only), BGSHeadPart*, SPECIALBookMenu::SpecialBookTextItem*, SPECIALBookMenu::SpecialBookButton*, char* (PAD), ReconstructFormData, OffsetData, BGSLoadFormBuffer*, CoverReservation, NiFrustumPlanes, BSHash* (B-only), ButtonIcon, DebugText::sPrintData*, bhkRagdollController::BoneTransf.
Combined registry after this slice: 45 + 28 = 73 owners, 61 + 37 = 98 functions (= all 99 family functions minus the 1 held UNIDENTIFIED).

## Test plan (PRE-STATED before post-edit run)
- Baseline: re-measure cargo test -p fo3_gamebryo_core on w62 pre-edit; expected 319 passed / 0 failed (slice-1 count at 16f12ef).
- Expected post-edit: baseline + 4 = 323 passed / 0 failed (any other delta stops the batch).
- New test names (4, slice-1 shape, in the same module):
  1. slice2_registry_matches_census
  2. slice2_destroy_buffer_releases_buffer_then_zeroes_in_order
  3. slice2_destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable
  4. slice2_scalar_deleting_destructor_flag_controls_self_release

- EXECUTION-RISK FLAG NOTE: a tool result carrying this project's own git output (w59 origin URL query) was flagged by the runtime execution-risk check. Noted here per the owner's standing instruction (2026-11-26) and the lane brief; work continues on this project's own worktrees as pre-authorized. The flagged content was only read as text; nothing from it was executed.
- Clone: git clone --local w59 -> w62 succeeded. HEAD at clone = 16f12ef9a4335e5eaf11c7ee33322d97e1bd4048, tree clean (empty porcelain), git identity set. NOTE: clone --local set w62's origin to the local w59 path; w59's own origin is the GitHub URL, so w62's origin is re-pointed to that same GitHub URL to match the source config (no fetch/push will be made).
- Telemetry before: A: 113.77 GB free, C: 32.48 GB free (both above 30 GB floor; C close to floor, watched), RAM free 22.25 / 31.92 GB.

## Progress
- [x] w62 clone + HEAD/clean verification — HEAD 16f12ef, clean, branch port/s2-w62 created, origin = https://github.com/sofia-gros/OpenFallout3.git, identity set.
- [x] baseline test — fo3_gamebryo_core on w62 pre-edit: **319 passed / 0 failed** (matches expected slice-1 count at 16f12ef). First attempt failed on a cmd `set` trailing-space quirk (CARGO_BUILD_JOBS parsed as "2 "); fixed with quoted set per brief, rerun clean.
- [x] code extension — bs_simple_array_dtors.rs only: registry extended 45 -> 73 owners / 61 -> 98 functions (+28 entries: 22 A incl. offset BoneTransf, 15 B across owners), helpers unchanged, slice-2 constants added (SLICE2_START=45, SLICE2_OWNER_COUNT=28, SLICE2_FUNCTION_COUNT=37), +4 slice2 tests named as pre-stated. No row deviated from the prep's machine-checked A/B skeletons (prep checked all 96 strict bodies with zero deviations; the offset BoneTransf row is skeleton A at its true start per prep/family_table). Naming grep on the new file: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses (only dummy test vtable words).
- [x] post-edit test — **323 passed / 0 failed** = baseline 319 + 4 exactly, as pre-stated. All 4 new slice2 tests present and ok in the log (slice2_registry_matches_census, slice2_destroy_buffer_releases_buffer_then_zeroes_in_order, slice2_destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable, slice2_scalar_deleting_destructor_flag_controls_self_release); slice-1's 4 tests also ok.
- [x] commit — **3e62c4d8152c0a5f63504c9ffede81a17fa95608** on port/s2-w62 (parent 16f12ef; 1 file changed, +243/-2: crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs). Tree clean after commit. Local commit only, no push, no ledger edits.
- W50 rule: A:\tmp\s2t-w62 DELETED (Test-Path False verified).
- Telemetry after: A: 114.07 GB free, C: 32.47 GB free (floors OK), RAM free ~22.1 GB during test.

## RESULT — COMPLETE
Slice 2 implemented: 37 distinct functions / 28 owners added to the bs_simple_array_dtors registry (combined registry now 73 owners / 98 functions = all identified family functions; G041:245 UNIDENTIFIED and the 9 D-SEH rows remain excluded as instructed). Row/function list is the derived set in the section above. Zero skeleton deviations encountered. Baseline 319/0 -> post 323/0. Commit 3e62c4d8152c0a5f63504c9ffede81a17fa95608 on port/s2-w62 in A:\Project\openfo3-s2-w62.
