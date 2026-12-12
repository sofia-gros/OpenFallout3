# S2-BESPOKE-8D1B-FIN — Status (PC finisher lane, worktree w71)

Started: 2026-12-06 00:02 JST (approx)
Worktree: A:\Project\openfo3-s2-w71, branch port/s2-w71
Expected HEAD: 3dd74a3b7fdeeae624489327c649f4e0e9c66113

## Stages
- [ ] 0. Status file created (this file) — DONE at start
- [x] 1. Read prep decision record + impl status + 8D1A fin reference — DONE
- [x] 2. Verify HEAD / branch / clean tree on PC — HEAD 3dd74a3b7fdeeae624489327c649f4e0e9c66113 ✓, branch port/s2-w71 ✓, porcelain empty ✓, origin https://github.com/sofia-gros/OpenFallout3.git ✓. PC free: A: 120,962,109,440 B (~112.7 GiB), C: 34,873,106,432 B (~32.5 GiB).
- [x] 3. BASELINE: cargo test -p fo3_gamebryo_core — **399 passed / 0 failed** ✓ (private target dir target-fin under the worktree; matches expected exactly)
- [x] 4. Implement 10 rows + variant changes in crates/fo3_gamebryo_core/src/extra_data.rs — DONE (only file changed; diff 1019 insertions / 192 deletions)
- [x] 5. Tests — **actual 412 passed / 0 failed == pre-stated 412/0 exactly.** Warnings: fo3_gamebryo_core lib carries only the one pre-existing warning ("value assigned to `world`", verified pre-existing in 8-D1a); no new warnings. Repo-wide git grep on the PC confirms no other .rs file references the renamed variants/getters or the changed-signature install setters.
- [x] 6. Commit on port/s2-w71, local only, NO PUSH — **55e44ba2ef3eaba69a7b00c494aade1757a94b15** (1 file changed, 1019 insertions / 192 deletions; only untracked target-fin/ remains, the private cargo target dir)
- [x] 7. Final report — below. PC free space after work: A: 117,323,722,752 B (~109.3 GiB), C: 34,870,710,272 B (~32.5 GiB).

