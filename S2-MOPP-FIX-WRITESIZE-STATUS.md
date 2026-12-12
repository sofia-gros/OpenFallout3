# S2-MOPP-FIX-WRITESIZE — fix lane for VA 00a87770 (ledger G308)

Lane: S2-MOPP-FIX-WRITESIZE. Scope: ONE MISMATCH row only — 00a87770
assemble_internal_node, the size-delta write element (RA record
S2-RA-MOPP-PEND-STATUS.md). Binary arbiter: Fallout3.exe MD5
cca1519163124089e768cfe336c416a5 (verified this lane 2026-12-05).
Worktree: A:\Project\openfo3-s2-w26 (MOPP lineage, batch basis 6748c18
to verify). Crate: fo3_physics. No ledger edits. Local commits only.

## Stages
- [x] Verify w26 HEAD/state (6748c18, clean, port/s2-w26)
- [x] Binary-verify canon bodies 00a87770 + writer 0xa864e0; record port current shape
- [x] Implement dedicated size writer (opcodes/tiers from binary trace) at this call site only
- [x] Tests pinning opcode bytes at tier boundaries 0xFF/0x100, 0xFFFF/0x10000

## Test expectation (pre-stated BEFORE any run, 2026-12-05)
- Baseline (unmodified 6748c18): `cargo test -p fo3_physics` =
  8 passed / 0 failed total (per the BATCH-MOPP-PEND-PASS record).
- Post-change: 11 passed / 0 failed (8 baseline + 3 new size-writer
  tests), no other test changes.
- [x] PC build/test: cargo test -p fo3_physics, expectation pre-stated before run
- [x] Commit on w26 branch; record hash here
- [x] Delete private target dir A:\tmp\s2t-w26-moppfix (W50 rule) — deleted, Test-Path False; run script also removed

## Results (2026-12-05, PC, CARGO_BUILD_JOBS=2, target A:\tmp\s2t-w26-moppfix)
- Baseline (unmodified 6748c18): 8 passed / 0 failed (7 lib + 1
  integration) — matches the BATCH-MOPP-PEND-PASS record's 8/0.
  Telemetry before: CPU load 1%, free mem 22,611 MB / 32,690 MB.
- Post-change: 11 passed / 0 failed (10 lib incl. the 3 new
  size-writer tests + 1 integration) — exactly the pre-stated
  expectation. Warnings unchanged (5 pre-existing, none in the
  edited file). Telemetry mid: CPU load 7%, free mem 20,997 MB.
- Commit: **d533961e431eb03e628333d3c8bf66e3aaa03388** on
  port/s2-w26 (row VA 00a87770, ledger G308), 1 file changed
  (crates/fo3_physics/src/mopp/assembler.rs, +53/-1), tree clean
  after commit. Local commit only, no push.
- Change summary: new `ReverseCodeStream::write_size_value`
  (byte form opcode 9 below 0x100; short form opcode 0xa below
  0x10000; int form opcode 0xb otherwise, reusing the existing
  value-then-opcode helpers whose encodings were re-derived from
  the binary helpers this lane); `assemble_internal_node` now calls
  it instead of `write_offset_value`. Three new tests pin the
  emitted bytes at 0xFF/0x100 and 0xFFFF/0x10000 plus interior and
  saturated values.
- No tool result was flagged during this lane. No ledger edits.

## Row disposition
The binary-proven MISMATCH element (size-delta writer) is FIXED.
The row still carries two UNPROVEN secondary elements (edge_range
identity stub; packet never emitted on internal paths) that belong
to this row's record — they were not the proven mismatch and are
out of this lane's one-writer scope. The row should NOT be flipped
to PASS on this fix alone; it needs an independent re-audit that
also dispositions those two elements.

## Secondary element disposition (from RA record, to confirm in code)
- edge_range stub vs canon helper 0xe07880 computed outputs: secondary
  UNPROVEN element of this same row — disposition to be recorded after
  code inspection (belongs to this row's record but was NOT the proven
  MISMATCH element; fixing it is out of this lane's one-writer scope
  unless it is the same call site — will name explicitly).
- packet hardcoded None at all internal call sites: secondary UNPROVEN
  element, same disposition handling.

## Findings

### Worktree (verified 2026-12-05 via PC SSH)
- A:\Project\openfo3-s2-w26 @ 6748c185006ac082bf38f3fb7af4b580c86876cc,
  branch port/s2-w26, clean tree. Disk: A: ~123.6 GB free, C: ~34.9 GB
  free (both above the 30 GB floor).
- crates/fo3_physics/src/mopp/assembler.rs on the PC is byte-identical
  to the RA lane's audited scratch copy of 6748c18.

### Binary-verified canon trace (this lane, capstone on the shipped exe)
Size writer body (the helper the internal-node assembler calls for the
size delta):
- arg value in eax, unsigned compares (`jae`):
  - value < 0x100 -> pair helper with opcode 9
  - 0x100 <= value < 0x10000 -> three-byte helper with opcode 0xa
  - value >= 0x10000 -> int helper with opcode 0xb
- Helper encodings (each disassembled this lane):
  - pair helper: writes the value byte first, then the opcode byte
    (write order [value, opcode], 2 bytes total)
  - three-byte helper: writes value low byte, value high byte, then
    opcode (3 bytes total)
  - int helper: writes the value's four bytes low-to-high, then the
    opcode (5 bytes total)
- Call site in the internal-node body: difference = third node's
  size field (+0x34) minus second node's size field (+0x34); the
  writer is called only when the difference is non-zero (`je` skip).
  All other elements of the body match the RA record's matching list.

### Port current shape (before edit)
- `assemble_internal_node` calls `self.code.write_offset_value(difference as u32)`
  — tiers <0x20 single byte v+0x30; <0x100 pair (0x50, v); <0x10000
  short 0x51; <0x1000000 three-byte 0x52; else int 0x53. Wrong writer.
- The stream's existing helpers already implement the canon helper
  encodings exactly: `write_byte_value_op(op, v)` = [v, op];
  `write_short_value_op(op, v)` = [v lo, v hi, op];
  `write_int_value_op(op, v)` = [v b0..b3, op]. The stream is a
  reverse stream, so `written_region()` (memory order) shows the
  opcode byte first.

### Fix plan
Add a dedicated `write_size_value` on the stream next to
`write_offset_value` (opcodes 9 / 0xa / 0xb, tiers 0x100 / 0x10000,
unsigned) and call it from `assemble_internal_node` only.
`write_offset_value` stays for its other (verified) call site in
`write_property_ops`.

### Secondary elements disposition
- edge_range identity stub: an UNPROVEN element of this same row per
  the RA record (not the binary-proven MISMATCH element). It belongs
  to this row's record but is a separate element with its own missing
  evidence (the canon helper's computed outputs); NOT fixed here —
  the brief scopes this lane to the one-writer fix. Named for the
  coordinator: row 00a87770 cannot flip to PASS until the edge_range
  element (and the packet element below) are also resolved/proven.
- packet `None` at all internal call sites: same disposition —
  UNPROVEN element of this row, not the proven mismatch, out of this
  lane's scope; named here for the coordinator.
