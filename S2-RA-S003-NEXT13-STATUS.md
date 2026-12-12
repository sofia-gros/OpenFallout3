# S2-RA-S003-NEXT13 — independent element re-audit (VM lane, no PC builds/tests)

- Target: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 2172e7bcc90c3250b8fe3ba59ef5f101733506ce. Audited the VM copy at step2-scratch-s003-next13/plugin_file.rs (572 lines); LF-normalized diff vs the committed-archive copy verify2/crates/fo3_esm/src/plugin_file.rs = identical (only CRLF differed). lib.rs = +1 registration line per implementation record (not independently re-read on PC; VM archive lib.rs present in verify2).
- Evidence: ledger-S003.tsv canon traces, implementation lane's disasm1.txt, plus my own objdump of the VM Fallout3.exe for 00449ee0, 0044a250 and its conversion helper at 0xc00690, and .rdata reads at 0xdba370 / 0xdb38a8 / 0xdb38b0.

## Wrap premise — CONFIRMED
ledger-S003.tsv ends at 0045feb0. The only rows after 0045f3e0 are 0045f400, 0045fba0, 0045fcc0, 0045fd30, 0045feb0 — all still 関数がない未実装 in the ledger and all in the standing NEXT12 exclusion list (host chain / dependents / refcount teardown). Zero implementable rows in the literal post-0045f3e0 run; wrapping to the S003 file start was correct.

## Naming grep — ZERO
`grep -n "FUN_|DAT_|Cls_|GlobalObjectO2|param_"` on plugin_file.rs (code, comments, tests): no matches (exit 1). Canon addresses also absent.

## Excluded rows — none implemented
The file's function inventory is exactly the 25 slice items (insert, report_or_clear, form_heap_allocate/free, two swap_endian, version, flag bits ×4, detect_big_endian, set_packed_byte, stored_byte, read_word, tail_node/base_token, reset_stamped_field, invoke, item_at, registry_lookup, key_matches_form_base, cached_value, component_field_address, round_up_float) plus the tag() accessor used by detect_big_endian. No 00447550 diagnostics-sink/stream-writer row, no dependent (004479b0 etc.), none of the 5 tail rows, none of the other ~45 listed exclusions.

