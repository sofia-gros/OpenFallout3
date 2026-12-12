# S2-RA-S003-NEXT5 — independent element re-audit (READ-ONLY)

- Auditor: VM subagent, read-only. No builds, no tests, no flips, no worktree modification.
- Target: A:\Project\openfo3-s2-w01 @ ab3aa82927a9fa409b947495d1132767d0383a26 (branch port/s2-w01, parent 5c59cb8). Diff read via PC git (`git show`): 3 files, 522 insertions, 0 deletions (form_core.rs +509 new, form_flags.rs +12, lib.rs +1).
- Evidence used independently: ledger-S003 decomp bodies (audit/chunks/s003-scratch/bodies.json), plus my own objdump disassembly and .rdata/.data extraction from the VM Fallout3.exe copy (~/workspace/openfallout3/playercam-work/Fallout3.exe). Scratch: ~/workspace/openfallout3/step2-scratch-ra-s003-next5/ (diff.txt, bodies.txt).

## Independent binary arbitration (re-done by this auditor, not taken from the lane)

- Form layout CONFIRMED in disassembly across rows: type byte +0x04, flags dword +0x08, form ID dword +0x0C (e.g. 00454240 `or dword [ecx+8],8`; 004547d0 reads [edi+4]/[edi+8]/[edi+0xc]).
- 00454240: `or [ecx+8],8` / `and [ecx+8],0xfffffff7`, no hook — matches. 00454260: `or 0x800` / `and 0xfffff7ff`, then `mov edx,[eax+0x48]`, arg dword overwritten with 1, tail-jmp — vtable +0x48 hook with 1 in BOTH branches CONFIRMED.
- 004542b0/004542d0: manager = global pointer ds:0x1079858, call 006ce5e0, pushed flag 0 / 1 respectively, `this` passed twice. 004542f0: same global, distinct call 006ce6a0 (queue). CONFIRMED.
- 00454370: `test byte [ecx+0x17],1` (stream flag byte +0x17 bit 0), write call 006e1830 with (this+8, 4, 0). 00454390: read 006e0750 into zeroed local, virtual call [edx+0xF0], masks 0x00912860 / 0x40000c20 applied via xor-merge — port formula `(flags & !mask)|(read & mask)` is arithmetically identical. CONFIRMED.
- Diagnostic strings extracted verbatim by this auditor from .rdata (VA→file mapping corrected for image base 0x400000): 0xdbd040 = `FORMS: Trying to copy form "%s".\r\nNo copy function for %s form types.\r\n`; 0xdbd088 = `FORMS: Trying to compare form "%s".\r\nNo compare function for %s form types.\r\n`. Port format strings match byte-for-byte, argument order (name, type name) matches.
- 00454630 binary refinement CONFIRMED by my disassembly: both sides' flags (+0x08) shifted right 1 and masked to bit 1 (the enabled bit); on difference, virtual call [edx+0xC8] on this with the source's bit; type byte [edi+4] copied; flags merged by the xor form `((own ^ src) & 0x4000) ^ src`, identical to the port's `(src & !0x4000)|(own & 0x4000)`.
- Begin-record header word constant 15 CONFIRMED from the callee body: 00446eb0 = bytes `66 b8 0f 00 c3` (`mov ax,0xf; ret`).
- 004547d0 disassembly CONFIRMED element-by-element: bit-14 gate (`shr eax,0xe; test al,1`), alloc 0x18, size global = 0x18, header +0x08 = flags masked 0x30032fe0 only when type byte != 1, +0x00 = dword [type*12 + 0xf4a750], +0x0C = form ID, +0x04 = 0, +0x14 word from 00446eb0, +0x10 = 0, +0x16 word = 0, tail-jmp vtable +0xDC.
- 00454750 disassembly CONFIRMED: null → false; header +0x00 vs global ds:0xf4a768; header +0x0C == 0; header +0x08 vs dword [type*12 + 0xf4a750] (type = byte [this+4]).
- 00454890: bswap of the value when the swap byte is set, then call 004548c0 with size 4. 00454a40: index byte taken via `movzx eax, al` after call 00447100 in BOTH the master and own-file branches (byte semantics CONFIRMED).
- Runtime-initialised tag values CONFIRMED: in the binary file, the tag column at 0xf4a750 + type*12 is 0 for every entry checked and the header-tag dword at 0xf4a768 is 0, while the neighbouring name pointers (table base 0xf4a74c, +0) are real static pointers. The values therefore cannot be file constants.

## Verdicts per row (24)

