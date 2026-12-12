# S2-W2-NISTREAM-FIX2 lane status — COMPLETE (queued for S2-V-NISTREAM re-run)

Worktree: A:\Project\openfo3-s2-w13 (branch port/s2-w13), stacked on fc147f6.
Commit: **c7f8635** (local only, no push). One file changed:
crates/fo3_nif/src/stream.rs (33 insertions / 12 deletions vs fc147f6;
SHA-256 9F4DEA90… verified identical VM-side vs PC-side after scp).
No builds/tests run in this lane (per brief; the re-run verifies).

## Per-item disposition

### D1 (0082cb10 load pipeline) — FIXED
Verified against canon first: ledger-G069 trace for 0082cb10 and the
decomp save/load pipeline bodies in f3_decomp nistream.cpp — after the
header read and the 3 cursor resets the pipeline calls the
ClearTopLevelObjects body (0082b4a0). `load_pipeline` now calls the
port's existing `clear_top_level_objects()` instead of
`clear_loaded_objects()` at the pipeline head; the final/abort cleanup
(`cleanup_after_load`, the Clear body) is unchanged. The pipeline doc
comment was updated to match.

### D2 (0082d5d0 save pipeline) — FIXED (both parts)
(a) **WriteData — grounded and implemented.** The callee is the stream
method at **0x0082ae20** (156 bytes): units.json records the symbol
`?WriteData@Thing@@QAEXXZ` at 0x0082ae20 in the staging unit
blk_00a60000_o2.cpp, whose decompiled body (f3_decomp
src/staging/blk_00a60000_o2.cpp, the stream-shaped class whose writer
field sits at +0x250 = m_pBackingStream per
nistream_types_NiStream.h) is:

- write one 32-bit int: the item count of the array at stream +0xC8
  (the object-groups array, NiTPrimitiveArray at +0xC8 per the types
  header; its data pointer at +0xCC, its count at +0xD2) **minus 1**;
- then for each index 1..count-1, write one 32-bit int: the first word
  of that group (the group's size — the same word LoadGroups reads
  back per group on the load side).

Implemented as `NifStream::write_data` over the port's
`object_groups` LargeArray (count = its size, slot 0 is the empty
placeholder; writes `(count as u32).wrapping_sub(1)` then each
remaining group's `size` via the backing stream), called in
`save_pipeline` between `update_texture_swap_list()` and the
per-object SaveBinary/size loop — exactly the canon position.
Modeling seam (named, not hidden): canon dereferences each group
pointer directly, so an empty slot mid-table has no canon behaviour;
the port writes 0 for an empty slot.
(b) **Final RemoveAll target — FIXED.** Canon's final RemoveAll is on
the array at +0x1EC (types header: the loaded-object array at +0x1EC
whose base +0x1F0 / count +0x1F8 are the save objects in this shell),
not the top-level list at +0x21C. `save_pipeline` now ends with
`save_objects.clear()` (the port's model of that array) instead of
`top_level_objects.remove_all()`; the object-to-index map clear after
it is unchanged. Pipeline doc comment updated.

### Compile errors (6 reported by S2-V-NISTREAM) — 5 FIXED, 1 UNLOCATED
- E0606 ×2 (add_object line 1080, write_object_link line 1146):
  `Rc::as_ptr(object) as usize` on the fat pointer
  `*const RefCell<dyn StreamObject>` → now
  `Rc::as_ptr(object) as *const () as usize` (drops the trait-object
  metadata, keeps the data-pointer address = the identity key; canon
  identity semantics unchanged).
- E0502 (read_counted_block): the slice length `count.min(out.len())`
  immutably borrowed `out` inside the mutable slice borrow → hoisted
  into a `read_len` local before the read; read order/behaviour
  unchanged.
- E0503 ×2 (write_header): `self.bs_version` and `!self.little_endian`
  were read while the `self.output()` mutable borrow was live →
  hoisted into `bs_version` / `restore_swap` locals at the top of the
  function; write order and values unchanged.
- **E0308 ×1 — NOT LOCATED, compile-risk for the re-run.**
  S2-V-NISTREAM-STATUS.md gives no location or parenthetical for this
  error (unlike the other five), and a full line-by-line inspection of
  stream.rs (plus header.rs/lib.rs) found no mismatched-types site.
  This lane is forbidden to compile, so it cannot be reproduced here;
  if the re-run still reports an E0308, its span from the cargo output
  will pinpoint it for a follow-up fix.

## Naming
Added lines contain no decompiler identifiers (checked in the final
diff: only `write_data`, plain field/local names, and prose comments).

## Canon evidence used
- f3_decomp/build/units.json: WriteData symbol at 0x0082ae20 (156
  bytes, staging unit blk_00a60000_o2.cpp); save pipeline symbol
  0x0082d5d0 in the nistream.cpp unit.
- f3_decomp/src/staging/blk_00a60000_o2.cpp: WriteData body (count-1
  int, then per-item first-word ints, via the stream writer at +0x250).
- f3_decomp/src/gamebryo2.2/corelibs/nimain/nistream.cpp: save
  pipeline body (WriteData call position; final RemoveAll on +0x1EC;
  map RemoveAll; return true) and load pipeline body.
- nistream_types_NiStream.h: +0xC8 object groups array, +0x1EC
  loaded-object array (base +0x1F0 / count +0x1F8), +0x21C top-level
  list, +0x250 backing stream, +0x274 object-to-index map.
- ledger-G069 row 0082d5d0 trace (check): same step order.