## Arbitrations verified in the binary myself
- 00446f30 clear mask: `andl $0xfffffff3,0x3e8(%ecx)` at 446f41 — clears bits 2 AND 3 ✓ (decomp "flag field" reading overridden, correctly).
- 00446f80: stream at +0x10, vtable slot +0x14 seek pushed (0, global 0xe2c4d0), header at +0x240 zeroed (6 dwords incl. word pair at +0x14), read via 0xbcd510 tested non-zero, tag cmp vs global 0xf4a75c, match → `orl $0x40,+0x3e8`; else call 00446e50 swap, re-cmp, match → `andl $0xffffffbf`; then byte at +0x299 = (bit6>>6 &1) ^1, only inside the successful-read branch ✓ port element-for-element.
- 00447350: head item dword at +0x3ec tested zero → return 0; counter starts 1, `cmp %ecx,%edx; jbe` exits before walking (indices 0 and 1 return head item at (%eax)); walk follows +4, null next → 0 ✓ port matches, decomp GetAt correctly overridden.
- 00447220: `mov 0xf499cc,%eax; mov %eax,0x22c(%ecx); ret $4` — the one stack argument is never read ✓ not carried in port.
- 00442880: pending +0x190, gate byte 0x106dd0d, marker 0x116d6b3 set BEFORE call 0x887da0 with push $0xdba370; I read .rdata at 0xdba370 from the exe — string begins "MASTERFILE: Invalid forms were encountered on load…" and the port's literal matches the ledger trace verbatim. Guard byte +0x5a9 saved, set 1 before the walk (even when head is null), item at node+8, next at node+0, virtual slot +0x10 called with 1, list-clear call after walk, guard restored after ✓.
- 0044a250 conversion: see NOT-PASS below. Constants verified: 0xdb38b0 = 0.0 (double, fcompl target), 0xdb38a8 = 1.0 (double, faddl) — the +1.0 and comparison are x87 double operations in the binary.
- 00449ee0 (my objdump): type byte at form+4 (movzbl), 0x18 → lea +0x164, 0x28 → lea +0xe0, null/other → 0 ✓.
- 004470d0/00447100, 004475c0 (base = call 00447200, null → form itself, found!=base → false), 00447620 (slot zeroed before lookup, hit returns slot), 004487d0 (+0x258, refresh 0x448030 boolean gates), 00447230 (callback at +0x0c loaded and called with NO null test — port's Option::unwrap is the crash equivalent ✓; status=1, constant 1, return added to +0x04): all match disasm.

## Per-row verdicts (25)

| row | verdict | basis |
|---|---|---|
| 00442150 | PASS | null→0xffffffff; scan size slots; grow(index+growBy) only when index>=capacity (+8); inlined set-at after growth carried incl. count-on-emptiness-change; append sets size=index+1, count++ only non-null (value already known non-null) |
| 00442880 | PASS | arbitrated above; message verbatim from .rdata |
| 00446e20 | PASS | wrapping count*size to allocator; context never read, not carried |
| 00446e40 | PASS | free(pointer); context never read |
| 00446e50 | PASS | 5 dwords then 2 words swap_bytes in offset order (barriers are no-ops) |
| 00446e90 | PASS | dword +0, word +4 swapped in order |
| 00446eb0 | PASS | returns 15 as i16 |
| 00446f10 | PASS | bit 4 of low byte of flags +0x3e8 (binary shr 4 over decomp field reading) |
| 00446f20 | PASS | bit 2 |
| 00446f30 | PASS | set \|=4; clear &= 0xfffffff3 verified in binary |
| 00446f50 | PASS | bit 3 |
| 00446f60 | PASS | set \|=8; clear &= 0xfffffff7 |
| 00446f80 | PASS | arbitrated above, all offsets/branches verbatim |
| 004470d0 | PASS | packed +0x3e4 & 0x00ffffff \| value<<24; value also to +0x40c |
| 00447100 | PASS | byte at +0x40c |
| 00447200 | PASS | head owner+4, next node+4, last node or none |
| 00447220 | PASS | argument never read (verified); +0x22c overwritten from supplied global |
| 00447230 | PASS | unconditional callback deref = unwrap; (owner, first, second, &status=1, 1); return wrapping-added to +0x04 |
| 00447350 | PASS | arbitrated above; indices 0/1 → head item |
| 004475c0 | PASS | base via 00447200 tail with form fallback; false only on registry+key+hit+non-null found != base |
| 00447620 | PASS | slot starts 0; no registry/miss → 0; hit → slot |
| 004487d0 | PASS | cached +0x258; zero → refresh bool false returns 0, else re-read cached |
| 00448830 | **NOT-PASS** | modelled element named below |
| 00449ee0 | PASS | byte at form+4; 0x18→+0x164, 0x28→+0xe0, null/other→0 (my objdump) |
| 0044a250 | **NOT-PASS** | unproven/modelled element named below |

## NOT-PASS details
- **00448830 read_word**: binary calls the read helper 0x447d60 with (output_ptr, 2) writing IN PLACE into the caller's word, then swaps if byte +0x299 set, returns count. The port reads into a fresh zero-initialised [0u8;2] buffer and unconditionally assigns *output = u16::from_ne_bytes(bytes). On a short read (count 0 or 1) the binary leaves the unread byte(s) of *output untouched; the port zero-fills them. Short-read output contents are therefore modelled, not proven — the read helper's count contract (0x447d60) was not established in this audit or the implementation record.
- **0044a250 round_up_float**: 0044a250 itself contains NO conversion instruction — it calls the CRT helper at 0xc00690 (_ftol2). That helper DISPATCHES: when its feature flag (0x117a76c) is non-zero it executes `cvttsd2si` (TRUNCATION toward zero); only the fallback path uses `fistpll` (round per x87 control word). The port instead models the conversion as round-to-nearest-even (f32::round_ties_even) — i.e. it hard-codes the fallback path's semantics and never represents the cvttsd2si path. I traced that the final results coincide for all inputs (ceil composition: trunc-then-conditional-+1 ≡ round-then-conditional-+1; overflow/NaN both yield the indefinite −2^31, then +1.0 because the comparison is unordered/false), so the observable outputs appear equal, but the conversion ELEMENT is not the binary's, and per the unproven-marker gate that is not a PASS. Additionally the lane's own disclosed seam stands: the binary compares and adds 1.0 in x87 double precision (fcompl/faddl against .rdata doubles) before fstps, the port computes in f32 — a disclosed double-rounding corner. Fix direction: model the conversion as truncation (cvttsd2si semantics, indefinite on overflow/NaN) — provably identical final behaviour — or prove the runtime dispatch flag's value and the fistpll path is the operative one.

## Flip-ready count
**23 / 25 PASS** (00448830 and 0044a250 NOT-PASS, elements named above). No ledger rows flipped by this lane. No PC builds/tests run.
