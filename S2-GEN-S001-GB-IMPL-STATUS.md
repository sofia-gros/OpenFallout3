# S2-GEN-S001-GB-IMPL — STATUS

Lane: S2-GEN-S001-GB-IMPL (OpenFallout3 STEP 2, generation slice 2 of ledger S001)
Scope: prep cluster G-B (GetByType thunk forms), 36 rows ONLY (per brief; G-D/G-F/G-Q/G-R are not in this lane's scope).
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD verified **333da37**, tree clean before start.
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — re-verified.

## Candidate list (BEFORE coding) — 36 rows, current ledger verdict + tree grep

All 36 rows: current ledger-S001 field-5 verdict = 関数がない未実装 (verified per row from ledger-S001.tsv).
Tree grep for an existing implementation (PC, crates/fo3_gamebryo_core/src/extra_data.rs at 333da37, patterns `entry_for_type|remove_extra|remove_entry`): **absent for every row** — no `entry_for_type_*` or remove-by-type method exists in the landed tree. Slice 1 landed only `field_for_type_*_at_dword_*` accessors plus the `get_extra_data` seam primitive. No row is already implemented; none is 合格 or 現代化層; none excluded up front.

| ledger line | VA | exe-derived shape (this lane's own sweep) |
|---|---|---|
| 272 | 0x0040a980 | push 45; call lookup; ret |
| 289 | 0x0040ac60 | push 47; call lookup; ret |
| 323 | 0x0040b880 | push 16; call remove-by-type; ret |
| 324 | 0x0040b890 | push 45; call remove-by-type; ret |
| 325 | 0x0040b8a0 | push 41; call remove-by-type; ret |
| 326 | 0x0040b8b0 | push 64; call remove-by-type; ret |
| 327 | 0x0040b8c0 | push 42; call remove-by-type; ret |
| 328 | 0x0040b8d0 | push 43; call remove-by-type; ret |
| 329 | 0x0040b8e0 | push 21; call remove-by-type; ret |
| 330 | 0x0040b8f0 | push 33; call remove-by-type; ret |
| 331 | 0x0040b900 | push 37; call remove-by-type; ret |
| 332 | 0x0040b910 | push 36; call remove-by-type; ret |
| 333 | 0x0040b920 | push 63; call remove-by-type; ret |
| 334 | 0x0040b930 | push 13; call remove-by-type; ret |
| 336 | 0x0040b960 | push 48; call remove-by-type; ret |
| 338 | 0x0040b9a0 | push 62; call remove-by-type; ret |
| 350 | 0x0040bbd0 | push 86; call remove-by-type; ret |
| 437 | 0x0040d2b0 | push 78; call remove-by-type; ret |
| 464 | 0x0040dd70 | push 69; call remove-by-type; ret |
| 465 | 0x0040dd80 | push 29; call lookup; ret |
| 467 | 0x0040ddb0 | push 72; call lookup; ret |
| 469 | 0x0040dde0 | push 65; call remove-by-type; ret |
| 473 | 0x0040df20 | push 66; call remove-by-type; ret |
| 477 | 0x0040e060 | push 61; call remove-by-type; ret |
| 483 | 0x0040e280 | push 74; call remove-by-type; ret |
| 485 | 0x0040e340 | push 77; call remove-by-type; ret |
| 486 | 0x0040e350 | push 85; call lookup; ret |
| 487 | 0x0040e360 | push 85; call remove-by-type; ret |
| 490 | 0x0040e400 | push 91; call remove-by-type; ret |
| 491 | 0x0040e410 | push 90; call lookup; ret |
| 494 | 0x0040e4f0 | push 94; call lookup; ret |
| 496 | 0x0040e570 | push 95; call lookup; ret |
| 497 | 0x0040e580 | push 96; call lookup; ret |
| 500 | 0x0040e620 | push 110; call lookup; ret |
| 504 | 0x0040e6f0 | push 117; call lookup; ret |
| 505 | 0x0040e700 | push 115; call lookup; ret |

## Own exe derivation (scratch derive.py → listings.txt, params.json)

**36/36 rows are exactly 3 instructions: `push <type imm>; call <callee>; ret`** — call-and-return in eax, NOT tail-jump thunks. Two distinct callees, so the prep's single "thunk" label splits into two shapes (cf. GEN-THUNK-10 precedent):
- **12 rows call the by-type lookup** (the slice-1 seam callee): the thunk returns the lookup's result unchanged (entry pointer / null in eax). Model: `entry_for_type_<T>(&self) -> Option<&BsExtraData>` = `get_extra_data(T)`.
- **24 rows call the remove-by-type function** (the lookup's sibling). This lane disassembled that callee in full (listings.txt). Its observable contract:
  1. Walk the head chain directly — **no presence-flag gate before the walk** (unlike the lookup).
  2. First entry whose type byte matches: unlink it (head or predecessor link), destroy it through its vtable deleting-destructor call, bump the global epoch and clear that type's lookup-cache slot (cache/epoch/lock = the same unmodelled acceleration seam as slice 1, judged RA-proven for the lookup; here they only keep that cache coherent with the removal).
  3. Whether or not an entry was found: if `type >> 3 < 0x12`, clear the type's presence-flag bit. (So with duplicate entries of one type, removing the first still clears the flag, and a later lookup then reports absent — modelled exactly.)
  Model: `remove_extra_data(&mut self, data_type)` performing unlink+drop of the first match, then the unconditional flag clear; per-row wrappers `remove_entry_for_type_<T>(&mut self)`.

Trace disagreements (binary arbitrates): ledger traces render several lookup thunks with non-pointer return types (e.g. line 497 as bool, line 505 as int) — the binary is push/call/ret with eax passed through, i.e. the entry pointer result; the port models the binary. Line 465/486 traces agree (entry pointer return).

## Stages
- [x] Inputs read; exe MD5 verified; candidate list + verdicts + tree grep recorded (above, before coding)
- [x] Own exe derivation: 36/36 match push/call/ret; two callee shapes identified; remove callee fully disassembled
- [x] Implementation in extra_data.rs (generated from params.json by scratch generate.py; +379 lines, 1 file)
- [x] Scoped test (PC, private target A:\tmp\s2gb-target): `cargo test -p fo3_gamebryo_core extra_data` — **14 passed, 0 failed** (6 slice-1 tests + 8 new G-B tests; 9 filtered out). No cargo/rustc process was running against w27 immediately before commit (checked).
- [x] Commit + record (Improvement #19)

## Commit
**291d55f** on branch port/s2-w27 (parent 333da37), local only, tree clean after commit.
Files: `crates/fo3_gamebryo_core/src/extra_data.rs` only (+379 lines): the `remove_extra_data` seam primitive (remove-by-type callee's observable contract), 12 `entry_for_type_<T>` lookup wrappers, 24 `remove_entry_for_type_<T>` remove wrappers, and 8 new tests with exe-derived ENTRY_TABLE (12) / REMOVE_TABLE (24).

## Implemented rows (36)
Lookup thunks (12) — ledger lines: 272 (0x0040a980, type 45), 289 (0x0040ac60, 47), 465 (0x0040dd80, 29), 467 (0x0040ddb0, 72), 486 (0x0040e350, 85), 491 (0x0040e410, 90), 494 (0x0040e4f0, 94), 496 (0x0040e570, 95), 497 (0x0040e580, 96), 500 (0x0040e620, 110), 504 (0x0040e6f0, 117), 505 (0x0040e700, 115).
Remove thunks (24) — ledger lines: 323 (0x0040b880, type 16), 324 (0x0040b890, 45), 325 (0x0040b8a0, 41), 326 (0x0040b8b0, 64), 327 (0x0040b8c0, 42), 328 (0x0040b8d0, 43), 329 (0x0040b8e0, 21), 330 (0x0040b8f0, 33), 331 (0x0040b900, 37), 332 (0x0040b910, 36), 333 (0x0040b920, 63), 334 (0x0040b930, 13), 336 (0x0040b960, 48), 338 (0x0040b9a0, 62), 350 (0x0040bbd0, 86), 437 (0x0040d2b0, 78), 464 (0x0040dd70, 69), 469 (0x0040dde0, 65), 473 (0x0040df20, 66), 477 (0x0040e060, 61), 483 (0x0040e280, 74), 485 (0x0040e340, 77), 487 (0x0040e360, 85), 490 (0x0040e400, 91).

## Excluded rows
None. All 36 rows matched one of the two exe-derived shapes (lookup call-and-return ×12, remove call-and-return ×24); no row was forced.

## Notes for the re-audit / flip lane
- The prep's G-B skeleton label ("thunk") hides two callees with different semantics; the binary split is 12 lookup / 24 remove (above). The remove callee's full disassembly is in scratch listings.txt.
- Remove semantics worth re-checking independently: no presence-flag gate before the walk; presence bit cleared whether or not an entry was found (limit type>>3 < 0x12); first match only; destroyed via its vtable deleting destructor (modelled as drop).
- Ledger traces render lines 497/505 with bool/int return types; the binary returns the lookup's entry pointer in eax — the port follows the binary.
- No ledger edits, no flips by this lane.
