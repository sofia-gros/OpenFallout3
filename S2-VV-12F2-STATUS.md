# S2-VV-12F2 STATUS — Fix lane for RA-24 MISMATCH row 00b9e8d0 (inflate_fast)

Classification: **class (b) fixed-by-me — needs independent RA** (this lane does not flip anything; no ledger edits, nothing pushed).

- Clone: ~/workspace/openfallout3/vm-drafts/vv-12f2 (fresh local clone of vm-drafts/vv-12, base aabe6eb; origin re-pointed to the GitHub URL; never pushed)
- Commit: **fa07362** "VV-12F2: add missing extra-bit refills in inflate_fast_loop (row 00b9e8d0)"
- Files changed: crates/fo3_bsa/src/b069_zlib_inflate.rs (+13), crates/fo3_bsa/src/lib.rs (+2, test-module registration), new crates/fo3_bsa/src/b069_zlib_inflate_refill_tests.rs (53 lines; separate file because the inflate file is near the repo 400-line cap)
- Owner pre-authorization (2026-12-07 14:57 JST) noted; one execution-risk notice attached to this project's own git output was noted and work continued per that authorization. The VV-12F dodist reprocess fix was not disturbed.

## The fix (canon evidence)

Canon basis: canon SOURCE body in f3_decomp/src/f3staging/f3blk_00b80000_o2.cpp, inflate_fast body (read directly by this lane, lines 1025–1238), not ledger traces.

1. **Length extra bits** — canon, in the length-base branch:
   `len = here.val; op &= 15; if (op) { if (bits < op) { hold += (unsigned long)(*++in) << bits; bits += 8; } len += hold & ((1U << op) - 1); hold >>= op; bits -= op; }`
   Port fix (inside `inflate_fast_loop`, length branch, guarded by the existing `op != 0`): a single conditional refill `if bits < op { refill1 }` placed immediately before `len += hold & ((1 << op) - 1)`, with the same bit-count arithmetic (hold += byte << bits; bits += 8). New `refill1!` macro mirrors the existing refill macro's input-exhaustion model seam (canon dereferences unconditionally; the slice model guards on remaining input, as with the previously accepted margins).
2. **Distance extra bits** — canon, in the distance-base branch:
   `dist = here.val; op &= 15; if (bits < op) { hold += (*++in) << bits; bits += 8; if (bits < op) { hold += (*++in) << bits; bits += 8; } } dist += hold & ((1U << op) - 1); hold >>= op; bits -= op;`
   Port fix: after `dop &= 15` and before the extra-bits add, the same nested form — outer `if bits < dop { refill1; if bits < dop { refill1 } }` (up to two single-byte refills, second one nested inside the first exactly as canon).

No other elements changed; no decompiler identifiers in port code or comments; no library-zlib substitution.

## Regression tests (new file b069_zlib_inflate_refill_tests.rs)

Hand-traced bit streams (LSB-first) that actually traverse the refill paths:

- `fast_length_extra_bits_refill`: two-level length code (root 9 bits → second level 6 bits, base 131, 5 extra bits). Only 1 bit remains in the buffer when the 5 length extra bits are due, so the refill must supply the rest; extra value 21 → length 152, distance 1, history "AAAA". Asserts Boundary outcome and exactly 152 output bytes.
- `fast_distance_extra_bits_refill`: length 10 (no extra), then two-level distance code (root 9 bits → second level 6 bits, base 24577, 13 extra bits). Only 2 bits remain when the 13 distance extra bits are due, so both conditional refills fire (2 → 10 → 18 bits); extra value 100 → distance 24677 into a patterned 25000-byte history. Asserts Boundary outcome and the exact 10 bytes copied from history offset 323.

## Test results

Scoped test: `cargo test -p fo3_bsa`, run under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, toolchain 1.99.1 (PATH prepended).

- Fixed form (commit fa07362 tree): **48 passed / 0 failed** (46 baseline + 2 new).
- Fail-on-old verification: scratch copy with the pre-fix `b069_zlib_inflate.rs` restored from aabe6eb and the new tests kept: **46 passed / 2 failed** — exactly the two new refill tests fail on the pre-fix form (bit-count underflow / wrong extra values), all pre-existing tests still pass. Scratch copy and both private target dirs were deleted after the runs.

## Bottom line

Row 00b9e8d0's two missing canon computation elements (conditional refill before length extra bits; conditional double refill before distance extra bits) are implemented with canon-identical condition, position and bit arithmetic, plus regression coverage that fails pre-fix and passes post-fix. Class (b): ready for independent re-audit by a different lane.
