# S2-RA-38 STATUS — Independent re-audit of VV-12F2 fix for row 00b9e8d0 (inflate_fast)

Judge ≠ implementer: this lane wrote none of the judged code. No ledger edits, no code fixes, nothing pushed.

- Row: 00b9e8d0 (inflate_fast), src/f3staging/f3blk_00b80000_o2.cpp, ledger-G033
- Final form judged: commit **fa07362** in clone ~/workspace/openfallout3/vm-drafts/vv-12f2 (parent aabe6eb, the exact form RA-24 judged)
- Port files: crates/fo3_bsa/src/b069_zlib_inflate.rs (`inflate_fast_loop`), new crates/fo3_bsa/src/b069_zlib_inflate_refill_tests.rs, lib.rs test-module registration
- Canon basis: canon SOURCE body read directly by this lane in ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00b80000_o2.cpp, inflate_fast (FUN_00b9e8d0), plus ledger-G033.tsv row 319 trace cross-check (the ledger trace omits the refill elements; the canon body is authoritative and contains them — consistent with RA-24's finding).
- Owner pre-authorization (2026-12-07 14:57 JST) noted; no execution-risk stops encountered.

## Verdict: **PASS** — row 00b9e8d0

### Element evidence (variable/computation trace, canon vs port)

**(1) Length extra-bits refill — MATCH.**
Canon (length-base branch): `len = here.val; op &= 15; if (op) { if (bits < op) { hold += (unsigned long)(*++in) << bits; bits += 8; } len += hold & ((1U << op) - 1); hold >>= op; bits -= op; }`
Port: inside the existing `if op != 0` guard, immediately before `len += hold & ((1u32 << op) - 1)`: `if bits < op { refill1!(); }`, where `refill1!` expands to `if in_pos < input.len() { hold += (input[in_pos] as u32) << bits; in_pos += 1; bits += 8; }`.
Condition (`bits < op`), position (inside the op≠0 guard, immediately before the extra-bits add), and arithmetic (hold += byte << bits; bits += 8; input advance by 1 ≡ `*++in`) all match canon exactly. Single refill only, as canon.

**(2) Distance extra-bits refill — MATCH.**
Canon (distance-base branch): `dist = here.val; op &= 15; if (bits < op) { hold += (*++in) << bits; bits += 8; if (bits < op) { hold += (*++in) << bits; bits += 8; } } dist += hold & ((1U << op) - 1); hold >>= op; bits -= op;` — note canon's refill block is NOT inside an `if (op)` guard.
Port: after `dop &= 15` and before the extra-bits add: `if bits < dop { refill1!(); if bits < dop { refill1!(); } }`. The nested form is preserved exactly (second refill nested inside the first, not flattened, not a loop), and the block sits outside the port's `if dop != 0` extra-bits guard, exactly as canon's block sits outside any op guard; when dop == 0 the condition `bits < 0` is false in both, so the trace is identical. Position (after `&= 15`, before the add) matches.

**(3) Input-exhaustion seam — no new divergence.**
`refill1!` uses the identical guard model as the pre-existing, previously accepted `refill15!` macro: per-byte `if in_pos < input.len()` — on exhausted input the refill is a no-op instead of canon's unconditional dereference. This is the same slice-model seam RA-24 already accepted for this row's margins/writeback; the fix introduces no new divergence model.

**(4) Regression tests genuinely discriminate — verified by my own run AND hand trace.**
Hand trace, length test: root entry consumes 9 bits, second-level entry 6 bits, leaving bits=1 when 5 extra bits are due; refill supplies byte 0x2A → extra value 21 → len = 131+21 = 152, output exactly 152 'A' bytes, Boundary. Pre-fix: extra read as 1 → len 132 and `bits -= 5` underflows u32.
Hand trace, distance test: after the 15-bit length entry and the 9+6-bit two-level distance entry, bits=2 when 13 extra bits are due; first refill (byte 0x19) → bits=10, still < 13, so the **nested** second refill genuinely fires → bits=18; extra value 100 → dist = 24577+100 = 24677, copying history[323..333]. Pre-fix: `bits -= 13` underflows.
My own scratch verification (in the ra-38 clone): with the pre-fix b069_zlib_inflate.rs restored from aabe6eb and the new tests kept, both refill tests FAIL (0 passed / 2 failed, "attempt to subtract with overflow" panic); with fa07362 restored they pass. The working tree was restored to fa07362 afterwards (git status clean).

**(5) No other element of the row changed.**
`git show fa07362`: b069_zlib_inflate.rs +13/−0 (the `refill1!` macro definition and the two insertion sites only), lib.rs +2/−0 (test-module registration), one new test file. Every other element of inflate_fast_loop is byte-identical to aabe6eb, the form RA-24 already PASSed except for these two elements. The dodist reprocess fix and all other row elements are undisturbed.

## Scoped test leg (this lane, fresh local clone)

Fresh local clone: `git clone --local` from vm-drafts/vv-12f2 → ~/workspace/openfallout3/ra-38, HEAD verified fa07362.
Command: `cargo test -p fo3_bsa` under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=ra-38/ra38-target, toolchain 1.99.1 (PATH prepended).
Result (exit 0): **48 passed / 0 failed** lib tests (46 baseline + the 2 new refill tests, both ok); doc-tests 0. Matches VV-12F2's claimed baseline of 48/48. The private target dir was deleted after the runs; the clone is left clean at fa07362.
The green test is corroboration only — the PASS verdict rests on the element traces above, per the 100% rule.

## Bottom line

Row 00b9e8d0 (inflate_fast) **PASS**: both conditional extra-bit refills RA-24 found missing are now present with canon-identical condition, position, nesting and bit arithmetic; the exhaustion seam reuses the row's accepted model; the regression tests provably fail pre-fix and pass post-fix; nothing else in the row changed.

**File f3blk_00b80000_o2.cpp is therefore 31/31 merge-ready**: RA-24 PASSed the other 17 VV-12F rows plus the 13 previously flip-ready rows (30 total), and this was the file's only outstanding MISMATCH row. This lane flipped no ledger rows; the flip is the coordinator's step.
