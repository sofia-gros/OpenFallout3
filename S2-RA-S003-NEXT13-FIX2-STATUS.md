# S2-RA-S003-NEXT13-FIX2 — re-audit 0044a250 round_up_float zero-sign fix (VM lane)

- Started 2026-12-05 07:02 JST. Scope: exactly one row 0044a250, scoped to changed elements (−0.0 element + new tests + naming). Fix commit 86915888fb0fa559f27ba8341582382bfeeaf7e9 on PC A:\Project\openfo3-s2-w01 branch port/s2-w01 stacked on 0fa2bfa (verified via PC git: log HEAD=8691588, parent 0fa2bfa, clean status).
- VM-side only, no PC builds/tests, no ledger flip.
- Evidence: my own objdump of VM Fallout3.exe at 0x44a250 and 0xc00690 (_ftol2), my own .rdata reads (0xdb38a8 = double 1.0, 0xdb38b0 = double 0.0), and PC git show of 8691588.

## Canon re-established myself (0x44a250)
- fld input; fld st(0); call 0xc00690; mov eax to slot; fild dword slot; fstp to f32 slot; fld it; diff = converted − input (fsubrp/fxch); fcomp vs double 0.0 at 0xdb38b0; fadd double 1.0 at 0xdb38a8 exactly when diff is NOT >= 0; fstp out.
- 0xc00690 (SSE2 path): fstp to double, `cvttsd2si eax` — truncation toward zero; overflow/NaN → indefinite −2^31. For inputs in (−1,0] the integer result is 0, and fild of integer 0 gives +0.0 (no negative-zero integer exists).

## Element 1 — the fix — PASS
Diff (single file crates/fo3_esm/src/plugin_file.rs, 37+/1−):
```
let mut truncated = value.trunc();
if truncated == 0.0 { truncated = 0.0; }
```
- Rust f32 `== 0.0` is true for both +0.0 and −0.0 and for nothing else: NaN compares false, every non-zero magnitude compares false. The assignment therefore fires only on a zero truncation.
- The literal `0.0` is +0.0; assigning it replaces the sign bit, so a −0.0 truncation becomes +0.0 — exactly canon (integer 0 → +0.0).
- Non-zero results: guard false, value untouched.
- Overflow/NaN indefinite path: trunc(+inf)=+inf, trunc(−inf)=−inf, trunc(NaN)=NaN, trunc of any |x|≥2^31 is that non-zero value — none equals 0.0, so the guard cannot reach them; the subsequent range check still yields −2147483648.0 for them exactly as before.
- Zero truncation is inside (−2^31..2^31), so converted = +0.0 after the fix; the following `converted − value` / +1.0 composition is unchanged from the previously-audited code.

## Element 2 — new tests, each verified independently against canon — PASS (lane's 0.5 deviation is CORRECT)
Traced each through cvttsd2si → fild/fstps → diff vs 0.0 → conditional +1.0 (constants read by me above):
| input | canon trace | canon result | pinned test | match |
|---|---|---|---|---|
| −0.5 | int 0 → +0.0; diff 0−(−0.5)=+0.5 ≥0, no add | +0.0 bits 0x00000000 | bits 0x00000000 | ✓ |
| −0.0 | int 0 → +0.0; diff 0, no add | +0.0 bits 0 | bits 0 | ✓ |
| 0.0 | int 0 → +0.0; diff 0, no add | +0.0 bits 0 | bits 0 | ✓ |
| −1.0 | int −1; diff 0, no add | −1.0 | −1.0 | ✓ |
| −1.5 | int −1; diff +0.5, no add | −1.0 | −1.0 | ✓ |
| 0.5 | int 0 → +0.0; diff 0−0.5=−0.5, NOT ≥0 → +1.0 | **1.0** | 1.0 | ✓ |
| 1.5 | int 1; diff −0.5 → +1.0 | 2.0 | 2.0 | ✓ |
- On the disputed 0.5: the implementation lane is RIGHT and its brief was wrong. Canon's converted value for 0.5 is 0, diff = 0 − 0.5 = −0.5 < 0, so the +1.0 branch at 0x44a27e fires; canon returns 1.0, not +0.0. Pinning +0.0 would have been a false test. Explicitly endorsed.

## Element 3 — naming grep — ZERO
My own grep (findstr over PC) for FUN_/DAT_/Cls_/GlobalObjectO2 over both the full diff of 8691588 and the complete post-fix plugin_file.rs: no matches (exit 1 = not found).

## Blast radius
git diff --stat 0fa2bfa..8691588: exactly 1 file, 37 insertions / 1 deletion — doc comment + the guard in round_up_float + a new #[cfg(test)] mod. No signature or other function touched. Worktree clean.

## Verdict
- 0044a250 round_up_float: **PASS (flip-ready)** — the sole remaining element from the prior audit (sign of zero for inputs in (−1,0]) is closed; all new test expectations are canon-correct, including 0.5 → 1.0.
- No ledger rows flipped by this lane. No PC builds/tests run.
