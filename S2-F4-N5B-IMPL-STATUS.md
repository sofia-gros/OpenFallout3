# S2-F4-N5B-IMPL — STATUS (FINISHER-READY)

Lane: implementation of slice N5-B (Menu base + small menus, 7 destructor bodies).
Worktree: PC A:\Project\openfo3-s2-w106, branch port/s2-w106, base e52c7ab (w104 tip).
Target crate per SPEC: fo3_gamebryo_core test command stated in brief is `cargo test -p fo3_gamebryo_core` — BUT SPEC placement says new `crates/fo3_ui/src/menu_dtors.rs`. To resolve at tip inspection (brief says run fo3_gamebryo_core; expected base 579/0 → ≈600/0). Will report which crate actually carries the tests.

## Verified state
- SPEC read: ~/workspace/openfallout3/step2-scratch-f4-n5-prep/SPEC.md §2 (N5-B).
- Ledger rows re-verified 2026-12-06 by anchored VA grep, field 5 == 関数がない未実装 for all 7:
  - B-1 ledger-S024.tsv:421 00bfd0f0 Menu (307 B)
  - B-2 ledger-S014.tsv:276 00636530 CharGenMenu (97 B)
  - B-3 ledger-G016.tsv:87 00668bb0 MessageMenu (119 B)
  - B-4 ledger-G016.tsv:186 006729a0 RepairMenu (118 B)
  - B-5 ledger-G016.tsv:205 006743d0 RepairServicesMenu (97 B)
  - B-6 ledger-S014.tsv:350 0063c090 CreditsMenu (138 B)
  - B-7 ledger-S014.tsv:382 0063e350 DialogMenu (153 B)
- Prep disassembly read for all 7 bodies (step2-scratch-f4-n5-prep/disasm/).

## SPEC CORRECTION (binary governs — found at desk check, before coding)
SPEC §2 says: "the BODIES of B-2..B-7 do not touch menu-manager globals (verified in dumps) — model the body only".
That is WRONG for the global writes inside the bodies themselves. My reading of the dumps shows:
- CharGenMenu: stores 0 to global 0x1075f5c.
- MessageMenu: stores 1 to 0xf6a35c, 0 to 0x1076cec, and (iff byte 0x1076ce9 != 0) 1 to 0x1076cea.
- RepairMenu: loads member +0x48 as this, calls 0xbed770 with arg 0xfa9 (4009); stores 0 to 0x1076ee8.
- RepairServicesMenu: stores 0 to 0x1076f68.
- CreditsMenu: loads global pointer 0x10770ac; iff non-null calls 0x67a7d0 on it.
- DialogMenu: stores 0 to byte 0x107613c; reads global pointer 0x1076138 and tests [ptr+0x12c]; later stores 0 to 0x1076138.
These ARE body instructions (not ledger-trace narration), so they must be implemented. The SPEC sentence is only correct in the weaker sense that the bodies do not do the full menu-manager bookkeeping their ledger traces narrate. Implementation will follow the binary.

## Execution-risk flag note
- The PC git-clone exec result was flagged by an execution-risk check. Per governing authorization (owner standing rule 2026-11-26 + order 2026-12-04; AGENTS.md execution-risk rule), this project's own git/build/test output is pre-authorized: noted here, lane CONTINUES.

## Remaining-work checklist
- [x] Own objdump verification of all 7 bodies + helper targets from Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5) — own dumps IDENTICAL to prep dumps for all 7; helpers dumped to step2-scratch-f4-n5b-impl/helper_*.txt
- [x] Create PC worktree w106 as local clone of w104, base == e52c7ab, git identity set — DONE: clone --local from w104, branch port/s2-w106 created, origin re-pointed to GitHub URL, user.name/email set, tip e52c7ab verified
- [x] Inspect tile_dtors.rs + sibling dtor slices at tip for modelling pattern (hooks/globals/vtable) — tile_dtors.rs is in fo3_gamebryo_core (not fo3_ui); pattern = state structs + fn-pointer hook structs + globals passed as params + recording-hook tests
- [x] Design menu_dtors.rs (B-1 Menu base first, then B-2..B-7 chaining into it)
- [x] Implement 7 bodies, trace-exact — menu_dtors.rs (1777 lines incl. 22 tests) written on VM, scp'd to PC, SHA-256 verified both sides (menu_dtors.rs 5310d8c3…, lib.rs 5d005e01…)
- [x] Tests: 22 new tests (Menu base 4, each small menu 3), every conditional store/call pinned in observable non-no-op state
- [x] cargo test on PC (windowless, private CARGO_TARGET_DIR target-w106) — MEASURED: **601 passed / 0 failed** for fo3_gamebryo_core (base 579/0 + 22 new tests; estimate was ≈600/+21, deviation +1: Menu base got 4 tests instead of 3 so the registry boundary id 1060 is pinned separately). No warnings from menu_dtors.rs.

