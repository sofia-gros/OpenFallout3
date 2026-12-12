# RA-GUARDCMP-2 — single-row confirmation re-audit STATUS (COMPLETE)

Lane RA-GUARDCMP-2, READ-ONLY, VM-only (PC untouched, owner gaming).
No code, ledger or draft files were modified. Target: row 0x8c8150
(NiTransformData equality, fo3_nif), fix commit **de1eb6b** on branch
`guardcmp-draft` in `step2-scratch-mech-guardcmp-draft/work`
(parent 56c9214, worktree clean, HEAD = de1eb6b at audit time).

Canon exe independently re-read by this lane: `p12-3-scratch/Fallout3.exe`,
MD5 `cca1519163124089e768cfe336c416a5` — verified by my own md5sum.
My own capstone disassembly of 0x8c8150–0x8c8286 was produced from
scratch (`step2-scratch-ra-guardcmp2/trace2.py`, output `dis.txt`);
all findings below are from that disassembly, not from either prior
lane's trace. No execution-risk flags were encountered.

## Item 1 — field chain order and group elements vs the binary trace: PASS

Binary (my disassembly):
- Entry: `esi = this`, `edi = [esp+0xc]` (other); `call 0x8258d0`
  (guard) at 0x8c8159; `test al,al / jne` continue, else
  `xor al,al` false exit, `ret 4` on every path.
- Field chain, in order, each `jne` → false: word +8 (rot count),
  dword +0x10 (rot type), word +0xa (pos count), dword +0x14 (pos
  type), word +0xc (scale count), dword +0x18 (scale type), then
  byte +0x1c, byte +0x1d, byte +0x1e (stride bytes).
- Rotation group: compare fn loaded ONCE at 0x8c81be,
  `ebp = [eax*4 + 0x1092358]` with eax = rot type dword (+0x10) —
  no type-value branching anywhere in the body. ONE unsigned loop
  over word [+8]; each element address = array dword [+0x20] +
  this-side stride byte [+0x1c] × index, for BOTH sides; args pushed
  other-elem then this-elem, i.e. call is (this_elem, other_elem);
  element false → whole result false immediately (je 0x8c8280).
- Position group: fn `[ecx*4 + 0x1092340]`, ecx = dword [+0x14];
  count word +0xa, array +0x24, stride byte +0x1d.
- Scale group: fn `[eax*4 + 0x1092328]`, eax = dword [+0x18];
  count word +0xc, array +0x28, stride byte +0x1e.
- All groups pass → `mov al,1`.

Fixed implementation (`NiTransformData::is_equal_traced`,
animation.rs): guard seam first (false → false, no tail work), then
the chain in exactly the binary order — quaternion_keys.len()
(word +8) → rotation_type (dword +0x10) → translations.keys.len()
(word +0xa) → translations.interpolation (dword +0x14) →
scales.keys.len() (word +0xc) → scales.interpolation (dword +0x18) —
then three single loops in rot→pos→scale order calling the seam as
groups 0, 4, 5, each returning false immediately on element failure.

Caveat carried from RA adjudication 3, re-confirmed as the only
non-literal elements: the stride-byte field compares (+0x1c/1d/1e)
and the this-side-stride stepping have no literal counterpart in
the port — the parsed model stores no stride; key byte size is
fixed by (group, KeyType) in the readers, so on every representable
input type equality implies the canonical strides the binary would
have loaded, and the seam indexes elements by ordinal. Subsumption
is sound; it is not a divergence on representable inputs.

## Item 2 — no XYZ-only / per-axis path reachable: PASS

