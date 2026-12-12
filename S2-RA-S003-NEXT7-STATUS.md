# S2-RA-S003-NEXT7 — independent element re-audit (READ-ONLY)

- Auditor: VM subagent, read-only. No builds, no tests, no flips, no worktree modification.
- Target: A:\Project\openfo3-s2-w01 @ 4f47a335ff37a1fbff547408d3e5487535e8773d (branch port/s2-w01, parent 2a8a3b1). Diff read via PC git (`git show` / `git show --numstat`): 5 files, 511 insertions, 0 deletions (form_core.rs +24, form_registry.rs +63, full_name.rs +176 new, lib.rs +2, value_components.rs +246 new) — the lane's additions-only claim is verified exactly.
- Evidence used independently: ledger-S003 decomp bodies (audit/chunks/s003-scratch/bodies.json, via the lane's bodies.txt extract), plus my own objdump disassembly of all 23 rows and the collaborators 00455560 / 004566c0 / 004548c0 / 00454890 from the VM Fallout3.exe copy (~/workspace/openfallout3/playercam-work/Fallout3.exe), and my own PE-section .rdata / jump-table extraction (my python PE parse, not the lane's). Scratch: ~/workspace/openfallout3/step2-scratch-ra-s003-next7/ (diff.txt, added.txt, dis.py, mydis_*.txt).

## Independent binary arbitration (re-done by this auditor, not taken from the lane)

