# S2-RA-S003-NEXT17 re-audit status — COMPLETE

- VM-only independent re-audit, no ledger flips, no PC builds/tests.
- Commit verified on PC: be6681fb14b2dd6137c6ec65766812223b612fa1 on port/s2-w01 (parent 269506f NEXT16), clean tree.
- Code obtained INDEPENDENTLY: PC `git archive` of be6681f (crates/fo3_esm/src/actor_flags.rs + lib.rs) → single tar at A:\tmp\ra-next17.tar, PC SHA-256 6ca6ca0a73c05a885fc613c0730231785912b11886ef2c63a7e2a75bafbb329d; scp (inline quoted options) → VM sha256sum matched exactly before extracting. Extracted actor_flags.rs (1094 lines) + lib.rs registration (`pub mod actor_flags;` line 13).
- Every row independently disassembled from the VM copy of Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5) with objdump; all format strings and float constants read byte-exact from the exe with a local PE reader. No tool result was flagged.

## HEADLINE FINDING — 0044e680 NOT-PASS (implementation record's arbitration is wrong on one element)

The NEXT17 record claims the owner file-source fetch "sits inside the first field's non-zero path". The binary says otherwise, and the ledger trace and the f3_decomp body agree with the binary:

- Binary 0044e680: `test ebx,ebx` (owner) at 44e686 gates the source call at 44e695–44e699 (`push -1; ecx=owner; call 0x455470`) — it runs whenever the owner is non-null, BEFORE the first-field zero test at 44e6a4. The decomp body is `file = owner ? owner->FUN_00455470(-1) : 0; if (id) { fixup(&id, file); … }`, and the ledger-S003 trace for 0044e680 records the same order (`ASN file = owner ? … : 0 ; IF(id) ; CALL FUN_00454a40(&id, file)`).
- The port fetches the source only inside `if self.pickup_sound != 0`, initialising `source = 0`. Divergence case: pickup == 0, putdown != 0, owner present — canon fixes the putdown ID up against the owner's real file source; the port fixes it up against source 0. (Second, host-observable-only divergence: with an owner and both fields zero, canon still calls the source getter once; the port never calls it.)
- The port's own test `dual_sound_resolve_unknown_owner_and_zero_first` enshrines the wrong behaviour, but only exercises owner=None, where source 0 coincides with canon.
- Fix shape (small, inside the existing seam): in `DualSoundComponent::resolve`, compute `source = if owner.is_some() { host.owner_source(owner) } else { 0 }` once at entry, before either field test; drop the fetch from the first field's path.
- Everything else in 0044e680 verifies: fields +4/+8 in order, fixup → lookup+cast, result stored even on failure, report uses the fixed-up ID, and all six format strings are byte-exact from the exe (0xdbb8b0/0xdbb860/0xdbb818 pickup, 0xdbb7d0/0xdbb780/0xdbb738 putdown; named variant single space + quoted %s, unnamed and unknown variants carry the double space).

## Per-row verdicts (all element-level, binary-arbitrated)