`is_equal_traced` contains no reference to `xyz_rotations`, no
comparison against `KeyType::XyzRotation`, and no match/branch on
the rotation type value at all — the only type operation is
`rotation_type != other.rotation_type`. KeyType derives PartialEq
(types.rs, `#[derive(Clone, Copy, Debug, PartialEq, Eq)]`), so
`Unknown(u32)` payloads compare by value, matching the binary's
dword compare; an Unknown type then runs the same single group-0
loop as every other value (the seam resolves the type-selected
compare, mirroring the binary's unconditional table indexing).
Repo-wide grep: no `key_compare(1|2|3, …)` or `1 + axis` seam call
remains anywhere in fo3_nif. (The XYZ branch in `NiTransformData::read`
is the parser, untouched by de1eb6b and outside this row's equality
trace.)

## Item 3 — the 4 new tests: PASS with a precision note

Expectations are independent literals: expected seam sequences are
written as literal vectors (`vec![(0,0),(0,1),(4,0),(5,0)]`, and
`[(0,0),(0,1)]` for the stop-at-failure case), seam doubles are
scripted by literal group/index predicates, and no expectation is
derived from the implementation (the implementation contains no
tables to derive from). I re-ran the fix lane's compiled fo3_nif
test binary myself: all 9 transform-data tests pass, 288 passed /
0 failed overall — matching the fix lane's claimed counts.

Discrimination, checked by tracing each test against the pre-fix
structure as shown in the de1eb6b diff itself:
- `transform_data_traced_xyz_axis_counts_ignored` — DISCRIMINATES:
  pre-fix chain compared per-axis counts (self 0/0/0 vs other 3/0/1)
  → false; fixed/binary result is true with seam calls exactly
  [(0,0),(0,1),(4,0),(5,0)].
- `transform_data_traced_xyz_axis_keys_never_compared` —
  DISCRIMINATES: pre-fix XYZ block called seam groups 1–3, whose
  scripted failure → false; fixed/binary result is true.
- `transform_data_traced_xyz_group_key_failure_still_fails` — does
  NOT fail on the pre-fix structure (its group-0 loop also fails at
  (0,1) with the same call sequence). It is a pinning test: it rules
  out a wrong fix that skipped/short-circuited the rotation loop
  for XYZ inputs.
- `transform_data_traced_unknown_type_single_loop` — does NOT fail
  on the pre-fix structure either (pre-fix, Unknown(7) ≠ XyzRotation
  already took the single loop with the same sequence). It pins
  table-selection-for-every-type-value against a fix that branched
  on known type values only.

So 2 of 4 fail against the pre-fix structure — exactly what the fix
lane itself claimed ("2 of which fail against the old structure",
empirically verified there) — and the other 2 pin the corrected
trace against adjacent wrong structures. The brief's phrasing
("the 4 new tests genuinely discriminate") is therefore accurate
for the suite as a whole, not for each test individually; this is
recorded here rather than silently rounded up.

## Item 4 — nothing else changed in de1eb6b: PASS

`git show de1eb6b`: parent 56c9214, exactly ONE file changed
(`crates/fo3_nif/src/blocks/animation.rs`, +75/−25), in 4 hunks only:
the `is_equal_traced` doc comment, the chain reorder + removal of
the per-axis count compares, removal of the XyzRotation-only
per-axis loop block, and the test module (+4 tests, +1 `xyz_sample`
helper). The diff contains zero occurrences of `PartialEq` — no
derive was added, removed or altered in this row or any other —
and no other row's code (the other 76 rows live in other
functions/files) is touched.

## Overall verdict for row 0x8c8150: PASS

The single RA-GUARDCMP FAIL is resolved: the fixed implementation
reproduces the binary's guard chain order, its three single-loop
groups with per-group type-selected compares (tables
0x1092358 / 0x1092340 / 0x1092328, arrays +0x20/+0x24/+0x28), and
(this, other) arg order, with the stride-byte elements subsumed by
type equality on representable inputs per RA adjudication 3. No
XYZ-only or per-axis path remains reachable for any representable
type value, including Unknown(u32). GUARDCMP now stands at
77/77 PASS (76 from RA-GUARDCMP + this row confirmed here).

Scratch: `~/workspace/openfallout3/step2-scratch-ra-guardcmp2/`
(my disassembly script + output, and the de1eb6b diff I audited).
