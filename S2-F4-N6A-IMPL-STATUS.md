# S2-F4-N6A-IMPL STATUS

Started: 2026-12-06 06:59 JST (VM lane, PC worktree A:\Project\openfo3-s2-w108)
Task: Slice N6-A — 10 remaining menu destructors, element-exact vs canon binary, tests, fresh PC worktree port/s2-w108 based on 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c (post-INT-39 tip).

## Verified state
- [x] Read RULES.md and SPEC.md §1 (N6-A) fully.
- [ ] Verify int6 HEAD == 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c
- [x] Create local clone A:\Project\openfo3-s2-w108, branch port/s2-w108, git identity set, origin re-pointed (never push)
- [x] Verify base contains menu_dtors.rs (N5-B) and listbox_dtors.rs (N5-A) — both in crates/fo3_gamebryo_core/src/, plus small_single_dtors.rs
- [x] Read precedent modules + disasm dumps for all 10 bodies (full dumps in step2-scratch-f4-n5-prep/disasm/)

## Binary-vs-SPEC divergences found (binary governs, SPEC §1 was lossy)
- SurgeryMenu: the three "clears" are actually checked-decref-and-clear (decrement at +4, deleting call via vtable+4 on zero, store inside non-null branch) — same for member +0xf0 (with clear), +0xf4 (no clear), +0xf0 again (no clear); then vector-iterator over +0xc8 (6×4, dtor 0x424aa0).
- HUDMainMenu: [0x10762b4] is not cleared early — its +4 object gets a deleting call first, singleton vtable+0xe8 call runs, [0x1076350]/[0x1076340] are checked-decref-and-clear, member list at +0x15c is drained node-by-node, and [0x10762b4]=0 lands after the drain, before the four list-head destroys.
- StatsMenu: [0x107724c] value is destroyed (0x6312d0) + freed BEFORE the slot is cleared; clear sits before the ListBox calls. Member +0x64 destroyed via 0x631350 + free. Vector-iterator over +0x28 (3×0x10, dtor 0x62d6a0).
- BarterMenu: the global walk walks two list heads inside the global object (+0xf8, +0x100), then list-head-destroys both, then the TES-singleton call 0x43c1c0 runs unconditionally, then [0x1075e6c]=0.
- StartMenu: [0x10770ac] is read (not just cleared): gated fade sequence (byte at tile+0x1a0 &1), byte [0x107903b]=0 inside that gate before 0x6becf0; [0x10770b0] has an allocate-if-null-then-free sequence via 0x86b930.
- ComputersMenu: [0x1075ff4]=0 is unconditional and happens BEFORE the [0x1075ff8] object (0x638300 + free) is used; [0x1075ff8]=0 lands before the +0x98 list-head destroy.
- HackingMenu: two counted intrusive lists (head/tail/count at +0x168/+0x16c/+0x170 and +0x174/+0x178/+0x17c) drained node-by-node onto the global list at 0x106e588 with count 0x106e5a4 and registry object 0x106e5a0 (remove call 0x409a80 per node, flush import when global count reaches 0, value deleting call after member-count decrement).

## Shared-helper blast radius
- Hacking list-drain helper used at 2 sites (lists at +0x168 and +0x174): per-site check — identical instruction sequence, only the head/tail/count offsets differ (+0x168/+0x16c/+0x170 vs +0x174/+0x178/+0x17c); global-side arithmetic (head store, count-1, flush-on-zero) identical at both sites. Verified from dump 006421e0 (642215–64229a vs 64229c–64231a).
- Checked-ref-release helper used at LockPick ×2, Surgery ×5 (3 global + member +0xf0 with clear / +0xf4 without / +0xf0 re-read without), HUD ×2, RaceSex ×1 (member +0xd4, no clear), StartMenu ×1 (member +0x1b4, no clear): every site decrements at object+4 and calls vtable+4 on zero; the only per-site difference is whether/where the slot store runs, which is handled at the call site, not inside the helper. Verified per dump.
- [x] Implement new module (menu_dtors_extra.rs), register in lib.rs (1 line EOF) — task instruction (new module) followed over SPEC §1's "extend menu_dtors.rs"; no existing module modified except the single lib.rs line.
- [x] Scoped tests: cargo test -p fo3_gamebryo_core, private target dir target-w108, CARGO_BUILD_JOBS=4 — **887 passed, 0 failed** (843 pre-existing + 44 new; cargo exit code 0 verified).
- [x] Commit on port/s2-w108: **5ac1638fa16c54bb1c850bd57f5f6e0e14aa514c** — "Port the ten remaining menu destructors (slice N6-A)", 2 files changed, 4127 insertions. Not pushed. Ledger rows NOT flipped (per instructions).

