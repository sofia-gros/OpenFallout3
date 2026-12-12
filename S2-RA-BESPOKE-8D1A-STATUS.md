# S2-RA-BESPOKE-8D1A — READ-ONLY re-audit of commit 3dd74a3 (BESPOKE-8 D1 slice A)

Status: **COMPLETE — all 8 rows PASS** (two disclosed caller-input seams judged non-diverging; see L321/L462)
Lane: VM, read-only. No code/ledger edits made.

## Verification basis (all done this lane, independently)
- Exe MD5: **cca1519163124089e768cfe336c416a5** ✓ (matches brief).
- Own capstone disassembly (scratch `step2-scratch-ra-bespoke8d1a/`, script `dis_ra.py`): bodies/ctors/helpers for all 8 rows + L555 + L462 helpers 0x4225a0 / 0x422080 / prune 0x421010.
- L462 constants read from the exe bytes myself: VA 0xf5e548 = `0000003f` = **0.5 f32**; VA 0xf5e53c = `00002041` = **10.0 f32**; VA 0x108cba0 bytes `12cbe890` = uninitialised runtime .data (no static value) ✓ FIN's reading confirmed.
- Port file fetched from PC worktree w70 via ssh-pc.sh + scp (inline quoted options): **git blob SHA-1 of extra_data.rs at 3dd74a3 = e3963d73139981ebaba2758e94698e488919f9b5, exactly the PC `git ls-tree` value** ✓. Diff base ef78ff4 → 3dd74a3 = +574/−97, one file only ✓ (recomputed locally from the two blobs).

## Per-row verdicts

### L321 (0x40b6f0, type 0x3E) — PASS
Canon (mine): flag = `[owner+0xF]>>6 &1`; arg≠0 & flag==0 → alloc 0x0C, ctor 0x41d6d0 stores header only (vtable/type/next — payload-less proven), add; arg==0 & flag==1 → remove 0x40a3f0(0x3E); other two combos no-op.
Port `set_cannot_wear(enable, owner_flag)`: create iff `enable && !owner_flag`, remove iff `!enable && owner_flag` — exact. Unit shrink `ExtraDataValue3E{u32}` → `ExtraCannotWear`; +0xC `payload_dword_at` arm dropped (offset now None, canon-correct); `new_for_type_62` builds unit; differs arm `a!=b`→`false` is outcome-identical (production values were only ever 0).
**Seam judged:** canon reads the owner's own presence bit; the port takes it as a caller-supplied bool. Under the stated contract (caller supplies that same bit) every input class matches canon. No production caller of `set_cannot_wear` exists at 3dd74a3 (repo grep: definition + tests only), so no flipped behaviour is affected. PASS with the disclosed seam standing as a caller contract, not a divergence.

### L554 (0x411250, type 0x50) — PASS
Canon (mine): arg≠0 → get-or-create (inlined ctor +0xC=0, +0xD=0xFF), store arg at +0xC on BOTH paths, +0xD untouched. Arg==0 & present → +0xC=0, remove (0x40ecb0) iff +0xD==0xFF (compare precedes the clear in the instruction stream; outcome as modelled). Arg==0 & absent → nothing.
Port `set_data_value_50_value`: identical in all four classes. Variant gains `field_0c: u8`; `new(field_0d)` defaults it 0.
**L555 check:** flipped `set_data_value_50_flag` changed only in its creation literal (`field_0c: 0` added — canon L555 ctor also zeroes +0xC; my disasm of 0x4112d0 confirms it writes +0xD only beyond the shared ctor). No other L555 behaviour moved. PASS.

### L492 (0x40e420, type 0x5A) — PASS
Canon (mine): present → no stores. Absent → alloc 0x14, `[+0xC]=dword[source+0xC]`, `word[+0x10]=word[source+0x10]`, add.
Port: `ExtraNavMeshPortal` gains `field_10: u16` (new() defaults 0); `add_nav_mesh_portal(portal, field_10)` stores both on create only, nothing on present ✓.
**Source1253 finding verified:** the port's only portal construction path is the XNDP loader; source payload follows the 0x0C header, so source+0x10 = chunk payload offset 4 = low half of chunk word 1. Loader passes `word(&bytes, 1, swapped) as u16`; I read the loader's `word()` helper — under `swapped` it returns the byte-swapped word, whose low half is exactly the swapped representation's low half, consistent with how word 0 is already consumed for `portal`. Both halves come from the same 8-byte chunk. PASS.

