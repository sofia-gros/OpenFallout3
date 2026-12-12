# S2-W3-S003-NEXT13 lane status

- Lane started 2026-12-05. Base: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, base HEAD 57500dc8836f3912f64733d167d57faf9da1e28c (NEXT12 + fix; ledger-S003 310 合格 of 687).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, it is noted here and work CONTINUES. (No tool result flagged so far.)

## Address-run finding (recorded BEFORE coding)
- ledger-S003 ends at 0045feb0. Rows after 0045f3e0 in address order: 0045f400, 0045fba0, 0045fcc0, 0045fd30, 0045feb0 — ALL are in the brief's own NEXT12 exclusion list (0045f400 host-runtime/singleton chain; 0045fba0/0045fcc0 depend on 0045f400; 0045fd30/0045feb0 refcount teardown). So the literal post-0045f3e0 run contains ZERO implementable rows.
- Interpretation applied: the address run wraps to the start of the S003 file (00441720) and continues in address order over the still-unimplemented rows, excluding all standing exclusions in the brief. Candidate list with verdicts below (Improvement #10).

## Candidate verdicts (from audit/chunks/ledger-S003.tsv, read BEFORE choosing)
TBD in next update.

## Candidate verdicts (Improvement #10 — read from audit/chunks/ledger-S003.tsv BEFORE choosing)
All rows below are currently 関数がない未実装 unless marked 合格/現代化層:
- Post-0045f3e0 tail: 0045f400 未実装 EXCLUDED (NEXT12 exclusion, host chain), 0045fba0 未実装 EXCLUDED (depends on 0045f400), 0045fcc0 未実装 EXCLUDED (depends on 0045f400), 0045fd30 未実装 EXCLUDED (refcount teardown), 0045feb0 未実装 EXCLUDED (depends on 0045fd30). ZERO implementable — run wraps to file start.
- 00441720 未実装 EXCLUDED (spreadsheet-writing tester + global state chain)
- 00441f30 未実装 EXCLUDED (global file-list singleton + path split + file construction + movie registry chain)
- 00442150 未実装 — candidate
- 00442250 未実装 EXCLUDED (form-ID virtual calls with owner context + diagnostics sink chain; collaborator contract not proven)
- 00442330 合格 (already done, skip)
- 00442880 未実装 — candidate
- 00442900 未実装 EXCLUDED (group-tree construction chain)
- 00442ed0 未実装 EXCLUDED (destructor teardown of global singletons)
- 004432c0 未実装 EXCLUDED (large cleanup over global registries)
- 00444630 未実装 EXCLUDED (large form-data handler body)
- 00444db0 未実装 EXCLUDED (constructor allocating global singletons)
- 00445190 未実装 EXCLUDED (very large file-load body)
- 00445f50 未実装 EXCLUDED (native file load chain)
- 00446220 未実装 EXCLUDED (large data-handler body)
- 00446e20 未実装 — candidate; 00446e40 — candidate; 00446e50 — candidate; 00446e90 — candidate; 00446eb0 — candidate; 00446f10 — candidate; 00446f20 — candidate; 00446f30 — candidate; 00446f50 — candidate; 00446f60 — candidate; 00446f80 — candidate
- 004470d0 未実装 — candidate; 00447100 — candidate
- 00447110 未実装 EXCLUDED (global interlocked counter + string-format collaborator chain)
- 00447200 未実装 — candidate; 00447220 — candidate; 00447230 — candidate; 00447350 — candidate
- 00447550 未実装 EXCLUDED (stream writer + diagnostics sink chain)
- 004475c0 未実装 — candidate; 00447620 — candidate
- 00447650 未実装 EXCLUDED (destructor, large teardown); 004479b0 EXCLUDED (depends on 00447550); 004479f0 EXCLUDED (allocator-owned node construction); 00447a50 EXCLUDED (free-list teardown); 00448130/00448190/00448350/004483d0 EXCLUDED (record finalization chain on excluded writer + global registry); 00448540 EXCLUDED (global tracker chain)
- 004487d0 未実装 — candidate; 00448830 — candidate
- 00448860 EXCLUDED (group writer chain); 00448900 EXCLUDED (depends on 00448860/00447550); 00448970 EXCLUDED (destructor teardown); 00448af0 EXCLUDED (stream notify/refresh chain); 00448b50 EXCLUDED (stream seek/read collaborator chain, deferred); 00448d10 EXCLUDED (depends on standing-excluded 00455d10); 00448da0 EXCLUDED (depends on 00448b50); 00448dd0 EXCLUDED (map teardown); 00448f60 EXCLUDED (stream chain); 00449080 EXCLUDED (list free teardown); 004490f0 EXCLUDED (form lookup chain); 00449210 EXCLUDED (standing: owner arbitration open); 00449ac0 EXCLUDED (depends on 00449210); 00449ae0 EXCLUDED (clone construction); 00449c50 EXCLUDED (node allocation chain); 00449cb0 EXCLUDED (global recursion guard + editor-name virtual chain); 00449cf0/00449e50 EXCLUDED (name-hash registration collaborator chain); 00449d10/00449d40/00449e70/00449ea0 EXCLUDED (RTTI cast helper chain); 00449e40/00449f10 EXCLUDED (polymorphic constructor rows); 00449f30 EXCLUDED (form registration chain)
- 00449ee0 未実装 — candidate; 0044a250 — candidate

## Slice choice (recorded BEFORE writing code)
25 rows: 00442150, 00442880, 00446e20, 00446e40, 00446e50, 00446e90, 00446eb0, 00446f10, 00446f20, 00446f30, 00446f50, 00446f60, 00446f80, 004470d0, 00447100, 00447200, 00447220, 00447230, 00447350, 004475c0, 00447620, 004487d0, 00448830, 00449ee0, 0044a250.
Port target: new module crates/fo3_esm/src/plugin_file.rs + lib.rs registration.

## Binary arbitration (done before code, 2026-12-05; objdump of VM Fallout3.exe, scratch disasm1.txt)
- 00442150 CONFIRMED + SetAt inline recovered: data +4, capacity +8, size +0xc, count +0x10, grow-by +0x14; null value -> 0xffffffff; scan of size slots; grow called with index+growBy only when index >= capacity; the appended SetAt (index==size) sets size=index+1, count++ only when value non-null, then stores.
- 00442880 CONFIRMED: pending dword at +0x190; global gate byte; marker byte set before the diagnostic call; list head at +0x188, item at node+8, next at node+0; flag byte at +0x5a9 saved/set/restored; item virtual slot +0x10 called with 1; list cleared after the walk. Message string verified in .rdata at 0xdba370.
- 00446e20 CONFIRMED (binary over decomp heap name): the global allocator object call carries count*size (imul, wrapping); the context argument is never read (not carried).
- 00446e40 CONFIRMED: allocator free call with the second argument; context never read (not carried).
- 00446e50 CONFIRMED: five dwords then two words, each byte-swapped in offset order.
- 00446e90 CONFIRMED: one dword at +0, one word at +4.
- 00446eb0 CONFIRMED: returns 15 as a signed short.
- 00446f10 CONFIRMED (binary over decomp "flag field"): bit 4 of the low byte of the flags dword at +0x3e8.
- 00446f20 CONFIRMED: bit 2 of the same byte.
- 00446f30 CONFIRMED: set -> flags |= 4; clear -> flags &= 0xfffffff3 (clears bits 2 AND 3).
- 00446f50 CONFIRMED: bit 3.
- 00446f60 CONFIRMED: set -> |= 8; clear -> &= 0xfffffff7.
- 00446f80 CONFIRMED (binary over decomp offsets): stream at +0x10; seek via virtual slot +0x14 with (0, supplied origin value); header at +0x240 zeroed (0x18 bytes); read result tested non-zero; tag compared against the supplied expected-tag value; match -> flags |= 0x40; mismatch -> header byte-swapped (the 00446e50 operation) and re-compared, match -> flags &= ~0x40; big-endian byte at +0x299 set to (bit6 == 0) afterwards, only on a successful read.
- 004470d0 CONFIRMED: packed dword at +0x3e4 keeps its low 24 bits, value shifted into the top byte; value also stored at +0x40c.
- 00447100 CONFIRMED: byte at +0x40c.
- 00447200 CONFIRMED: head pointer at owner+4, next pointer at node+4; returns the last node or null.
- 00447220 CONFIRMED (binary over decomp): the int argument is never read (not carried); the dword at +0x22c is overwritten from a global value (supplied).
- 00447230 CONFIRMED: callback pointer at +0x0c called with (owner, first, second, &status=1, 1); its return is added to the dword at +0x04.
- 00447350 CONFIRMED (binary over decomp GetAt): embedded list head at +0x3ec; head item dword zero -> return 0; walk follows next at node+4 while the 1-based counter is below the index, a missing next returns 0; returns the item at the reached node (index 0 and 1 both return the head item).
- 004475c0 CONFIRMED (binary over decomp GetBase): the base of the form argument is the 00447200 tail walk, falling back to the form itself when the walk returns null; result stays true unless the registry exists, the key is non-null, the lookup hits with a non-null found value, and found != base.
- 00447620 CONFIRMED: result slot starts at 0; registry null or lookup miss -> 0; hit -> the slot value.
- 004487d0 CONFIRMED (binary over decomp): cached dword at +0x258; when zero, the refresh call's boolean decides: false -> return 0; otherwise the (possibly refreshed) cached dword is returned.
- 00448830 CONFIRMED: read helper called with (output, 2); the byte at +0x299 (the same big-endian byte as 00446f80) gates the word byte-swap; return is the read count.
- 00449ee0 CONFIRMED: type is a BYTE at form+4; 0x18 -> form+0x164; 0x28 -> form+0xe0; null/other -> 0.
- 0044a250 CONFIRMED: float-to-int conversion via the CRT conversion call (round-to-nearest-even, indefinite value on overflow), converted back to float; adds 1.0 exactly when (converted - x) is not >= 0.0 (NaN included).

## Landing progress
- plugin_file.rs staged via A:\Project\openfo3-re\staging; PC-side SHA-256 57d840766abdd7f6d0d1246dce93890c7a3331d2e418ba9f9fe581ccf35daee2 matched the VM original before copying.
- lib.rs diff reviewed on PC before committing: exactly +1 registration line (pub mod plugin_file;).
- Commit 684a4b03b9111885d6870d4e230a89932f8d60a6 on port/s2-w01, stacked on 57500dc, local only, no push. Diff stat: 573 insertions, 0 deletions (new plugin_file.rs 572 lines + lib.rs line).
- Blob verification: committed plugin_file.rs blob 0263061b056b0f72b42e536ab6293f48302035a7 == VM git hash-object of the original.
- Naming check: grep of the new file for decompiler identifier patterns and canon addresses = zero matches.
- VM check in progress: PC git archive tar SHA-256 ab73313010e5824f1d4fcec26ca5a9d94c150906a7aee816b0285904fa510d46, size 10403840.

## Final report (2026-12-05)
- DONE: commit 2172e7bcc90c3250b8fe3ba59ef5f101733506ce on port/s2-w01 (stacked on 57500dc, local only, no push). New crates/fo3_esm/src/plugin_file.rs + lib.rs +1 registration; diff stat 573 insertions, 0 deletions; tree clean after commit. (First landing 684a4b0 passed the VM check with one NEW warning — an unpredictable-function-pointer-comparison note from deriving PartialEq on the callback holder — so the derive was dropped and the commit was amended in place to 2172e7b before final verification.)
- Hash verification: committed blob IDs match the VM originals — plugin_file.rs 9833a98835dadaf6835365b5f54d562abdfb609b, lib.rs 2c1cce500c9ec03eaa2affae8579665cb6977450 (the VM lib.rs copy carried CRLF from the PC working tree; its LF-normalized hash-object equals the committed blob). PC-side SHA-256 of the staged plugin_file.rs (9c2a0e2c10c4cbcf399717af06b335c6b42948a753ee7f5b6f60303c6d48390d, amended version) matched the VM original before copying; the lib.rs diff was reviewed on the PC before committing: exactly the +1 registration line.
- VM cargo check: PASS, run on the PC git archive of commit 2172e7b (tar SHA-256 cf4da0bea46b1be583954b1a040e3b2062e64e153850db24dbaa25b7dbc43b48, size 10403840, both matching the PC-computed values), under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-s003-next13/verify-target, rustc/cargo 1.99.1: cargo check -p fo3_esm exit 0, 0 errors, 2 warnings — both pre-existing in untouched files (records/image_space.rs, records/dial.rs); none in the new/changed files. No PC build/test run. Rows NOT flipped — pending independent re-audit + PC batch.
- IMPORTANT SCOPE NOTE for the coordinator: the literal post-0045f3e0 run contains zero implementable rows (all five remaining tail rows are in the brief's own NEXT12 exclusion list). This slice therefore wrapped to the start of the S003 file and took the next implementable rows in address order (00442150–0044a250), with every skipped row's exclusion grounds recorded above. If the coordinator intended a different continuation, this is the point to arbitrate.

## Rows implemented (25 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item | canon grounding |
|---|---|---|
| 00442150 | SparsePointerArray::insert | disasm: data +4, capacity +8, size +0xc, count +0x10, grow-by +0x14; null -> all-ones; grow(index+growBy) only when index >= capacity; appended set-at sets size=index+1, count++ only for non-null |
| 00442880 | LoadedFormList::report_or_clear | disasm + .rdata message: pending at +0x190, gate byte, marker set before report; head at +0x188, item at node+8, virtual slot +0x10 with 1; flag at +0x5a9 saved/set/restored; list cleared after walk |
| 00446e20 | form_heap_allocate | disasm: allocator call carries wrapping count*size; context argument never read |
| 00446e40 | form_heap_free | disasm: allocator free with the pointer argument; context never read |
| 00446e50 | PluginRecordHeader::swap_endian | disasm: five dwords then two words byte-swapped in offset order |
| 00446e90 | SmallSwapHeader::swap_endian | disasm: dword at +0, word at +4 |
| 00446eb0 | PluginFile::version | disasm: returns 15 as a signed short |
| 00446f10 | PluginFile::flag_bit_4 | disasm (over decomp field reading): bit 4 of the low byte of flags at +0x3e8 |
| 00446f20 | PluginFile::flag_bit_2 | disasm: bit 2 |
| 00446f30 | PluginFile::set_flag_bit_2 | disasm: set |= 4; clear &= 0xfffffff3 (bits 2 and 3) |
| 00446f50 | PluginFile::flag_bit_3 | disasm: bit 3 |
| 00446f60 | PluginFile::set_flag_bit_3 | disasm: set |= 8; clear &= 0xfffffff7 |
| 00446f80 | PluginFile::detect_big_endian | disasm: stream at +0x10, seek slot +0x14 with (0, origin); header at +0x240 zeroed and read; tag vs supplied expected value; swap via the 00446e50 operation; big-endian byte at +0x299 = (bit6 == 0), only on a successful read |
| 004470d0 | PluginFile::set_packed_byte | disasm: packed at +0x3e4 low 24 bits kept, value << 24; value also at +0x40c |
| 00447100 | PluginFile::stored_byte | disasm: byte at +0x40c |
| 00447200 | ChainOwner::tail_node | disasm: head at owner+4, next at node+4 |
| 00447220 | GlobalStampedOwner::reset_stamped_field | disasm: int argument never read; dword at +0x22c overwritten from a supplied global value |
| 00447230 | CallbackCounter::invoke | disasm: callback at +0x0c called with (owner, first, second, &status=1, 1); return added to count at +0x04 |
| 00447350 | EmbeddedListOwner::item_at | disasm (over decomp GetAt): embedded head at +0x3ec; zero head item -> 0; 1-based counter walk, missing next -> 0; indices 0 and 1 return the head item |
| 004475c0 | key_matches_form_base | disasm (over decomp GetBase): base = the 00447200 tail walk, falling back to the form itself; false only on a registry hit with a non-null found value != base |
| 00447620 | registry_lookup | disasm: result slot starts at 0; no registry or miss -> 0 |
| 004487d0 | CachedValueOwner::cached_value | disasm: cached at +0x258; refresh boolean gates the zero return; cached re-read after refresh |
| 00448830 | PluginFile::read_word | disasm: read helper with (output, 2); byte at +0x299 gates the word swap; read count returned |
| 00449ee0 | component_field_address | disasm: type BYTE at form+4; 0x18 -> +0x164; 0x28 -> +0xe0; else 0 |
| 0044a250 | round_up_float | disasm: CRT float-to-int (round-to-nearest-even, indefinite on overflow/NaN) converted back; +1.0 exactly when (converted - x) is not >= 0.0 |

## Seams / modelled points (for the verification lane)
1. 00442150's grow collaborator is a closure receiving the buffer and the requested capacity (index + grow-by); the binary's inlined set-at branch after growth is carried verbatim, including its count adjustment, even though it is reachable only when the collaborator changes the size.
2. 00442880's global gate byte is a boolean parameter, the marker byte is a mutable out parameter, and the diagnostic + per-item virtual call are closures; the verbatim message text was read from the binary .rdata.
3. The allocator callbacks (00446e20/00446e40) take the global allocator as a closure; the original context arguments are never read in the binary and are not carried (the NEXT12 0045df10 pattern). The stamped-field row (00447220) likewise does not carry its unread integer argument; its global source value is supplied.
4. 00446f80's expected tag and seek origin are runtime global values supplied by the caller; the stream is a trait carrying exactly the seek (virtual slot +0x14) and header-read results the row branches on.
5. 00447230's callback is a function-pointer field; it is invoked through Option::unwrap (the binary dereferences the stored pointer unconditionally — panic is the crash equivalent).
6. 00447350's embedded list is modelled with index 0 as the embedded head node, matching the binary's head-item test and counter walk.
7. 0044a250's conversion models the x87 conversion instruction: round-to-nearest-even with the indefinite integer value (-2^31) on overflow and NaN; the final +1.0 is f32 arithmetic (the binary adds in x87 double precision before storing as float — a double-rounding corner on huge values is not modelled).

## Naming check
grep of the new file for the decompiler identifier patterns (FUN_ / DAT_ / Cls_ / GlobalObjectO2 / param_ and canon addresses) = zero matches.
