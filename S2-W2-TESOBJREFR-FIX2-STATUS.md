# S2-W2-TESOBJREFR-FIX2 status

- Done 2026-12-05 JST. Compile-only fix lane for the 6 E0106
  missing-lifetime errors found by S2-V-TESOBJREFR in
  crates/fo3_physics/src/refr_runtime.rs (worktree
  A:\Project\openfo3-s2-w23, stacked on c76da5b).
- **Commit: b835b87** (local only, no push), 1 file changed,
  37 insertions / 34 deletions, tree clean after commit.
- NO builds/tests run by this lane (per brief; the S2-V-TESOBJREFR
  re-run verifies — its re-audit only needs the changed
  signatures/call sites below).
- No callers of any of the six functions exist anywhere in the tree
  (verified by `git grep` on the PC before editing): the getters are
  zero-argument closures whose returned slice borrows the caller's
  buffer captured by the closure, and each body swaps that buffer
  in place. Dispositions were decided per getter kind (FnOnce vs Fn)
  on that basis. Nothing else changed: no logic, no constants, no
  other signatures; the verifier's modelled notes (debug-line label,
  registry-entry address, singleton block) were left untouched.

## Per-signature disposition

1. `load_then_swap_record_word` (was line 365, `virtual_get`,
   FnOnce, [u8]) — EXPLICIT LIFETIME: function is now
   `load_then_swap_record_word<'a>(..., virtual_get: impl FnOnce() -> Option<&'a mut [u8]>)`.
   Honest as-is: the getter is consumed exactly once, so it can move
   a `&'a mut` borrow of the caller's buffer out of itself; `'a` is
   the lifetime of that caller buffer.
2. `swap_save_swap_record_word` (was line 383, `get_record`, Fn,
   [u8]) — FORM SWITCH to callback form (reason below):
   `with_record: impl FnMut(&mut dyn FnMut(&mut [u8]))`. The body
   defines one local `swap_word` closure holding the unchanged swap
   logic (word at 0x1a, same copy_from_slice) and hands it to
   `with_record` at exactly the two points/order the getter was
   called before (guarded by endian_byte != 1, save_body between).
3. `save_then_swap_record_dword` (was line 465, `get_record`,
   FnOnce, [u8]) — EXPLICIT LIFETIME: `save_then_swap_record_dword<'a>(..., get_record: impl FnOnce() -> Option<&'a mut [u8]>)`.
   Same single-consumption reasoning as (1).
4. `load_then_swap_eight_record_words` (was line 524, `get_record`,
   FnOnce, [u8]) — EXPLICIT LIFETIME:
   `load_then_swap_eight_record_words<'a>(..., get_record: impl FnOnce() -> Option<&'a mut [u8]>)`.
   Same reasoning as (1).
5. `save_wrapped_then_swap_four_words` (was line 689, `get_record`,
   FnOnce, [u32]) — EXPLICIT LIFETIME:
   `save_wrapped_then_swap_four_words<'a>(..., get_record: impl FnOnce() -> Option<&'a mut [u32]>)`.
   Same reasoning as (1).
6. `swap_save_swap_four_words` (was line 706, `get_record`, Fn,
   [u32]) — FORM SWITCH to callback form (reason below):
   `with_record: impl FnMut(&mut dyn FnMut(&mut [u32]))`. The body
   defines one local `swap_words` closure holding the unchanged
   four-word swap (indices 4,5,6,7, same order) and hands it to
   `with_record` at exactly the two points/order the getter was
   called before (guarded by endian_byte != 1, save_wrapped between).

## Why the two Fn getters could not take an explicit lifetime

Both Fn getters are called TWICE (swap, save, swap again on the same
record). A shared `Fn() -> Option<&'a mut [u8]>` / `&'a mut [u32]`
getter would have to hand out two successive exclusive borrows of
the same caller buffer: a closure callable through a shared
reference cannot yield a `&mut` of a buffer it only borrows
sharedly, and any `&'a mut` it moved out on the first call cannot be
produced again on the second. No function-level lifetime expresses
that honestly. The callback (with-accessor) form can: the accessor
is `FnMut`, is invoked once per swap, and passes the caller's record
to the swap closure for the duration of that one call, regaining it
afterwards — the same in-place byteswap semantics, and the same
callback shape the file already uses elsewhere (collaborator
closures receiving `&mut` data, e.g. in load_world_object and
ForwardingHolder::reset_peer). An owned-buffer return was rejected:
the swaps must write back into the caller's record in place, so an
owned copy would silently lose the canon semantics.

## Mechanics

- Edits applied on the PC by two staged ASCII Python scripts
  (A:\Project\openfo3-re\staging\fix_refr_lifetimes.py, SHA-256
  verified after scp, and fix_refr_lifetimes2.py for the Fn->FnMut
  refinement of the two accessors); every replacement was
  count-asserted (exactly 1 occurrence) before writing.
- Post-edit check: `git diff` reviewed in full (only the six
  signatures, the two switched bodies and their doc comments);
  no `Option<&mut ...>` closure-return remains in the file.