### L602 (0x413270, type 0x75) — PASS
Canon (mine): topic==0 & present → remove (0x40ecb0); absent → nothing. Topic≠0 → get-or-create (ctor 0x41ea90 zeroes +0xC/+0x10/+0x14; create path additionally stores 0 at +0xC), then 0x41eae0 = plain `mov [ecx+0x10], eax` store on both paths.
Port `set_data_value_75_topic`: identical; creation via `new(0)` zeroes +0xC; `topic_ref` plain-stored at +0x10; `flag_14: u8` storage-only, default 0 (G4 stands, disclosed).
**Forced edit judged:** flipped `set_data_value_75`'s literal → `ExtraDataValue75::new(value)`; `new` zeroes the two new fields, which is exactly what canon's ctor does on L633's create path — identical outcome. PASS.

### L622 (0x414060, type 0x54) — PASS
Canon (mine): key==0 → `test ebx,ebx; je ret` BEFORE the 0x40a4c0 lookup. Else get-or-create (ctor 0x41f1a0: list head zeroed, f32 +0x14 = 0.0); walk +0xC list matching item[0]==key; append 8-byte item {key, 0.0f} via 0x49fac0 iff absent; +0x14 never written by the row.
Port `add_float_value_54_entry_key`: early return on 0 before any lookup; appends `(key, 0.0)` iff no entry with that key; `value` (+0x14) untouched (creation 0.0 = ctor). Variant gains `entries: Vec<(u32, f32)>`, keeps `value: f32`. PASS, element-exact.

### L462 (0x40dcc0, type 0x45) — PASS
Canon (mine): get-or-create (ctor 0x421fb0, alloc 0x1C, embedded f32 array buffer +0x10 / count +0x14 / cap +0x18), then 0x4225a0 then 0x422080 on both paths; return = count after the second helper.
- Prune (0x421010, called at the head of BOTH helpers): remove iff `now − elem > 10.0` (constant at 0xf5e53c, read myself), strict (exactly 10.0 kept); NaN kept (x87 PF path skips removal); erase is swap-remove with the same index re-examined. Port `prune_friend_hits`: `current_time - hits[i] > 10.0`, `hits[i]=last; pop()`, no index advance on removal — exact, including NaN (`NaN > 10.0` is false).
- Append (0x4225a0 after its prune): if count>0, diff = now − last; skip iff diff < 0.5 (constant at 0xf5e548, read myself); append at exactly 0.5; NaN diff appends. Port: `skip = last.map_or(false, |l| current_time - l < 0.5)` — NaN `< 0.5` is false → appends ✓; empty → appends ✓.
- Second helper prunes again and returns count; port returns `hits.len()` after the second prune ✓.
Variant: unit `ExtraObject45` → `ExtraFriendHits { hits: Vec<f32> }` ✓ ruling.
**current_time seam judged:** canon reads the runtime global at 0x108cba0 (file bytes uninitialised — no static value exists to hard-code); the port takes it as a caller-supplied parameter. Under the contract every trace matches; no production caller exists at 3dd74a3 (definition + tests only). PASS with disclosed seam.
**differs arm judged:** the type-0x45 arm of `is_not_equal` (owned by the flipped list-comparison rows `differs_from`/`compare_list`, NOT by L462) was constant `false` before this commit (unit variant) and stays constant `false`. Keeping it changes **no** flipped behaviour — comparison of 0x45 entries remains presence-only, exactly as at base. Whether canon's comparator should compare hit arrays is that comparator row's own future audit, not a divergence introduced here. PASS.

