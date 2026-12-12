# S2-RA-BESPOKE — Independent re-audit of S2-GEN-THUNK-11-BESPOKE
Scope: 3 bespoke ledger-S025 rows (0x00c85c80, 0x00c955d0, 0x00c99510), commit 113755463af401684e5b00866352d5d887522e52 on port/s2-w30. Read-only audit.
Stages:
- [ ] S0 setup: status file, scratch, read impl record + ledger
- [ ] S1 fetch committed file, SHA-256 CRLF-normalized identity vs PC blob
- [ ] S2 exe MD5 verify + disassembly tooling
- [ ] S3 row 0x00c85c80 element audit
- [ ] S4 row 0x00c955d0 element audit
- [ ] S5 row 0x00c99510 element audit (all 37 entries)
- [ ] S6 naming grep, test-derivation check, diff scope check
- [ ] S7 verdicts recorded

## Evidence (all independently derived from the VM exe copy)
- Exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED. Sections: .data raw end VA 0x0106c800 (rawsize 0x126800 @ VA 0xf46000).
- Committed file identity: fetched via ssh-pc.sh git show + scp; git blob id of fetched setting_collection.rs = 0ae064b0399848e0dc050663b212e710c7e623c3 == PC-side blob id of commit 1137554; SHA-256 (CRLF-normalized; file is LF-only) = 0e4a724f315b957f7682e0ace1d763fb0e58891b0b7ebc2e0bba851a6f4aa954. Diff = 1 file, +452, 0 deletions, 3 hunks (module doc, new section, tests) — pure insertions, no other rows' code, no shared-machinery change.

### Row 1 — 0x00c85c80
- Body disasm (capstone): mov eax,[0x106e9cc]; lea ecx,[eax+2]; imul ecx,eax; add ecx,1; push ecx; push 0xdb901c; mov ecx,0x106cb6c; call 0x43b7f0; push 0xd86c50; call 0xc00d1f; pop ecx; ret. Formula (v+2)*v+1, operand order exact.
- Name bytes at 0xdb901c: "uExterior Cell Buffer:General" byte-exact.
- Ctor 0x43b7f0 stores stack arg2 at [this+4] (0x43b824) and arg1 at [this+8] (0x43b821) → 0x106e9cc IS the value slot (+4) of object 0x106e9c8. That object's registration body 0xc8be50: push 5; push 0xdc0b80 ("uGridsToLoad:General"); mov ecx,0x106e9c8; call 0x43b7f0. Pairing confirmed.
- BSS: 0x106e9cc and 0x106cb6c both > .data raw end 0x106c800 → zero at load.
- Writers of the cell: ctor-relative [this+4] store only via object calls; absolute-address census (objdump full .text): ~85 reads, exactly ONE absolute write at 0x47bb0c — a runtime function, not a static initializer. Object-base xrefs exactly {0x439bea, 0x5212ab (runtime), 0xc8be58 (the registration), 0xd87d71 (its cleanup thunk)} — matches lane.
- Init-table ordering: pointer to 0xc85c80 at VA 0xd9ba28, pointer to 0xc8be50 at VA 0xd9c510, single occurrences, contiguous .rdata pointer array → row 1 runs EARLIER, cell still 0, registered value = 1. PROVEN. CORRECTION: slot distance is 698 slots (0xAE8/4; 697 entries between, 3 null, 694 non-null initializers) — the "688" figure in the lane record and brief does NOT reproduce. Ordering direction and the v=0 conclusion are unaffected; the port code does not encode the count.
- Port: live cell Mutex<i32> init 0, wrapping (v+2)*v+1, runtime-built setting registered via established initialize_value_setting (family A: ensure collection → register → exit-cleanup registration, same order as canon ctor call → cleanup registration). Not a baked constant.
- SEAM-BESPOKE1-INIT-ORDER: NON-BLOCKING. This row's full trace is reproduced order-faithfully; the seam only names the future landing of a DIFFERENT row (uGridsToLoad's own registration, not an S025 row of this lane) which must write through write_grids_to_load_value — the write path exists. Nothing in this row is missing or divergent.

