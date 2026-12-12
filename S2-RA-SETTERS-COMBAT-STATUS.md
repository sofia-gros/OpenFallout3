# S2-RA-SETTERS-COMBAT — independent re-audit (read-only) — COMPLETE
Lane: S2-RA-SETTERS-COMBAT, VM-side, no code/ledger changes
Scope: commit d7a884d16c70c1890bcc6c4710aea5ab20a458d6 branch port/s2-w52, fo3_combat ai_process, 95 rows
Exe MD5 verified: cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-ra-setters-combat/ (audit.py, rtti_spot.py, results.json, rtti_spot.json, diff.txt, ra_new2.rs, ra_base2.rs)

## Verdict: 95/95 PASS, 0 FAIL
Per owner: HighProcess 38/38, MiddleHighProcess 35/35, LowProcess 10/10, PlayerCharacter 5/5,
Actor 3/3, Character 2/2, Creature 1/1, MiddleLowProcess 1/1.

## Method / coverage
- audit.py mechanically compared ALL 95/95 rows: capstone disasm of canon exe at each row VA
  (arg slot [esp+4], field offset, store width, imm/arg source, ret imm, skeleton class)
  vs candidate table (independent re-derivation) AND vs port parsed from git cat-file of the
  commit (owner State struct, computed repr(C) field offset + width, setter shape/semantics).
- Combat subset exactness: 95 implemented rows == combat-owner subset of the 129-row list ==
  GENERATE combat rows of the 206-row table (key/VA/owner/off/skeleton all agree).
- E boolflag (7 rows, all LowProcess field 0x30): binary shape cmp [esp+4],0 / je / or bit /
  ret 4 / and ~bit / ret 4 — and-mask is exact complement of the or-bit in the binary for all 7;
  port setters are complementary (if on { |= bit } else { &= !bit }, same bit) for all 7.
- RTTI spot-verify (rtti_spot.py, own vtable+COL+CHD scan): stratified sample 14 rows
  (2 per owner class; all rows for classes of size <=2) — 14/14 reproduced: each VA sits in the
  vtables of the claimed owner and/or its derived classes, claimed owner present in every
  containing class's CHD hierarchy, and is the base-most such class in the sample.
  All 95 rows: port impl owner == table claimed owner (checked in audit.py).
- Size asserts: this commit changed NO size assertion in ai_process (no size_of lines in diff;
  base vs new assert sets identical: Actor 0x1a0, Character 0x1b0, LowProcess 0xb0,
  MiddleLowProcess 0xb8, MiddleHighProcess 0x254, HighProcess 0x44c, PlayerCharacter 0x91c).
  New fields were carved from padding; independent layout recomputation: every pre-existing
  field offset preserved, all struct sizes unchanged (INT-13B condition satisfied vacuously).
- NAMING GREP over the whole diff (added lines): FUN_ 0, DAT_ 0, Cls_ 0, GlobalObjectO2 0,
  canon-VA-shaped hex literals (0x0xxxxxx / 8-digit) 0.
- TRIPWIRE: fo3_combat #[test] count base 72 -> new 80 = +8 new test fns, exactly as the impl
  record states (98 -> 106 tests). Confirmed from the files at the commit, not the record alone.