| row | verdict | basis |
|---|---|---|
| 00454240 | PASS | mask 0x8 set/clear on flags +0x08, no hook (binary + decomp + port set_bit) |
| 00454260 | PASS | mask 0x800, vtable +0x48 hook arg 1 both branches (binary) |
| 00454290 | PASS | `value != 0 && value <= 0x7ff` |
| 004542b0 | PASS | manager dispatch (this, value, false) via host seam |
| 004542d0 | PASS | same with flag true |
| 004542f0 | PASS | distinct queue entry point, (this, handle) |
| 00454310 | PASS | bit 0 → 4 else 0, i32 return |
| 00454370 | PASS | stream +0x17 bit 0 gate; writes flags dword |
| 00454390 | PASS | gated read, vtable +0xF0 predicate, masks 0x00912860/0x40000c20, merge equivalent |
| 004543f0 | PASS | small-identifier predicate on form ID at +0x0C |
| 00454420 | PASS | verbatim copy diagnostic (binary .rdata), (name, type-name) order, void return |
| 00454450 | PASS | verbatim compare diagnostic, returns false |
| 00454630 | PASS | cast-fail no-op; bit-1 enabled compare, vtable +0xC8 setter, type copy, flags merge keeping own 0x4000 (binary-verified) |
| 004546a0 | PASS | cast fail → true; type byte; has-name agreement + _stricmp name compare; `(other ^ own) & 0xffffbff4 != 0` |
| 00454750 | PASS | null → false; tag vs runtime header-tag; ID field 0; type-tag vs runtime table value (binary) |
| 00454790 | PASS | only non-null output && mode == 0; fills tag/0/type-tag/0/0/word 0/word 0 (decomp, matches) |
| 004547d0 | PASS | bit-14 gate; 0x18 alloc/size; masked flags; tag/ID/0/15/0/0 header; vtable +0xDC tail call (binary) |
| 00454860 | PASS | bit-14 gate; data size = size − 0x18; record-header swap when swap mode on |
| 00454890 | PASS | value bswap first when swap on, then 4-byte chunk write (binary) |
| 004548c0 | PASS | size > 0xffff → 'XXXX' (0x58585858) chunk with full (swapped) size, stored size 0; size computed pre-growth; header {tag, size word} at old end, swapped when swap on; payload after 6-byte header |
| 00454970 | PASS | header un-swap/re-swap; count truncated to word; (size==0 && n==0) or size+n > 0xffff → false; chunk size += full count, used size += count word |
| 00454a00 | PASS | allocation freed, pointer cleared, used size NOT reset (port release() clears only data) |
| 00454a20 | PASS | `((id ^ other) & 0x00ffffff) == 0` on form ID +0x0C |
| 00454a40 | PASS | runs when id == 0 or > 0x7ff and file present; master index (top byte + 1); new top byte = master's or file's own index byte (movzx, binary); low 24 bits kept |

Result: 24 PASS / 0 MISMATCH / 0 UNPROVEN.

## Named seams — all NON-BLOCKING

1. Global event manager as host trait (dispatch/queue): NON-BLOCKING. Binary proves only the global pointer, the two entry points and the argument tuples; the manager object itself is another row's home. Port passes exactly (source, value, flag) / (source, handle). Note: the port methods take the source as an explicit token parameter rather than deriving it from `self`; the caller must pass the form's own token — a call-site obligation, not an element difference.
2. Runtime-initialised tag column / header tag as host-supplied values: NON-BLOCKING, and the modelling is judged CORRECT — this auditor confirmed both values are zero in the binary file and filled at engine init (name pointers beside them are static), so any hard-coded constant would be fabrication. Same TESCORE group-type pattern.
3. Record-save buffer as a port struct (allocation/size/swap byte): NON-BLOCKING. The three canon globals map 1:1; release leaves size untouched as in canon. The port's extra `data.len() < 0x18` guard in finish_form_record only fires in states canon reaches only through a null/garbage pointer (UB), never in a begun record — no canon-reachable behaviour differs. Write-after-release is unmodelled, as the lane disclosed (canon would dereference null).
4. Byte-swap helpers as private functions in this module: NON-BLOCKING. Field sets match the canon helper bodies (record header dwords +0x00/+0x04/+0x08/+0x0C/+0x10, words +0x14/+0x16; chunk header dword + word); their home rows belong to another chunk.
5. Virtual seams (load predicate +0xF0, enabled setter +0xC8, component-save +0xDC) and ASCII case-insensitive name compare for _stricmp: NON-BLOCKING. Slots and passed values verified in the binary; _stricmp vs ASCII-insensitive equality differ only for non-ASCII names, which the game's stored names are not (lane's stated ground, accepted).
6. Positional field names (header +0x10/+0x14/+0x16, chunk tag/size): NON-BLOCKING. Canon stand-ins prove no names; positions and widths are proven and used consistently.

## Excluded rows

- 00454480 and 00454550: CONFIRMED genuinely absent — zero occurrences of either address in the diff, and no temporary-state-object construction (0044ed20/0044ec70 Init/Eq shapes) anywhere in form_core.rs. Their decomp bodies do depend on those unproven collaborator rows, so the exclusion ground stands.

## Flipped-row safety

- form_flags.rs: the +12 hunk is purely additive — appended after the existing set_flag_00000080 at the end of the impl block; the whole commit has 0 deletions, so no NEXT4 flipped setter (or any existing line) changed. The new setters reuse the already-proven set_bit / flag_hook_set(1) helpers (present in the parent file).
- lib.rs: exactly +1 line, `pub mod form_core;` after `pub mod form_flags;` (line 16 in the committed file, single occurrence) — no duplicate registration, no shadowing of an existing module name.

## Naming grep

- Over the full diff: zero matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 or canon addresses. The only "unk_" substring is inside the ordinary word "chunk" — not a decompiler identifier.

## Summary

24/24 PASS, all six named seams NON-BLOCKING, runtime-tag host-supplied modelling explicitly upheld, excluded rows confirmed absent, flipped-row safety confirmed. No builds/tests run by this auditor (per brief); flip decision rests with the coordinator's PC batch + this record.
