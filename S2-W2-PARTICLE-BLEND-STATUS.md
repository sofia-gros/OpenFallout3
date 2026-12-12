# S2-W2-PARTICLE-BLEND — blend interpolator callee fix for blocked row 00abb9d0

Lane: S2-W2-PARTICLE-BLEND (implementation). Worktree:
A:\Project\openfo3-s2-w27, branch port/s2-w27.
Base commit (PC git, verified at lane start):
**4c3e105125ecf4b092ac419ba7fe30ac35d188a9**, tree CLEAN
(`git status --porcelain` empty). Local commits only, no push.

## PRE-CODE RECORD (written before any code change)

### The blocked row and the callee row

- Blocked row: **00abb9d0** (ledger-G072, PARTICLE,
  nipsysemitterctlr.cpp) — EmitterController SetActiveTimeRange
  propagation. Implemented at 4c3e105 but held MISMATCH by
  S2-RA-PARTICLE-IMPL solely on its blend callee.
- Callee row (the row that governs this fix): **008b0e40**
  (ledger-G060, nianimation/niblendinterpolator.cpp; real exe VA
  0x008b0e40, size 111 bytes per f3_decomp build/units.json; the
  symbol's embedded address 0x00a36e10 is the FNV twin address).
  Ledger-G060's current canon_trace for this row is abbreviated
  ("FOR: every item … CALL") and omits the count==1 branch; the
  legacy ledger-G060 trace, the f3_decomp body and the binary all
  carry the full body, and the binary is arbiter.

### Canon behaviour proven (binary-first)

Fallout3.exe (playercam-work copy), objdump at 0x8b0e40–0x8b0eaf:
- `cmpb $1, 0xe(%esi)` — interp count (+0xE) compared to 1.
- Equal: `mov 0x18(%esi),%ecx` — the single interpolator (+0x18);
  call through its vtable slot +0xc4 (SetActiveTimeRange) with
  (start, end) in original order; `ret`. NO other entry is called.
- Not equal: loop `uc` from 0 while `uc < byte at +0xD` (array
  size); item stride 0x18 from the array at +0x14; item's
  interpolator at item+0 tested non-null; each present one called
  through vtable +0xc4 with (start, end).
- NO store to any field of the blend itself anywhere in the body
  (no lo/hi write; the only reads are +0xD/+0xE/+0x14/+0x18).
f3_decomp niblendinterpolator.cpp, namespace for fnv 0x00a36e10
(lines 637–652), is element-identical to the binary. Field layout
corroborated by the same file's layout struct: array size +0xD,
interp count +0xE, single index +0xF, array +0x14, single
interpolator +0x18.

Row 00abb9d0 itself, re-checked against the binary at
0xabb9d0–0xabba11 (size 65): calls the base helper at 0x8b2620,
which loads the interpolator at +0x34, null-tests it, and calls
vtable +0xc4 with (start, end) — binary-verified this lane; then
00abb9d0 loads the interpolator at +0x40, null-tests it, and calls
vtable +0xc4 with (start, end). Port
`EmitterController::set_active_time_range` (particle_system.rs)
reproduces exactly these two presence-gated forwards in order,
delegating to `Interpolator::set_active_time_range`. **00abb9d0's
own elements differ in nothing; it is NOT changed by this lane.**
Its only defect was the callee below.

### Port callee audit (element-by-element)

Port `BlendInterpolator::set_time_range` (fo3_render
particle_system.rs, at base):
```
lo_key_time = lo; hi_key_time = hi;               // (A) self-store
for e in entries { if let Some(i)=e.interpolator  // (B) all entries,
    { i.set_time_range(lo,hi) } }                 //     unconditionally
```
- (A) DIFFERS: canon stores nothing on the blend. The store is
  observable via `BlendInterpolator::time_range()`.
- (B) DIFFERS: canon forwards to entries only when count != 1;
  when count == 1 it forwards ONLY to the single interpolator
  (+0x18) and returns. Port has no count/single branch at all.
- Port representation mapping (established by already-flipped
  rows): canon "interp count == 1" (byte +0xE == 1) is the port's
  `single_channel` flag — flipped row 00abbd40's canon condition
  is exactly (count==1 && key==single index) and the port models
  it as `single_channel && key == single_index` (S2-RA-PARTICLE-
  FULL PASS). Canon's single index (+0xF) is `single_index`. But
  the port has NO field for the single interpolator object
  (+0x18) itself: `single_value` models only its cached value for
  value lookups, not a forwardable interpolator. A distinct
  single interpolator (canon-representable, e.g. via the legacy
  load link) therefore cannot be forwarded to at all today.

### Exact diff intended (ONE file: crates/fo3_render/src/particle_system.rs)

1. Add one field to `BlendInterpolator`:
   `pub single_interpolator: Option<Box<Interpolator>>`
   (the +0x18 single interpolator, kept apart from the channel
   array), initialised to `None` in `BlendInterpolator::new` —
   the struct's only constructor in the tree (git grep: the sole
   `BlendInterpolator {` literal is inside `new`).
