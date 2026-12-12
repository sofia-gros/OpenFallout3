# S2-REHOME-GIGM-IMPL — Status

Lane: S2-REHOME-GIGM-IMPL (re-home G-I…G-M slice, 27 of 30 rows, onto int6 BsExtraData model)
Started: 2026-12-05 17:24 JST — COMPLETE 2026-12-05
Base: int6 23d1ba9abe8be21a817aeba10851441fa323796c, branch port/s2-w36, worktree A:\Project\openfo3-s2-w36
Spec: S2-REHOME-GIGM-ANALYSIS-STATUS.md (RE-HOME 27, STAY 3 type-131 lines 300/536/781 — NOT implemented, NOT claimed; Q-A not decided by this lane)
File changed: crates/fo3_gamebryo_core/src/extra_data.rs only (+656 insertions, 0 deletions — purely additive)

## COMMIT: 4c289f33e144bd493e3d6dca9d2582d3415a5fff (branch port/s2-w36, local only, no push)

## Stages
- [x] Stage 0: early status + worktree setup (local clone, branch, identity, HEAD verify)
- [x] Stage 1: baseline recorded (84 passed / 0 failed at 23d1ba9, per brief INT-18 count)
- [x] Stage 2: implementation N1–N9b (27 rows)
- [x] Stage 3: 23 tests (gi_gj_gk1_gl_gm_rehome_tests)
- [x] Stage 4: PC cargo check PASS + cargo test 107 passed / 0 failed, committed, hash recorded

## Verification (PC, w36, CARGO_TARGET_DIR=A:\tmp\s2t-w36, CARGO_BUILD_JOBS=2)
- cargo check -p fo3_gamebryo_core: exit 0
- cargo test -p fo3_gamebryo_core: **107 passed / 0 failed** (baseline 84 + 23 new)
- Telemetry before runs: RAM free 20309 MB; A: free 96.2 GB; C: free 30.9 GB (floor 30 GB — nothing written to C:); GPU temp 46 C
- Process checks: before the test run another lane's cargo test (not w36) was running — waited until clear. Before committing, running cargo/rustc were an int6 fo3_viewer release build — none against w36.

## Implemented rows (27) — ledger-S001 line + VA
- G-I triple copy-out (5): 297 (0x0040ad40, t79), 298 (0x0040ad80, t125), 299 (0x0040adc0, t138), 301 (0x0040ae40, t134), 302 (0x0040ae80, t135)
- G-J set-or-create triple (5): 534 (0x004103e0, t125), 535 (0x004104d0, t138), 537 (0x004106b0, t134), 538 (0x004107a0, t135), 539 (0x00410890, t79)
- G-K1 type-only ctors (6): 716 (0x0041d670, t31), 717 (0x0041d690, t22), 718 (0x0041d6b0, t23), 719 (0x0041d6d0, t62), 796 (0x0041eaf0, t128), 810 (0x0041f010, t24)
- G-L direct cast-compares (6): 746 (0x0041dd80, t59), 748 (0x0041dde0, t81), 751 (0x0041de60, t60), 753 (0x0041dec0, t30), 757 (0x0041df80, t63), 792 (0x0041e9f0, t107)
- G-M 3-arg ctors (5): 778 (0x0041e420, t79), 779 (0x0041e450, t125), 780 (0x0041e480, t138), 782 (0x0041e4e0, t134), 783 (0x0041e510, t135)

## NOT implemented (3 STAY rows, type 131 — flips remain on w27 basis 5395d44)
- Line 300 (0x0040ae00, G-I), line 536 (0x004105c0, G-J), line 781 (0x0041e4b0, G-M). No *_for_type_131 wrapper exists; triple()/set_triple() are NOT armed for ExtraWeaponIdleSound (pinned by test 23). Q-A left undecided, per brief.

## Implementation summary (seams N1–N9b, all additive)
- N1: new variants ExtraTriple7D (0x7D) / ExtraTriple8A (0x8A) with struct+new, enum/type_id/is_not_equal arms, typed getter pairs get_extra_triple7_d / get_extra_triple8_a.
- N2: ExtraDataTriple { id: i32, flag: u8, value: u32 }.
- N3/N4: ExtraData::triple() / set_triple() armed for the 5 triple variants only.
- N5: triple_or_default + triple_for_type_{79,125,138,134,135}.
- N6: set_or_remove_triple composed from existing remove_found_entry / get_by_type_mut / add (tail for these types) + 5 wrappers.
- N7: new_for_type_{79,125,138,134,135}(id, flag, value).
- N8: new_for_type_{22,23,31,62,128,24}() — type 31 keyed by byte (variant ExtraEnableParent NOT renamed).
- N9: NEW differs_from_kind_dword_direct (cast + payload dword only, NO base_differs, NO is_not_equal delegation) + 6 wrappers differs_from_{random_teleport_marker, linked_ref, merchant_container, levelled_creature_modifier, poison, primitive}.
- N9b: ONE new payload_dword_at arm: ExtraDataValue1E at 0xC (type 30).
- No existing body modified. Naming: no decompiler identifiers, no canon addresses in code/comments/tests (grep-verified).

## Deviations / notes for RA
1. Test-19 receiver plant: analysis suggested ExtraCount (type 36), but ExtraCount has NO payload_dword_at arm on int6 (projection None), so it cannot plant an equal payload dword and the pin would fail for a projection reason, not the trace reason. Receiver planted as ExtraDataValue20 (type 32, non-kind WITH +0xC dword projection) — same discriminating property: a G-H-shaped or is_not_equal-delegating implementation FAILS this test, the direct implementation passes.
2. Test-21 expected values: analysis text "::new(0x09AB_CDEF as i32) -> Some(0x89AB_CDEF)" is arithmetically inconsistent (storing 0x09AB_CDEF reads back 0x09AB_CDEF; the MSB cannot flip). Used the GH test-12 pattern instead: new(0x89AB_CDEF_u32 as i32) -> Some(0x89AB_CDEF), pinning exact bit preservation incl. MSB. Analysis-vs-RA disagreement class: canon semantics (bit-exact store/read) govern.
3. An execution-risk check flagged this project's own git-clone output during setup. Per owner standing pre-authorization (2026-11-26 / 2026-12-04) for this project's own worktrees, noted here and CONTINUED — pipeline not parked.
4. Two compile-fix iterations during testing (overflowing-literal in the type-32 receiver plant; the test-21 pattern above) — both in the NEW test module only, no implementation body changed after first check (cargo check was green from the first run).

## Log
- 17:24 lane started; analysis + RA records read. No disagreement between analysis and RA record on row traces.
- Worktree: local clone A:\Project\openfo3-int6 -> A:\Project\openfo3-s2-w36, branch port/s2-w36 @ 23d1ba9, origin re-pointed to github.com/sofia-gros/OpenFallout3, git identity sofia-gros / sofiagros4@gmail.com set, HEAD verified, tree clean.
- Implementation drafted from the audited int6 file + w27 slice, applied as a single additive patch (+656 lines), scp'd to w36.
- cargo check exit 0; cargo test final: 107 passed / 0 failed.
- Committed 4c289f33e144bd493e3d6dca9d2582d3415a5fff on port/s2-w36 (local only, no push, no ledger edits, no flips).
