# S2-BESPOKE-7-FIN STATUS — COMPLETE
Lane: finisher for BESPOKE-7 (33 rows ledger-S001), file crates/fo3_gamebryo_core/src/extra_data.rs, worktree A:\Project\openfo3-s2-w66 branch port/s2-w66
Commit: a6f2b4e4466beedafe5519655fd31a76815259df (local only, NO PUSH). Tree clean after commit. Diff: 1 file, 855 insertions, 16 deletions.

## Tests
- Baseline (pre-edit, PC): 349 passed / 0 failed — matches brief expectation.
- PRE-STATE (recorded before the post-edit run): 349 + 30 new tests = 379 passed / 0 failed.
- Post-edit (PC): 379 passed / 0 failed — exactly as pre-stated. No other crate touched; only cargo test -p fo3_gamebryo_core was run (scoped per brief).

## Per-row outcomes (33)
IMPLEMENTED (new wrapper / fix / return-shape completion, 21):
- L499 set_data_value_69: 0 removes by type; else store/create.
- L501 FIXED set_ammo: tip was no-op on zero; canon removes by type 0x6E when ammo==0 || count==0; else store/create.
- L525 set_data_value_10 -> &ExtraData: store/create and return entry; zero still creates/stores.
- L526 set_teleport_data: list trace was exact at tip; completed return shape to Option<&ExtraData> (present+None -> None after removal; pointee-inline TeleportData disclosed in doc).
- L532 set_heading_target: see spec correction below; external post-call on the reference object disclosed in doc (not list state).
- L533 set_health: exactly 1.0 removes present; NaN stores/creates (Rust == reproduces x87 parity).
- L540 set_seed_value_from_int (new int-arg wrapper; existing u8 set_seed_value kept for its load-path callers): low byte 0xFF removes; other low bytes store.
- L541 set_data_value_49: 0 removes by type; else create-with-zero then store / store.
- L555 set_data_value_50_flag: true stores 1 (create when absent); false on present stores 0 WITHOUT removing; false absent no-op. Created entry's canon +0xC zero byte unmodelled (variant holds only field_0d) — disclosed in doc.
- L559 set_data_value_8c: 0 removes present entry; else store/create.
- L572 set_data_value_89: non-zero create-with-zero then store / store; 0 removes present entry.
- L592 set_float_value_48(enable, value): enable stores/creates; disabled removes present entry.
- L593 set_last_finished_sequence(Option<&str>): unconditional remove-by-type 0x41 first, then create when text supplied (canon C-string content modelled as String).
- L600 set_data_value_60: 0 removes by type; present same-cause no-op; present different stores; absent creates holding cause. Release/incref = refcount bookkeeping, modelled as replacement (doc).
- L607 set_data_value_88(Option<u32>): caller-extracted field seam per spec — absent+Some creates holding field; present+None removes; present+Some NO-OP (field not re-read); absent+None no-op.
- L613 set_data_value_40 -> &ExtraData: store/create and return; canon ctor type 0x29 overwritten to 0x40 before add — port variant is type 0x40 directly, equivalent (doc + test pin type 0x40).
- L629 add_follower(follower, is_sentinel): sentinel returns untouched; entry ensured; prepend (insert at head) when not contained; zero never recorded.
- L633 set_data_value_75: 0 removes present entry; else store/create. Created entry's zeroed container fields unmodelled (doc).
- L634 add_say_topic_info_once_a_day: census CLEAR (below); 0 removes present entry; else prepend (value, 0), duplicates allowed; absent creates exactly [(value, 0)].
- L641 set_data_value_29 -> &ExtraData: store/create and return (L613's ctor without the override).
- L652 FIXED update_lit_water_ref: tip appended and removed all matches; canon prepends (most-recent-first, zero = no-op) and removes first match only; entry removed when list empties.

ALREADY-EXACT at tip (test-only, BESPOKE-6 pattern, 9):
- L278 set_timed_value, L282 add_value_20 (test pins two-entry coexistence), L382 set_position_13, L419 set_primitive, L527 set_map_marker_data, L530 set_rank, L531 set_count (i16 word semantics), L547 set_health_perc (NaN pinned), L606 set_ignored_by_sandbox.

HELD (not implemented, binary evidence from the stopped lane stands, 3):
- L414: post-call maintains a list of 0x1C-byte records the port variant (ExtraPair57 two dwords) cannot store — L492-class storage extension needed. Ledger trace also wrong on args b/c (both are pointers to 3-dword arrays).
- L627 + L628 (Class T): canon payload block carries list heads at BOTH +8 (L627) and +0 (L628); port RoomData models only one Vec — neither list provably RoomData.refs. Needs a RoomData layout decision.

## L634 census result
CLEAR. Repo-wide PC grep + tip read: every writer of ExtraSayTopicInfoOnceADay.pairs is in extra_data.rs — empty Vec (new_for_type) and a test helper vec![(dword, 0)]; second component always 0. Only reader reads pairs[0].0. The `.pairs` hits in fo3_physics (mopp assembler) and fo3_save (payload) are unrelated types. No other row's proven behaviour depends on the pair shape.

## Spec correction (binary governs)
L532 absent + reference==0: the stopped lane's summary was ambiguous; the binary (0x410283 test eax,eax / je 0x4102ae create path) and the ledger trace both show the create path is taken when the entry is absent regardless of the argument — so absent + 0 CREATES an entry holding 0 (post-call still skipped for 0). Implemented and tested that way.

## Disclosed seams (for the RA)
Pointee-teardown / refcount class (list state identical): L525, L526, L600, L613, L641. External post-call: L532. Caller-side extractions: L607 (argument object's +0xC field as Option<u32>), L629 (sentinel global as bool). Partial payload models: L555 (+0xC zero byte), L633 (zeroed container fields). Pointee-inline: L526 TeleportData by value. Allocator-failure: UB class, excluded.

## Housekeeping
- Scratch dir ~/workspace/openfallout3/step2-scratch-bespoke-7-fin/ deleted after the run.
- PC free space after commit: A: 123270512640 bytes (~114.8 GB), C: 34868912128 bytes (~32.5 GB) — both above the 30 GB floor.
- No ledger edits. No push. No schtasks / visible windows used (SSH session only).
