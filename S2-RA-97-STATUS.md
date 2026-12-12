# S2-RA-97 STATUS — 独立再照合 (007fb080 / 007fb0d0 精度・演算型)

- Lane: RA-97 (判定者≠実装者 VV-88、他レーン記録を鵜呑みにしない独立トレース)
- Completed: 2026-12-07 23:01 JST
- State: **COMPLETE — 2行とも PASS**
- Canon read by self: `f3_decomp/src/f3staging/f3blk_007e0000_o2.cpp`
  - 007fb0d0: lines 5470–5492, 007fb080: lines 5691–5717
  - units.json: addresses `0x007fb080` / `0x007fb0d0` confirmed as real addresses in this unit (symbols `?FUN_007fb080@...@@QAEMMH_N@Z` / `?FUN_007fb0d0@...@@QAEMMH_N@Z`); no DAT_ name is involved in either row.
- Impl read by self: `step2-scratch-nextwave-b117/crate/src/m4_mid.rs:62-65`, `m3_mid.rs:220-223`
- PC: not touched. VM only. Work files only under `~/workspace/openfallout3/ra-97/`.

## 判定サマリ
| VA | Draft fn | Verdict |
|---|---|---|
| 007fb080 | `centred_7fb080` (m4_mid.rs) | **PASS** |
| 007fb0d0 | `centering_offset_7fb0d0` (m3_mid.rs) | **PASS** |

判定は値ではなく演算型のトレースによる（両行とも旧 f32 形と新形は値レベルで全入力一致しうるため、値テストだけでは判定不能 — 下記テストの sweep がその事実自体を実証している）。

---

## 1. 007fb080 — PASS

Canon (self-read):
```cpp
float CCounter::FUN_007fb080(float a, unsigned int b, bool flag)
{
    if (flag) return 0.0f;
    return ((float)v28() - (float)b * a) * 0.5;
}
```
`v28()` is declared `virtual unsigned int v28();`.

Draft:
```rust
pub fn centred_7fb080(a: f32, b: u32, flag: bool, value: &mut dyn FnMut() -> f32) -> f32 {
    if flag { return 0.0; }
    ((value() - b as f32 * a) as f64 * 0.5) as f32
}
```

Element trace:
1. Early return: canon `if (flag) return 0.0f;` ⇔ draft `if flag { return 0.0; }` — polarity same (flag=true), literal is f32 `0.0` by return-type inference = `0.0f`, seam/`v28()` not evaluated on this path in either. MATCH.
2. Seam value: canon `(float)v28()` — unsigned int result explicitly converted to float. Draft seam `value() -> f32` supplies exactly that post-conversion float value (the uint→float conversion itself lives in the seam abstraction, as framed in the brief). Type entering the subtraction: float/f32 in both. MATCH.
3. `(float)b`: canon converts `unsigned int b` to float, then `(float)b * a` is float×float=float (no double operand present). Draft `b as f32 * a`: `as` binds tighter than `*`, so `(b as f32) * a` is f32×f32=f32, operand order b-then-a same as canon. MATCH.
4. Subtraction: canon float − float = float. Draft f32 − f32 = f32, evaluated fully inside the parentheses before the `as f64` cast. MATCH — the inner arithmetic is NOT performed in double in either.
5. Final multiply: canon `* 0.5` — `0.5` is an unsuffixed literal = **double**; usual arithmetic conversions promote the float subtotal to double, multiply is double, result double. Draft `(inner as f64) * 0.5` — `0.5` inferred f64 from the f64 operand, multiply is f64×f64=f64. MATCH.
6. Return narrowing: canon return type `float` converts the double result to float. Draft outer `as f32` does the same narrowing, and it is the last operation. MATCH.
7. Evaluation structure order: seam → float multiply → float subtract → promote → double multiply → narrow. Identical in both. No extra/missing operation, no reordering, no short-circuit difference.

## 2. 007fb0d0 — PASS

