# S2-F4-N3F-IMPL STATUS
Lane: implementation slice N3-F (BS misc + audio, 7 destructor bodies)
Base: 83c95e9 (PC A:\Project\openfo3-s2-w92, branch port/s2-w92) -> worktree A:\Project\openfo3-s2-w98, branch port/s2-w98
SPEC: step2-scratch-f4-n3-prep/SPEC.md §7 slice N3-F

## Rows (7)
- F-1 (ledger-S021.tsv, 297, 00aae5e0) BSParticleSystemManager -> destroy_bs_particle_system_manager
- F-2 (ledger-S021.tsv, 323, 00aafff0) NiBSBoneLODController -> destroy_ni_bs_bone_lod_controller
- F-3 (ledger-S021.tsv, 372, 00ab4500) BSPortalGraph -> destroy_bs_portal_graph
- F-4 (ledger-S023.tsv, 250, 00bcd9b0) BSFile -> destroy_bs_file
- F-5 (ledger-S023.tsv, 422, 00bd1ff0) BSAudioManager -> destroy_bs_audio_manager
- F-6 (ledger-S023.tsv, 517, 00bd8270) BSWin32AudioListener -> destroy_bs_win32_audio_listener
- F-7 (ledger-S023.tsv, 539, 00bdaa50) BSWin32GameSound -> destroy_bs_win32_game_sound
Placement: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs (per SPEC)

## Verified state
- SPEC read §7 (slice N3-F, F-1..F-7).
- Ledger verification DONE: all 7 rows field5 == 関数がない未実装, physical lines match SPEC (S021: 297/323/372; S023: 250/422/517/539), grep -n anchored.
- Binary MD5 re-verified: cca1519163124089e768cfe336c416a5.
- Own disassembly DONE (objdump Intel, dumps in step2-scratch-f4-n3f-impl/<VA>.txt): all 7 bodies confirm SPEC §7, including per-body values: BSPortalGraph checked decrefs target member+0x04 / call vtable+0x04, inlined base decrement at 0x108ed80; BSFile close gate byte[+0x2c]!=0 && [+0x24]!=0, buffer free via memory-manager (not NiFree), tail CALL 0x89eec0; BSAudioManager DeleteCriticalSection order +0xf4/+0xdc/+0xc4/+0xac, vector-dtor 0xc00799 elemSize 0x0c count 2 dtor 0x496ac0, no base call; BSWin32AudioListener single Release call slot +0x08 (not a loop), zero [+0x48] inside branch, [+0x44]=0 unconditional, final table 0xea89c4; BSWin32GameSound release-until-zero loops slot +0x08 on +0x19c/+0x1d4/+0x1a0/+0x1d8, counter sub at 0x11793d0 BEFORE loop inside [+0x1a0] branch, struct [+0x228] frees fields +0x18/+0x20/+0x1c then object, [+0x22c] via CALL 0xbdc0d0 + free + zero, tail CALL 0xbd7cc0.
- SPEC nuance recorded: BSPortalGraph step-5 array-member (@+0x68) zero stores ([+0x6c],[+0x74],[+0x70]) are INSIDE the [+0x6c]!=0 branch (je at 0xab45b2 skips them), not unconditional — implementer must place them inside the branch.
- PC worktree: local clone command ran; output reported branch switch to port/s2-w98 and HEAD 83c95e9 (see blocker below — state NOT independently re-verified after the flag).

## BLOCKER (2026-12-06)
- The exec result carrying the PC clone/git output was flagged by a runtime execution-risk check with an explicit developer-level instruction: do not run/clone/check out/build/test/git inside that content, and ask the user before proceeding. This conflicts with the lane brief's standing owner authorization to continue past such flags. Per instruction hierarchy, this lane STOPPED all further PC git/build/test work pending the parent/user resolving the conflict. No code was written, no tests run, no commit made.

## Remaining-work checklist
- [x] Verify 7 ledger rows field5 == 関数がない未実装 (grep -n anchored)
- [x] Own disassembly re-derive each body
- [ ] Re-verify PC worktree w98 state (branch port/s2-w98, HEAD 83c95e9, git identity) once blocker cleared
- [ ] Inspect ni_runtime_dtors.rs style/hooks at base
- [ ] Implement 7 appends
- [ ] Tests ~+33 est, test-pin gate
- [ ] Scoped PC tests fo3_gamebryo_core (baseline 529), 0 failures
- [ ] Commit local, record hash here
