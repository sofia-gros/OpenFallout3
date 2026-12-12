# S2-MECH-GUARDCMP-PREP — STATUS

Lane: S2-MECH-GUARDCMP-PREP (OpenFallout3 STEP 2, PREP SPEC only — no
implementation, no ledger edits). VM only; PC untouched.
Scratch: `~/workspace/openfallout3/step2-scratch-mech-guardcmp-prep/`
Deliverable: `SPEC.md` in scratch, reconciling all 77 GUARDCMP rows
(census-3 keys GUARDCMP52 ×52 + GUARDCMP25 ×25).

## State
- 2026-12-06 09:39 JST: lane started. Census SPEC + family_rows.json read.
  Exe MD5 re-verified: `cca1519163124089e768cfe336c416a5` ✓.
- Full-CFG + linear full-body disassembly of all 77 rows done
  (`disasm.py`, `analyze.py`, `tails.py`, `classify.py`, `build_spec.py`;
  outputs `disasm_rows.json/txt`, `traces.json/txt/tsv`, `slices.json`).

## Key measured results (all 77 rows, no sampling)
- Entry prefix identical in 77/77 (8 insns); the census 52/25 split is
  exactly the false-exit: GUARDCMP52 falls out with the guard's `al=0`,
  GUARDCMP25 inserts `xor al,al` (its tails jump back to the shared exit).
- **Split-block risk resolved: 0/77 rows branch outside their own ledger
  span.** Every body closes linearly; the "tail" is a per-row compare /
  forward block sitting past the false-exit `ret` inside the same span.
- Sub-shapes (13): VFWD54x1 22, VFWD54x2 3, VCMP5C 4, ICMP 9, FCMP 4,
  DCALL 8, FLAGBYTE 2, VFWD20 2, PTRPAIR 2, COMPFWD 1, LOOPFWD 1,
  COMP-EQ 13, BIG 6 = 77 ✓.
- Guard callees: 36 distinct; states 合格 10 rows / 現代化層 19 /
  未実装 44 / 中身が違う 4. 15 rows are guarded by another family row
  (0x8b1000 guards 6, 0x837cd0 guards 4, five others guard 1 each).
- Ledger re-verification: 77/77 still work rows (73 関数がない未実装 +
  4 関数あるが中身が違う — the 4 divergent rows are exactly the 4 with
  fo3_nif PartialEq-derive port_locations).
- Tier A identity: 15/77 (census said 19–20% ✓); placement grounded for
  all 77 by canon file + binary-read tail parameters.
- Strict pairing: 9 ready / 16 held-modern-only / 52 held-work = 77;
  under the seam design (§6 of SPEC) 77/77 implementable, 0 dropped.

## Remaining
- SPEC.md written (524 lines): §1 split-block resolution, §2 entry trace, §3 13 sub-shapes, §4 per-row tables (77/77 VAs present, verified), §5 placement, §6 seams, §7 slices GC-1..GC-6 (25+19+8+6+13+6=77), §8 ~295 tests, §9 strict-pairing 9/16/52=77, 0 unimplementable.
