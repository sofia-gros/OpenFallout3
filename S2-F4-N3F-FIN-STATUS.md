# S2-F4-N3F-FIN STATUS
Lane: finisher for N3-F (BS misc + audio, 7 destructor bodies)
Base: 83c95e9 -> worktree A:\Project\openfo3-s2-w98, branch port/s2-w98
SPEC: step2-scratch-f4-n3-prep/SPEC.md §7 (N3-F)
Commit: f0f226f23c32a69dfcb6bbaff8bf4af278d27c04 (local only, no push)

## Rows (7) — all implemented in crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
- F-1 (ledger-S021.tsv, 297, 00aae5e0) BSParticleSystemManager -> destroy_bs_particle_system_manager
- F-2 (ledger-S021.tsv, 323, 00aafff0) NiBSBoneLODController -> destroy_ni_bs_bone_lod_controller
- F-3 (ledger-S021.tsv, 372, 00ab4500) BSPortalGraph -> destroy_bs_portal_graph
- F-4 (ledger-S023.tsv, 250, 00bcd9b0) BSFile -> destroy_bs_file
- F-5 (ledger-S023.tsv, 422, 00bd1ff0) BSAudioManager -> destroy_bs_audio_manager
- F-6 (ledger-S023.tsv, 517, 00bd8270) BSWin32AudioListener -> destroy_bs_win32_audio_listener
- F-7 (ledger-S023.tsv, 539, 00bdaa50) BSWin32GameSound -> destroy_bs_win32_game_sound

## Verified state
- Ledger re-verified this lane: all 7 rows field5 == 関数がない未実装, physical lines match SPEC, VA in field 1 matches.
- PC worktree re-verified: branch port/s2-w98, HEAD 83c95e9ee2dae5d97f978eba6fa0032d4151d62b, clean, user.name sofia-gros / user.email sofiagros4@gmail.com, origin https://github.com/sofia-gros/openfallout3.git.
- Predecessor disassembly dumps re-read in full; every offset/gate/order/constant checked against SPEC §7 + dumps before writing.
- SPEC nuance applied: BSPortalGraph step-5 zero stores ([+0x6c],[+0x74],[+0x70]) are INSIDE the [+0x6c]!=0 branch; pinned by test portal_graph_array_branch_skipped_keeps_size_and_capacity.
- No decompiler identifiers (FUN_/DAT_/param_/Cls_) in port code or comments (grep clean).

## Tests
- fo3_gamebryo_core: baseline 529 (at base) -> 562 passed, 0 failed. +33 new tests (exactly the SPEC estimate), in mod fam4_n3f_dtor_tests.
- Private CARGO_TARGET_DIR A:\Project\openfo3-s2-w98\target-n3f (removed after the run); only fo3_gamebryo_core touched, fo3_nif not used.
- Test-pin gate: every conditional store/call is pinned in an observable state, including: BSFile close gate (both conditions separately), BSWin32AudioListener single Release (returns 2, exactly 1 call), BSWin32GameSound counter placement (first release of the +0x1a0 member observes the already-decremented counter via a counter-pointer snapshot in the recording release hook), struct-field free order 0x18/0x20/0x1c with null-field skip, dead re-decrefs in BSPortalGraph (exactly one decrement per object).

## Pin limits / SPEC corrections
- No further SPEC corrections: SPEC §7 + the predecessor nuance fully matched the dumps.
- Modelling note (not a pin limit): BSWin32GameSound struct-member (+0x228) fields are original-width 4-byte words; the port reads them as u32 words and releases them as block pointers (64-bit host pointers cannot be stored at 4-byte-spaced offsets). All three field gates and their order are pinned by test.
- cargo fmt --check reports pre-existing diffs across the base file (and other files); the file was not reformatted to avoid unrelated churn.

## Remaining-work checklist
- [x] Verify 7 ledger rows field5 == 関数がない未実装
- [x] Re-verify PC worktree w98 (branch, HEAD 83c95e9, clean, identity, origin)
- [x] Inspect ni_runtime_dtors.rs style/hooks at base
- [x] Implement 7 appends
- [x] Tests +33, test-pin gate
- [x] Scoped PC tests fo3_gamebryo_core 529 -> 562, 0 failures
- [x] Commit local f0f226f23c32a69dfcb6bbaff8bf4af278d27c04, no push
- Ledger flips / STEP2-STATUS.md edits: NOT done (later RA/CK lanes, per brief).
