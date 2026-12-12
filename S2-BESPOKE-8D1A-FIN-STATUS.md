# S2-BESPOKE-8D1A-FIN — BESPOKE-8 D1 slice A finisher (8 rows)
Lane: S2-BESPOKE-8D1A-FIN, PC worktree w70 (A:\Project\openfo3-s2-w70), branch port/s2-w70
Date: 2026-12-05
Status: **COMPLETE — committed locally on port/s2-w70 as 3dd74a3b7fdeeae624489327c649f4e0e9c66113 (no push). Tests 399 passed / 0 failed = pre-stated exactly.**

Rows: L321, L554, L492, L602, L622, L462, L651, L644 in crates/fo3_gamebryo_core/src/extra_data.rs

## Stages
- [x] Origin re-point + HEAD/clean verify — origin now https://github.com/sofia-gros/OpenFallout3.git (fetch+push), HEAD ef78ff4d69ce22d07aa782f6fdbbe59c89181615, status clean (0 entries)
- [x] Baseline cargo test -p fo3_gamebryo_core — **384 passed / 0 failed** (matches expected exactly; private target dir target-fin under the worktree)
- [x] Read L462 constants from exe (MD5 cca1519163124089e768cfe336c416a5 verified on VM copy) + disasm check — see below
- [x] Implement 8 rows + variant changes — all in crates/fo3_gamebryo_core/src/extra_data.rs (574 insertions, 97 deletions)
- [x] Enumerate L321 test removals, pre-state expected post-edit count BEFORE running tests — see below
- [x] Run tests — **actual 399 passed / 0 failed == pre-stated 399/0 exactly**
- [x] Commit local only, no push — 3dd74a3b7fdeeae624489327c649f4e0e9c66113 on port/s2-w70