### Row 2 — 0x00c955d0
- Body: call 0x4b0c30; mov byte [0x10706ed], al; ret. Exact.
- Callee 0x4b0c30 disasm (objdump, function ends 0x4b0cd9, int3 pad after): side effects as lane described (bitmask byte 0x10706ec from [0x107079c]/[0x1070738]/[0x1070768] with =4 fallback, clamp [0x1070790]→1, clamp [0x10707b8]→2, floats [0x10706fc]/[0x10707a8]→1.0f on ==0.0f). `mov al,cl` (cl=1) at 0x4b0cc9 executes BEFORE both rets (0x4b0cd6, 0x4b0cd9) → AL=1 on both exit paths, unconditionally.
- Xref census for 0x10706ed (method: 4-byte LE pattern scan of whole file + .text operand scan): exactly ONE hit in the entire exe — the store at 0xc955d6. Flag byte is BSS, immediately after 0x10706ec.
- Port: dedicated Mutex<u8> init 0, modelled query returns true, initializer stores 1. No registration/cleanup (canon has none).
- SEAM-BESPOKE2-CALLEE: NON-BLOCKING. This row's trace is call+store+ret only; the call's only row-visible result (AL) is proven unconditionally 1. The callee's side effects write other addresses owned by the callee's own S004 row and cannot alter this row's stored byte.

### Row 3 — 0x00c99510
- Body: 105 instructions, push ebx/ebp/esi/edi … pop … ret, ZERO calls, exactly 74 dword stores. Store chain reconstructed instruction-by-instruction (register-tracked loads from the 9 list objects): wiring = [2,2,2,1,8,1,5,1,2,0,0,0,0,0,3,4,6,7,0,0,0,3,0,0,0,0,0,3,0,0,0,0,0,0,1,2,2]; count-store and names-store agree per entry; also agrees with the ledger trace address-by-address.
- .data raw: 9 lists at 0xf5a57c+8k resolved byte-exact (L0 [Perk Owner]; L1 +Weapon; L2 +Weapon,Target; L3 Target; L4 Attacker; L5 Attacker,Attacker Weapon; L6 Attacker,Attackee; L7 Item; L8 Item) — L7/L8 distinct list objects sharing names array ptr 0xf5a56c.
- Descriptor table 0xf5a5d0, 37×16B: all 37 names byte-exact (programmatic compare vs port: match), params (0,0) for all 37 pre-init, unknown words 1@21, 2@27, 0 elsewhere.
- Port: 9 statics with identical contents (two distinct Item statics), 37-entry table names+unk programmatically equal to canon, parameters None pre-init, wiring const equal to the binary store chain (entry4=ITEM_SECOND≙L8, entry17=ITEM_FIRST≙L7), initializer assigns all 37 by reference to the shared statics (value-copy content equivalent; list distinctness preserved, ptr::eq-tested).

### Cross-cutting
- Naming grep over the full added diff: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VAs in code or comments (only +0x04/+0x0c field-offset notations in comments).
- Tests: 5 new tests' expectations derive from canon — formula points f(0)=1, f(5)=36, f(1)=4, f(3)=16, f(-1)=0 all recompute from the canon formula; registration test's 1 follows the proven init order; flag test's 1 from the proven unconditional AL; descriptor tests' names/unk/wiring contents match the .data extraction above. (bespoke3 wiring test is partly self-referential against the wiring const, but the const itself is here verified directly against the binary store chain, and the test adds canon-anchored content checks.)
- Diff scope: the 3 rows only; pure insertions.

## Verdicts
- Row 1 (0x00c85c80): PASS — every element proven. Flagged correction: init-table slot distance is 698, not the 688 stated in the lane record/brief; ordering direction (the load-bearing element) is proven and the port encodes no count.
- Row 2 (0x00c955d0): PASS — every element proven. SEAM-BESPOKE2-CALLEE NON-BLOCKING.
- Row 3 (0x00c99510): PASS — every element proven, all 37 entries/fields checked, no sampling.
- SEAM-BESPOKE1-INIT-ORDER: NON-BLOCKING (reasons above).
Stage: DONE.
