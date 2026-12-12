# S2-RA-S003-NEXT15 re-audit — FINAL (VM only, no ledger flips)

Commit audited: 8ab00d43a29248fa8bfe199e472e431d9ae83311 (PC git archive tar SHA-256 493d0463d9009213ef6dff6d2019bbcd5482154b2b8594c249dff5dbe2c243a0, size 10496000, PC-computed hash == VM sha256sum after scp with inline quoted options; extracted to step2-scratch-ra-next15/tree).
Method: ledger traces (ledger-S003.tsv) + own objdump of VM Fallout3.exe for every row + f3_decomp cross-check + independent VM run: cargo check implied by test build; `cargo test -p fo3_esm --lib idle_collection` = 26 passed / 0 failed (flock, CARGO_BUILD_JOBS=2, private target dir). Naming grep for FUN_/DAT_/Cls_/GlobalObject patterns in idle_collection.rs: zero matches. lib.rs diff: +1 module registration line only.

## Per-row verdicts (all element-level vs binary)
- 0044ced0 PASS — push [this+4], push 0x50595445, call 00454890; ported writer write_chunk_value(tag,value) matches 454890 incl. conditional bswap of value.
- 0044cf20 PASS — cast 0xc0050a (0xf46040/0xf46238); null→true; else dword+4 != dword+4 (setne).
- 0044cfe0 PASS — vtable 0xdbb5d0 not carried (precedent), dword+4=0.
- 0044cff0 PASS — cmp 0xd/ja→""; table 0x106d984[index*4]; null entry→""; name at +0x1c; null name→"" (0xdb3438 verified empty).
- 0044d1d0 PASS — fldz→fstps +0x0c, byte+4, byte+5, dword+8, exact order.
- 0044d1f0 PASS — free (0x86ba60, ecx=0x1090a78) of dword+8 unconditional, then +5=0, +8=0.
- 0044d210 PASS — cast 0xf49cd4; flag first; free old; +8=0,+5=0; count!=0→alloc count*4, memcpy, count set; timer (flds/fstps +0x0c) last, always.
- 0044d2b0 PASS — null→true; +4, +5, float fucompp (test 0x44/jp: unordered→differ; Rust f32 != matches incl. NaN), memcmp over this-count*4 gated on both arrays non-null.
- 0044d470 PASS — movzbl +4, and 1.
- 0044d480 PASS — unsigned index>=count→ret; count==1: count=0 set BEFORE free, +8=0 after; else count-=1 first, alloc, prefix/suffix memmove (0xbffa60), free old, store new.
- 0044d540 PASS — actor null→false; skip null entries; 0x701f00(entry) then 0x552a80(actor,target,true); first pass→true.
- 0044d5a0 PASS — float +0x0c=0 first, vtable 0xdbb62c not carried, +4/+5=0, +8=0.
- 0044d5f0 PASS — form call 0x455470(-1); 00454a40(&id,file) in place; 00455190+cast (0xf46078/0xf49cf4); 0x552a40 true→store casted; false→report 0x887da0 fmt 0xdbb678 (verified byte-exact: "MASTERFILE: MBGSIdleCollection has an idle '%s' without an animation file on form '%s' (%08X).") args (idle name via vtbl+0x130, form name, form dword+0x0c), remove_at, index-=1; cast fail→fmt 0xdbb63c ("MASTERFILE: Unable to find Idle (%08X) on form '%s' (%08X).") args (resolved id, form name, form id), remove, retry.
- 0044d6d0 PASS — tag via 0x4487d0; six tags IDLF/IDLA/IDLB/IDLC/IDLN/IDLT else ret; IDLC: file+0x25c==1→read 1 byte into +5, else 0x448800 dword→low byte; nonzero→free old, alloc+memset zeroed (0xc00610); IDLA: array present && size==count*4→read, file+0x299 set→bswap each; IDLF: 1 byte→+4; IDLT: 0x448800→+0x0c bits (binary over trace's "&m_form"); IDLB/IDLN empty. Zero-count stale-array corner: see seam 4.
- 0044d840 PASS — as d540 plus out (data+4, size+0x0c): found<existing→data[found], else data[0x5e5350()]; found++ per match; returns found; actor null→0; out null→count only.
- 0044d8f0 PASS — vtable slot +0x00 of object at +4, called on that object (ecx=this+4).
- 0044d900 PASS — vtable slot +0x04 of object at +4, result returned.
- 0044da00 PASS — word+0x0c==0xffff→strlen(ptr+8), else word; !=0→0x455560(stream, ptr-or-0xdb3438"", length+1); length computed twice in binary (seam 6).
- 0044da70 PASS — cast 0xf461dc null→true; strings +8 both sides, null→""; 0xc009eb: with CRT locale global unset it tail-calls 0xc008e3, whose loop folds only 'A'-'Z' (+0x20, (c-0x41)<=0x19) on both sides, byte-wise with length effect — port's folded iterator equality is identical; result !=0→differ.
- 0044daf0 PASS — cast null→nothing; else 0x4019c0 set this+8 from casted+8, null→"".
- 0044db30 PASS — word+0x0c: test 0x20 on low byte, bit6 via shr 6/test 1: (0x20 set && 0x40 clear)→1 else 0 (binary over trace's TestBit6 abstraction).
- 0044db50 PASS — forwarder to 0x8aecd0(first,second,third,fourth,fifth,false), float order preserved.
- 0044db80 PASS — vtable slot +0x8c, args (value, object, 0) (seam 7).
- 0044dba0 PASS — null→false; kind byte+4; jump table decoded from binary (targets 0x44dbc4/0x44dbc6, index bytes at 0x44dbd4): kinds 21,23,27,28→true exactly; range kind-21<=0x12.
- 0044dbf0 PASS — map at this+0x50, call 0xbea7b0(map, dword key+0, &found) (binary over trace/decomp's 00a53c30 name); neg/sbb mask: hit→found, miss→0.

## The 8 named seams — judged explicitly
1. RTTI cast as Option: NON-BLOCKING — cast outcome only selects null-branch vs field reads at binary-proven offsets on the same layout; identical for every ported caller.
2. d5f0 IdleResolveHost: NON-BLOCKING — every varying input (file value for -1, resolved id, lookup/cast result, name tokens, form id +0x0c) crosses the seam; both report format strings and argument orders verified byte-exact from the exe; the report call itself is a diagnostics sink with no state effect on the collection beyond the modelled remove/retry.
3. d6d0 IdleChunkFile: NON-BLOCKING — offsets +0x25c (size) and +0x299 (swap) proven from binary; port does raw LE reads + conditional bswap exactly as the binary's read-then-bswap sequence.
4. d6d0 zero-count stale array: NON-BLOCKING — binary keeps a stale pointer with count 0; every ported reader is count-bounded (d2b0 memcmp, d540/d840/d5f0 loops, IDLA size==count*4==0 reads zero bytes and does not move the file), and a later nonzero IDLC frees/reallocs in both; no stored value observable through any ported caller differs.
5. d480 Vec model + count timing: NON-BLOCKING — count in the model is Vec length; the free is an allocator seam with no callback into the collection, so count-store vs free ordering is unobservable.
6. da00 single length computation: NON-BLOCKING — strlen/word read is pure, nothing mutates the text between the binary's two computations; value identical. (Null pointer with word 0xffff would be a null deref in the binary — undefined behaviour, excluded by owner decision; BSString invariant gives word 0 for a null/empty string, and the port's None+nonzero-word case matches the binary's "" substitution exactly.)
7. db80 self-as-argument: NON-BLOCKING — the binary passes the object itself as the second stack argument to its own slot +0x8c; the seam's (value, 0) carries every varying value, the dropped argument is by construction identical to the receiver.
8. d1f0 allocator release seam: NON-BLOCKING — release runs unconditionally in both, including on a zero token (canon free-of-null is an allocator-internal no-op); subsequent +5/+8 clearing order preserved.

## Test-claim spot check
26 tests exist and all pass in my own VM run. Expected values are canon-derived, not port-output-derived: 'TYPE' tag 0x50595445 and held value placement, kinds {21,23,27,28} (jump table independently decoded), bswap expectation 0x01000000 for entry 1, count-chunk low-byte rule (dword 0x10002→2 entries), NaN-timer differs. The resolve test's report strings are the mock seam's own format (canon format strings live behind the seam and were verified from the exe directly, above).

## Counts
PASS 25 / NOT-PASS 0. Flip-ready: all 25 rows (0044ced0, 0044cf20, 0044cfe0, 0044cff0, 0044d1d0, 0044d1f0, 0044d210, 0044d2b0, 0044d470, 0044d480, 0044d540, 0044d5a0, 0044d5f0, 0044d6d0, 0044d840, 0044d8f0, 0044d900, 0044da00, 0044da70, 0044daf0, 0044db30, 0044db50, 0044db80, 0044dba0, 0044dbf0).
