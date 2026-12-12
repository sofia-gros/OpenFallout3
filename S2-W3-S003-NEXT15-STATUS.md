# S2-W3-S003-NEXT15 lane status

- Lane started 2026-12-05. Base verified on PC: A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD abf6f5d (NEXT14), clean tree. Matches brief.
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note here and CONTINUE. (None flagged so far.)
- Ledger state: ledger-S003.tsv 687 rows, 335 合格 per brief.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
Frontier: NEXT14 last taken row = 0044cef0. Pool = rows after 0044cef0 in address order. All rows below are 関数がない未実装 unless marked:
- 0044ced0 未実装 — candidate, JUDGE CAREFULLY (single forwarding call FUN_00454890(0x50595445, type); 00454890 itself is 合格; save-writer family collaborator is already-ported, take only as a thin forwarder with that call as seam)
- 0044cf20 未実装 — candidate (RTTI cast seam like NEXT14's 0044cef0; null cast -> true; else this+4 != casted+4)
- 0044cfe0 未実装 — candidate (constructor: vtable install not carried, dword at +4 zeroed — NEXT14 0044b000 precedent)
- 0044cff0 未実装 — candidate (index <= 13 name-table lookup; global name table supplied as a value/seam)
- 0044d020 未実装 — STOP candidate (creates forms, SetFormID/SetEditorID, texture load, global form-registry add DAT_0106cdcc, fills the 0044cff0 global table — global host-runtime/registry chain, not standalone)
- 0044d1d0 未実装 — candidate (pure field reset: float +0x0c, bytes +4/+5, dword +8, order per trace)
- 0044d1f0 未実装 — candidate (free of dword at +8 via global allocator seam, then byte +5 = 0, dword +8 = 0)
- 0044d210 未実装 — candidate (idle-collection copy: RTTI cast seam, flags copy, old array dropped, array copy, timer copy)
- 0044d2b0 未実装 — candidate (idle-collection compare: cast seam, bytes +4/+5, float at +0x0c, array memcmp gated on both arrays and byte+5 count)
- 0044d470 未実装 — candidate (getter returning field at +4 — width to be proven from binary)
- 0044d480 未実装 — candidate (slot-array element removal with rebuild; allocator modelled by Vec)
- 0044d540 未実装 — candidate (entry scan; actor/entry virtual calls as seams)
- 0044d5a0 未実装 — candidate (constructor: float +0x0c = 0, vtable not carried, bytes +4/+5 = 0, dword +8 = 0)
- 0044d5f0 未実装 — candidate pending trace/binary check (idle resolve loop; uses taken 0044d480, ported 00454a40, RTTI cast seam, diagnostics-report call FUN_00887da0 as log seam — take only if the report call is a plain seam, else STOP)
- 0044d6d0 未実装 — candidate pending full trace (IDLE chunk load: file chunk/read/swap calls as file seams)
- 0044d840 未実装 — candidate (like 0044d540 plus out-array append-index seam 005e5350, NEXT14 precedent)
- 0044d8f0 未実装 — candidate (single virtual call on sub-object, seam)
- 0044d900 未実装 — candidate (returns inner object's call result, seam)
- 0044d910 未実装 — candidate pending collaborator check (forwards &record->part + context to 0045bab0; take only if 0045bab0 is not in an excluded set, as seam)
- 0044da00 未実装 — candidate (name string write: length>0 -> write seam call with length+1)
- 0044da70 未実装 — candidate (RTTI cast seam; string compare with empty-string fallback on both sides; compare function identity to be proven from binary)
- 0044daf0 未実装 — candidate (message-icon copy: cast seam, string set with "" fallback)
- 0044db30 未実装 — candidate (flag test: (flags & 0x20) && !TestBit6() -> 1 else 0; TestBit6 meaning to be proven from binary)
- 0044db50 未実装 — candidate (forwarder to receiver method with trailing false)
- 0044db80 未実装 — candidate (forwarder: object SetValue(value, 0))
- 0044dba0 未実装 — candidate (pure kind switch: 21/23/27/28 accepted)
- 0044dbf0 未実装 — candidate (map lookup seam: key at key+0, found value or null)
- 0044dc70 / 0044df30 / 0044e010 / 0044e120 未実装 — STOP (door/animation host chains resting on global managers, sequence maps, and each other; large host-runtime bodies, not standalone)
- Standing exclusions re-affirmed, not taken: 00449210 (DECIDED-BY-OWNER-(c) — closed), diagnostics-sink rows 00457e80/00458ea0/00459180/00459780/00459900/0045a740 + dependents 00458000/004580b0, 00447550 + dependents, intrusive node-surgery family, spell-list family 0045aa10–0045b6e0, NEXT12 host-runtime/save-stream/hash-map exclusion sets, NEXT14 stopped families (global singleton 0044a2d0, node-traversal 0044b030/0044b130/0044b210, global registry map 0044b540/0044b690/0044b950, extra-list host chain 0044b980, destructor teardowns 0044bbd0/0044be40/0044c060 + dependent 0044bf00, smart-pointer chain 0044bc90), 現代化層 rows (0044d920/0044d990 in this range), already-合格 rows.

## Final report (2026-12-05)
- DONE: commit 8ab00d4 on port/s2-w01 (stacked on abf6f5d, local only, no push). New crates/fo3_esm/src/idle_collection.rs + lib.rs +1 registration; diff stat 1324 insertions, 0 deletions. NOTE: after this lane's verification archive was taken, a concurrent NEXT14-fix lane stacked 05dd338 on top of 8ab00d4; this lane's commit is intact in history and the tree was clean at last check.
- Hash verification: committed idle_collection.rs blob c53d13e3b21212a3ff2d04db708319b23961cfce == VM git hash-object of the original; PC-side SHA-256 of the staged file (82fd1cd0ecadced1b8fc65f0ba6feec18075754266ec863a7db5d2e758e4f073) matched the VM original before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +1 registration line. (First landing 07283f8 had one test-only failure — my test harness's expected strings omitted the 0x prefix its own format produced — fixed and amended in place to 8ab00d4 before final verification.)
- VM verification: run on the PC git archive of commit 8ab00d4 (tar SHA-256 493d0463d9009213ef6dff6d2019bbcd5482154b2b8594c249dff5dbe2c243a0, size 10496000, matching the PC-computed hash), under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next15/verify-target, cargo/rustc 1.99.1: cargo check -p fo3_esm PASS (0 errors, 2 warnings — both pre-existing in untouched records/image_space.rs and records/dial.rs; none in the new file); cargo test -p fo3_esm idle_collection: all 26 new unit tests PASS. No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.

## Rows implemented (25 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 0044ced0 | TypedChunkComponent::save_type_chunk (thin forwarder to the already-ported chunk-value writer, 'TYPE' tag + dword at +4) |
| 0044cf20 | CastComparedValue::value_differs_from_casted (cast as Option; null -> true) |
| 0044cfe0 | PlainValueComponent::new (dword at +4 zeroed; vtable not carried) |
| 0044cff0 | equip_type_name (index <= 13, global name table supplied; name at entry+0x1c; "" fallbacks) |
| 0044d1d0 | ResettableFields::reset_fields (float +0x0c, bytes +4/+5, dword +8) |
| 0044d1f0 | OwnedFieldHolder::release_owned (allocator release seam, then +5 = 0, +8 = 0) |
| 0044d210 | IdleCollection::copy_from_component (cast as Option; flag first, array replaced, timer last) |
| 0044d2b0 | IdleCollection::differs_from_component (flag, count, timer, array bytes) |
| 0044d470 | IdleCollection::first_flag_bit ((byte at +4) & 1) |
| 0044d480 | IdleCollection::remove_at (count==1 empties; rebuild without the index otherwise) |
| 0044d540 | IdleCollection::any_entry_matches (actor/entry checks as the IdleEntryScanner seam) |
| 0044d5a0 | IdleCollection::new (float +0x0c zeroed first; vtable not carried) |
| 0044d5f0 | IdleCollection::resolve_entries (resolve/lookup/report seams; remove + retry same index) |
| 0044d6d0 | IdleCollection::load_chunk (file seams; IDLC/IDLA/IDLF/IDLT bodies, IDLB/IDLN empty) |
| 0044d840 | IdleCollection::collect_entries (out array fill-then-reserve; append-index modelled as slot reservation) |
| 0044d8f0 | FirstSlotHolder::call_target_first_slot (vtable slot +0x00 seam) |
| 0044d900 | SecondSlotHolder::target_second_slot_result (vtable slot +0x04 seam) |
| 0044da00 | StoredText::save_text (0xffff length word = character length; writer seam with length+1) |
| 0044da70 | TextComponent::characters_differ_from_casted (ASCII case-insensitive compare, A-Z fold only) |
| 0044daf0 | TextComponent::copy_characters_from_casted (missing source reads as "") |
| 0044db30 | FlagWordHolder::flag_query_result (word +0x0c: 0x20 set and 0x40 clear -> 1) |
| 0044db50 | forward_sequence (receiver seam, trailing false) |
| 0044db80 | forward_set_value (set-value seam, trailing 0) |
| 0044dba0 | form_kind_is_accepted (kinds 21/23/27/28) |
| 0044dbf0 | SequenceMapOwner::sequence_for_key (map lookup seam; miss -> 0) |

## Seams / modelled points (for the verification lane)
1. All runtime casts (0xc0050a) are supplied as Option results, per the NEXT13/14 precedent; the cast target data differs per row but is not observable in the model.
2. 0044d5f0's form file value (the form call with index -1), ID resolution (the already-ported 00454a40 row), form lookup + cast, name tokens, and the two master-file reports are the IdleResolveHost seam; the report format strings themselves were read from the binary and are recorded in the arbitration notes above.
3. 0044d6d0's file is the IdleChunkFile seam: chunk tag, stored chunk size (file dword +0x25c), raw byte reads, dword reads, and the swap flag (file byte +0x299). Entries-chunk reads are modelled as raw little-endian reads followed by the binary's conditional byte swap.
4. 0044d6d0 count-chunk zero case: the binary leaves the old entry array allocated with count 0; the port clears the vector. Observable through ported rows only in the corner where a following entries chunk has size 0 (binary would read zero bytes into the stale array; the port skips the read) — no stored value differs.
5. 0044d480's allocator rebuild is modelled by Vec removal; the count-byte timing (count set before the free in the count==1 path, decremented before allocation otherwise) has no observable effect in the model.
6. 0044da00 computes the length once where the binary computes it twice (before the zero check and again for the call); the value is identical and nothing mutates the text between.
7. 0044db80's set-value call passes the object itself as a stack argument in the binary (the trace's SetValue(value, 0)); the seam models it as a method call with (value, 0).
8. Interlocked/allocator effects (0044d1f0's release) are closure seams; the release runs unconditionally, including on a zero token (the binary's free of null).

## Slice choice (recorded BEFORE writing code, after binary arbitration)
25 rows: 0044ced0, 0044cf20, 0044cfe0, 0044cff0, 0044d1d0, 0044d1f0, 0044d210, 0044d2b0, 0044d470, 0044d480, 0044d540, 0044d5a0, 0044d5f0, 0044d6d0, 0044d840, 0044d8f0, 0044d900, 0044da00, 0044da70, 0044daf0, 0044db30, 0044db50, 0044db80, 0044dba0, 0044dbf0.
Port target: new module crates/fo3_esm/src/idle_collection.rs + lib.rs registration.
STOPPED: 0044d020 (global form-creation/registry chain), 0044d910 (pure forwarder into unexamined 0045bab0 — not proven standalone), 0044dc70/0044df30/0044e010/0044e120 (door/animation host chains).

## Binary arbitration (own objdump of VM Fallout3.exe, scratch disasm1.txt)
- 0044ced0 CONFIRMED: push dword [this+4], push 0x50595445 ('TYPE'), call 00454890 (already ported as RecordSaveBuffer::write_chunk_value). Taken as a thin forwarder to that ported function.
- 0044cf20 CONFIRMED: RTTI cast (0xc0050a, target data 0xf46040/0xf46238); null -> true; else this+4 != casted+4.
- 0044cfe0 CONFIRMED: vtable 0xdbb5d0 installed (not carried), dword +4 = 0, return this.
- 0044cff0 CONFIRMED (binary over trace): index > 13 -> ""; entry = global table [0x106d984 + index*4]; null entry -> ""; name pointer at entry+0x1c; null name -> "" (0xdb3438 is the empty string).
- 0044d1d0 CONFIRMED: fldz -> float +0x0c = 0.0, bytes +4/+5 = 0, dword +8 = 0, in that order.
- 0044d1f0 CONFIRMED: global allocator free (0x86ba60) of dword +8 called unconditionally, then byte +5 = 0, dword +8 = 0.
- Idle-collection layout CONFIRMED across 0044d210/d2b0/d480/d540/d5a0/d5f0/d6d0: byte +4 = flags, byte +5 = entry count, dword +8 = entry array (4-byte entries), float +0x0c = timer.
- 0044d210 CONFIRMED: cast (target data 0xf49cd4); null -> return; flag byte copied FIRST, then old array freed, array pointer and count zeroed; count != 0 -> allocate count*4, memcpy, count set; timer float copied last (always).
- 0044d2b0 CONFIRMED: cast null -> true; byte +4 differs -> true; byte +5 differs -> true; float +0x0c differs -> true (fucompp; unordered also differs, matching Rust != on f32); both arrays non-null and memcmp of this-count*4 bytes != 0 -> true; else false.
- 0044d470 CONFIRMED (binary over trace): returns (byte at +4) & 1 as u32 — bit 0 of the flag byte.
- 0044d480 CONFIRMED: count is the byte at +5; index (unsigned) >= count -> return; count == 1 -> count = 0 BEFORE the free call, array = 0 after; else count -= 1 first, new array allocated, prefix (index entries) and suffix (newcount - index entries) memmoved, old freed, new stored.
- 0044d540 CONFIRMED: actor null -> false; entries in order, null entries skipped; actor call 0x701f00(entry) false -> skip; entry call 0x552a80(actor, target, true) true -> return true; else false.
- 0044d5a0 CONFIRMED: float +0x0c = 0.0 first, vtable 0xdbb62c (not carried), bytes +4/+5 = 0, dword +8 = 0.
- 0044d5f0 CONFIRMED: per entry — id = entry; file = form call 0x455470(-1); 00454a40(&id, file) resolves the id in place (already ported row, used as seam); form-by-id 0x455190 then cast (0xf46078/0xf49cf4); cast success + entry call 0x552a40 true -> entry = casted pointer; cast success + false -> report call 0x887da0 with format at 0xdbb678 ("MASTERFILE: MBGSIdleCollection has an idle '%s' without an animation file on form '%s' (%08X).", read from the binary) then remove_at(index), index -= 1; cast failure -> report with format at 0xdbb63c ("MASTERFILE: Unable to find Idle (%08X) on form '%s' (%08X).") with (resolved id, form name, form id), remove, index -= 1. Names come from vtable slot +0x130 calls, form id is the dword at form+0x0c.
- 0044d6d0 CONFIRMED: chunk tag via file call 0x4487d0; accepted tags IDLF/IDLA/IDLB/IDLC/IDLN/IDLT (0x464c4449/0x414c4449/0x424c4449/0x434c4449/0x4e4c4449/0x544c4449), anything else returns. IDLC: chunk size (file dword +0x25c) == 1 -> read 1 byte into count; else read u32 (0x448800) and count = low byte; count != 0 -> old array freed if present, new zeroed array of count entries stored (count == 0 leaves the old array in place in the binary — modelled as cleared, see seams). IDLA: array present and chunk size == count*4 -> read count*4 bytes; if file byte +0x299 set, every entry is byte-swapped. IDLF: read 1 byte into flags +4. IDLT: read u32 (0x448800) into +0x0c (the timer field's bits). IDLB/IDLN: no body.
- 0044d840 CONFIRMED: like 0044d540 plus out array (data at out+4, existing size at out+0x0c): a match stores at data[found] when found < existing, else at data[append-index call 0x5e5350]; found increments per match; returns found (0 when actor null).
- 0044d8f0 CONFIRMED: tail call to vtable slot +0x00 of the object at this+4, called on that object.
- 0044d900 CONFIRMED: tail call to vtable slot +0x04 of the object at this+4, returns its int.
- 0044da00 CONFIRMED: string at this+8 (pointer) with length word at +0x0c; word == 0xffff -> length = strlen(pointer); length != 0 -> call 0x455560(stream, pointer-or-empty, length + 1). The length is computed twice in the binary (before the check and again for the call); the port computes it once — same value, no side effects between.
- 0044da70 CONFIRMED: cast (target data 0xf461dc) null -> true; strings = dword at +8 on both sides, null reads as the empty string (0xdb3438); returns compare(0xc009eb)(this-string, other-string) != 0. 0xc009eb disassembled: it tail-calls 0xc008e3, a byte loop folding 'A'-'Z' by +0x20 on both sides — an ASCII case-insensitive compare; the port folds exactly 'A'..='Z'.
- 0044daf0 CONFIRMED: cast (0xf461dc) null -> nothing; else string at this+8 is set (0x4019c0) from the casted string at +8, null reading as "".
- 0044db30 CONFIRMED (binary over trace): word at +0x0c; (word & 0x20) set and (word & 0x40) clear -> 1, else 0. "TestBit6" is the bit-6 test of the same word.
- 0044db50 CONFIRMED: stdcall forwarder to receiver call 0x8aecd0(first, second, third, fourth, fifth, false).
- 0044db80 CONFIRMED: object vtable slot +0x8c called with (value, object, 0) — the trace's SetValue(value, 0); modelled as a set-value seam with the trailing 0.
- 0044dba0 CONFIRMED: null record -> false; kind byte at record+4; jump table (index kind-21, range-checked <= 0x12) accepts exactly kinds 21, 23, 27, 28 (matches trace).
- 0044dbf0 CONFIRMED: map at this+0x50; lookup call 0xbea7b0(map, dword at key+0, &found); found -> return found value, else return 0.
