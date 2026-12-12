# S2-BESPOKE-8A-IMPL — status

Lane: S2-BESPOKE-8A-IMPL (PC implementation, BESPOKE-8 slice A: L554 + L614 of ledger-S001)
Worktree: A:\Project\openfo3-s2-w67, branch port/s2-w67
File: crates/fo3_gamebryo_core/src/extra_data.rs
Scratch: ~/workspace/openfallout3/step2-scratch-bespoke-8a-impl/ (disx6.py + disasm.txt — full disassembly of 0x411250, 0x4112d0, 0x4139e0, 0x41d9e0)
Binary: Fallout3.exe v1.7.0.3, MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane (VM copy).

## ⚠ STOPPED ON EXECUTION-RISK FLAG (owner standing rule 2026-11-26)
The PC exec result that created the worktree was flagged by an execution-risk check.
Per the lane brief, work stopped at that point: **no baseline test run, no code edits, no
commit were made.** A finisher lane should be re-dispatched with the pre-authorization
stated explicitly. All desk/binary proof work (VM-side, read-only) was completed first —
see below; the finisher only needs to run the baseline, write the L614 wrapper + tests,
and commit.

Worktree state at stop (from the flagged call's own output, reported as-is):
- `git clone --local A:\Project\openfo3-int6 A:\Project\openfo3-s2-w67` done; branch
  `port/s2-w67` created from int6 HEAD (the branch did not pre-exist in int6 — first
  clone attempt with `--branch port/s2-w67` failed "Remote branch not found", retried
  as plain clone + `checkout -b`).
- HEAD verified == ef78ff4d69ce22d07aa782f6fdbbe59c89181615 ✓; `git status --porcelain`
  count 0 (clean) ✓; origin re-pointed to the GitHub URL; git identity set in the clone.
- Baseline `cargo test -p fo3_gamebryo_core` NOT run (expected 384/0 — finisher must
  measure pre-edit and report deviation before editing).

## PROOF 1 — L554 (canon 0x00411250, type 0x50): mode-byte offset PROVEN = +0xD

Full body disassembled this lane (disasm.txt). Element trace:
- lookup 0x40a4c0(0x50) → e; arg `on` = byte at [esp+0xC].
- on != 0:
  - if e == null: alloc 0x10; inlined ctor stores: [e]=vtable 0xdb5934, byte[e+4]=0x50,
    dword[e+8]=0, **byte[e+0xC]=0, byte[e+0xD]=0xFF**; add via 0x40a320 (null on alloc
    failure flows into add — owner UB class, out of universe).
  - then (both sub-paths): **byte[e+0xC] = on**.
- on == 0:
  - if e != null: **byte[e+0xC] = 0**; then `cmp byte[e+0xD], 0xFF` — if equal,
    call 0x40ecb0(list, e, true) (remove-entry).
- **The ==0xFF mode byte is at offset +0xD.** Sibling L555 (0x4112d0, flipped in
  BESPOKE-7) writes its value byte at +0xD and never touches +0xC except the ctor's 0;
  L554 is the mirror: it writes +0xC and reads +0xD as the mode byte. The two rows are
  the two setters of the two payload bytes of one type-0x50 entry (alloc 0x10 =
  0xC header + payload bytes at +0xC/+0xD; +0xE/+0xF never written by either row/ctor).

### L554 disposition: PROOF PASSED, implementation HELD → moves to 8-D1 (storage decision)
The mode byte (+0xD) IS the modelled byte (port `ExtraDataValue50 { field_0d: u8 }`,
generic byte accessor maps offset 0xD only). BUT the row's own value byte lives at
**+0xC, which the variant does not store** (BESPOKE-7's L555 disclosure already records
"+0xC byte belongs to the held L554 row's concern"). Element-exact implementation of
L554 is impossible without storing +0xC: both its on-store and its off-clear write that
byte, and its remove decision reads the other byte. Per prep R8/§4.2, a second payload
byte puts the row in the storage-decision class — NOT approximated, NOT forced.
Needed decision (additive, L555-compatible): extend `ExtraDataValue50` with the +0xC
byte (e.g. `field_0c: u8`, ctor default 0 — canon ctor writes +0xC=0 on both rows'
create paths, and `ExtraDataValue50::new` can keep its current call shape/semantics
for L555). Once that lands, L554 is a plain wrapper:
`on=true → get-or-create (ctor: +0xC=0, +0xD=0xFF), store on at +0xC;
 on=false && present → +0xC=0, and if field_0d==0xFF remove-entry.`
No ledger conflict: the ledger trace for L554 matches the binary exactly
(e->on is +0xC; e->mode is +0xD).

## PROOF 2 — L614 (canon 0x004139e0, type 0x19 ExtraPackage): field mapping PROVEN

Row body + ctor 0x41d9e0 both disassembled this lane (disasm.txt).

Ctor 0x41d9e0 (thiscall, ret 0x18 = 6 stack args) stores, in order:
[e]=vtable 0xdb6ffc, byte[e+4]=0x19, dword[e+8]=0, and
+0xC ← arg1 (package), +0x10 ← arg2 (value, dword), +0x14 ← arg3 (options, dword),
byte +0x18 ← arg4 (flag1), byte +0x19 ← arg5 (flag2), byte +0x1A ← arg6 (flag3).
Alloc size 0x1C = 0xC header + exactly these fields. ✓

Port `ExtraPackage` fields map 1:1 in order (port struct read from the int6 source;
byte-offset accessors in the port already treat +0xC/+0x10/+0x14 as the dword fields
and +0x18/+0x19/+0x1A as the flag bytes):
+0xC → package_data (u32), +0x10 → field_10 (i32; canon stores the raw dword —
bit-identical), +0x14 → field_14 (i32), +0x18 → flag_18, +0x19 → flag_19, +0x1A → flag_1a.
The port's extra `package_data_serialized_len: u16` has NO canon counterpart in this
object (no room in the 0x1C layout; this ctor never writes it) — the wrapper must
construct with it at its default 0 and never invent a value (disclosed seam, below).

Row body trace (0x4139e0, thiscall, ret 0x18; args: package, value, options, f1, f2, f3):
1. Gate (only if package != null), short-circuit in this order:
   call 0x5a49a0(package); if true AND byte[package+0x20] != 1 → return.
   call 0x5a4a20(package); if true → return.
   byte[package+0x20] == 0x18 → return; == 0x17 → return.
   (byte[package+0x20] is the package type byte; the ledger trace's GetType() reads it.)
2. e = lookup(0x19).
3. package == null: if e present → canon looks up 0x19 a SECOND time and calls
   0x40ecb0(list, e, true) (remove-entry); absent → return. (Second lookup is
   side-effect-free in the model; remove-if-present is element-equivalent.)
4. package != null, e present: store all six fields at the ctor offsets above
   (instruction order +0x10, +0x14, +0x18, +0xC, +0x19, +0x1A — same final state,
   no interleaved observable calls).
5. package != null, e absent: alloc 0x1C, ctor 0x41d9e0(package, value, options,
   f1, f2, f3) (push order verified: args passed in declaration order), add 0x40a320
   (null-on-alloc-failure → UB class, out of universe).
Ledger trace for L614 matches the binary on every element. No conflict.

### L614 disposition: PROOF PASSED — implementable as a plain slice row (by the finisher)
Wrapper shape (family precedent): gate → if package null { remove-entry if present }
else if present { store 6 fields } else { add(ExtraPackage::new(package, 0, value,
options, f1, f2, f3)) } — with serialized_len = 0 per the seam note.
Tests: pin gate-return (each of the 4 gate conditions), present-store (all 6 fields),
absent-create (all 6 fields + type presence), null-package remove, null-package absent
no-op. Expected post-edit count = baseline + number of tests written (finisher
PRE-STATES before the run, per slice rules).

## Disclosed seams (for the RA)
- L614 gate predicates 0x5a49a0 / 0x5a4a20 and the package type byte at +0x20 are
  EXTERNAL Package-object state, not list state (same disclosed class as L359's
  external predicates / L532's external post-call in BESPOKE-7). The finisher must
  choose the wrapper's parameter shape for these inputs and disclose it in-code per
  family precedent; the list-side trace above is exact.
- L614: port-only `package_data_serialized_len` is not a canon field of this object;
  wrapper constructs it as 0 (Default) and the present path leaves it untouched,
  exactly as canon leaves the (nonexistent) field alone.
- Both rows: allocator-failure path = owner UB class (2026-12-05 ruling), excluded —
  the family's standing disclosure.
- L554: held for the 8-D1 variant-extension decision (proof + exact needed change
  recorded above); NOT implemented, NOT approximated.

## Per-row outcomes
- L554 (0x00411250): proof PASSED (mode byte +0xD = modelled field_0d; full trace
  proven) — implementation HELD → 8-D1 storage decision (variant lacks the +0xC byte
  this row writes). No code written.
- L614 (0x004139e0): proof PASSED (ctor field mapping 1:1, in order) — ready to
  implement; implementation NOT done by this lane (stopped on the flag above).
- Files changed: none. Baseline/post test counts: not run (see flag note).
- Commit: none (no edits made).
