# S2-BESPOKE-8D2-IMPL — status

Lane: S2-BESPOKE-8D2-IMPL (PC implementation lane, worktree w72 = A:\Project\openfo3-s2-w72, branch port/s2-w72)
Base: e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08 (port/s2-w71, 8-D1 chain tip)
Rows: ledger-S001 L430, L548, L549, L551, L560 + type-0x0A accessor arms. All in crates/fo3_gamebryo_core/src/extra_data.rs.
Prep record: S2-BESPOKE-8D2-PREP-STATUS.md (read). Exe MD5 cca1519163124089e768cfe336c416a5.

## Stages
- [x] Worktree setup (local clone of w71, checkout base, re-point origin, git identity)
- [x] Baseline cargo test -p fo3_gamebryo_core — 413 passed / 0 failed (as expected)
- [x] Census re-check at e93e54c (types 0x7C/0x02/0x01/0x0A zero presence — confirmed)
- [x] Implementation (4 new variants + wrappers + accessor arms)
- [x] Tests (bespoke8d2_tests module; pre-stated count recorded BEFORE run)
- [x] Full crate test run — actual 430 passed / 0 failed == pre-stated 430 exactly
- [x] Commit on port/s2-w72 (local only, no push)

## Setup record
- Worktree A:\Project\openfo3-s2-w72 created as LOCAL clone of A:\Project\openfo3-s2-w71 (no network clone).
- Branch port/s2-w72 at e93e54ce5e3a77ba1b6600cd14ad3ed4a20f4d08; HEAD verified == base; `git status --porcelain` empty (clean); origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; user.name sofia-gros / user.email sofiagros4@gmail.com set.
- Census re-check at e93e54c: git grep for ExtraGuardedRefData/ExtraCell3D/ExtraHavok/ExtraCellCanopyShadowMask and get_by_type(124)/(10)/(2)/(1) across crates/ — all no-match. Zero presence holds at the 8-D1 chain tip; no collision.

## Baseline
- cargo test -p fo3_gamebryo_core (PC, private target dir target-w72): **413 passed / 0 failed** — matches the expected 8-D1 chain tip state exactly.

## Pre-stated expected test counts (recorded BEFORE the post-edit run)
- Baseline (measured): 413 passed / 0 failed.
- New tests: 17, all in the new `bespoke8d2_tests` module, none rewritten or removed:
  guarded_ref_creates_entry_and_appends, guarded_ref_appends_if_absent_only,
  cell3d_creates_and_stores_node, cell3d_present_store_replaces_node,
  cell3d_zero_on_zero_stored_removes_entry, cell3d_zero_without_entry_does_nothing,
  havok_first_ref_create_seeds_first_word, havok_first_ref_present_store_keeps_second_word,
  havok_first_ref_null_removes_entry, havok_first_ref_null_without_entry_does_nothing,
  havok_second_ref_create_seeds_second_word_only, havok_second_ref_present_store_and_null_store,
  havok_second_ref_null_without_entry_creates_nothing,
  canopy_create_stores_fields_and_hands_out_rect, canopy_present_store_updates_state_and_texture,
  canopy_zero_state_removes_and_hands_out_nothing, canopy_accessor_arms.
- **Pre-stated post-edit expectation: 430 passed / 0 failed (413 + 17 new − 0 removed).**

## Accessor-arm shapes added for type 0x0A (ruling item 5)
- `payload_dword_at`: `ExtraCellCanopyShadowMask` arm for offsets 0xC (→ `state as u32`) and 0x10 (→ `texture`); offset 0x14 deliberately has NO dword arm (the rect region is not a dword projection).
- `payload_dword_ref`: `ExtraCellCanopyShadowMask` arm at offset 0x14 → `&rect[0]`; the fn's doc sentence was adjusted to name this 0x14 exception (it previously said all arms are at 0x0C).
- No other accessor arms were added for the new types (their neighbouring getters are unflipped and out of this slice).