## Per-row outcomes
- L321: `ExtraDataValue3E` → unit `ExtraCannotWear`; +0xC read arm dropped; `new_for_type_62` builds the unit; wrapper `set_cannot_wear(enable, owner_flag)` — owner flag is a disclosed caller-supplied bool (canon reads the list's own presence bit at [owner+0xF]>>6&1; file precedent = externally held state inputs). Semantics follow the flag exactly (create only when enable && !flag; remove only when !enable && flag).
- L554: `ExtraDataValue50` gains `field_0c: u8` (new() defaults 0); wrapper `set_data_value_50_value(u8)` verified against a fresh disassembly of 0x411250 this lane (arg!=0 get-or-create with ctor +0xC=0/+0xD=0xFF, store arg at +0xC both paths; arg==0 present → +0xC=0, remove iff +0xD==0xFF). L555's `set_data_value_50_flag` creation now constructs field_0c = 0 (ruling) and its doc updated.
- L492: `ExtraNavMeshPortal` gains `field_10: u16`; `add_nav_mesh_portal(portal, field_10)` create-only stores, present stores nothing; XNDP loader passes word 1's low half (see Source1253 finding above). `ExtraNavMeshPortal::new(portal)` keeps its shape with field_10 = 0 (same precedent as DataValue50::new).
- L602: `ExtraDataValue75` gains `topic_ref: u32` + storage-only `flag_14: u8`; wrapper `set_data_value_75_topic(u32)`: 0 → remove if present; else get-or-create (creation zeroes +0xC via new(0)) and plain-store topic at +0x10. Forced call-site edit: `set_data_value_75`'s struct literal replaced by `ExtraDataValue75::new(value)` (identical outcome) + doc refresh.
- L622: `ExtraFloatValue54` gains `entries: Vec<(u32, f32)>`, keeps `value`; wrapper `add_float_value_54_entry_key(u32)`: key==0 returns before any lookup; else get-or-create, append (key, 0.0) only if absent; +0x14 never written.
- L462: variant → `ExtraFriendHits { hits: Vec<f32> }`; wrapper `record_friend_hit(current_time: f32) -> usize` (current time = disclosed caller-supplied input; canon reads the global at 0x108cba0, runtime .data with no static value). Both helpers modelled element-exactly: prune (window 10.0 from 0xf5e53c, strict >, swap-remove) → append unless newest remaining is < 0.5 behind (threshold from 0xf5e548; append at exactly 0.5; NaN appends) → prune again → return count. `differs` arm for type 0x45 kept at its existing constant `false` (conservative: no flipped behaviour change; the row does not touch the comparator).
- L651: variant → `ExtraItemList84 { items: Vec<u32> }`; wrapper `update_item_list_84(value, add)` with the four quadrants exactly per the trace (entry stays when its list empties).
- L644: variant → `ExtraEditorID { editor_id: String }`; wrapper `set_editor_id(Option<&str>)` — disclosed choice: None = canon null (remove if present); Some(text) = Set on both paths, and Some("") stores an empty string without removing (canon non-null path). The +0xC dword read arm is dropped (canon word = string data pointer); production accessor `field_for_type_6_at_dword_0` kept, now yields 0 for present entries too, disclosed in its doc and in the test enumeration above.
- Getter renames (no users outside extra_data.rs — repo-wide grep on the PC returned none): get_extra_object45→get_extra_friend_hits, get_extra_data_value84→get_extra_item_list84, get_extra_data_value06→get_extra_editor_id, get_extra_data_value3_e→get_extra_cannot_wear (each +_mut).
- Warnings: the one fo3_gamebryo_core lib warning ("value assigned to `world`") is pre-existing at baseline (verified by stash + cargo check on the unmodified tree); no new warnings from this change.
- PC free space after work: A: 121,569,337,344 bytes (~113.2 GiB), C: 34,876,878,848 bytes (~32.5 GiB). Untracked `target-fin/` (private cargo target dir) remains in the worktree, uncommitted.
- No execution-risk flags were raised during this lane.

## L462 constants (read from Fallout3.exe this lane)
- VA 0xf5e548 (append threshold) = **0.5 f32** (bytes 0000003f).
- VA 0xf5e53c (prune window, used by the shared prune helper called at the head of BOTH hit helpers) = **10.0 f32** (bytes 00002041).
- VA 0x108cba0 (current-time global) is in .data: runtime state, file bytes uninitialized (0x90e8cb12) — no static value exists; the wrapper takes the current time as a caller-supplied input (disclosed).
- Append/skip (helper at 0x4225a0, re-disassembled): prune first; if count>0, diff = time − last element (f32); skip append iff diff < 0.5 (x87 compare: skip taken iff threshold > diff, strict); append iff diff >= 0.5 or count==0 (NaN diff appends).
- Prune (helper at 0x421010, re-disassembled): for each element, remove iff time − element > 10.0 (strict; equal kept; NaN kept); removal is swap-remove (last element copied into the slot, count decremented, same index re-examined) — verified in the erase helper at 0x5e30b0.
- Second helper (0x422080) = prune again + return count at +0x14. Row return = count after both helpers.

## L492 Source1253 finding
No source-object type exists in the port: repo-wide, the only construction path feeding the portal entry is the XNDP chunk loader in extra_data.rs. Canon's source object carries its payload after the standard 0x0C entry header, so source+0xC = chunk word 0 (bytes 0..4, already passed as the portal) and source+0x10 = the low half of chunk word 1 (bytes 4..6). The loader now passes `word(&bytes, 1, swapped) as u16` as the new field, keeping the two halves of the same 8-byte chunk consistent. Disclosed in the loader comment and here.

## Test enumeration (L321 shrink + L644 replacement impact)
Existing tests REMOVED by name: **none (0)**.
Existing tests REWRITTEN in place (count unchanged):
1. `new_variant_types_round_trip_through_list` (gb_gc_rehome_tests) — type-62 block: planted 0x3E3E3E3E dword assertion replaced by unit-entry presence + payload_dword_at(0xC)==None + removal.
2. `every_type_only_ctor_sets_only_type_and_empty_link` — match arm for the type-62 entry changed from field assertion to the unit-variant group.
3. `new_variant_types_round_trip_through_mut_and_read_paths` (gd_ge_gf_gg_rehome_tests) — type-6 block rewritten to the editor-id string path.
4. `branched_accessor_table_covers_every_row` + `every_branched_accessor_returns_planted_field_value` + `every_branched_accessor_returns_zero_when_type_absent` — type-6 row removed from BRANCHED_ACCESSOR_TABLE (8→7 rows; the covers test's length assertion updated 8→7). Forced by the L644 ruling: canon's +0xC word for type 6 is the string's data pointer, which the String model cannot return as a dword; the production accessor `field_for_type_6_at_dword_0` is kept and now yields 0 (its absent-entry value) for present entries too. Disclosed.
Test helpers changed (not tests): planted-entry builder arms for types 62 (gb_gc), 69/planted-payload (gb_gc, friend-hits), 6 (gd_ge).
New tests in new module `bespoke8d1a_tests`: **15** (per-row canon-derived; includes one pinning the L555 creation shape, field_0c = 0). Correction note: this section first said 14; the module as written contains 15 tests (recounted by grep before any test run) and the pre-stated total below was corrected to match, still before running.

## Pre-stated counts (recorded BEFORE the post-edit test run)
- Baseline: 384 passed / 0 failed.
- Removed: 0. Rewritten: 4 test functions (count unchanged). New: +15.
- **Expected post-edit: 399 passed / 0 failed.** Any deviation = investigate and report.

## Notes
- Owner pre-authorization noted (2026-11-26 + 2026-12-04 23:33). No approval cards.
- Key material off-limits. scp options inline/quoted only. PC windowless via ssh-pc.sh only.
