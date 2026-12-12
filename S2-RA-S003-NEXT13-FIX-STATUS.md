# S2-RA-S003-NEXT13-FIX — independent re-audit of NEXT13 fix (VM lane, no PC builds/tests)

- Target: PC A:\Project\openfo3-s2-w01, branch port/s2-w01, HEAD 0fa2bfa3b8e823965d6e9b92b094c14b1bf80794 stacked on 2172e7b (verified via PC git: log, clean status, rev-parse = 0fa2bfa).
- Scope: rows 00448830 (read_word), 0044a250 (round_up_float) + blast radius of diff 2172e7b..0fa2bfa.
- Evidence: my own objdump of VM Fallout3.exe (0x447d60–0x448028 helper, caller 0x448830, 0xc00690 _ftol2, 0x44a250, thunk 0xc1be1e, detector 0xc1bdbe, probe 0xc1bd6e), full-binary grep for references to 0x117a76c, .rdata byte reads, and the PC git diff/show of the fix commit. No PC builds/tests run, no ledger rows flipped.

## Canon established from the binary myself

### Helper 0x447d60 (chunk-data reader, called by 00448830 with N=2)
- Return is a success boolean in AL only (`mov $1,%al` exits; `xor %al,%al` on failure paths); caller 0x448830 does not test it — it byte-swaps the word at the output pointer in place whenever byte this+0x299 is non-zero, success or not (`cmpb $0,0x299(%esi); je skip; mov (%edi),%cx; … mov %dx,(%edi)`).
- remaining (+0x25c) == 0 at entry: writes NOTHING, returns 1 (0x447d76–0x447d91).
- Source select: buffered iff header tag at +0x240 != global 0xf4a768 AND flags +0x248 & 0x40000 (0x447d94–0x447db6). Pending +0x26c != 0: stream source seeked via vtable slot +0x14 to +0x264+0x1e++0x268 under global origin, +0x26c zeroed; no dest writes.
- Truncation (0 < N < remaining, 0x447e09–0x447e17): `movb $0,-1(%ebx,%edi)` — dest[N-1] = 0 written FIRST, before the source test; then exactly N-1 bytes to dest[0..N-1] (buffered: memcpy 0xbffa60 from +0x420 + (+0x268+6), +0x26c := N-1, truncation report, return 1; stream: read 0xbcd510 of N-1 bytes, +0x26c := actual, full → report + return 1, short → "First ReadFile() failed" (0xdbada0) + return 0, bytes actually read stay, dest[N-1] stays 0).
- Fits (N == 0 or remaining <= N, 0x447f57): exactly `remaining` bytes written (buffered memcpy, +0x26c := remaining, return 1; stream read of `remaining`, +0x26c := actual, full → return 1, short → "Second ReadFile() failed" (0xdbace8) + return 0, partial bytes stay).
- Net: the helper writes only the bytes it supplies (plus the truncation terminator); unsupplied bytes keep the caller's previous contents, on every outcome.

