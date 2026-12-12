# S2-RA-INI-PEND — fresh FULL re-audit of INI scope pending rows (VM, read-only)

Lane: S2-RA-INI-PEND. Done 2026-12-05. Scratch: step2-scratch-ra-ini-pend/ (disasm.py, dis1.txt)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 VERIFIED.
Port audited: token_reader.rs from the w08 lineage at BATCH-11 HEAD (3d05053),
VM copy step2-scratch-ck-ini-r/tree/crates/fo3_ui/src/token_reader.rs,
MD5 63fb2d03e8921db2f0beced23155e931 (identical in ck-ini and ini-testfix trees).
No commits, no ledger edits.

## VERDICT SUMMARY: PASS 4 / PENDING 1 / FAIL (missing) 1

## Enumerated scope — exactly 6 pending rows

Source: S2-BATCH-11-STATUS.md "NOT flipped (must stay pending)" list (13 rows
flipped there; these 6 left). These are NOT the S038 REGISTRY-ONLY (172) /
ABSENT (32) pairs — those are a separate unmade decision, excluded from scope.
All 6 are ledger-G350.tsv rows, canon file src/staging/blk_00dc0000_o2.cpp.

## Per-row results

### 1. G350 VA 00a4a040 — seek forwarding — **PENDING (element unproven)**
Binary (capstone, this lane): 24-byte body, ret 4. Elements proven:
ecx=this saved in esi; stream = [esi+8]; eax=[stream vtable]; call
vtable+0x10 with stack args (arg, 1) — push 1 first, then push edx=arg;
return this (eax=esi). Port TokenReader::seek(offset) forwards
stream.seek(offset, 1) and returns &mut Self — forwarding pair, field and
return all match.
UNPROVEN element: the concrete stream's vtable+0x10 semantics for the
flag argument 1 (seek origin). The binary at this VA proves only the
forwarding; it does not establish what origin flag 1 means for the concrete
stream class, so the port SliceTokenStream::seek interpretation
(absolute position = offset, clamped, flag ignored) is NOT proven — and
flag 1 carries a current-relative reading in C seek conventions, so the
risk is live, not merely formal. Exactly S2-V-INI note 4. Stays PENDING.

### 2. G350 VA 00a4a060 — GetFloatValue wrapper — **PASS**
Binary: 21-byte body, ret 4: eax = [esi+8] (stream field); call 0xa49e50
(the float parser, stream passed in eax — matching its flipped row);
fstp dword ptr [out] (f32 store); eax=esi (return this). Port
TokenReader::get_float_value: *out = parse_float(&mut self.stream);
returns &mut Self. Every element proven: field offset, callee (parse_float
= 0xa49e50, itself flipped PASS in BATCH-11), f32 width of the store,
return-this. No unproven markers.

### 3. G350 VA 00a4a290 — ReadInt64 — **PASS**
Binary: 48-byte body, ret 4: push stream [esi+8] and lea of the neg-flag
byte; call 0xa49ce0 — the REAL core integer parser in the exe (the same
body flipped PASS as 00a49ce0/parse_unsigned), NOT the decomp TU stand-in
the ledger trace described (the stand-in text is superseded by the binary:
the inner parser sets the neg flag and returns a 64-bit eax:edx value).
If neg byte != 0: full 64-bit two's-complement negate (neg eax /
adc edx,0 / neg edx). Store eax->[out], edx->[out+4]; return this.
Port TokenReader::read_signed_int64: parse_unsigned -> u64, cast i64,
wrapping_neg when negative, store, return &mut Self. Every element
proven against the binary. No unproven markers.

### 4. G350 VA 00a4a2d0 — ParseSignedInt — **PASS**
Binary: body BYTE-IDENTICAL to 00a4a290 (verified by raw-byte compare in
scratch; only the call's rel32 encoding differs, target is the same
0xa49ce0). Canon itself duplicates the function with identical insides.
The port's single read_signed_int64 (row 3) therefore matches this row's
every element for the same reason row 5 passes: identical canon insides,
one port implementation. Elements: same call, same neg handling, same
64-bit store, same return-this — all proven. No unproven markers.
(Disclosure: the port has one entry point where canon has two identical
ones; the computation trace is identical, per the owner's trace rule.)

### 5. G350 VA 00dcc1b0 — SkipWhitespace duplicate marker — **PASS (duplicate)**
At exe VA 0x00dcc1b0 there is NO code: the bytes are .rdata data
(f0578200 x4 = pointer 0x008257f0 repeated). This is a decomp-addressed
marker duplicate of the real exe SkipWhitespace at 0x00a49c50, whose row
was flipped PASS in BATCH-11. Its canon trace elements were re-verified
against the 0xa49c50 binary in this audit: vtable+0x1c prepare(64),
vtable+0x10 read(buf,64), count==0 return, scan for first byte not in
{0x20, 0x09, 0x0d, 0x0a}, then vtable+0x20 reset() and vtable+0x14
advance(index), else prepare/read next 64-byte chunk. Port
skip_whitespace matches every element (64-byte chunks, same whitespace
set, reset+advance(i) on first non-space, loop). No distinct element
exists beyond the already-proven function. No unproven markers.

### 6. G350 VA 00dcc9c0 — ReadToken-caller wrapper — **FAIL (function missing)**
Canon trace elements: create a local string buffer; call
this->ReadToken(&buf); call target->FUN_00cb0c10(buf.m_data); return this.
(Exe VA 0x00dcc9c0 is likewise .rdata pointer-table data — c0d8ce00
d0d8ce00... — a decomp-addressed row; the canon body is the decomp trace.)
Port: NO counterpart exists. Whole-tree grep over the audited tree:
read_token is defined once (TokenReader::read_token, which appends into a
caller-supplied &mut Vec<u8>) and is never called anywhere; no function
creates its own buffer, reads a token into it, and dispatches the buffer's
data pointer to a target callback. Named missing element: the entire
read-token-and-dispatch wrapper. Stays pending as NOT-IMPLEMENTED.

## Totals for the flip decision (coordinator)
- PASS (flippable on this re-audit, subject to the standing batch
  build/test chain — BATCH-11's full PASS at w08 @ 3d05053 already covers
  this exact port file): rows 00a4a060, 00a4a290, 00a4a2d0, 00dcc1b0 (4).
- PENDING: 00a4a040 (seek origin semantics unproven).
- FAIL/NOT-IMPLEMENTED: 00dcc9c0 (wrapper missing; needs an implementation
  lane, not a fix — the dispatch target FUN_00cb0c10's port counterpart
  must be identified by that lane).
DONE.
