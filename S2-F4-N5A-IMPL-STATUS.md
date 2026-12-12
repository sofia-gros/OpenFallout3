# S2-F4-N5A-IMPL — STATUS

Lane: implementation of slice N5-A (ListBox, 15 destructor bodies)
Worktree: PC A:\Project\openfo3-s2-w105, branch port/s2-w105, base e52c7ab (w104 tip)
Test crate: fo3_gamebryo_core, base 579/0, expected ≈624/0 (+45)

## Verified state
- [x] Status file created (this file)
- [x] SPEC N5-A section read
- [x] Ledger rows: all 15 still 関数がない未実装 (anchored grep by VA; physical lines match SPEC: S014 184/186/188/190/192/232/303/376, G015 151, G016 35/39/43/55/357/369)
- [x] Per-body disassembly verified vs SPEC uniformity claim — MY OWN objdump of Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5), dumps in step2-scratch-f4-n5a-impl/disasm/. All 15 bodies: 113 B / 32 insns; normalised instruction sequences byte-identical (same MD5 across all 15). Trace per body: store own table word at [this+0] → element hook (ecx=this) → local=this, registry-remove (ecx=0x1075bd4, arg=&local) → list-head destroy (ecx=this+0x04). No zero stores, no decrefs, no fixed-string release, no conditions. Uniformity claim CONFIRMED; parameterised core + 15 wrappers justified.
- [x] Worktree created (local clone from w104, origin re-pointed to GitHub URL, git identity sofia-gros <sofiagros4@gmail.com> set, branch port/s2-w105, base = e52c7ab, clean tree)
- [x] Implementation written — crates/fo3_gamebryo_core/src/listbox_dtors.rs (parameterised destroy_list_box + 15 wrappers), module registered in lib.rs; files edited on VM, scp'd with inline quoted options, SHA-256 verified both sides; rustfmt (edition 2021) applied on PC, formatted copy pulled back and re-verified.
- [x] cargo test -p fo3_gamebryo_core green on PC (windowless, CARGO_TARGET_DIR=target-w105): **624 passed / 0 failed** = base 579 + 45 new, exactly the SPEC estimate. Filtered run confirms 45 listbox tests with 579 filtered out. No warnings originate from listbox_dtors.rs (remaining warnings are pre-existing in other modules).
- [x] Committed (local only, NO push). Working tree clean except untracked target-w105/ build output.
- [x] Commit hash + 15-row list recorded below

## SPEC correction (binary governs)
- SPEC §1 table lists "own vtable 0x0" for all 15 rows — that column is an extraction artifact (it captured the SEH state store). The binary stores a real per-row table word at [this+0]; values (from my dumps): A-1 0xe04718, A-2 0xe04768, A-3 0xe04790, A-4 0xe047b8, A-5 0xe047e0, A-6 0xe0498c, A-7 0xe04ce4, A-8 0xe04fd8, A-9 0xe06098, A-10 0xe06988, A-11 0xe069b0, A-12 0xe069d8, A-13 0xe06960, A-14 0xe0809c, A-15 0xe08074. Element hooks all match SPEC §1. No body deviates from the uniform shape.

## Placement decision
- SPEC suggested crates/fo3_ui/src/listbox_dtors.rs ("impl lane confirms at tip"). Confirmed at tip: every sibling dtor slice (tile_dtors, ni_runtime_dtors, bs_simple_array_dtors) lives in fo3_gamebryo_core and the lane's test gate is fo3_gamebryo_core (base 579). Placed in fo3_gamebryo_core/src/listbox_dtors.rs.

## Commit
- **a20779c** "Port N5-A ListBox destructors (15 rows)" on branch port/s2-w105, parent e52c7ab. 2 files changed, 531 insertions.

## 15 rows (all implemented; VA / ledger / table word / element hook — binary-verified)
- A-1 00630df0 (ledger-S014.tsv:184) ListBox<ActorValue::Index> — table 0xe04718, hook 0x630240
- A-2 00630e90 (ledger-S014.tsv:186) ListBox<PerkRankData*> — table 0xe04768, hook 0x630380
- A-3 00630f30 (ledger-S014.tsv:188) ListBox<MiscStatID> — table 0xe04790, hook 0x6304c0
- A-4 00630fd0 (ledger-S014.tsv:190) ListBox<StatusEffect*> — table 0xe047b8, hook 0x630600
- A-5 00631070 (ledger-S014.tsv:192) ListBox<unsigned int> — table 0xe047e0, hook 0x630740
- A-6 00633cb0 (ledger-S014.tsv:232) ListBox<ItemChange*> — table 0xe0498c, hook 0x6339b0
- A-7 00638070 (ledger-S014.tsv:303) ListBox<TERMINAL_MENU_ITEM*> — table 0xe04ce4, hook 0x637c40
- A-8 0063dfc0 (ledger-S014.tsv:376) ListBox<int> — table 0xe04fd8, hook 0x63de00
- A-9 00656760 (ledger-G015.tsv:151) ListBox<BGSPerk*> — table 0xe06098, hook 0x656280
- A-10 00662d40 (ledger-G016.tsv:35) ListBox<BGSNote*> — table 0xe06988, hook 0x661050
- A-11 00663170 (ledger-G016.tsv:39) ListBox<TESObjectREFR*> — table 0xe069b0, hook 0x661720
- A-12 006635a0 (ledger-G016.tsv:43) ListBox<BGSQuestObjective*> — table 0xe069d8, hook 0x661d80
- A-13 00664750 (ledger-G016.tsv:55) ListBox<TESQuest*> — table 0xe06960, hook 0x662c00
- A-14 0067e7d0 (ledger-G016.tsv:357) ListBox<BGSSaveLoadFileEntry*> — table 0xe0809c, hook 0x67da00
- A-15 0067f130 (ledger-G016.tsv:369) ListBox<StartMenu::Option*> — table 0xe08074, hook 0x67e690

## Deviations / SPEC corrections
- SPEC §1 "own vtable 0x0" column is an extraction artifact; real per-row table words used (see SPEC correction section above). No body deviates from the uniform shape; no per-body special implementations were needed.
- Placement: fo3_gamebryo_core instead of the SPEC-suggested fo3_ui (see Placement decision above).

## Test-pin notes
- The bodies contain NO conditional stores or calls (verified in all 15 dumps), so there are no gates to pin in two directions. Every effect is unconditional and is pinned per row by 3 tests (45 total): (1) the element hook observes the row's own table word already stored at offset 0 (the box starts with a sentinel value, so a missing or late store fails); (2) the exact step order element-teardown → registry-remove → list-head-destroy, with the shared registry address 0x1075bd4, the box pointer as key value, and the list-head argument equal to box+0x04; (3) the registry remove receives the address of a caller local distinct from the box whose contents equal the box pointer, and each step runs exactly once.
- Nothing was unpinnable in principle: the one store and all three calls are observable through the recording hooks.

## Remaining work
- None for this lane. Ledger rows NOT flipped (per brief). RA + CK lanes follow from the coordinator.
