# S2-RA-SYNTAX-B2 — independent element re-audit, SYNTAX-RECHECK class B2 (VM, READ-ONLY)

- Lane: S2-RA-SYNTAX-B2. Date: 2026-12-05. READ-ONLY audit: no commits, no ledger edits, no port edits.
- Standard: owner 2026-12-05 09:35 trace-not-syntax ruling — PASS only when every computation-trace element (incl. float→int conversion semantics and x87 rounding/precision) is proven; syntactic form alone does not fail a row.
- Binary arbiter: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified 2026-12-05 by this lane).

## Exact scope (stated BEFORE auditing)

Source record: S2-SYNTAX-RECHECK-1-STATUS.md, class B2 ("Conversion whose final results coincide — 1 row — EXCLUDED: overflow semantics + precision element differ"), summarised in STEP2-STATUS.md Window 22 as "B2 0044a250 rounding 1".

| # | Ledger | Line | VA | Canon name |
|---|---|---|---|---|
| 1 | audit/chunks/ledger-S003.tsv | 100 | 0044a250 | FUN_0044a250 (`round_up_float`), SIG `float __cdecl FUN_0044a250(float x)` |

That is the complete B2 set: exactly 1 row.

### Tail rows named in the brief — NOT in B2 scope, with reason
- ledger-G012.tsv 004cf050 and ledger-S017.tsv 006e18e0 appear in SYNTAX-RECHECK-1 under the separate heading "Other trap hits checked and excluded (not near-misses)" — they are NOT listed under class B2 (nor under B1/B3/B4/B5). 004cf050 was excluded for a missing gated lazy-load early-return path; 006e18e0 for substantive overflow-handling divergence (canon reports via FUN_006cd570 and continues; port aborts with Err). Neither record ties either row to B2's conversion/rounding element. Therefore both are OUT of this lane's scope; they remain held on their own named elements, unaudited here.

## Baseline at audit start
- Ledger line 100 (0044a250) currently carries verdict 合格 in field 5 — noted; this lane re-audits the element independently of that label and does not edit it.
- Prior record: S2-RA-S003-NEXT13-STATUS.md verdict NOT-PASS for 0044a250, naming (i) conversion via CRT helper 0xc00690 (_ftol2) dispatch: flag 0x117a76c non-zero → cvttsd2si truncation, fallback → fistpll (x87 control-word rounding); port modelled f32::round_ties_even; (ii) binary compares/adds 1.0 in x87 double precision (fcompl/faddl vs .rdata doubles at 0xdb38b0=0.0, 0xdb38a8=1.0) before fstps, port computes in f32 — double-rounding corner.

## Stage log
- [x] Scope fixed (above).
- [x] Binary disassembly of 0044a250 + helper 0xc00690 (capstone, actual bytes) — this lane's own run, scratch `disasm.py`.
- [x] Dispatch-flag verification — this lane's own run, scratch `flagcheck.py`.
- [x] Port implementation read (whole-file context: plugin_file.rs @ fix commit 8691588, scratch copy step2-scratch-s003-next13-fix2/plugin_file.rs lines 560–622 incl. tests).
- [x] Element enumeration + EXHAUSTIVE input comparison (all 2^32 f32 bit patterns) — scratch `sweep.c`.
- [x] Verdict (below).

## Canon established from the binary myself (capstone, MD5-verified exe)

0044a250 (bytes at file off 0x49650):
```
fld [esp+4]            ; x (f32 -> x87 extended, exact)
fld st(0)              ; duplicate for the conversion call
call 0xc00690          ; _ftol2; SSE path fstp pops the duplicate, x remains on stack
mov [esp+4], eax       ; integer result slot
fild dword [esp+4]     ; converted integer -> extended (exact)
fstp dword [esp+4]     ; converted stored back AS F32  <- converted value is an f32
fld [esp+4]            ; c (f32)
fld st(0)
fsubrp st(2)           ; st(2) := c - x   (diff computed in x87 extended precision)
fxch st(1)
fcomp qword [0xdb38b0] ; diff vs double 0.0 (I read 0xdb38b0 = 0.0, 0xdb38a8 = 1.0)
fnstsw ax; test ah,1   ; C0: set iff diff < 0 OR unordered (NaN)
je +6                  ; skip add iff diff >= 0
fadd qword [0xdb38a8]  ; c + 1.0 in x87 extended
fstp dword [esp+4]     ; result rounded once to f32
fld [esp+4]; ret
```
_ftol2 0xc00690: `cmp dword [0x117a76c],0; je 0xc006c6` (fistpll fallback); non-zero path at 0xc00699: `fstp qword [esp]; cvttsd2si eax, [esp]` — truncation toward zero; overflow/NaN → indefinite −2^31.