## Implemented rows (all 10, in commit 5ac1638)
| # | ledger | line | VA | owner | function |
|---|---|---|---|---|---|
| A-1 | ledger-G015.tsv | 20 | 006421e0 | HackingMenu | destroy_hacking_menu |
| A-2 | ledger-G015.tsv | 81 | 00649c10 | HUDMainMenu | destroy_hud_main_menu |
| A-3 | ledger-G015.tsv | 210 | 0065a270 | LockPickMenu | destroy_lock_pick_menu |
| A-4 | ledger-G016.tsv | 69 | 00666ca0 | MapMenu | destroy_map_menu |
| A-5 | ledger-G016.tsv | 150 | 0066cc10 | RaceSexMenu | destroy_race_sex_menu |
| A-6 | ledger-G016.tsv | 375 | 0067f3f0 | StartMenu | destroy_start_menu |
| A-7 | ledger-S014.tsv | 136 | 0062e040 | SurgeryMenu | destroy_surgery_menu |
| A-8 | ledger-S014.tsv | 199 | 006313b0 | StatsMenu | destroy_stats_menu |
| A-9 | ledger-S014.tsv | 237 | 00633eb0 | BarterMenu | destroy_barter_menu |
| A-10 | ledger-S014.tsv | 319 | 00639770 | ComputersMenu | destroy_computers_menu |

Tests: 44 new (Hacking 5, HUD 4, LockPick 5, Map 4, RaceSex 4, Start 5, Surgery 4, Stats 4, Barter 5, Computers 4) — every conditional store/call exercised in an observable non-no-op state; every global write pinned pre-filled. No in-principle-impossibility exceptions needed.

Modelling note (Barter): the two global list heads sit 8 bytes apart in the 32-bit original (0xf8/0x100), so they are modelled as two typed HudListNode fields of a BarterGlobalObject struct rather than as raw buffer offsets — a 64-bit node cast at those offsets would overlap (this was caught by an access-violation in the first test run and fixed before the green run).

## Rows (10)
| # | ledger | line | VA | owner |
|---|---|---|---|---|
| A-1 | ledger-G015.tsv | 20 | 006421e0 | HackingMenu |
| A-2 | ledger-G015.tsv | 81 | 00649c10 | HUDMainMenu |
| A-3 | ledger-G015.tsv | 210 | 0065a270 | LockPickMenu |
| A-4 | ledger-G016.tsv | 69 | 00666ca0 | MapMenu |
| A-5 | ledger-G016.tsv | 150 | 0066cc10 | RaceSexMenu |
| A-6 | ledger-G016.tsv | 375 | 0067f3f0 | StartMenu |
| A-7 | ledger-S014.tsv | 136 | 0062e040 | SurgeryMenu |
| A-8 | ledger-S014.tsv | 199 | 006313b0 | StatsMenu |
| A-9 | ledger-S014.tsv | 237 | 00633eb0 | BarterMenu |
| A-10 | ledger-S014.tsv | 319 | 00639770 | ComputersMenu |

Note F-N6-1: HackingMenu ledger trace header names sibling; binary body at row VA is HackingMenu's own dtor — follow binary.

## Remaining-work checklist
- DONE. All 10 rows implemented, 44 tests green (887 total, 0 failed), committed as 5ac1638fa16c54bb1c850bd57f5f6e0e14aa514c on port/s2-w108. Nothing remaining in this lane; integration and ledger flips are the parent/integration lane's work. Untracked target-w108/ build directory remains in the PC worktree (not committed).

## Notes / risks
- 2026-12-06: an exec result carrying this project's own git clone output was flagged as an execution risk. Per governing authorization (owner standing rule 2026-11-26 + order 2026-12-04), noted here and CONTINUING — not parking.
- int6 HEAD verified == 6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c before cloning.
- Worktree created: A:\Project\openfo3-s2-w108, local clone from openfo3-int6, branch port/s2-w108 at that commit, git identity sofia-gros <sofiagros4@gmail.com>, origin re-pointed to GitHub URL (never push).