## Implementation notes (per row; every trace re-verified against the prep disassembly this lane)
All changes in crates/fo3_gamebryo_core/src/extra_data.rs only (+455/−2; the −2 is the reworded payload_dword_ref doc sentence). New structs derive Clone/Debug/Default/PartialEq like their neighbours; each got an enum variant, a type_id arm, an is_not_equal `a != b` arm (the file's universal pattern), and typed get/get_mut getters.

- **L430 (0x7C)** — `ExtraGuardedRefData { entries: Vec<u32> }` + `ExtraDataList::add_guarded_ref(value: u32)`. Canon body re-verified: lookup, absent → alloc 0x1C/ctor/add, BOTH paths call the post helper; post helper re-verified: value = dword at the argument object's +0xC, linear scan of buffer[0..count], grow+store at buffer[count] only when absent. Port: get-or-create (created empty), then append-if-absent; the fn takes the extracted dword directly (the port's value-passing convention for this seam, per prep §3.1).
- **L548 (0x02)** — `ExtraCell3D { cell_node: u32 }` + `set_cell_3d_node(node: u32)`. Body re-verified instruction-level: arg==0 + absent → return; arg==0 + present + stored==0 → remove (flag 1) + return; arg==0 + present + stored!=0 → assign tail stores 0 (entry stays); arg!=0 + absent → create (ctor default 0) then assign tail; assign tail = release-old/store/incref, modelled as the value store.
- **L549 (0x01)** — `ExtraHavok { first_ref: u32, second_ref: u32 }` + `set_havok_first_ref(value: u32)`. Body re-verified: null + present → remove; null + absent → return; non-null + absent → ctor(value) seeds first_ref, second_ref 0, add, return; non-null + present → ref-counted assign into +0xC.
- **L551 (0x01)** — `set_havok_second_ref(value: u32)` on the same variant. Body re-verified: non-null + absent → ctor arg is the (zero) lookup result, i.e. ctor(0), add, then the inline assign tail writes +0x10; every reached path assigns +0x10 (null into a present entry stores 0). Absent + null reaches the tail with a null entry (see seams).
- **L560 (0x0A)** — `ExtraCellCanopyShadowMask { state: i32, texture: u32, rect: [u32; 2] }` + `set_cell_canopy_shadow_mask(state: i32, texture: u32) -> Option<&[u32; 2]>`. Body + ctor re-verified: state==0 + present → remove, return, out-rect NOT written (port returns None); state!=0 + absent → ctor(state, texture) (plain state store at +0xC, ref-counted texture assign at +0x10, zero stored at +0x18 only); state!=0 + present → plain state store + texture assign; both state!=0 paths write *out = entry+0x14 (port returns Some(&rect)). The existing `ExtraDataValue10` (type byte 0x10) was not touched or reused.
- **Accessor arms** — shapes disclosed in the section above. The flipped getter row's flip state and function were not touched (no rehome in this slice).

## Disclosed seams
- **Handle-value convention (L548/L549/L551/L560):** canon stores reference-counted object pointers (incref on store, release + possible destructor call on replace/remove). The port stores the handle value (u32) only; the refcount/destructor effects are modelled as the value replacement itself — the file's established convention, stated in each wrapper's and struct's docs.
- **L551 absent + null:** canon falls into the assign tail with a null entry and dereferences it — no defined result (owner UB exclusion). The port models the defined paths only: the call is a no-op. Noted in the wrapper doc without decompiler identifiers.
- **L560 rect[0] creation default (GAP G1):** the ctor never stores +0x14, so the creation value is undefined in canon. The port constructs 0 as a modelling choice; the struct doc, wrapper doc, and the creation test all state this explicitly and do not claim it as proven. rect[1]'s zero IS ctor-proven.
- **L430 argument shape:** canon's argument is an object pointer read at +0xC; the port fn takes that dword as a plain u32 value (prep-sanctioned convention).
- **is_not_equal arms:** added for the four new variants in the file's universal `a != b` form. No flipped row reads these types (census), so no existing behaviour changes.

## Result
- Commit: **08d671467a748a6c3888e5a8a9dc6a48e0da7c5a** on port/s2-w72 (local only, NO PUSH). 1 file changed: crates/fo3_gamebryo_core/src/extra_data.rs (+455/−2). Working tree clean except the untracked private target dir target-w72/.
- Baseline measured: 413 passed / 0 failed. Pre-stated post-edit: 430 passed / 0 failed. **Actual: 430 passed / 0 failed — exact match.**
- Warnings in the run are pre-existing and outside this file (fo3_esm unused import, geometry.rs, Cargo.toml slotmap note); extra_data.rs produced none.
- No decompiler identifiers in added code/comments (verified by scanning the diff).
- PC free space after the run: A: 108.0 GB, C: 32.5 GB (both above the 30 GB floor).

## Status: COMPLETE
