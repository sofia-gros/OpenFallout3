# S2-W2-NICONTROLSEQ-FIX1 status — fix lane for S2-V-NICONTROLSEQ @ 5790555 (w19)

- Lane: S2-W2-NICONTROLSEQ-FIX1, worktree A:\Project\openfo3-s2-w19 (port/s2-w19).
- Result: **commit 927b629** stacked on 5790555, 1 file
  (crates/fo3_render/src/controller_sequence.rs), +19/−5, tree clean, LOCAL ONLY, no push.
- No builds/tests in this lane (pipeline: scoped VM re-audit → VM cargo check → PC batch).

## Item 1 — CrossFadeTo (008aef80): BINARY-ARBITRATED CORRECTION of the brief's field name

The brief/verifier named the destination field `m_fWeightAdjustedLastTime` (from the
f3_decomp CrossFadeTo partial struct). Binary arbitration (Fallout3.exe, the governing
arbiter per RULES / lane brief) shows that name is attached to the wrong slot in that
partial struct; the substance of the divergence is confirmed and fixed:

- Static-assert layout (f3_decomp interface_rebase_types_BSAnimGroupSequence.h):
  LastTime @ 52 (0x34), WeightAdjustedLastTime @ 56 (0x38), ScaledLastTime @ 60 (0x3C).
- CrossFadeTo disassembly (0x008aef80, dest in esi): stores are 0x1C weight,
  0x58 partner=0, 0x44 state=5/1, 0x4C start=−FLT_MAX/0.0, 0x50 end=duration,
  0x48 sequence_offset=−FLT_MAX (fsts), **0x34 last-time slot = −FLT_MAX (fstps)**.
  There is NO store to 0x38 anywhere in the function.
- ComputeScaledTime disassembly (0x008aa930): sentinel-compare/read/write field @ 0x34,
  accumulator read/write @ 0x38 — i.e. the port's `accumulated_time` IS canon's
  offset-0x38 field (the weight-adjusted last time, used as the scaled-time accumulator),
  and the port's `last_time` IS the offset-0x34 field.
- Full access audit (decomp + ledger-G061 + binary): offset-0x38 field is written only
  by the ctor (= fInvalid) and ComputeScaledTime (update path), read by ComputeScaledTime
  and Deactivate (accumulated/frequency − lastTime + offset, binary-confirmed at
  0x008aede0: flds 0x38, fdivs 0x28, fsubs 0x34, fstps 0x48). Offset-0x34 field is written
  by the ctor (= fInvalid), StartSequence (= −FLT_MAX; binary fstps 0x34 at 0x8aedce),
  ComputeScaledTime (= time), the transition helper (= 0.0), and CrossFadeTo (= −FLT_MAX).
- Ctor initial value for the offset-0x38 field per ctor evidence (008ac9e0):
  fInvalid = the shared invalid-time constant; its file-image value is 0.0f
  (independently confirmed by S2-V-NICONTROLSEQ for the same constant). The port's
  `accumulated_time` already initialises to 0.0 — correct, unchanged.
- Port audit: every port read/write of `last_time` / `accumulated_time` lands on the
  canon-correct field EXCEPT CrossFadeTo, which wrote `accumulated_time` (0x38).
  Fix: CrossFadeTo now writes `dest.last_time.set(NEGATIVE_FLT_MAX)` (0x34) and no
  longer touches the destination's accumulated time; field/doc comments record that
  the two fields are distinct. No new field was added: the port already has both
  distinct fields — adding a third would be a non-canon element, and writing the
  sentinel to a new offset-0x38 alias would contradict the binary.
- Re-audit note: judge this item by offsets/behaviour (binary), not by the decomp
  partial-struct field name.

## Item 2 — E0038/E0277: ItemStreamSource dyn compatibility

- Cause: `fn read_object_as<T: RefCounted>(&mut self) -> Option<Rc<T>>` is a generic
  method, so `ItemStreamSource` is not dyn compatible (E0038 at the
  `&mut dyn ItemStreamSource` call site, controller_sequence.rs:826; E0277 Self-size
  companion). Verified: no implementors of the trait exist anywhere in the tree
  (git grep), and it is not re-exported from lib.rs.
- Fix (standard object-safety restructuring, call structure and element behaviour
  preserved): the dyn trait now exposes the non-generic core
  `fn read_object(&mut self) -> Option<Rc<dyn Any>>`; the generic typed reader moves
  to a new extension trait `ItemStreamSourceExt` (blanket-implemented for every
  `S: ItemStreamSource + ?Sized`, so it also applies to `dyn ItemStreamSource`) whose
  `read_object_as::<T>()` downcasts the erased object — `load_from_stream`'s body is
  byte-identical (same three typed reads, same assign-ref semantics, same version /
  remaining-count behaviour).

## Scope

Nothing else changed (diff = exactly the 3 hunks above). Naming: no decompiler
identifiers in added lines. S2-V-NICONTROLSEQ re-run ready (re-audit scoped to
CrossFadeTo + the trait, plus full scoped build/test).