### L651 (0x4172c0, type 0x84) — PASS
Canon (mine), four quadrants: present+add → contains-walk on +0xC list, append (0x49fac0) iff absent; present+remove → 0x421610 removes the matching node, entry itself never removed; absent+add → create (alloc 0x14, zeroed list head), add entry, append value; absent+remove → nothing.
Port `update_item_list_84`: identical, including entry persisting when its list empties. Variant `ExtraDataValue84{value: i32}` → `ExtraItemList84 { items: Vec<u32> }` ✓ ruling. (Duplicates are impossible via the add path, so first-match removal = canon's single-node removal.) PASS.

### L644 (0x416fa0, type 0x06) — PASS
Canon (mine): arg is `const char*` (0x4019c0 strlen loop confirmed). Null & present → remove; null & absent → nothing. Non-null → get-or-create (ctor 0x416ec0: BSString at +0xC zeroed {ptr, len u16, cap u16}, then Set(arg,0) inside the ctor); present → Set(arg,0) at entry+0xC. Non-null empty string Sets an empty string — no removal.
Port `set_editor_id(Option<&str>)`: None = remove-if-present; Some = Set on both paths; Some("") stores empty without removing — identical in all classes. Variant `ExtraDataValue06{u32}` → `ExtraEditorID { editor_id: String }` ✓ ruling; +0xC dword read arm dropped (canon word = string data pointer).
**Type-6 accessor census (my own repo-wide `git grep` at 3dd74a3):** `field_for_type_6_at_dword_0` has NO production caller anywhere in the repo — only its definition and one test assertion. It now yields 0 for present entries (its absent value); since no flipped row reads type 6 through it, **no flipped behaviour changed**. The BRANCHED_ACCESSOR_TABLE drop (8→7) is the same surface, test-only. PASS.

## Variant-model / collateral audit
- Every variant change matches the 8D1 ruling exactly (fields, widths, defaults): 0x3E unit; 0x50 +`field_0c: u8`=0; 0x5A +`field_10: u16`=0; 0x75 +`topic_ref: u32`=0, +`flag_14: u8`=0; 0x54 +`entries: Vec<(u32,f32)>` empty; 0x45 → `ExtraFriendHits{hits: Vec<f32>}`; 0x84 → `ExtraItemList84{items: Vec<u32>}`; 0x06 → `ExtraEditorID{editor_id: String}`.
- Full local diff inspected hunk-by-hunk: NO other variant, accessor arm, or flipped construction changed, except the three disclosed items (L555 `field_0c: 0` literal; `set_data_value_75` → `::new(value)`; type-6 accessor/table) plus the outcome-identical L321 differs-arm change noted above.
- Getter renames confirmed: `get_extra_object45→get_extra_friend_hits`, `get_extra_data_value84→get_extra_item_list84`, `get_extra_data_value06→get_extra_editor_id`, `get_extra_data_value3_e→get_extra_cannot_wear` (+`_mut`). **Repo-wide grep at 3dd74a3 for all four old names (and the old variant names) returned zero hits** — the FIN no-users claim is confirmed by my own grep.
- Naming grep on the diff: no `FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` / `??` mangled names anywhere in the change. New names are clean (`ExtraCannotWear`, `ExtraFriendHits`, `ExtraItemList84`, `ExtraEditorID`, `set_cannot_wear`, `record_friend_hit`, …).

## Tests audit
- `bespoke8d1a_tests`: **15 tests** (recounted by grep on the blob: file total `#[test]` 230 → 245, fn-name diff shows exactly the 15 new test fns, zero test fns removed). Expectations are canon-derived and cover the distinguishing classes per row: L321 create/remove gating (incl. no-op combos), L554 create-with-0xFF / zero-clear with 0xFF-remove vs non-0xFF-keep, the L555 creation pin (`field_0c=0`), L492 create-stores-both / present-stores-nothing, L602 create-zeroes-+0xC / present store / zero-remove, L622 zero-key-no-create / duplicate-key-no-append / value untouched, L462 first append+count, skip at 0.4, append at exactly 0.5, prune of two stale entries (swap-remove re-examination), exactly-10.0 kept, L651 all four quadrants + entry-persists-empty, L644 Some-create / Some("")-keeps / None-remove.
- The 4 rewritten-in-place tests match the FIN enumeration exactly (`new_variant_types_round_trip_through_list`, `every_type_only_ctor_sets_only_type_and_empty_link`, `new_variant_types_round_trip_through_mut_and_read_paths`, `branched_accessor_table_covers_every_row` 8→7). No test was deleted.
- Gaps in test coverage that do NOT affect the verdict (implementation verified by reading): no explicit NaN test for L462 (code paths verified above); L622 zero-key against a present entry and L644 Some("") on the create path are untested but code-exact.
- Test execution itself was the FIN lane's (399/0, pre-stated); this read-only lane did not re-run cargo.

## Verdict summary
L321 PASS · L554 PASS · L492 PASS · L602 PASS · L622 PASS · L462 PASS · L651 PASS · L644 PASS — **8/8 PASS, no FAIL, no diverging element found.** The two caller-input seams (L321 owner flag, L462 current time) and the two kept-as-is surfaces (L462 differs arm = constant false as at base; type-6 dword accessor yielding 0 with zero production readers) are all disclosed, contract-bounded, and change no flipped behaviour.