## SPEC CORRECTION 2 (placement)
SPEC §2 placement says new `crates/fo3_ui/src/menu_dtors.rs`. The sibling dtor slices (tile_dtors, ni_runtime_dtors, bs_simple_array_dtors) all live in fo3_gamebryo_core, and the brief's test gate is `cargo test -p fo3_gamebryo_core` with base 579/0 → ≈600/0. Placing in fo3_ui would make the gate count unmovable. Implemented in `crates/fo3_gamebryo_core/src/menu_dtors.rs`, registered in that crate's lib.rs after tile_dtors. RA to judge.

## Design notes (binary-derived, for RA)
- Menu base registry gate uses the word at registry+8 (0x106a7bc+8 = 0x106a7c4) as the size bound; the registry store hook receives (registry address, signed index, &mut zeroed local).
- Menu base manager step: activity hook returns 0 → lookup(manager, 14, 0) → query(result) != 0 → lookup again → word at result+0x1b92 |= 8. Callee 0x6e4eb0 itself is a plain global getter and 0x6191a0 / 0x6c94e0 read their own globals; modelled as hooks per sibling pattern.
- Dialog gate word is read through the GLOBAL dialog pointer's +0x12c, while the destroyed resource and the cleared slot are this menu's +0x12c — modelled exactly; pinned by test dialog_menu_gate_reads_global_object_not_this_menu.
- Credits member release is the checked release (decrement at member+4, deleting entry on zero); the member slot is never written, matching the body.
- Repair fade release is UNGATED (member pointer passed even when null) with identifier 0xfa9; pinned by test.
- [x] Local commit on port/s2-w106 (NO push) — DONE, see COMMIT RECORD below.

## COMMIT RECORD (written immediately after commit)
- Commit: **b387656** "Port N5-B Menu base and small menu destructors (7 rows)" on branch port/s2-w106, parent e52c7ab. 2 files changed, 1778 insertions: new crates/fo3_gamebryo_core/src/menu_dtors.rs + lib.rs module registration. NOT pushed. Worktree clean except untracked target-w106/ build dir.
- The 7 rows implemented:
  1. ledger-S024.tsv:421 00bfd0f0 Menu (base body, destroy_menu)
  2. ledger-S014.tsv:276 00636530 CharGenMenu (destroy_char_gen_menu)
  3. ledger-G016.tsv:87 00668bb0 MessageMenu (destroy_message_menu)
  4. ledger-G016.tsv:186 006729a0 RepairMenu (destroy_repair_menu)
  5. ledger-G016.tsv:205 006743d0 RepairServicesMenu (destroy_repair_services_menu)
  6. ledger-S014.tsv:350 0063c090 CreditsMenu (destroy_credits_menu)
  7. ledger-S014.tsv:382 0063e350 DialogMenu (destroy_dialog_menu)
- Ledger rows NOT flipped (per brief). STEP2-STATUS.md NOT edited.

## Test-pin impossibility notes
- Menu base step 5 second reload of the referenced-object member: the binary reloads and re-tests the slot between clearing the object's +0x3c field and the deleting call. No instruction in the body can change the slot in between (the +0x3c store targets the object, not the slot), so the second null branch is unreachable in any state the body itself can produce; it is modelled exactly (reload + re-test) but cannot be pinned in its null state. RA to judge.
- All other conditional stores/calls are pinned in observable non-no-op states by the 22 tests (both branches wherever the body can reach them).