- 0044e680 NOT-PASS — source-fetch gating wrong (see headline). All other elements PASS.
- 0044eac0 PASS — field +4 zero → nothing; owner null → NO source/fixup call at all (je 44eaf3 skips both), lookup on the raw ID; owner present → source(-1) then fixup; lookup+cast (0xf46a30 target set) result stored at +4 even on failure; failure strings byte-exact from exe (0xdbbb20 named / 0xdbbad8 unnamed / 0xdbba90 unknown); resolved item's type read through its +0x18 chain, virtual slot +0x18, == 6; owner present → compatibility call is item-thiscall (ecx = resolved item) with owner as stack arg (call 0x405570); false → Enchanting report byte-exact (0xdbba28; arg order item id at +0x0c, item name via vtable +0x130, owner id at +0x0c, owner name) and field zeroed.
- 0044f1c0 PASS — global byte flag at 0x106dd0e read before AND after the chunk write, swap call 0x44f0c0 (NEXT16-verified ChunkSwapBlock) on the block at +4 both times; chunk write tag 0x53424341, size 0x18; then refs at +0x1c/+0x20/+0x24 in order, each present ref writes the dword at ref+0x0c under tags 0x4d414e49 / 0x4b435456 / 0x544c5054. Port exact.
- 0044f2a0 PASS — mask out-param set to 0xffff unconditionally (44f2af, before the head-null test); per entry virtual slot +0xf8 false → return that entry; else mask &= word at entry+0x4a; next at entry+0x54; chain end → return null. Port's index return models the pointer return.
- 0044f380 PASS — x87 compare order re-derived instruction by instruction. Constants read from the exe: 0xf4a1c4 = −250.0, 0xf4a1dc = −750.0, 0xf4a1d0 = 250.0, 0xf4a1e8 = 750.0. First fcomp tests C0 of (−250 vs value); negative branch fcompp (−750 vs value) returns 4 when value ≤ −750 (equal included: C3 set, C0 clear → no jump), else 2; positive branch: (250 vs value) parity path returns 1 for −250 < value < 250, then (750 vs value) returns 0 for 250 ≤ value < 750 and 3 for value ≥ 750. NaN: unordered sets C0/C2/C3 → first jump taken, then test ah,0x41 yields 0x41 (even parity) → jp → return 1. Port's band outcomes identical for every boundary and NaN.
- 0044f3e0 PASS — actor null → fallback string at 0xdb3438 = "" (verified empty in exe); level call result taken as u16, minus 1, signed-clamped to [0, 29]; skill = value-container call (index 0x17) result converted fild/fstp i32→f32; band via 0044f380; fold for band > 2 re-derived from the sub/neg/sbb/and sequence: 3 → 0, 4 → 2; table index = band*30 + level into the table at 0xf4a020; entry null or text pointer at entry+4 null → fallback. Port exact.
- 0044f490 PASS — flag = bit 1 of the dword at context+0x17 (mov edx,[ecx+0x17]; shr 1; test dl,1); when set, read call fills 24 bytes (0x18) at this+4. Port exact.
- 0044f540 PASS — dword at +4, shr 20, &1.
- 0044f550 PASS — dword at +4, shr 21, &1.
- 0044f560 PASS — dword at +4, shr 28, &1.
- 0044f570 PASS — dword at +4, shr 29, &1.
- 0044f580 PASS — re-derived independently: `test DWORD PTR [ecx+0x4], 0x80000000; setne al` — bit 31 as bool. Port exact (binary over the trace, as the record claimed — this one holds).
- 0044f590 PASS — dword at +4, shr 22, &1.
- 0044f5a0 PASS — dword at +4, shr 23, &1.
- 0044f5d0 PASS — word at +0x1a, shr 15, &1.
- 0044f5e0 PASS — byte arg non-zero → word at +0x1a |= 0x8000; zero → &= 0x7fff.
- 0044f600 PASS — re-derived: form pointer at +0x24 (not +0); null → false; kind byte at form+4; (kind − 44) unsigned ≤ 1. Port exact.
- 0044f6a0 PASS — list head embedded at +0x2c (item at node+0, next at node+4); a node holding no item ends the search with −1; when the check-flag byte arg is set, entries whose record flag dword (+0x34) bit 3 is set are skipped (shr 3, test bit 0); match compares the entry's record pointer; return is the sign-extended (movsx) byte at entry+4; no match → −1. Port exact.
- 0044f6f0 PASS — list at +0x2c; has-items = head item non-null OR head next (+4) non-null; each present item's inner record (item → record → dword at +0x34) bit 1 clear → result false. Port exact.
- 0044f730 PASS — combined = this − 0x30; value stored at combined+0x34 first; then, combined non-null (degenerate check), tail-jump to vtable slot +0x48 with the stack argument replaced by 2. Port store-then-notify(2) exact.
- 0044fc00 PASS — list at +0x2c; walk nodes (item at node+0, next at node+4), empty nodes skipped; item's key dword at item+0 compared; found → true. Port exact.
- 00450a00 PASS — byte at +0x12.
- 00450a10 PASS — byte at +0x13.
- 00450a20 PASS — byte at +0x05.
- 00450a30 PASS — index is an unsigned BYTE (mov al,[esp+4]; cmp al,5; jb); ≥ 5 → fldz (0.0); else global table at 0x106db9c. Table values verified from the binary's own one-time init at 00450980: fld/fstp pairs copy 0xf4a6a0 = 1000.0, 0xf4a694 = 2.0, 0xf4a688 = 1.0, 0xf4a67c = 0.5, 0xf4a670 = 0.0 into table slots 0–4. KARMA_SCALE_TABLE exact.
- 00450a50 PASS — byte at +0x06.
- 00450a60 PASS — byte at +0x07.
- 00450a70 PASS — (dword at +0x0c & mask arg) != 0 via test/setne.

## Seam judgements (implementation record §Seams 1–10)