## Per-row outcomes
- L414 (0x57): ExtraPair57 → ExtraDecalRefs { records: Vec<DecalRefRecord> }, DecalRefRecord { key, first: [u32;3], second: [u32;3] }; wrapper add_decal_ref (key==0 no-op; get-or-create; upsert overwrites both arrays on both paths). Seam D1 (pointer-word arms dropped).
- L627+L628 (0x7B): RoomData gains refs_at_8 (block+8, L627) + storage-only field_10 (G1); existing refs = block+0 (L628). Wrappers add_room_ref / add_room_ref_at_8 (create only for non-zero item when absent; contains+append otherwise, zero included). set_room_data and the whole-struct differs arm unchanged in shape.
- L409+L620+L621 (0x53): unit ExtraObject53 → ExtraActivateRef { entries: Vec<ActivateRefEntry>, flag_14: bool }, ActivateRefEntry { form: FormRef, time: f32 }. Wrappers set_activate_ref_flag (absent+clear = no-op; absent+set = create with flag set), add_activate_ref (append {form, 0.0} once), add_activate_ref_timed (time overwritten on both paths). Seam D6 (differs arm stays constant-false).
- L603 (0x7E): ExtraDataValue7E → ExtraWaterZoneMap { entries: Vec<(u32,u32)>, current: u32 }; wrapper update_water_zone_map(key, add, readings) -> u32 implementing the map update exactly as desk-verified (add: count:=1, current=key iff key f32 > f32::MIN; remove: decrement >1, else erase + strict-max rescan; empty map removes the entry; return = current item's caller-read dword). Seams D2 (payload-address arm lends &current) + caller-supplied readings (set_data_value_88 precedent); bucket substrate = modernization layer per ruling.
- L615 (0x35): ExtraDataValue35 → ExtraPlayerCrimeList { items: Vec<u32> }; wrapper add_player_crime (ctor seeds the first item; later calls append unconditionally, duplicates included). Seam D1.
- L575 (0x76): ExtraDataValue76 { value } → { slots: Vec<u32> }; this row creates vec![0;4]; wrapper write_data_value_76_slot; paired same-commit change of the flipped install wrapper set_data_value_76 (now Vec-based) and replace_pointer_for_type_118 (D4). Seam D7 (unchecked write: in-bounds exact, out-of-range leaves the array unchanged, UB comment without decompiler identifiers).
- L654 (0x77/0x78/0x79): ExtraPortalRefData and ExtraDataValue78 → { slots: Vec<u32> }; 0x79 (ExtraRoom scalar) unchanged. Wrapper update_portal_ref_data(index, value, value_list) -> u32: creates vec![0;2] for 0x77 through set_portal_ref_data (also Vec-based now, with replace_pointer_for_type_119); 0x79 scalar read on the caller-resolved value object's list (the deciding room-data check is a helper outside this list — disclosed caller-supplied input); 0x78 writes at slots 63/64 with grow-on-write (G2 honoured, no invented creation size). Seam D3: set_or_remove_container_pointer_for_type_120 reconciled as install-this-array (Vec-based, own implementation; types 121/97 keep the shared scalar helper); set_payload_dword_at loses its 0x78 arm.

## Status: COMPLETE

## Desk verification (this lane, vs prep disassembly + own spot disassembly; exe MD5 cca1519163124089e768cfe336c416a5 re-verified on the VM copy)
- L414 body+helper re-read: key==0 → return; get-or-create; upsert-by-key stores both 3-dword arrays on BOTH paths; new record 0x1C B appended on miss. ✓ prep §3.2.
- L409 body re-read: present → set/clear flag byte +0x14 bit0; absent → creates ONLY when the arg is true (then sets the bit); absent+false = no-op. ✓ (sharper than the prep summary; modelled exactly.)
- L620: key==0 → return; present+found → return; else append {key, 0.0}; absent → create + append. L621: ref==0 → return; get-or-create; find or append {ref, 0.0}; time stored at item+4 on BOTH paths. ✓ §3.6.
- L627/L628 bodies re-read: entry absent or block-null + item!=0 → block created through the flipped install wrapper; L627 walks/appends at block+8, L628 at block+0; present entry → contains-walk + append-if-absent for any item (incl. 0). Absent+item==0: canon falls into a near-null walk (no defined result); port = no-op, disclosed in the wrapper docs. ✓ §4.
- L603 body+ctor re-read; helper (map update) disassembled/read this lane: map = key→count; insert-or-assign; ADD path stores count 1 for the key, then sets current=key iff the key object's f32 field is NOT <= -FLT_MAX (both threshold constants read from the exe this lane: f32 bits 0xff7fffff and the matching double = f32::MIN); REMOVE path: stored count >1 → decrement only; else erase key and rescan all remaining keys, current = first key attaining the strict maximum f32 (best starts at f32::MIN; ties/NaN never take the slot), current unchanged when none qualifies. Body: after the update, count==0 → remove entry, return 0; current==0 → return 0; else return the dword at current-item +0x10 (an external object's field — caller-supplied readings, per the file's set_data_value_88 precedent). Map substrate (insertion-ordered pairs) = modernization layer per ruling. ✓ §3.9.
- L615 body+ctor re-read: absent → ctor allocs the list-head block and appends the item argument (the body's second argument; the first does not touch the entry); present → append unconditionally (duplicates allowed). ✓ §3.11.
- L575 body+wrapper re-read: entry absent or handle null + value!=0 → fresh zeroed [u32;4] installed through the flipped wrapper (remove+recreate), then handle[index]=value unchecked; value==0 never creates. ✓ §3.14.
- L654 body+wrapper re-read + helper at 0x417440 disassembled this lane: part 1 = L575 shape on type 0x77 with a fresh [u32;2]; stores the value dword at handle[index] unchecked. Part 2: the 0x79 (= ExtraRoom) scalar is read on a resolved second object's list (a room-data check on the value object's list decides which object; that check is the helper's own semantics — the port takes the resolved list as a caller-supplied input, disclosed). Part 3: if this list's 0x78 array handle is non-null, index 0 → array[63] = value, index 1 → array[64] = value; returns the 0x79 scalar (0 when value==0 or no 0x79 entry). ✓ §3.15.

## Design decisions / disclosed seams (implementation)
- D1 (L414/L615/L575/L654 generic arms): the +0xC payload_dword_at arms for types 0x57/0x35/0x76/0x77/0x78 are variant-specific arms over a pointer word (list head / array handle); following the accepted 8-D1a L644 treatment of the same named-care class, they are DROPPED (the by-type dword getters for types 53/118/119/120 keep working and now yield 0 for present entries, as field_for_type_6_at_dword_0 did in 8-D1a). The payload_dword_mut arm for 0x57 is dropped likewise: field_ref_for_type_87_at_dword_0 is kept and now yields None for present entries. Basis: canon's word is a pointer; no canon row proves a numeric read/write there (prep §3.2/§3.11/§3.14/§3.15 censuses).
- D2 (L603 payload-address arm): payload_dword_ref keeps an arm for the water-zone map returning a reference to the entry's stored current-item word (the prep-sanctioned "reference to a stored word"); field_ref_shared_for_type_126_at_dword_0 therefore still returns Some exactly when the entry is present. Disclosed in the accessor docs.
- D3 (L654 0x78 install): set_or_remove_container_pointer_for_type_120 is reconciled as "install this array": it now takes the caller's Vec<u32> (empty = the null handle → remove entry; non-empty = install/replace the slots), implemented on its own instead of through the shared u32 container helper (types 121/97 keep the shared helper untouched). set_payload_dword_at loses its 0x78 arm (that helper was its only production caller). Gap G2 honoured: no 0x78 creation size invented; the L654 row grows the installed array with zeros up to index 63/64 on write (prep-sanctioned grow-on-write).
- D4 (L575/L654 paired wrappers): set_data_value_76 and set_portal_ref_data (flipped install wrappers) change in the same commit to take the caller's Vec<u32> (empty = null handle → remove-only). replace_pointer_for_type_118 / replace_pointer_for_type_119, which model the same install wrappers from another batch, change identically.
- D5 (RoomData G1): field_10: u32 is storage only, default 0; refs = block+0 list (L628), refs_at_8 = block+8 list (L627); set_room_data and the differs arm stay whole-struct.
- D6 (0x53 differs): the differs arm for the renamed ExtraActivateRef keeps its existing constant-false outcome (the comparator's own row is untouched, per the 8-D1a L462 precedent).
- D7 (L575/L654 unchecked writes): in-bounds writes match exactly; an out-of-range index has no defined canon result (owner UB exclusion) — the port leaves the array unchanged; noted in code comments without decompiler identifiers.
- Getter renames (8-D1a precedent, no users outside this file): get_extra_pair57→get_extra_decal_refs, get_extra_object53→get_extra_activate_ref, get_extra_data_value35→get_extra_player_crime_list, get_extra_data_value7_e→get_extra_water_zone_map.

## Pre-stated test counts (recorded BEFORE the post-edit run)
- Baseline (measured): 399 passed / 0 failed.
- Existing tests REMOVED by name: **none (0)** — table ROWS are removed inside surviving tests (see rewrites 6/9/10/11), no test function is deleted.
- Existing tests REWRITTEN in place (count unchanged), by name:
  1. `every_float_getter_returns_its_default_kind_when_absent` (type-126 filler → ExtraWaterZoneMap::new())
  2. `shared_ref_getters_return_payload_reference_or_none` (type-126 plant → water-zone map with current = 0x0BAD_F00D; the reference now lends the current word, D2)
  3. the typed-getter test containing `get_extra_data_value7_e` (renamed getter, reads `current`)
  4. `remove_by_type_if_present_removes_only_when_found` (type-126 filler)
  5. `set_or_create_byte_stores_or_creates_at_tail`, `set_or_create_dword_stores_or_creates_with_type_link_position`, and the other tests using the type-126 filler entry (filler → ExtraWaterZoneMap::new())
  6. ga_accessor_tests: `accessor_table_covers_every_row` (ACCESSOR_TABLE 50 → 46 rows: (53,0xC), (118,0xC), (119,0xC), (120,0xC) removed per D1) + `every_accessor_returns_planted_field_value` / `every_accessor_returns_zero_when_type_absent` (table-driven, follow the table) + planted_entry arms 53/118/119/120 removed
  7. `inlined_object_payloads_have_no_dword_projection` + `pointer_payloads_have_no_mutable_dword_projection` (RoomData literals gain refs_at_8/field_10)
  8. gd_ge_gf_gg_rehome_tests: `field_ref_table_covers_every_row` (FIELD_REF_TABLE 6 → 5: the (413, 87) row removed per D1), `every_field_ref_points_at_payload_dword_zero` (type-87 special block removed), `excluded_gd_types_are_not_claimed` (len 6 → 5), planted_entry arm 87 removed
  9. replace-pointer test module: REPLACE_POINTER_TABLE 4 → 2 (118/119 rows removed per D4; covered instead in bespoke8d1b_tests) + pointer_entry arms 118/119 removed; `replace_pointer_removes_old_and_creates_new_at_tail` follows the table
  10. sl3_rehome_tests: `container_pointer_set_or_remove` (CONTAINER_TABLE 3 → 2 per D3; covered instead in bespoke8d1b_tests), the direct-store test (type 120 removed from its type list), planted_entry arm 120 removed, type-126 fillers → ExtraWaterZoneMap::new()
  11. sl5_rehome_tests: `every_member_ctor_builds_single_dword_entry` (type 53 moves from the dword group to the list group), `every_container_ctor_builds_empty_head_entry` (type 120 asserts empty slots instead of a dword), `member_alloc_list_entries_hold_no_pointer_dword` (type 53 moves to the None group), `member_ctor_names_are_keyed_by_decimal_type_byte` (variant name only)
  12. the strict-ctor test containing new_for_type_83/new_for_type_87 (type 83 → ExtraActivateRef; type 87 → empty record list, no dword projection)
  13. `has_entry_for_type_128_follows_lookup` (type-126 filler)
  14. the add-order test module's entry_for arm 0x7E (→ ExtraWaterZoneMap::new())
  (Test helpers changed, not tests: planted builders in ga/gb_gc/gd/sl3 modules as listed.)
- New tests in new module `bespoke8d1b_tests`: **13** (decal upsert; room two lists; room set_room_data round-trip with new fields; activate flag; activate add; activate timed; water-zone add; water-zone remove/rescan; crime list; 0x76 slot write + install pairing; portal row full trace; 0x78 container install; pointer-word projections pinned off).
- **Expected post-edit: 399 + 13 − 0 = 412 passed / 0 failed.** Any deviation = investigate and report.

## Notes / disclosed seams
- (see Design decisions above)

## Execution-risk flags
- (none yet)
