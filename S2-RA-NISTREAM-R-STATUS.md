# S2-RA-NISTREAM-R — scoped re-audit of NISTREAM-FIX2 (c7f8635) — PASS (scoped)

Lane: S2-RA-NISTREAM-R (VM, re-audit only; no code fixed, NO builds/tests
run — per the 2026-12-05 new protocol).
Target: worktree A:\Project\openfo3-s2-w13, fix commit **c7f8635** stacked
on fc147f6. Diff verified three ways: PC `git show c7f8635` (read-only via
ssh-pc.sh; 1 file, crates/fo3_nif/src/stream.rs, 33 insertions /
12 deletions) == the VM scratch copy in step2-scratch-nistream-fix2/
(stream.rs SHA-256 9F4DEA90…, matching the FIX2 lane's recorded hash) ==
diff vs the S2-V-NISTREAM-audited fc147f6 copy. Scope: ONLY D1, D2 and
the 5 compile-error fixes from S2-V-NISTREAM-STATUS.md; the rest of the
original re-audit stands and was not redone.

## Verdict: PASS on every scoped element

### 1. D1 (0082cb10 load pipeline) — PASS, element-exact
Canon (ledger-G069 trace for 0082cb10): after LoadHeader and the 3 cursor
resets the pipeline calls the ClearTopLevelObjects body (0082b4a0).
Port at c7f8635: `load_pipeline` head is now read_nif_header → the 3
cursor resets (post_link / link_object / load_object = 0, the mapping
already audited PASS) → `clear_top_level_objects()` — the single changed
call, replacing `clear_loaded_objects()`. The callee's body matches the
0082b4a0 ledger trace element-for-element: top-level list RemoveAll,
fixed-string table RemoveAll, every object-size entry zeroed over
0..size, then object_sizes size = 0 and effective_size = 0 (canon's
critical-section wrap is the already-accepted threading seam). The
final/abort cleanup (`cleanup_after_load`, the Clear body) is untouched
by the diff, as required.

### 2. D2 (0082d5d0 save pipeline) — PASS, element-exact
Canon order (ledger-G069 trace for 0082d5d0): RegisterSaveObjects →
size-table SetSize → SaveHeader → WriteRTTIHeader → starting offset →
SaveFixedStrings → UpdateTextureSwapList → **WriteData** → per-object
SaveBinary/size loop → SaveTopLevelObjects → BackPatch → RemoveAll on
the array at **+0x1EC** → map RemoveAll → true.
Port `save_pipeline` at c7f8635 matches this order exactly, with
`write_data()` inserted between `update_texture_swap_list()` and the
per-object loop — the canon position.
- **write_data body** grounded independently at canon 0x0082ae20
  (units.json: `?WriteData@Thing@@QAEXXZ`, 156 bytes, staging unit
  blk_00a60000_o2.cpp; body read in f3_decomp): WriteInt(itemCount − 1),
  then for i = 1..itemCount−1 WriteInt(first word of item i). The
  staging struct layout confirms the array is the stream's object-group
  array at +0xC8 (data pointer at +0xCC, count as unsigned short at
  +0xD2) with the writer at +0x250. Port `write_data`: writes
  `(object_groups.size as u32).wrapping_sub(1)`, then for
  index in 1..size writes each group's `size` — ObjectGroup.size is the
  group's first word (the word load_groups reads per group; that side
  was audited PASS originally). wrapping_sub reproduces canon's
  count−1 even at count 0 (0xFFFFFFFF either way). Named seam, not a
  mismatch: an empty slot mid-table writes 0 in the port; canon
  dereferences the group pointer directly, so no canon behaviour exists
  for that case.
- **Final cleanup**: `save_objects.clear()` (the port's model of the
  +0x1EC array — base +0x1F0 / count +0x1F8 in the save shell) replaces
  `top_level_objects.remove_all()`; the top-level list at +0x21C is no
  longer cleared, and `object_to_index.clear()` still follows, matching
  canon's RemoveAll-then-map-RemoveAll order. Modeling note, not a
  mismatch: the port's separate `save_object_count` snapshot is not
  reset by the clear, but its only readers are inside the pipeline /
  register_save_objects, which recomputes it from the (now empty) array
  first — no observable divergence.

### 3. The 5 compile-error fixes — PASS, each value/order-preserving
- E0606 ×2 (add_object, write_object_link): `Rc::as_ptr(object) as usize`
  → `Rc::as_ptr(object) as *const () as usize`. The `*const ()` step
  drops only the trait-object metadata word; the key remains the Rc
  allocation's data-pointer address — the value the original cast
  intended. These are the only two key-derivation sites in the file and
  they stay identical to each other, so insert/lookup agreement (and
  canon pointer-identity semantics) is preserved.
- E0502 (read_counted_block): `count.min(out.len())` hoisted into the
  `read_len` local before the mutable slice borrow. The expression is
  pure (local count, out.len()); the same slice is read, in the same
  order (count word first, then bytes), and the trailing NUL write is
  unchanged.
- E0503 ×2 (write_header): `self.bs_version` (u32, Copy) and
  `!self.little_endian` hoisted into `bs_version` / `restore_swap`
  locals at the top. Neither field is written anywhere in write_header,
  so both values are identical at their use points; the write sequence
  (swap off → header fields → BS block → swap restored) is unchanged.

### 4. Naming — PASS
Zero decompiler identifiers (FUN_ / DAT_ / Cls_ / fnv_ / g_ui) in the
fix diff's added lines; new names are descriptive (`write_data`,
`read_len`, `bs_version`, `restore_swap`).

## Caveat (not an element mismatch)
The 6th error from the original build, E0308 ×1, was NOT located by the
fix lane and no hunk in c7f8635 addresses a mismatched-types site. This
lane runs no builds, so whether an E0308 remains is undetermined here.
The scoped element re-audit is PASS, but the nistream rows should flip
only after the coordinator's PC scoped build/test on c7f8635 confirms
the crate compiles (resolving the E0308 question) and tests pass.
