# S2-MECH-GUARDCMP-FIX — STATUS (COMPLETE)

Lane S2-MECH-GUARDCMP-FIX, VM-only (PC untouched, owner gaming).
Fixes the single RA-GUARDCMP FAIL: 0x8c8150, NiTransformData equality
(fo3_nif), in worktree
`step2-scratch-mech-guardcmp-draft/work`, branch `guardcmp-draft`.
Commit: **de1eb6b** on top of 56c9214 (local only, not pushed).
Only file touched: `crates/fo3_nif/src/blocks/animation.rs`.
No execution-risk flags were encountered.

## 1. Binary trace re-read by this lane (canon exe, MD5 cca1519163124089e768cfe336c416a5)

Own capstone disassembly of 0x8c8150–0x8c8286
(scratch: `step2-scratch-mech-guardcmp-fix/dis.txt`, script `trace.py`).
Confirms the RA trace in full:

- Entry: `esi = this`, `edi = [esp+0xc]` (other); guard call
  0x8258d0(other); `test al,al / jne` → guard false exits false.
- Field chain, in order, each `jne` → false:
  1. word +8 — rotation key count
  2. dword +0x10 — rotation type
  3. word +0xa — position key count
  4. dword +0x14 — position type
  5. word +0xc — scale key count
  6. dword +0x18 — scale type
  7. byte +0x1c — rotation stride byte
  8. byte +0x1d — position stride byte
  9. byte +0x1e — scale stride byte
- Rotation group (0x8c81b7–0x8c81fb): compare fn loaded ONCE,
  `ebp = [rot_type*4 + 0x1092358]` (type dword indexes the table
  directly, no type-value branching anywhere). ONE loop,
  `ebx = 0 .. word[+8]` (unsigned): each element address =
  array dword [+0x20] + this-side stride byte [+0x1c] * index, for
  BOTH sides; call `ebp(this_elem, other_elem)`; false → whole
  result false.
- Position group: same shape, fn from `[pos_type*4 + 0x1092340]`,
  count word +0xa, array +0x24, stride byte +0x1d.
- Scale group: fn from `[scale_type*4 + 0x1092328]`, count word
  +0xc, array +0x28, stride byte +0x1e.
- All groups pass → `mov al,1`.

There is NO XyzRotation conditional, NO per-axis count, and NO
per-axis loop anywhere in the body. (The neighbouring setter/destructor
bodies at 0x8c8290+ likewise treat each group as one array + one type +
one stride byte derived from the type.) Stride-byte field compares
(steps 7–9) and this-side-stride stepping remain subsumed by type
equality in the parsed model per RA adjudication 3 — not re-added.

## 2. What changed

`NiTransformData::is_equal_traced` in
`crates/fo3_nif/src/blocks/animation.rs`:

- Field chain reordered to the binary order above (rotation count →
  rotation type → translation count → translation type → scale count
  → scale type). Pure equality compares, so this only makes the trace
  literal; results unchanged.
- Rotation group is now exactly one loop over the rotation key count
  (`quaternion_keys.len()`, the group's single count in the parsed
  model), calling the seam `key_compare(0, i)` for every rotation
  type value — Linear, Quadratic, Tbc, XyzRotation, Const and
  `Unknown(u32)` alike — mirroring the binary's unconditional
  table selection by type dword (the seam resolves the selected
  compare behaviour).
- Removed, with no counterpart in the binary: the three per-axis
  `xyz_rotations[axis].keys.len()` count compares in the chain, and
  the `rotation_type == XyzRotation`-only block of three per-axis
  key loops (seam groups 1–3). Seam groups are now 0 (rotation),
  4 (translations), 5 (scales) only. Doc comment updated to match.
- Everything else in the row (guard, other groups, arg order) and
  all other 76 rows untouched; the retained PartialEq derives were
  not touched (out of scope per brief).

## 3. Discriminating tests (4 new, in `transform_data_equal_tests`)

Expectations are independent literals (exact seam call sequences)
derived from the binary trace above, not from the implementation:

- `transform_data_traced_xyz_axis_counts_ignored` — XyzRotation
  input whose per-axis counts (3 and 1) differ from the group count
  (2) and from the other side's (0): binary result is TRUE with seam
  calls exactly [(0,0),(0,1),(4,0),(5,0)]. **Fails on the old
  implementation** (verified empirically, see §4).
- `transform_data_traced_xyz_axis_keys_never_compared` — XyzRotation
  input with per-axis keys present and a seam that fails for every
  axis group (1–3): binary result is TRUE because axis groups are
  never called. **Fails on the old implementation** (verified).
- `transform_data_traced_xyz_group_key_failure_still_fails` —
  XyzRotation input, seam fails at rotation element 1: result false,
  calls stop at [(0,0),(0,1)] (pins that the single loop, not some
  axis path, carries XYZ failure).
- `transform_data_traced_unknown_type_single_loop` — rotation type
  `Unknown(7)`: the single type-selected loop still runs with the
  exact call sequence (pins table selection for every representable
  type value, no type branching).

## 4. Results

Scoped suites, run under
`flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`,
private `CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-mech-guardcmp-fix/target`:

- fo3_gamebryo_core: **1276 passed / 0 failed** (unchanged).
- fo3_nif: **288 passed / 0 failed** (284 baseline + 4 new).
- Warnings in the touched file (`blocks/animation.rs`): **0**
  (verified by forced rebuild of fo3_nif; pre-existing warnings in
  other crates/files untouched).
- Discrimination check: with the old implementation temporarily
  restored under the new tests, the two XYZ tests above FAILED and
  the other 7 transform-data tests passed; the fixed file was then
  restored and the full suites re-run green (counts above are from
  that final run).

Scratch: `~/workspace/openfallout3/step2-scratch-mech-guardcmp-fix/`
(disassembly, script, target dir, pre-fix file copy).