### _ftol2 dispatch 0xc00690 and flag 0x117a76c
- 0xc00690: `cmpl $0,0x117a76c; je 0xc006c6` (fistpll fallback); non-zero → 0xc00699: fstpl to double slot, `cvttsd2si (%esp),%eax` (truncation; overflow/NaN → indefinite −2^31), return.
- Flag writers: full-binary objdump grep for 0x117a76c finds 8 references — 7 are reads (`cmpl $0,…` at 0xbffa88, 0xc0062e, 0xc00690, 0xc006ac, 0xc01558, 0xc1f8ad; `cmp %eax,…` at 0xc0f576) and exactly ONE store: 0xc1be23 `mov %eax,0x117a76c` in the thunk at 0xc1be1e (`call 0xc1bdbe` then store). Confirmed: only writer is that thunk.
- Startup registration: the LE pointer 0xc1be1e occurs exactly once in the whole binary, in .rdata at VA **0xdb3068**, inside a null-bounded table of CRT-range code pointers (0xc00cb4, 0xc0216a, 0xc07abf, 0xc0bf16, 0xc0d2e6, 0xc1be1e, 0xbff89a, 0xc159dd) — the CRT initialiser table, so it runs at process startup. CORRECTION to the fix record: it cites the table at 0xdb38d8; the bytes at 0xdb38d8 are inside a text string ("…fectSetting encountered…"). The substance (startup thunk in the .rdata CRT initialiser table) is true; the cited address is wrong — actual entry 0xdb3068.
- Detector 0xc1bdbe: EFLAGS-ID toggle test, CPUID leaf 1, EDX stored, then at 0xc1be02 `testl $0x4000000,-4(%ebp)` (EDX bit 26 = SSE2); set → call probe 0xc1bd6e, non-zero → return 1, else 0. Probe 0xc1bd6e: SEH frame (push $0xf43d10, call 0xc0cb08), executes `movapd %xmm1,%xmm0` at 0xc1bd7e, success local := 1; filter at 0xc1bd8b returns handler-execute (1) for exception 0xc0000005 or 0xc000001d, handler clears the success local → probe returns 0. Net: flag = 1 from startup on any SSE2-capable machine; the cvttsd2si path is the operative one.
- Caller 0x44a250 (my objdump): flds arg, fld %st(0), call 0xc00690, store EAX, fildl back, fstps to f32 slot, reload, diff = converted − input on the x87 stack, fcompl vs double at 0xdb38b0, faddl double at 0xdb38a8 exactly when diff is not >= 0, fstps out. I read .rdata myself: 0xdb38a8 = 1.0 (double), 0xdb38b0 = 0.0 (double). ✓
- Precision at the conversion: flds widens f32 → x87 extended exactly; the SSE path's fstpl extended → double is exact for every f32 value; cvttsd2si therefore converts exactly the port's f32 input value. No precision element differs AT the conversion. (The compare/+1.0 in x87 extended/double vs the port's f32 is the pre-existing disclosed seam, unchanged by this fix and disclosed in the new doc comment.)

## Row 00448830 read_word — PASS

Port (from git show of 0fa2bfa): `let mut bytes = output.to_ne_bytes(); let count = reader.read_into(&mut bytes); *output = u16::from_ne_bytes(bytes); if self.big_endian { swap } count` — buffer seeded from *output, passed through in place, swap and returned count unchanged from the pre-fix code (diff confirms those lines untouched).

Outcome classes, byte-for-byte on the output word (old word bytes [b0,b1], supplied bytes [s0,s1]; the reader seam writes into the seeded buffer exactly what canon's helper writes into dest):

| class | canon dest after helper | port *output | match |
|---|---|---|---|
| full read (fits, remaining=2, or buffered supply of both bytes) | [s0,s1] | [s0,s1] | ✓ |
| 1-byte read, fits case (remaining=1) | [s0,b1] | [s0,b1] | ✓ |
| 1-byte supply, stream short read of a 2-byte fits read | [s0,b1] | [s0,b1] | ✓ |
| failed read (0 bytes supplied, stream error) | [b0,b1] | [b0,b1] | ✓ |
| remaining==0 (no supply, success) | [b0,b1] | [b0,b1] | ✓ |
| truncation (remaining>2): terminator + 1 data byte | [s0,0] | [s0,0] (terminator is an in-place buffer write by the reader; read_word imposes no zero-fill and no count-based truncation) | ✓ |
| truncation, stream short (0 bytes read) | [b0,0] | [b0,0] | ✓ |

Post-read swap (canon swaps whenever +0x299 set, success or not) and returned count: unchanged by the diff ✓. Every element of the row now matches canon.

## Row 0044a250 round_up_float — NOT-PASS (one element named)

Port: `let truncated = value.trunc(); converted = if (-2147483648.0..2147483648.0).contains(&truncated) { truncated } else { -2147483648.0 }; if !(converted - value >= 0.0) { converted + 1.0 } else { converted }`.

| input class | canon (cvttsd2si path) | port | match |
|---|---|---|---|
| in-range positive (incl. fractions, e.g. 1.5 → trunc 1, diff<0 → +1 → 2) | ✓ same | ✓ |
| in-range negative ≤ −1 (e.g. −1.5 → −1, no add) | ✓ same | ✓ |
| exactly −2^31 (valid cvttsd2si result, in range) | −2147483648, diff 0, no add | same | ✓ |
| largest f32 below 2^31 (2147483520) | same value | same | ✓ |
| overflow positive (≥ 2^31, +inf) | indefinite −2^31, diff<0 → +1 → −2147483647 → fstps −2147483648.0 | same composition | ✓ |
| overflow negative (< −2^31, −inf) | indefinite −2^31, diff>0 → no add → −2147483648.0 | same | ✓ |
| NaN | indefinite −2^31, unordered compare → +1 → −2147483648.0 after fstps | NaN fails range test → −2^31, NaN diff → +1 → same | ✓ |
| +0.0 | cvttsd2si → 0 → +0.0, no add → +0.0 | trunc +0.0 → +0.0 | ✓ |
| **−0.0, and every input in (−1, 0)** | cvttsd2si → integer 0 → fildl/fstps **+0.0**; diff = 0 − value ≥ 0 → no add → returns **+0.0** (bits 0x00000000) | value.trunc() = **−0.0**; in range, so converted = −0.0; diff = −0.0 − value ≥ 0 → no add → returns **−0.0** (bits 0x80000000) | **✗ sign of zero** |

Remaining item, NAMED: the conversion element's zero sign. cvttsd2si produces the integer 0 for all inputs in (−1, 0] (including −0.0 itself), and the canon path converts that integer back to +0.0; the port's f32 `trunc()` preserves the input's sign and yields −0.0, which the function then returns. Numerically −0.0 == +0.0, but the returned f32 differs in its sign bit (observable via signbit / reciprocal / bit pattern), so under the unproven-marker gate this row is not a full PASS. All other elements of the row — truncation semantics, indefinite −2^31 on overflow/NaN, the unchanged conditional +1.0 composition, and exactness of the widenings at the conversion — now match canon. Fix direction (one line): normalise a zero truncated result to +0.0 (e.g. use the truncated value only when it is non-zero, else 0.0), which closes this class without touching any other class.

## Blast radius — CONFIRMED as claimed
`git diff 2172e7b..0fa2bfa` on the PC worktree: exactly 1 file (crates/fo3_esm/src/plugin_file.rs), exactly 3 hunks (@@ -196 PluginByteReader trait doc; @@ -309 read_word doc+body; @@ -552 round_up_float doc+body), 27 insertions / 13 deletions. No function, struct, or signature changed anywhere: read_word's and round_up_float's signatures are byte-identical, the PluginByteReader trait method signature is unchanged (doc only). None of the other 23 NEXT13 rows' functions (flipped in BATCH-48) and no earlier S003 row is touched. Worktree clean at 0fa2bfa.

## Naming grep — ZERO
`grep -n "FUN_|DAT_|Cls_|GlobalObjectO2"` over both the full diff and the complete post-fix plugin_file.rs (code and comments): no matches.

## Verdicts
- 00448830 read_word: **PASS**
- 0044a250 round_up_float: **NOT-PASS** — remaining element: sign of zero for inputs in (−1, 0] (port returns −0.0, canon +0.0); all other input classes and elements match.
- Flip-ready: **1 / 2**. No ledger rows flipped by this lane. No PC builds/tests run.
- Side note (record accuracy only, not a port divergence): the fix record cites the CRT initialiser table entry for thunk 0xc1be1e at 0xdb38d8; the pointer actually sits at 0xdb3068 (unique occurrence in the binary).
