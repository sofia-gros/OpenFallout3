# S2-MECH-CMDVEC-DRAFT — STATUS: COMPLETE (draft committed)

- Lane: PREP + draft implementation CMDINIT (34, ledger-S028) + VECINIT (21, ledger-G041).
- SPEC: ~/workspace/openfallout3/step2-scratch-mech-cmdvec-draft/SPEC.md (+ params.json, disasm.json, extract*.py there).
- Canon exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓. All 55 bodies disassembled from the binary; ledger traces match binary operands 55/55. CMDINIT ∩ INI2 = ∅, VECINIT ∩ INI2 = ∅ (VA sets re-verified).
- Worktree: A:\Project\openfo3-s2-w123, branch port/s2-w123, created via git clone --local from A:\Project\openfo3-int6 at base 61d20f1ddb983c29947de0c97a40e3cc354901a4 (int6 HEAD == base, verified), identity sofia-gros <sofiagros4@gmail.com>, origin re-pointed to GitHub URL. No push.
- COMMIT: 009a1a97ec98b073ab037b1d4b20428687068ad8 (parent = base), 2 files, +1679: new crates/fo3_ui/src/startup_registrations.rs + 1 line in crates/fo3_ui/src/lib.rs. Tree clean after commit. Transferred file SHA-256 verified identical both sides (6f42bb7d…26e).
- Tests (PC, cargo test -p fo3_ui --lib, private CARGO_TARGET_DIR target-w123, since removed): baseline 234 passed / 0 failed → after 294 passed / 0 failed = +60 new (34 CMD + 21 VEC per-row + 5 shared), exactly as pre-stated. Zero warnings in touched files (cargo check recompiled fo3_ui clean; the only warnings in the build are pre-existing fo3_esm ones, untouched crate). RAM during runs: ~15–17 GB free of 32 GB (≤85% used ✓). A: ~65 GB / C: ~36 GB free (≥30 GB floor ✓).
- No ledger edits, no STEP2-STATUS edits, no ledger flips (draft lane).

## Key findings (binary wins over census labels)
- CMDINIT is NOT console commands: shared callee 0x00401db0 = register_create_function(index, handler) into a 16-byte-stride factory table at 0x00f462b4 (create pointer at offset 0; returns 1 iff the slot was empty, else 0 and no overwrite). Neighbour consumer 0x00401dd0 calls the stored pointer as an object create function. Each row stores the returned byte into its own zero-initialised flag global. Indices: 34 distinct values in 0..=34 (only 26 missing).
- VECINIT dtor is NOT constant: 15 rows use 0x00424aa0 (checked virtual release), 6 rows use 0x008865a0 (reference-counted release: decrement [pointee+0x64], delete at 0 via 0x00888c10). Ctor is constant 0x004280b0 (zero the pointer slot), elem size always 4. All 21 exit thunks cross-checked against their rows (array/count/size/dtor match, destruction in reverse order via 0x00c00799).

## Held rows
NONE — 55/55 grounded and implemented. Declared seams in the module doc: CV1 pointee concrete objects are owner-unit territory (model holds address/refcount/constructed; test-injection setter follows the exit-cleanup-thunks precedent); CV2 the checked-virtual destructor's imported validity check is unidentified in this slice (modelled pointees pass it; the call is event-recorded); CV3 create-function bodies are owner-unit territory (registry stores addresses as identity); CRT iterator exception-unwind prefix destruction not modelled (port constructors do not fail — GEN-THUNK-10 G-E precedent).
