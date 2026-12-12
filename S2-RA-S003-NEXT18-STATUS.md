# S2-RA-S003-NEXT18 re-audit status — COMPLETE

- VM-only independent re-audit, no ledger flips, no PC builds/tests.
- Commit verified on PC: 3d9753bd433bd525d830b89be1387a9ed5874f91 on port/s2-w01 (parent be6681f NEXT17), HEAD matches the implementation record.
- Code obtained INDEPENDENTLY: PC `git archive` of 3d9753b (crates/fo3_esm/src/actor_base_accessors.rs + lib.rs) → single tar at A:\tmp\ra-next18.tar, PC SHA-256 dafb5be2cfe4b85a7b62a7012b3db9d3dabec773f570512a61aa6c8b0057e282; scp (inline quoted options) → VM sha256sum matched exactly before extracting. Extracted actor_base_accessors.rs (574 lines) + lib.rs registration (`pub mod actor_base_accessors;` line 13).
- Every row independently disassembled from the VM copy of Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5) with objdump. No tool result was flagged.
- Scope note: the actor-base triad 0044ff00/00450030/00450210 is NOT audited here (separate RA lane, per brief).

## Per-row verdicts (all element-level, binary-arbitrated)

- 00450eb0 PASS — byte arg → [this+4]; notify flag byte ([esp+8]) read at entry; when set, owner = this−0x90 (add 0xffffff70), degenerate owner-null check (je after the add), vtable slot +0x48 called with pushed 8. Port stores first, then notifies with 8 iff flag set and closure present. Exact.
- 00450f10 PASS — identical shape, store at [this+6] (port payload index 2). Exact.
- 00450f40 PASS — identical shape, store at [this+7] (port payload index 3). Exact.
- 00450f70 PASS — `cmp al,8; jae` (unsigned): value ≥ 8 → no store, no call, ret 4. Else store at [outer+0x98] = component +8 (port payload index 4), then owner-null check, then slot +0x48 TAIL-called (jmp) with the stack argument overwritten to 8 — no notify-flag parameter exists. Port matches, including the unconditional notify. Exact.
- 00450fa0 PASS — dword arg → [this+0x0c] (port payload bytes 8..12), same gated notify shape as 00450eb0. Exact.
- 00450fd0 PASS — re-derived store-by-store. Null data arg → return before any store. Owner esi = this−0x90 computed once, null-tested before each notify. Order: [edi+4]←data[0] +N; [edi+0x12]←data[0x0e] +N; [edi+5]←data[1] +N; [edi+6]←data[2] +N; [edi+7]←data[3] +N; dword [edi+0x0c]←data dword +8 +N; gated: data[4] < 8 (unsigned) → [edi+8]←data[4] +N; [edi+0x13]←data[0x0f] +N; dword [edi+0x14]←data dword +0x10 +N; then WITHOUT notify [edi+0x10]←data[0x0c], [edi+0x11]←data[0x0d]; finally byte [edi+5] ≥ 5 → [edi+5] = 0. That is 9 notifies when the gated byte passes, 8 when it does not — the port's sequence and its tests match exactly. (Binary detail: the `cmp [edi+5],5` is evaluated just before the two trailing stores, but those stores do not touch +5, so the reset decision is identical to the port's read-after-store.) The implementation record's claims (per-store notify order, gated byte, two un-notified trailing stores, final ≥5 reset, 20-byte payload model) all hold.
- 00450a80 PASS — arg += 0x18, this += 0x18, tail-jump to the list copy at 0x5ac780. Port's entries clone is the copy's modelled effect. Exact.
- 00451220 PASS — constructor: vtable dword 0xdbca04 installed at [this] (type identity), dwords at +4 and +8 zeroed. Port `NameSet::new` = empty list head. Exact.
- 004512c0 PASS — empty iff dword +8 == 0 AND dword +4 (head item) == 0 → false; else per node: call 0xc009eb (two string pointers, cdecl, result == 0 means equal — the case-insensitive compare) on node item vs the argument; match → true; advance via node +4; exhausted → false. Port's `eq_ignore_ascii_case` scan matches. Exact.
- 00451310 PASS — true iff dword +8 != 0, else iff dword +4 != 0. Port checks second then first. Exact.
- 00451390 PASS — calls 004512c0 first; present → return with no change. Absent → strlen, heap-copy the string, push the copy on the list at this+4 (call 0x61c430). Port: contains-check then append. Exact.
- 00451450 PASS — both arguments required (context [esp+0xc] non-null, input edi non-null) else return; input's tag call 0x4487d0 must return 0x5a46464b else return; size = dword at input+0x25c; buffer allocated, filled via the input's read call 0x447d60; names added one by one via 00451390 starting at the buffer start, advancing past each NUL, stopping when the next name's first byte is 0 (an empty first name adds nothing); buffer freed after. Port's context_present + Option block + tag check + stop-at-first-empty-name loop matches. Exact.
- 00451570 PASS — `mov word [ecx+4], 0`. Port `ShortValue::clear`. Exact.
- 004515d0 PASS — cast call 0xc0050a (type pair 0xf46078/0xf49f90) on the argument; null → xor ax,ax (return 0); non-null → tail-jump (jmp) through the object's vtable slot +0x10, returning its result in ax. Port's optional closure returning u16, else 0, matches — the "short read" is the slot call's ax result, as the record claimed. Exact.
- 00451600 PASS — `mov ax, word [ecx+4]`. Port `get` returns the held word. Exact.
- 00451610 PASS — word arg → [this+4]. Port `set`. Exact.
- 00451620 PASS — constructor: vtable 0xdbca1c installed, WORD at +4 zeroed (binary confirms word, not dword). Port `new` zeroes the value. Exact.
- 00451680 PASS — eax = 0x05050505; dword store at +4, word store at +8, byte store at +0x0a → exactly 7 bytes of 5 at +4..+0x0a. Port `fill_with_fives`. Exact.
- 00451690 PASS — copies dword +4 / word +8 / byte +0x0a out to the argument buffer, returns eax = 7. Port `write_to` returns 7. Exact.
- 004516b0 PASS — mirror copy in from the argument buffer, returns 7. Port `read_from`. Exact.
- 004516d0 PASS — `mov al, byte [eax + ecx − 1]` with eax = index arg, ecx = this: byte at object start + index − 1, one-based, no bounds check in the binary. Port `byte_at_one_based` = bytes[index−1]. Exact (see seam 7).
- 00451720 PASS — gate re-derived from the binary: edx = dword at source+0x17; `shr edx,2; test dl,1` — bit 2 of the flag dword (the trace's bare "flags & 1" is indeed only the post-shift view; the record's correction holds). When set, read call 0x6e1830 fills 7 bytes at this+4 (args: dest, 7, 0). Port's `(source_flags >> 2) & 1` gate + closure read. Exact.
- 00451750 PASS — same gate on the context argument's +0x17 dword; when set, the DIFFERENT read callee 0x6e0750 fills 7 bytes at this+4 (args: dest, 7). Port keeps two separate methods with separate closures. Exact.
- 00452710 PASS — constructor: vtable 0xdbcb88 installed, dwords at +4 and +8 zeroed. Port `TwinDwordBlock::new`. Exact.