1. Resolve host traits (0044e680/0044eac0) — seam shape NON-BLOCKING: owner source with −1 selector, in-place fixup, combined lookup+cast returning 0 on failure, diagnostics sink receiving the fully formatted message, and owner_has_name modelling the binary's name check all preserve every observable element (same pattern as NEXT16's verified 0044e850). The 0044e680 failure is NOT a seam defect: it is a call-order error in the resolve body, fixable inside the seam as described in the headline.
2. 0044e680 source-fetch placement (record seam note 2) — BLOCKING for that row: the record's claimed binary order is wrong; binary/ledger/decomp all place the fetch at entry, gated only on owner presence. This is the one blocking item in the slice.
3. 0044eac0 no-fixup-without-owner + item-side compatibility call (note 3) — NON-BLOCKING: verified instruction-for-instruction, including the +0x18-chain type read (slot +0x18) and owner as the compatibility call's argument.
4. 0044f1c0 byte-swap bool parameter (note 4) — NON-BLOCKING: the binary reads the global flag twice (before/after the write) and the port tests the same bool twice; nothing in the canon call path mutates the flag mid-call. Reuse of the NEXT16-verified ChunkSwapBlock keeps the swap layout single-homed.
5. 0044f2a0 entry pass flags as slice data (note 5) — NON-BLOCKING: slot +0xf8 result, word at +0x4a and next pointer at +0x54 are the row's only observable elements; slice order + failing index preserve them.
6. 0044f3e0 actor inputs + 90-slot rank table seam (note 6) — NON-BLOCKING: (u16 level, i32 skill) are the calls' exact result types; the Option<&str> slot collapses the binary's two null levels (entry null, text-at-+4 null) into one observable outcome, the empty-string fallback, which is byte-verified.
7. 0044f490 context flag bool + read closure (note 7) — NON-BLOCKING: bit-1 extraction at context+0x17 and the 24-byte read at this+4 verified; the closure is the read's only observable effect.
8. Node-slice types for the three +0x2c lists (note 8) — NON-BLOCKING: three distinct canon classes kept separate, and each row's distinct empty-node semantics are preserved (key-record search breaks, key chain skips, inner-flag list derives has-items from head item or successor).
9. 0044f730 notify closure (note 9) — NON-BLOCKING: store precedes the call, argument is exactly 2, slot +0x48; the binary's combined-null check is degenerate (this−0x30) and closure presence models it without observable difference.
10. 00450a30 KARMA_SCALE_TABLE constant (note 10) — NON-BLOCKING: all five values read from the exe's read-only init sources and matched; the only writer in canon is the one-time init inside 00450980 (itself a stopped row), so the constant is the table's stable state. If a future slice ever ports a table writer, this row reopens.

## Naming grep

Zero genuine matches in actor_flags.rs for decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2) or canon addresses (0044…/0045…/0xdb…/0xf4… patterns). (Raw grep hits on "unk_" are the substring inside the English word "chunk"/"chunk_save" only.)

## Stopped rows — confirmed genuinely absent

The module's public items enumerate exactly the 28 in-slice rows and nothing else. Specifically absent: 0044f4b0 (no global singleton accessor), 0044f520 (現代化層, no such constructor), 0044f620 (no TLS/factory chain), 0044fb70 (no global-player read), 0044fd40 (no singleton/change-flag code), the actor-base triad 0044ff00/00450030/00450210 (no base copy/differs/resolve), 00450980 (no settings-defaults/init function — only the 00450a30 table constant it initialises), 00450a80 (no package-list tail call), 00450b40/00450b70/00450ba0, the save/load stream set 00450ce0/00450d00/00450d70/00450de0/00450e10, and the outer-offset notify setters 00450eb0/00450f10/00450f40/00450f70/00450fa0/00450fd0 (SecondaryValueHolder is the in-slice 0044f730, a different row).

## Counts

PASS 27 / NOT-PASS 1 (0044e680).
Flip-ready (fully proven): 27 rows — 0044eac0, 0044f1c0, 0044f2a0, 0044f380, 0044f3e0, 0044f490, 0044f540, 0044f550, 0044f560, 0044f570, 0044f580, 0044f590, 0044f5a0, 0044f5d0, 0044f5e0, 0044f600, 0044f6a0, 0044f6f0, 0044f730, 0044fc00, 00450a00, 00450a10, 00450a20, 00450a30, 00450a50, 00450a60, 00450a70.
Not flip-ready: 0044e680 (one-element fix: move the owner source fetch to resolve entry, gated on owner presence only).
