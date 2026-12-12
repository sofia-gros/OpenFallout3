# S2-V-BARTER status — verification of S2-W1-BARTER commit 059debd (w05)

- Lane: S2-V-BARTER, verification semaphore slot 2 of 3. Worktree
  A:\Project\openfo3-s2-w05, branch port/s2-w05, commit
  059debde0aad098d3d9e7b3911a1588c0cbc99cf (verified via git log/show on
  the PC; tree clean). Target: crates/fo3_ui/src/barter.rs
  merchant_buy_factor / merchant_sell_factor, ledger-S011.tsv rows
  102-103 (canon 0x00585530 buy / 0x005855b0 sell).
- PC disk before build: A: 129.63 GB free / C: 32.66 GB free (floor
  30 GB each — OK).

## 1. Independent element re-audit (done FIRST) — PASS, all elements

Canon sources: ledger-S011.tsv canon traces + f3_decomp bodies in
src/f3staging/f3blk_00580000_o2.cpp (buy line 6925, sell line 5904),
read directly. Committed diff (git show 059debd) compared element by
element:

Buy (0x00585530), canon:
`capped = DAT_00dba730 < input ? DAT_00dba730 : input` (double 100.0);
`value = (float)(base - sqrt(DAT_00db8b00 - capped) * DAT_00f612e4 -
((level-50)/10) * (double)DAT_00f61320)`; `return value * DAT_00dcf568`.
- Cap form/type: port `if skill as f64 > 100.0 { 100.0 } else { skill as
  f64 }` — f64 min-cap, equivalent for all i32 inputs. MATCH.
- sqrt placement: port `(200.0 - capped).sqrt()` in f64, inside the
  composed value, multiplied by fBarterBuyMult. MATCH.
- GMST term order/signs: port `base - sqrt*BuyMult - disp*DispBase`,
  base = fBarterBuyBase as f64. MATCH (canon DAT_00f612cc = BuyBase,
  DAT_00f612e4 = BuyMult, DAT_00f61320 = DispBase).
- Disposition term: `disp_term = (disposition - 50) / 10` i32 truncating
  division, cast to f64 after. MATCH (canon `((level-50)/10)` int div).
- f32 cast BEFORE the x0.01: port casts the composed f64 value `as f32`,
  then `(value as f64 * 0.01) as f32` — canon value is float, multiplied
  by the double 0.01, result returned as float. MATCH.
- No truncation: conv::ftol_trunc removed from both functions. MATCH.

Sell (0x005855b0), canon step order: cap t in f64 -> t = 200.0 - t ->
t = sqrt(t) -> t *= (double)SellMult -> t += (double)SellBase ->
t += (double)((b-50)/10) * (double)DispBase -> f = (float)t ->
f = (float)((double)f * 0.01) -> return f.
- Port performs exactly these steps in exactly this order, all in f64,
  with the same single f32 cast of t before the x0.01 (in f64, result
  cast to f32). Cap form, sqrt placement, GMST order/signs
  (DAT_00f612f0 = SellMult, DAT_00f612d8 = SellBase, DAT_00f61320 =
  DispBase), disposition integer division — all MATCH. No truncation.

Hand-checks against the implementation lane's expectations:
buy(0,50) = 0.01*(1.55 - sqrt(200)*(-0.45)) = 0.07913961;
buy(100,50) = 0.01*(1.55 - 10*(-0.45)) = 0.0605;
sell(0,50) = 0.01*(sqrt(200)*0.45 + 0.45) = 0.06813961. All confirmed.

Re-audit verdict: PASS (no element mismatch in either function).

## 2. Scoped build+test (PC, windowless) — check PASS, test FAIL

- Script: A:\Project\openfo3-re\staging\verify-barter-w05.ps1
  (ASCII-only, SHA-256 verified after scp:
  7f1dee1737396c05ad7978878f00c9c38825706c06af1daaae0478e6f47a7b71).
  Log: A:\Project\openfo3-re\staging\s2v-barter-log.txt.
  Env: CARGO_TARGET_DIR=A:\tmp\s2t-w05 (private), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree openfo3-s2-w05.
- `cargo check -p fo3_ui`: PASS (CHECK_EXIT=0; only pre-existing fo3_esm
  warnings: unused import, unused mut).
- `cargo test -p fo3_ui`: TEST_EXIT=101.
  - Unit tests (src/lib.rs): 33 passed / 0 failed — including
    barter::tests::merchant_factors_follow_listing with the canon
    expectations (0.07913961 / 0.0605 / 0.06813961) and
    branch_b_caps_at_value_and_gold.
  - Integration test golden_formulas_differential: FAILED, verbatim:
    "thread 'golden_formulas_differential' panicked at
    crates\fo3_ui\tests\golden_formulas.rs:123:17:
    merchant_buy(0,-50) = 0.22913961" (test result: FAILED. 0 passed;
    1 failed).

## Failure analysis (precise)

- The failing assertion is NOT a code defect. The port's output
  merchant_buy(0,-50) = 0.22913961 is exactly the canon value:
  disp_term(-50) = -10; 0.01 * (1.55 - sqrt(200)*(-0.45) - (-10)*1.5)
  = 0.01 * 22.913961 = 0.22913961.
- The expectation comes from the pre-existing data file
  crates/fo3_ui/tests/golden_formulas.tsv (Phase 11c, commit 382465c;
  NOT touched by 059debd). Its merchant_buy / merchant_sell rows encode
  the OLD divergent formula with no sqrt and the ftol truncation, e.g.
  merchant_buy(0,50) = 0.9155 (the pre-fix port value) and
  merchant_buy(0,-50) = 1.0655, merchant_sell(0,50) =
  0.9045000000000001 — i.e. the very values ledger-S011 rows 102-103
  classify as divergent. The TSV was generated (golden_gen.py) from the
  same false "listing" the old port comment claimed.
- Consequence: with the canon code in place, every merchant_buy /
  merchant_sell row of that TSV disagrees; the differential stops at
  the first merchant row. The barter code cannot pass this test until
  the TSV is regenerated from the canon bodies. Regenerating the TSV /
  fixing the test is outside this verification lane's mandate (do NOT
  fix code myself); it is follow-up work for the coordinator.

## Outcome

- NOT flipped to verified-PASS in STEP2-STATUS.md (protocol: either
  half failing blocks the flip). The two S011 barter rows remain
  classified divergent pending a re-run of `cargo test -p fo3_ui` after
  the golden TSV merchant rows are regenerated to canon.
- Code itself: re-audit PASS, cargo check PASS, all 33 unit tests PASS
  (barter canon expectations confirmed by the test run).