Canon (self-read):
```cpp
float Centering907::FUN_007fb0d0(float value, unsigned int count, bool enabled)
{
    if (!enabled) return 0.0f;
    return (v2c() - count * value) / 2.0;
}
```
`v2c()` is declared `virtual unsigned int v2c();`.

Draft:
```rust
pub fn centering_offset_7fb0d0(value: f32, count: u32, enabled: bool, centre: &mut dyn FnMut() -> f32) -> f32 {
    if !enabled { return 0.0; }
    ((centre() - count as f32 * value) as f64 / 2.0) as f32
}
```

Element trace:
1. Early return: canon `if (!enabled) return 0.0f;` ⇔ draft `if !enabled { return 0.0; }` — polarity same (negated), f32 zero, seam/`v2c()` not evaluated on this path in either. MATCH.
2. Seam value: canon `v2c()` (unsigned int) enters `v2c() - …` where the other operand is float, so usual conversions convert it to float before the subtraction. Draft seam `centre() -> f32` supplies that post-conversion float value (same seam abstraction as row 1). Type entering subtraction: float/f32 in both. MATCH.
3. `count * value`: canon `unsigned int * float` → count converted to float, product is float×float=float. Draft `count as f32 * value` = `(count as f32) * value`, f32×f32=f32, operand order count-then-value same as canon. MATCH.
4. Subtraction: canon float − float = float. Draft f32 − f32 = f32, fully evaluated inside parentheses before `as f64`. MATCH — inner arithmetic is float in both, not double.
5. Final divide: canon `/ 2.0` — `2.0` unsuffixed = **double**; float subtotal promoted to double, division is double, result double. Draft `(inner as f64) / 2.0` — `2.0` inferred f64, division f64/f64=f64. MATCH. (Divide, not multiply-by-reciprocal, in both.)
6. Return narrowing: canon double → float on return. Draft outer `as f32` as the last operation. MATCH.
7. Evaluation structure order: seam → float multiply → float subtract → promote → double divide → narrow. Identical in both.

Note on value-indistinguishability (checked, not assumed): 0.5 / 2.0 are powers of two, so the f32 and f64 final steps agree in value on every input (including subnormal/inf/NaN, barring the shared NaN payload handling in the test harness's `same_f32`). This is why the verdict above rests on the type trace, and why the tests below are transcription guards, not the verdict basis.

---

## Tests (run by RA-97 itself, logs read by self)

Toolchain: cargo/rustc 1.99.1 (`~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` on PATH — first two attempts failed before any compilation: `cargo` not on default PATH (flock exit 69), then rustup shim with no default toolchain (exit 1); both are environment PATH issues, recorded here, no code/test impact).
Command (under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, dedicated `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-97/target`, deleted after the run):
- `cargo test --test vv88_tests` → **exit 0, 6 passed / 0 failed** — log: `~/workspace/openfallout3/ra-97/vv88_test.log`
  - vv88_007fb080_flag_returns_zero_and_skips_seam … ok
  - vv88_007fb080_matches_f64_reference … ok
  - vv88_007fb080_old_f32_form_value_indistinguishable … ok (200k xorshift bit-pattern sweep)
  - vv88_007fb0d0_disabled_returns_zero_and_skips_seam … ok
  - vv88_007fb0d0_matches_f64_reference … ok
  - vv88_007fb0d0_old_f32_form_value_indistinguishable … ok (200k sweep)
- Full crate `cargo test` → **exit 0, 36 passed / 0 failed total** (lib 0, b117_tests 20, vv86_tests 10, vv88_tests 6, doc 0) — log: `~/workspace/openfallout3/ra-97/full_test.log`

Role of these tests in the verdict: the f64-reference tests catch transcription/operand-order mistakes; the sweeps prove old vs new are value-indistinguishable, confirming a value-only verdict would be vacuous. The PASS verdicts themselves rest on the element type traces above.

## Holds / mismatches
None. No row held, no mismatch found.