## Seam judgements (implementation record §Seams 1–7)

1. Raw twenty-byte payload block + optional notify closure (00450eb0–00450fd0) — NON-BLOCKING: the binary addresses the component byte-wise at fixed offsets +4..+0x17 (exactly 20 bytes) and the owner at the fixed −0x90 offset through slot +0x48 with argument 8; the binary's owner check is degenerate (this−0x90 == 0), and closure presence reproduces both of its branches with no observable difference. Every store offset, order and notify placement was verified instruction-by-instruction. Same precedent as NEXT17's verified notify closure (0044f730).
2. 00450fd0 notify order — NON-BLOCKING (not a divergence at all): the port reproduces the binary's exact store/notify interleaving, including the gated byte's conditional notify, the two silent trailing stores and the silent final reset.
3. 00450a80 list modelled as a Vec of entry tokens, copy = clone — NON-BLOCKING: the binary tail-jumps to the intrusive-list copy with both heads offset +0x18; the copy's only effect on the modelled state is destination entries := source entries, in order.
4. Name set as Vec<String>, lossy decode in the block load — NON-BLOCKING: canon holds heap C strings in an intrusive list at +4; contains/add observable behaviour (case-insensitive equality, insertion order, no duplicates) is preserved. Caveat recorded: names are byte strings in canon; the port's lossy UTF-8 decoding could in theory merge two distinct invalid-UTF-8 byte names into one lossy string. No canon name source in this slice produces such bytes (names arrive as C strings from the tagged block), and the String model follows the NEXT16/17 precedent.
5. 00451450 tag and bytes taken as data (NameBlock) — NON-BLOCKING: the binary's tag call, +0x25c size field, read call, buffer allocation and free are the seam's internal mechanics; their only effect on the modelled state is the byte sequence the port receives as data. Both null checks (context, input) are preserved as context_present + Option.
6. 004515d0 cast + slot +0x10 value call as one optional closure — NON-BLOCKING: binary is cast → null ? 0 : tail-call slot +0x10; the closure collapses exactly those two steps and nothing else is observable in the row.
7. 004516d0 free function over a byte slice — NON-BLOCKING: the binary indexes from the object start with a 1-based index and no bounds check; the slice model preserves the result for every in-range index, and the array's length is genuinely not established by this row alone (out-of-range behaviour is the caller's contract, as in canon).
8. 00451720/00451750 two read callees as two closure-seamed methods — NON-BLOCKING: the callees differ in the binary (0x6e1830 vs 0x6e0750, different arities) and the port keeps them as separate methods; each read's only modelled effect is the 7 bytes at +4, gated identically.

No BLOCKING seam in this slice.

## Naming grep

Zero matches in actor_base_accessors.rs for decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2/unk_) and for canon addresses (0045… VA patterns, raw 0xdb…/0xf4…/0x5ac… values). The only hex literal in the file is the data constant NAME_BLOCK_TAG = 0x5a46_464b — the tag VALUE the binary compares against, not an address.

## Stopped rows — confirmed genuinely absent

The module's public items enumerate exactly the 24 in-slice rows and nothing else. Specifically absent: 00450980 (no settings-defaults / global float-table init), 00450b40 (no global-flag gate), 00450b70/00450ba0 (no host receiver chains), the stream set 00450ce0/00450d00/00450d70/00450de0/00450e10 (no save/load stream code), NEXT17's stops 0044f4b0/0044f620/0044fb70/0044fd40, and the actor-base triad 0044ff00/00450030/00450210 (no copy/differs/resolve items in this module — they live in actor_base_data.rs, outside this lane's scope). Neighbouring non-slice binary functions (00450ee0, 004510d0, 00451240, 00451580, 00451640, 004516e0, 00451770, 004517a0) are likewise not ported here, correctly per scope.

## Counts

PASS 24 / NOT-PASS 0.
Flip-ready (fully proven): 24 rows — 00450a80, 00450eb0, 00450f10, 00450f40, 00450f70, 00450fa0, 00450fd0, 00451220, 004512c0, 00451310, 00451390, 00451450, 00451570, 004515d0, 00451600, 00451610, 00451620, 00451680, 00451690, 004516b0, 004516d0, 00451720, 00451750, 00452710.
Not flip-ready: none.
Ledger NOT flipped by this lane; no PC builds/tests run.