2. Rewrite `BlendInterpolator::set_time_range` to canon:
   - if `single_channel` (count == 1): forward (lo, hi) to
     `single_interpolator` when present, then return — no entry
     is touched;
   - else: forward (lo, hi) to each entry's interpolator when
     present, in entry order;
   - store NOTHING on the blend (the lo/hi self-store is removed).
   Doc comment rewritten to state this canon shape.
3. Nothing else: `lo_key_time`/`hi_key_time` fields and
   `time_range()` are NOT part of this callee's canon body; they
   stay byte-identical so every other row's port model is
   untouched (named seam, see safety below). `Interpolator::
   set_time_range` / `set_active_time_range` and
   `EmitterController::set_active_time_range` are unchanged.

### Flipped-row safety (PC git grep over the whole worktree, base 4c3e105)

Every caller of the changed function, enumerated:
- `BlendInterpolator::set_time_range` ← only
  `Interpolator::set_time_range` (Blend arm).
- `Interpolator::set_time_range` ← only
  `Interpolator::set_active_time_range` and (recursively) the
  blend forwarding itself.
- `Interpolator::set_active_time_range` ← only
  `EmitterController::set_active_time_range` — row 00abb9d0
  itself, NOT flipped (pending MISMATCH; this fix is its remedy).
- `EmitterController::set_active_time_range` ← NO callers anywhere
  in the tree.
So no flipped row's code path calls the changed function at all.
Flipped rows that share the `BlendInterpolator` struct, and why
each is preserved:
- 008b0920 FindHighestWeightIndex (`find_highest_weight_index`):
  untouched; reads entries/fixed only.
- 00abbd40 GetValue (`BlendController::get_value`): untouched;
  reads single_channel/single_index/single_value/entries — all
  unchanged in meaning and defaults.
- 00abb9a0-family value lookup (`get_value_for_index`): untouched.
- 00abb930 blend factory (`create_blend_interpolator` →
  `BlendInterpolator::new`): `new` gains one defaulted field
  (`single_interpolator: None`); every pre-existing field keeps
  its exact initial value, so constructed blends are observably
  identical for all pre-existing readers.
- 00abba20 BlendController UpdateKeyTimeRange (flipped PASS):
  reads `Interpolator::time_range()`; `BlendInterpolator::
  time_range()` and the lo/hi fields are byte-untouched, and no
  in-tree code calls `set_time_range` at all, so no state this
  row can observe changes. (Canon side agrees: canon's blend
  SetActiveTimeRange stores no range, so a canon blend's range
  query cannot observe that call either.)
- 00abc2f0 emitter-controller update (flipped via FIX2): uses
  as_blend_mut / update_normalized_weights /
  get_value_for_index — all untouched.
- fo3_nif blend parsing (read_blend_core) is a separate type
  (BlendCore) in another crate; untouched.

