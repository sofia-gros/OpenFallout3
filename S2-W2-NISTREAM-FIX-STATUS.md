# S2-W2-NISTREAM-FIX — implementation lane (7 rows) — DONE (committed, awaiting verification queue)

Lane: S2-W2-NISTREAM-FIX (implementation, PC worktree w13)
Finished: 2026-12-05 JST
Worktree: A:\Project\openfo3-s2-w13, branch port/s2-w13
Base: 34c58c4bddb7555cea53701938673dfd9641294c (verified at lane start: HEAD,
 branch, clean tree, git identity sofia-gros <sofiagros4@gmail.com> already set)
**New commit: 2030abe1acd52a287e7ac67a53fa88d59382478d** (local only, NO push;
 tree clean after commit)
Files changed: crates/fo3_nif/src/stream.rs only — **+83 / −20** (git diff --stat
 and the committed diff both confirm exactly this one file).
No builds/tests run in this lane (verification is a separate queue, per brief);
 no VM cargo check run (no rustc on the VM PATH; the check is optional in the
 brief). Naming grep over the changed file: ZERO decompiler identifiers.

## Overlap re-verification (record claim re-checked from the code)

The record claimed the shared path standardizer is called only from the three
affected rows. Re-verified by grep over the whole w13 crates tree before editing:
standardize_file_path call sites are stream.rs 902/905 (open_file), 926/929
(load_from_file, the stand-in load row), 973 (set_stream_path) — exactly the
three affected rows; no flipped row uses it. Also verified: no callers anywhere
in the crates tree of get_object_group, register_objects, save_to_memory, or
FixedStringTable::add outside stream.rs itself, so the signature/behaviour
changes below cannot affect any flipped row.

## Per-row account (what changed, and the binary/canon evidence it implements)

Canon sources re-read at writing time: f3_decomp
src/gamebryo2.2/corelibs/nisystem/nipath.cpp (standardizer body) and
src/gamebryo2.2/corelibs/nimain/nistream.cpp (OpenFile, Save, GetObjectGroup,
RegisterObjects, add-name wrapper bodies), arbitrated by the binary evidence
recorded in S2-RA-NISTREAM-FULL-STATUS.md.

1. **0082a9e0 OpenFile / 0082aec0 stand-in load / 0082a540 SetStreamPath —
   path standardizer rewrite.** `standardize_file_path` was the inverse of
   canon (it replaced '\\' with '/' and never collapsed repeats). Rewritten to
   the canon body (nipath.cpp standardizer; binary callee arbitration in the
   record): every '/' (0x2f) becomes '\\' (0x5c) and sets the changed flag; a
   separator is dropped when the previous character was a separator and the
   input index is > 1 (the previous-separator flag is only updated on a kept
   character, exactly as canon); the result is terminated at the output
   length; the function now returns whether anything changed. All three rows
   share this one helper, so all three are fixed by this single rewrite.
2. **0082a9e0 OpenFile — failure-branch state.** On open failure the port set
   the error code/message pair (code 1, "Cannot open file."). Canon sets the
   native thread id to 1 and copies "Cannot open file." into the second path
   buffer, and does not touch an error pair. Added the missing state to
   NifStream (`native_thread_id: u32`, `second_path_buffer: String`, both
   zero/empty at construction) and the failure branch now sets
   native_thread_id = 1 and stores the message in second_path_buffer via the
   path-buffer copy; the set_error call is removed from this branch. The
   doc comment was corrected to match. (The error_code module's code-1
   constant remains, unused by this branch; other rows' set_error uses are
   untouched.)
3. **0082a0e0 Save — backing-stream clear.** `save_to_binary_stream` now
   clears the backing slot after the save pipeline returns and returns the
   pipeline result (canon: install backing stream, virtual call, backing
   stream = 0, return result — nistream.cpp Save body). Its self-contradicting
   doc comment is fixed. `save_to_memory` was restructured as the record
   directs: it now installs its memory stream as the backing stream itself,
   runs the pipeline, and captures the written stream with `backing.take()`
   (which is the clear) before reading the buffer/logical size out of the
   captured stream — same outputs as before, with the slot cleared.
4. **0082a330 GetObjectGroup — guard difference.** Was `Option<&ObjectGroup>`
   via a guarded get. Now returns `&ObjectGroup` by indexing the group
   array's base directly (`base[group_id]`), panic-equivalent on an
   out-of-range id, per the adjudicated guard-difference pattern (canon
   returns the base element unconditionally — nistream.cpp GetObjectGroup
   body).
5. **0082a400 RegisterObjects — guard difference.** Was skipping empty slots
   with `if let Some`. Now every slot in 0..size is indexed directly from the
   base array and its object is asked to register its streamables, with no
   presence guard (canon iterates the size and calls RegisterStreamables on
   every slot's object unconditionally — nistream.cpp RegisterObjects body).
6. **0082c410 add-name wrapper.** Added the missing wrapper on
   FixedStringTable: a new `find` (empty string yields −1 before the scan,
   matching the shared-empty-handle rule; otherwise the first slot whose
   stored string equals the value, else −1) and a new `add_name` that adds
   through the existing `add` callee-model only when find misses, and
   returns true in all cases (canon: if Find == −1, add; return true
   unconditionally). The existing `add` itself (slot index / u32::MAX for
   empty) is unchanged, as the record specifies it is only the callee model.

## Seams / notes for the re-audit lane

- get_object_group / register_objects on an *empty in-range slot*: canon
  would hand back / dereference the stored (null) pointer; the port stores
  slots as optional values and has no value to hand back, so both use an
  `expect` panic on an empty slot. Out-of-range behaviour is the adjudicated
  panic-equivalent; the empty-slot panic is the closest port equivalent and
  is named here rather than hidden.
- add_name's find compares stored strings by value; canon's Find compares
  interned string handles by identity. That is the port's pre-existing
  FixedStringTable representation (values, not handles) — the same model the
  flipped fixed-string rows already stand on — not a new divergence.
- No other seams. Nothing outside the 7 rows and their direct support was
  changed; no flipped row's behaviour is affected (overlap checks above).