- Collaborator 00455560 CONFIRMED a 1-instruction thunk: at 0x455560 the sole instruction before the int3 padding is `jmp 0x4548c0` — the NEXT5 write-chunk operation itself. 00456390 therefore writes through RecordSaveBuffer::write_chunk, as the port does.
- Format string CONFIRMED verbatim by my own .rdata extraction (image base 0x400000, .rdata VA 0x99b000): bytes at VA 0xdbd2ec are exactly `"%s Form '%s' (%08X)"` (NUL-terminated, no trailing newline). 00455fc0 pushes exactly 0xdbd2ec, the empty string at 0xdb3438 (first byte 00, confirmed), the type name from table base 0xf4a74c with stride 12 (`lea (%eax,%eax,2)` then `mov 0xf4a74c(,%ecx,4)`, name pointer at entry +0), and the dword at form +0x0C, into the formatting entry 00403a00. Port string and argument tuple match byte-for-byte.
- 00455e90 non-optional host CONFIRMED: after the equal-value early return and the flags-bit-14 gate (`shr $0xe; test $1` on the dword at +0x08), the binary loads the registry pointer with `mov 0x106dd14,%ecx` unconditionally before both the remove call 00899cf0 and the insert call 00880f70, and `mov 0x106cdcc,%ecx` unconditionally before the notify call 0043bd30 — no null test anywhere. Order in the binary: remove old (old != 0) → notify (flag argument byte true AND old != 0) → insert new (new != 0, arguments (value, this)) → store the new key at +0x0C regardless (also when bit 14 is set, with no registry traffic). Port `set_registered_reference` matches element-for-element, and taking the host as always present (no presence option) is the correct modelling for this row, exactly as the lane claimed.
- String layout CONFIRMED across the family: the string object embedded at component +0x04 holds its character pointer at +0x00, length word at +0x04, capacity word at +0x06 (component offsets +0x04 / +0x08 / +0x0A). The length helper pattern recurs verbatim in 00456390 / 00456400 / 00456600's family: stored word, except 0xffff triggers a scan of the characters for the terminating zero. 00456530 frees a non-null pointer through the allocator at 0x1090a78 (entry 0086ba60), then zeroes pointer (+0x04), capacity word (+0x0A), length word (+0x08) in that binary order — the port's `free_name` produces the identical end state.
- 00456390 CONFIRMED: non-zero length gate; the character pointer (or the empty string at 0xdb3438 when null) is pushed with length + 1 and tag 0x4c4c5546 ('FULL') into the thunk. Port `save_name` (length-worth of characters + terminating zero through write_chunk with that tag) matches.
- 00456400 CONFIRMED: RTTI call 00c0050a with pair 0xf46040 / 0xf46134, cast failure returns true; the gate is "either length non-zero" (self length tested first, other length only when self is zero, both-zero returns false at 0x456523); then lengths are compared (unequal → true) and the characters compared by an inlined byte compare with null pointers substituted by 0xdb3438 — the port's `c_strings_differ` (byte-by-byte until a difference or a zero byte) is the same test.
- 00456560 CONFIRMED: arguments are (out at ebp+0x08, reader at ebp+0x0C); nothing happens unless both are non-null and the reader's ensuring getter 004487d0 returns 0x4c4c5546 ('FULL'); the chunk length is the dword at reader +0x25c; non-zero length allocates a stack buffer of that length, fills it via 00447d60 with (buffer, 0), and sets the output's string (at out +0x04) via 004019c0 with (buffer, 0); zero length frees the string inline with exactly the 00456530 sequence. Port `load_full_name` matches.
- 00456600 CONFIRMED: same RTTI pair as 00456400; on success the string set 004019c0 is called with the other component's character pointer (0xdb3438 when null) and limit 0. Port matches.
- Value components CONFIRMED individually: 00456640 stores 0x64 at +0x04; 00456650 / 00456680 use RTTI pair 0xf46040 / 0xf49f3c, 00456880 / 004568b0 use 0xf46040 / 0xf49de8; copy rows assign the dword at source +0x04 only on cast success; difference rows return true on cast failure, else compare the dwords at +0x04 (004568b0 compares the held modifier pointers themselves at +0x04 — the port's identity-token compare is that comparison). 00456740 installs vtable 0xdbd3d8 and 0x64 at +0x04; 004568f0 installs vtable 0xdbd500 and 0 at +0x04. 00456790: pointer at +0x04, when non-null, calls the NEXT5 write-chunk-value 00454890 with tag 0x4d414e4d ('MANM') and the dword at the linked object +0x0C. Port matches each.
- 00456900 CONFIRMED: getter 0044a2d0, then entry 0086c4b0 with -1 pushed, result discarded. 00456910 CONFIRMED: byte +0x0C = 0, byte +0x0D = 0, dword +0x10 = 0, in that order. Port matches both.
- 00456920 x87 truncation CONFIRMED instruction-for-instruction: source pointer at +0x10; when present, `flds 0x24(%eax)`, `fnstcw`, the control word is ORed with 0xc00 (rounding-control = truncate), `fldcw`, `fistpl`, and the low byte of the stored integer is returned after restoring the saved control word; otherwise the byte at +0x0C is returned. The port's `(source.value as i32) as u8` is Rust's truncate-toward-zero conversion followed by the low byte — identical for every in-range value.
- 00456970 / 00456980 / 00456990 CONFIRMED as one byte: all three load the single byte at +0x0D — `and $1`, `shr $1; and $1`, `shr $2; and $1` respectively. The decomp's separate flag fields are the same byte; the port's three getters on one `flags` byte are exact.
- 00456720 form-pointer correction CONFIRMED (binary over decomp): the row's stack argument is moved and pushed straight into the resolver 004566c0 — it is a form pointer, not an integer. I decoded the resolver's jump tables myself: index bytes at 0x456708 for types 0x18..0x2b are [0,3,3,3,3,3,3,3,3,3,3,3,3,3,3,3,1,3,2,2] and targets at 0x4566f8 are [0x4566eb = lea +0x68, 0x4566e4 = lea +0x94, 0x4566ef = lea +0xb0, 0x4566f5 = ret null] — i.e. type 0x18 → form +0x68, 0x28 → +0x94, 0x2a / 0x2b → +0xb0, anything else or a null form → null. The row then tail-calls the resolved object's vtable slot +0x10 (`mov 0x10(%edx),%eax; jmp *%eax`) or returns 0. Port `form_value_sub_object_result` matches.
- 004569a0 CONFIRMED by my own table decode: type byte − 0x2c indexes the byte table at 0x4569d0 (range 0x2c..0x4c); the entries equal to target-index 0 (the `lea 0x30(%ecx)` arm at 0x4569c4) are exactly types 0x2c, 0x2d, 0x34, 0x4c — every other type, and a null form, yields null. Port matches.

## Verdicts per row (23)

| row | verdict | basis |
|---|---|---|
| 00455e90 | PASS | equal-value return; bit-14 gate; remove → notify → insert order; both globals dereferenced unconditionally (binary, above); stored key set regardless |
| 00455fc0 | PASS | format string verbatim from .rdata 0xdbd2ec (auditor-extracted); table 0xf4a74c stride 12 name at +0; empty string 0xdb3438; value at +0x0C; entry 00403a00 |
| 00456390 | PASS | length word at +0x08 with the 0xffff scan rule; non-zero gate; thunk 00455560 = jmp 004548c0; tag 'FULL'; null pointer → empty string; length + 1 |
| 00456400 | PASS | RTTI pair 0xf46040/0xf46134, failure differs; either-length gate; length compare then byte compare with null → empty substitution (binary) |
| 00456530 | PASS | non-null pointer freed via allocator 0x1090a78 / 0086ba60; then pointer, capacity word, length word zeroed in binary order |
| 00456560 | PASS | (out, reader) argument order; both-non-null + tag == 'FULL' (getter 004487d0) gates; length at reader +0x25c; read via 00447d60 (buffer, 0), set via 004019c0 (buffer, 0); zero length frees inline |
| 00456600 | PASS | same RTTI pair as 00456400; set from the other's pointer (empty when null) with limit 0 |
| 00456640 | PASS | dword at +0x04 set to 0x64 (binary) |
| 00456650 | PASS | RTTI pair 0xf46040/0xf49f3c; assign +0x04 only on cast success (binary) |
| 00456680 | PASS | same pair; failure → true; else stored != stored at +0x04 (binary) |
| 00456720 | PASS | argument is a form pointer (binary over decomp); resolver tables 0x456708/0x4566f8 decoded by this auditor: 0x18→+0x68, 0x28→+0x94, 0x2a/0x2b→+0xb0, else null; tail-call vtable +0x10, else 0 |
| 00456740 | PASS | vtable 0xdbd3d8 installed (not modelled) and 0x64 stored at +0x04 (binary) |
| 00456790 | PASS | held pointer at +0x04; non-null writes its +0x0C dword via 00454890 with tag 'MANM' (binary) |
| 00456880 | PASS | RTTI pair 0xf46040/0xf49de8; otherwise identical to the pair-A copy (binary) |
| 004568b0 | PASS | same pair as 00456880; failure → true; else the +0x04 modifier pointers compared (binary) |
| 004568f0 | PASS | vtable 0xdbd500 installed (not modelled) and 0 stored at +0x04 (binary) |
| 00456900 | PASS | getter 0044a2d0, entry 0086c4b0 with −1, result discarded (binary) |
| 00456910 | PASS | byte +0x0C, byte +0x0D, dword +0x10 zeroed in binary order |
| 00456920 | PASS | source at +0x10; float at source +0x24 converted under x87 truncate control (OR 0xc00) via fistpl, low byte returned; else byte at +0x0C (binary) |
| 00456970 | PASS | byte at +0x0D, bit 0 (binary) |
| 00456980 | PASS | same byte, bit 1 (`shr $1; and $1`) (binary) |
| 00456990 | PASS | same byte, bit 2 (`shr $2; and $1`) (binary) |
| 004569a0 | PASS | null → null; table at 0x4569d0 decoded by this auditor: only 0x2c/0x2d/0x34/0x4c yield form +0x30 |

Result: 23 PASS / 0 MISMATCH / 0 UNPROVEN.

## Named seams — all NON-BLOCKING

1. String set (004019c0) modelled by its observable result; capacity grows only when the new content does not fit: NON-BLOCKING. No row in this slice observes the capacity word except the free row, which zeroes it (verified above); the characters and the length word — the only results the copy/load/compare/save rows branch on — are carried exactly.
2. Cast families modelled by optional views, pair-A / pair-B as separate methods: NON-BLOCKING. Each option carries exactly the cast result the binary branches on, and I verified each row's own RTTI pair in the binary (0xf46134 name pair, 0xf49f3c pair A, 0xf49de8 pair B), so the two families are not conflated.
3. Registered-reference host always present (no presence option): NON-BLOCKING — and strengthened here: this auditor verified in the binary that both globals (0x106dd14, 0x106cdcc) are loaded unconditionally once the row's gates pass, so a presence option would mis-model this row (unlike NEXT6's checked-globals rows).
4. Form-description formatting as a host seam carrying the verbatim format and the exact argument tuple: NON-BLOCKING. The format string, the table lookup (base/stride/name offset), the empty name and the ID value were all verified in the binary/.rdata by this auditor; only the rendering itself is the collaborator's.
5. Chunk reader as a host trait (tag / length / data read); the ensuring getter inside the reader; stack buffer as a heap vector: NON-BLOCKING. The gate values (tag via 004487d0, length at +0x25c) and the read call's arguments (buffer, 0) are exactly the row's own elements, all binary-verified.
6. Resolver 004566c0 implemented inside the row's function behind a form trait; sub-objects as trait objects: NON-BLOCKING — and strengthened here: I decoded both jump tables from the binary myself and the type→position mapping matches exactly. (The trait's per-position Option can express "no sub-object" for a matching type, a state the embedded-field original cannot be in; no defined canon state differs.)
7. Construction rows not modelling vtable pointers: NON-BLOCKING. The installed vtable values (0xdbd3d8 / 0xdbd500) and the stored-field initialisations (100 / null) are binary-verified; the port carries the stored fields, which are all any row observes.
8. Random generator as a host trait: NON-BLOCKING. The row observes nothing but the call itself (getter, entry 0086c4b0, argument −1, result discarded) — all verified.
9. Positional descriptions for unproven canon names (modifier's +0x0C dword, stat source's +0x24 float, leveled-list +0x30 field): NON-BLOCKING. Offsets and widths are binary-proven and used consistently.
10. (Auditor-added) 00456920's Rust `as i32` conversion saturates where x87 `fistpl` would store the indefinite integer for |value| ≥ 2^31 or NaN: NON-BLOCKING. The divergence is confined to inputs outside the stat-value range the row operates on; for every in-range float the truncation and low byte are identical, and the control-word evidence (OR 0xc00) confirms truncation is the canon mode the port implements.