Dispatch flag is operative (SSE path), proven by me: the LE pointer 0xc1be1e occurs exactly once in the whole binary, at .rdata VA 0xdb3068 (CRT initialiser table, runs at startup); the thunk at 0xc1be1e is `call 0xc1bdbe; mov [0x117a76c], eax; ret` — the only writer of the flag. Detector 0xc1bdbe: CPUID leaf 1, `test dword [ebp-4], 0x4000000` (EDX bit 26 = SSE2), then probe call 0xc1bd6e; returns 1 iff SSE2 present and the probe succeeds. So on any SSE2-capable machine (Fallout 3's minimum spec class) flag = 1 from startup and cvttsd2si is the operative conversion. The fistpll fallback is reachable only on a non-SSE2 machine, where the game itself does not run.

## Port audited
`round_up_float` at commit 86915888fb0fa559f27ba8341582382bfeeaf7e9 (branch port/s2-w01; the commit BATCH-51 PC-verified — cargo check 0, tests 112/0 — before flipping the ledger row to 合格): f32 `trunc()`, zero result normalised to +0.0, range test `[-2^31, 2^31)` else −2^31, then `if !(converted - value >= 0.0) { converted + 1.0 } else { converted }` in f32. (The pre-fix round_ties_even model named in the original B2 record no longer exists in the port; the int6 integration tree does not yet contain this function — the flip awaits integration, as recorded in STEP2-STATUS.)

## Element-by-element verdict

| # | Element | Canon | Port | Verdict |
|---|---|---|---|---|
| 1 | Conversion semantics | cvttsd2si truncation toward zero on (double)x — f32→double widening exact, so converts exactly the f32 input | `trunc()` + range/indefinite composition; trunc(x) for \|x\|<2^31 is exactly the f32 of the truncated integer (for \|x\|≥2^24 the input is already integer-valued) | MATCH |
| 2 | Overflow / +inf | cvttsd2si indefinite −2^31 | range test fails → −2^31 | MATCH |
| 3 | Overflow negative / −inf | indefinite −2^31; diff = −2^31 −(−inf) = +inf ≥ 0 → no add | same composition | MATCH |
| 4 | NaN | indefinite −2^31; diff NaN, fcomp unordered → C0 set → +1.0 branch taken | trunc=NaN, range test false (NaN comparisons) → −2^31; diff NaN, `!(NaN >= 0)` → +1.0 taken | MATCH |
| 5 | Sign of zero, inputs in (−1, 0] | integer 0 → fild/fstps **+0.0**; no add; returns +0.0 (bits 0) | zero-normalisation assigns +0.0 literal (the FIX2 fix) | MATCH |
| 6 | Boundary −2^31 exactly | valid cvttsd2si result −2^31, diff 0, no add | range lower bound inclusive → −2^31 | MATCH |
| 7 | Boundary largest f32 < 2^31 (2147483520) | converts to itself | in range, converts to itself | MATCH |
| 8 | Comparison precision (THE B2 x87 element) | diff = c − x in x87 extended, compared vs 0.0 | diff in f32 | **PROVEN EQUAL** — see sweep + argument below |
| 9 | +1.0 addition precision (THE B2 x87 element) | c + 1.0 exact in extended, rounded ONCE at fstp to f32 | f32 add: exact sum c+1.0 rounded ONCE to f32. c is integer-valued, \|c\| ≤ 2^31, so the exact sum needs ≤ 32 significand bits — identical single rounding of the identical exact value | MATCH |
| 10 | Return | f32 result of the above | f32 | MATCH |

Element 8 proof: (a) Argument — c and x are both f32 values, hence both are integer multiples of 2^-149; a non-zero exact difference therefore has magnitude ≥ 2^-149, and round-to-nearest f32 subtraction cannot round it to zero or across zero, so the f32 comparison outcome (`>= 0` or not, incl. NaN-unordered) equals the extended-precision fcomp outcome for every input. (b) EXHAUSTIVE SWEEP — a C model of the exact canon sequence (cvttsd2si semantics with explicit indefinite handling, fild→fstp f32 conversion, 80-bit `long double` difference and addition, single final rounding to f32) vs the port algorithm, compared by output bit pattern over **all 4,294,967,296 f32 bit patterns: 0 mismatches** (sweep.c, gcc -O2, ran 81 s on the VM). The disclosed "double-rounding corner" in the port's doc comment is thereby closed by proof, not merely disclosed: there is no input on which the f32 compare/add diverges from the x87 extended compare/add in the final f32 result.

No unproven markers attach to this verdict: every element above is either read from the binary bytes by this lane, proven by the exhaustive sweep, or both. The one path not swept — the fistpll fallback — is not an element of the operative trace: it is reachable only when the startup detector finds no SSE2, a machine class the game does not run on (flag provenance proven above from the binary itself).

## Verdict
- **0044a250 (ledger-S003.tsv line 100): PASS** — every trace element, including the float→int conversion semantics (element 1–7) and the x87 rounding/precision elements (8–9), is proven identical between the binary and the port at commit 8691588. The current ledger verdict 合格 is CORRECT under the 2026-12-05 09:35 trace-not-syntax standard.
- B2 class total: **1 row audited, 1 PASS, 0 FAIL, 0 PENDING.**
- G012 004cf050 / S017 006e18e0: out of scope (see scope section — SYNTAX-RECHECK-1 lists them under "Other trap hits", not B2); not audited, no verdict implied.

No ledger edits, no code edits, no commits by this lane. Scratch: ~/workspace/openfallout3/step2-scratch-ra-syntax-b2/ (disasm.py, flagcheck.py, sweep.c, sweep binary).