## EXECUTION LOG

- Canon proven from the binary (objdump, playercam-work
  Fallout3.exe): blend body at 0x8b0e40 (count byte +0xE == 1 →
  single at +0x18 via vtable +0xc4, return; else loop array size
  +0xD, stride 0x18, present entries via vtable +0xc4; no
  self-store), row 00abb9d0 at 0xabb9d0, and its base helper at
  0x8b2620 (+0x34 gated forward). f3_decomp bodies agree
  element-for-element.
- Diff applied EXACTLY as recorded above (PC `git diff` reviewed
  before staging): 1 file, crates/fo3_render/src/particle_system.rs,
  +16/−3. Naming grep over the added lines for the decompiler
  identifier patterns: ZERO hits.
- VM pre-check (optional step, taken): base tree extracted from a
  PC `git archive` tar whose SHA-256 matched on both sides
  (844d359c…3f3b346), edited file overlaid (SHA-256 d01f929b…51f8f,
  identical on VM, PC staging file, and the extracted copy), then
  `cargo check -p fo3_render` under `flock -w 1800
  ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR in the lane scratch: **exit 0** (8 pre-existing
  warnings in unrelated files; no warning touches
  particle_system.rs). No PC build/test (coordinator pipeline).
- PC staging verification: staged blob
  c67ca430ea44c2ddfaea4bb84ed8405c7ecef506 == `git hash-object` of
  the VM-edited file; after commit, `git ls-tree HEAD` shows the
  same blob. Committed file SHA-256 (working copy, LF) d01f929b…
  matches the staged file.
- **New commit: c4a23b36fd78a3d8266e0e55714417f84bb3011b** on
  port/s2-w27, parent 4c3e105125ecf4b092ac419ba7fe30ac35d188a9,
  local only, no push. Tree clean after commit.

## PER-ROW DISPOSITION

- **008b0e40 (callee, ledger-G060, niblendinterpolator.cpp) —
  FIXED to canon.** `BlendInterpolator::set_time_range` now:
  count==1 (port `single_channel`) → forwards (lo, hi) only to
  the new `single_interpolator` field (canon +0x18) when present
  and returns; otherwise forwards to every present entry
  interpolator in order; stores nothing on the blend. The
  previous self-store of lo/hi and the unconditional all-entries
  forwarding are gone.
- **00abb9d0 (blocked row, ledger-G072, nipsysemitterctlr.cpp) —
  RE-CHECKED, own elements exact, NOT changed.** Binary-verified:
  base helper forwards to the +0x34 controller interpolator when
  present, then the +0x40 visibility interpolator receives the
  same call when present, arguments in order — the port's
  `EmitterController::set_active_time_range` is element-identical.
  With the callee now in canon shape, the BLOCKING seam named by
  S2-RA-PARTICLE-IMPL is closed; the row is ready for scoped
  re-audit (this lane does not flip rows).

## SEAMS NAMED

- `BlendInterpolator::lo_key_time` / `hi_key_time` and
  `time_range()` are unchanged port-model members, not elements
  of row 008b0e40's body; after this fix nothing writes them
  (they keep their `new` defaults). They remain because flipped
  row 00abba20 reads ranges through `time_range()`; changing
  them is that row's own lane, not this callee's.
- Canon dereferences the single interpolator without a null test
  when count == 1; the port forwards only when
  `single_interpolator` is present (the None-guard modelling
  standard already accepted for flipped rows in this file, e.g.
  00abba20). A count==1 blend with a null single is not reachable
  through canon's Add/Remove mutators, which always set it.
- Ledger-G060's current canon_trace for 008b0e40 omits the
  count==1 branch (the legacy ledger trace, the f3_decomp body
  and the binary all carry it); the fix follows the binary. The
  coordinator may wish to re-record that trace at re-audit.

Scratch: ~/workspace/openfallout3/s2-w2-particle-blend-scratch/
(archive, extracts, VM target dir).