## Excluded rows

- 00454480, 00454550, 00449210 (owner arbitration), 00455920, 00455a70, 00455b50, 00455d10, 00455ef0, 00456040, 00456070, 00456190: CONFIRMED genuinely absent. Zero occurrences of any of these addresses in the diff; more substantively, every added function in the diff is accounted for by the 23 audited rows plus their helpers (c_strings_differ, FullName::length / set_from_characters, and the five trait definitions), and the diff contains no Drop/destructor shape, no form-factory creation, no TESFile open, no list node-surgery, and no registry-bootstrap/constructor shape at all. Note the neighbours that ARE present are rows in their own right (00456790's collaborator 00454890 and 00456390's thunk target 004548c0 are previously audited NEXT5 operations, called — not re-implemented — here).

## Flipped-row safety

- The whole commit is additions-only (numstat: 511 insertions, 0 deletions across all 5 files, verified via PC git), so no previously flipped row's line changed. form_core.rs and form_registry.rs are each a single append hunk at the file end (@@ -815,3 +815,27 @@ and @@ -252,3 +252,66 @@); the new code reuses already-audited helpers (RecordSaveBuffer::write_chunk / write_chunk_value).
- lib.rs: exactly +2 lines, `pub mod full_name;` and `pub mod value_components;` after `pub mod linked_list;`; `git show` of the committed lib.rs shows each name occurring exactly once — no duplicate registration, no shadowing.

## Naming grep

- Over the added lines of the full diff: zero matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ or canon addresses. Every "unk_" substring (7 occurrences) is inside the ordinary English word "chunk" (chunk_length, current_chunk_tag, read_chunk_data, write_chunk_value) — descriptive names, not decompiler identifiers.

## Summary

23/23 PASS, all nine lane-named seams NON-BLOCKING (plus one auditor-added conversion-range note, also non-blocking), the lane's binary claims independently upheld — 00455e90's unconditional global dereferences, the verbatim format at 0xdbd2ec, the 00455560 one-instruction thunk, the string layout with the 0xffff scan rule, 00456720's form-pointer argument and both jump-table decodings (0x456708/0x4566f8 and 0x4569d0), 00456920's x87 truncation, and 00456970/80/90 as bits 0/1/2 of the one byte at +0x0D — excluded rows confirmed absent, flipped-row safety confirmed. No builds/tests run by this auditor (per brief); flip decision rests with the coordinator's PC batch + this record.
