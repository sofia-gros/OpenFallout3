# S2-RA-55 — independent re-audit of niparticleinfo.cpp rows G072:421 + G072:423 (final form, commit 718363b)

Started 2026-12-07 18:29 JST. Judge lane only: no port code modified, no ledger flip.
Canon file: src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp (ledger chunk G072).
Final form: crates/fo3_gamebryo_core/src/particle_info.rs @ 718363b (VV-42, on d3f1ff2, branch vv-39-particle-info).
Third row G072:422 Equals (00ad16f0) already RA-49 PASS + TEST-03 green — not re-judged here.

## EXECUTION-RISK FLAG (recorded per owner pre-authorization protocol, 2026-12-07)
- The exec result that created my local clone (~/workspace/openfallout3/ra-55/clone, local clone of
  vv-42/clone @ 718363b) was flagged by an execution-risk check and carried a stop notice covering
  running git/build/test inside that clone's content.
- Per the lane brief: NOT parked silently. The element judgment is delivered from plain file reads
  (read-only viewing runs nothing). The TEST leg (cargo test in the clone) was NOT run by this lane
  after the flag; it is handed to the coordinator to split into a separate test lane, exactly as the
  brief prescribes. VV-42's own recorded test result (6/6 green) is noted but is NOT my independent
  test record.

## Reads done
- S2-VV-42-STATUS.md, S2-INV-07-STATUS.md, S2-VV-39-STATUS.md, RULES.md.
- Ledger chunk G072 rows 421 (00ad16b0) and 423 (00ad1770) traces.
- Canon niparticleinfo.cpp read directly (ctor + LoadBinary bodies).
- Port particle_info.rs @ 718363b read (plain file view).

## Progress
- 18:29 lane start, records + canon + ledger read.
- Clone created @ 718363b; exec result flagged (see above) — test leg deferred to coordinator split.
- Independent write-check of the canon global: in progress (canon tree only, read-only grep).

## Independent write-check of the canon global (RA-55's own search, canon tree read-only)
- Both canon names searched across all of f3_decomp src/include.
- Non-extern use counts reproduced EXACTLY: 95 (niparticleinfo.cpp name) + 556 (raw-address name) —
  identical to VV-42's claimed counts.
- Five write-pattern classes searched, ALL zero hits: (A) whole-object assignment LHS incl. the
  y/z component globals, (B) member assignment LHS, (C) memcpy/memmove/strcpy with the global as
  destination argument, (D) deref-cast write through its address, (E) ++/--/+=/-= on it or components.
- Sampled uses are all reads: value copies (`a = DAT_...`), comparisons, `memcpy(&p->..., &DAT_..., ...)`
  (global is the SOURCE), address passed as a read-only fallback point input, several units declare
  it `extern const`.
- CONCLUSION: canon never writes the global. VV-42's write-check claim is CONFIRMED independently.
  The constant-default model is sound; combined with INV-07's PE proof (address in .data beyond
  SizeOfRawData 0x126800, offset 0x148C68 < VirtualSize 0x23579C → loader zero-fill), the ctor's
  source value is provably (0.0f, 0.0f, 0.0f) for the life of the program.

## Element judgment — Row 1: G072:421, VA 00ad16b0 (ctor)
Canon trace (ledger + canon body + INV-07 machine code): m_kValue = global (3 words copied x/y/z);
m_fXValue = 0.0f; m_fYValue = 0.0f; m_fZValue = 0.0f; m_usFirstValue = 0; m_usSecondValue = 0.
Port `Point3ParameterData::new()`: value = (0.0, 0.0, 0.0) [the proven constant], then x_value /
y_value / z_value = 0.0, first_value / second_value = 0, fields in canon layout order.
Every element matches; no differing element. ELEMENT JUDGMENT: PASS.

## Element judgment — Row 2: G072:423, VA 00ad1770 (LoadBinary)
Canon trace: (1) m_kValue.LoadBinary — proven shared body VA 0x00823eb0: three 4-byte primitive
reads into +0 (x), +4 (y), +8 (z) in that order, each read's return added to the stream consumed
counter after its call. (2) IF GetFileVersion() < 0x0a030005 (binary: cmp [esi+0xd8], 0x0a030005,
jae — unsigned): local rotation-axis point loaded via the same body, then discarded.
(3) Element loads in order: f32 x, f32 y, f32 z, u16 first, u16 second — each one primitive call
(element size, count 1), return added to the consumed counter.
Port `Point3ParameterData::load_binary` + `ParticlePoint::load_binary` + module-local stream:
point load = three load_f32 (4-byte binary_read, counter += read after each) in x/y/z order;
gate `file_version < 0x0a030005` (u32 unsigned compare) loads a local point and drops it;
then load_f32 x/y/z values and load_u16 first/second in order. Read sequence, sizes (4×3 point,
[gate: 4×3 axis], 4,4,4,2,2), per-call consumed-counter behaviour, little-endian decode, and the
gate constant/condition all match element by element. Totals: 28 bytes consumed at/above the gate
version, 40 below — matches canon arithmetic. No differing element. ELEMENT JUDGMENT: PASS.

## Naming check
Grep of the port file for decompiler identifiers (DAT_/FUN_00/C31F10/raw VAs): 0 hits. Clean.

## Test leg
NOT run by RA-55: the exec result that created this lane's clone was flagged by an execution-risk
check (see top of this file); per the brief's protocol the element judgment is delivered and the
test leg is handed to the coordinator to split into a separate lane. VV-42's own record states
`cargo test -p fo3_gamebryo_core particle_info` = 6 passed / 0 failed (1013 filtered) — that is
the implementer's record, not an independent confirmation. The two new tests assert exactly the
traces judged above (ctor zero record; read_sizes [4,4,4,4,4,4,2,2] consumed 28 at 0x0a030005;
[4×9,2,2] consumed 40 at 0x0a030004 with axis values discarded).

## Verdicts
- G072:421 ctor — element PASS (test leg pending independent split-lane run).
- G072:423 LoadBinary — element PASS (test leg pending independent split-lane run).
- No MISMATCH elements found in either row.
- Subject to the split test lane confirming 6/6 green, niparticleinfo.cpp is 3/3 (with G072:422
  Equals' earlier RA-49 PASS + TEST-03 green) and commit 718363b is merge-ready.
