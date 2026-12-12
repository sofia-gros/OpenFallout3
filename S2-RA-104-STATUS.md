# S2-RA-104 STATUS — VV-91 修正62行の独立再照合 (f3blk_00680000_o2)

開始: 2026-12-07 23:33 JST
方法: 正典本文 (f3_decomp/src/f3staging/f3blk_00680000_o2.cpp) を ra-104/canon/<addr>.txt に
行別抽出し自分の要素トレースで照合。精度行は Fallout3_ref.exe を objdump で裏取り。
テストは自前実行 (flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除)。
判定: ra-104/verdicts.tsv

## 進捗
- 正典62行分を抽出済み。バイナリ裏取り: 006862f0 (fildl+f64 fmull 0xdb8c48+fistpll 切替) と
  006843b0 (fmull f64→fstps 格納点、Maximum の fcom 経路で NaN 保持) を実測確認。
- 判定作業中。

## Final tallies (2026-12-07, RA-104 complete)

- PASS: 37 / MISMATCH: 24 / 保留 (hold): 1 — total 62 rows. Full per-row element basis in ra-104/verdicts.tsv.
- HOLD: 006969b0 only — all elements pass except the gamepad-gate seam input `gamepad_ok` has no written definition; canon gate is `if (DAT_01075b28 && !DAT_01075cac && !flag105) return;`. Fix spec in verdicts.tsv.

## My own test runs (flock, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR under ra-104/, deleted after; logs in ra-104/logs/)

- reatk_b1_680000: 56 passed, 0 failed
- reatk_b1_680000a: 79 passed, 0 failed
- reatk_b1_680000b: 82 passed, 0 failed
- reatk_b1_680000c: 35 passed, 0 failed
- reatk_b1_680000d: 32 passed, 0 failed
- reatk_b1_680000d2: 18 passed, 0 failed
- nextwave_b116: 43 passed, 0 failed
- vm-drafts/BASE fo3_viewer (pipboy filter): 6 passed, 0 failed (51 filtered out)
- Total: 351 passed, 0 failed. NOTE: every suite passes even on the 24 MISMATCH rows — the tests were fitted to VV-78's specs / the implementations and do not discriminate the canon divergences (clearest case: anim_update_gates passes with the wrongly-nested 00698310 implementation; its pre-VV-91 expectation was the canon-correct one and should be restored).

## Numeric discrimination checks (verified by me, Python f32/f64 exact)

- 0068a510 raw=16777217: canon (fildl-exact, f64 mul, single f32 store) = 0.024543695151805878; draft ((raw as f32) first) = 0.02454369328916073. Differ.
- 0068f0d0 hit_chance=0.29f32: canon double product trunc = 28; draft f32 product = 29. Differ.
- 006843b0/00697410/006995d0: constant 2.3283064365386963e-10 is exactly 2^-32 in f64, so the draft's (rand as f32) pre-rounding is value-identical for every u32 — PASS stands.

## VV-91 regressions (rows correct before VV-91, broken by it)

006811b0 (zeroing wrongly nested), 00698310 (calls wrongly nested + anim_update_gates test fitted to it), 00699d80 (everything wrongly nested under tile_present), 00699dc0 (destination apply wrongly nested under related), 0069e4e0 (tail wrongly wrapped in flag), 0068f570 (fabricated boundX>=1.0 early return).

## Class warning

VV-78 systematically misread compact decompiled bodies: `if (cond) single-statement; following…` was reported as "everything inside the if", and VV-91 implemented those specs faithfully. Canon text + binary disassembly together are the evidence; the binary governs on conflict. Other VV-78-classified files should be re-checked for the same misread pattern before their fixes are trusted.
