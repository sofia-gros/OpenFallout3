# S2-W1-BARTER-GOLDENFIX-2 status — fix golden_gen.py merchant derivation + regenerate 54 price rows

- Lane: S2-W1-BARTER-GOLDENFIX-2 (test-data fix only, NO code changes, NO
  builds/tests). Worktree A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base commit: 5251671 (GOLDENFIX merchant-row regeneration). Coordinator
  approval for both items recorded in STEP2-STATUS.md (same defect class:
  test data encoding the old divergent merchant formula).
- Commits (local only, tree clean after):
  - **cfe69d88e6c51c7f259866c1cd3f7f1e1efb1a5c** — "test data - fix
    golden_gen.py merchant factors to canon (S011 rows 102-103)"
    (crates/fo3_ui/tests/golden_gen.py, 32 insertions / 13 deletions)
  - **42410c3b83e82a81a8deb83fc2c87811d0a0ebf8** — "test data - regenerate
    54 price mode-2 golden rows from canon merchant factors"
    (crates/fo3_ui/tests/golden_formulas.tsv, 54 insertions / 54 deletions)

## 1. Generator fix (crates/fo3_ui/tests/golden_gen.py)

Replaced the old merchant derivation (ftol_trunc(200 - capped), no sqrt,
plain f64 GMST) in merchant_buy_factor / merchant_sell_factor with the
canon derivation exactly as the verified barter.rs implements it
(ledger-S011.tsv rows 102-103; predecessor's regen_merchant.py used as the
verified reference implementation):

- Added helpers `f32(x)` (round a Python float to the nearest f32 value
  via struct pack/unpack) and `disp_term(disp)` ((disp-50)/10 with C
  integer division, truncate toward zero — same expression as before,
  factored out).
- Buy: capped = skill > 100 ? 100.0 : skill (f64);
  value = (f32)(f32(BuyBase) - sqrt(200 - capped) * f32(BuyMult)
  - disp_term * f32(DispBase)); result = (f32)((f64)value * 0.01).
- Sell: steps in f64 with f32-widened GMST: t = 200 - capped;
  t = sqrt(t); t *= f32(SellMult); t += f32(SellBase);
  t += disp_term * f32(DispBase); f = (f32)t;
  result = (f32)((f64)f * 0.01).
- ftol_trunc is no longer used by either merchant function (it remains
  in the file for force_lock_chance / round_price, which are separate
  canon functions). CRLF line endings of the file preserved.

Verification (local, scratch step2-scratch-barter-goldenfix2/):
- The fixed generator's merchant functions reproduce the current TSV's
  98 merchant rows EXACTLY (repr string equality, 98/98, 0 mismatches)
  and agree value-for-value with regen_merchant.py on the whole grid.
- Running the fixed generator standalone (no Data arg) emits a
  golden_formulas.tsv identical to the regenerated TSV below (modulo
  line endings) — the generator is now self-consistent with the data.

## 2. Price-row regeneration (crates/fo3_ui/tests/golden_formulas.tsv)

All 243 price rows recomputed with the fixed generator's own
barter_price() composition (mode 1 -> merchant_buy_factor, mode 2 ->
merchant_sell_factor, cond_raw 100.0 as in the generator's main):

- **54 rows changed, all mode 2** — exactly the predecessor lane's list
  (S2-W1-BARTER-GOLDENFIX-STATUS.md), same lines, same old -> new values.
  Spot values: line 579 price(10.0, mode 2, skill 0, disp 0, gold 40)
  8.0 -> 0.0; line 661 (100.0, skill 0, disp 0, gold 100000)
  83.0 -> 0.0; line 666 (100.0, skill 0, disp 100, gold 40)
  40.0 -> 14.0; line 745 (250.0, skill 0, disp 50, gold 100000)
  226.0 -> 17.0; line 766 (250.0, skill 100, disp 100, gold 100000)
  132.0 -> 31.0.
- **Mode-1 invariance: PASS** — 0 of the mode-1 rows changed (the mandate's
  stop condition was not triggered).
- Byte-identity: byte-wise diff of old vs new TSV = exactly 54 differing
  lines, all `price` rows; every non-merchant, non-price row (and every
  merchant and mode-0/mode-1 price row) byte-identical; CRLF endings
  preserved. Old TSV SHA-256 ef0734f6c1bcccc800de20e377c88f9d07f9cd51cc1e1d4c326bd4b127159e68
  (unchanged from GOLDENFIX), new TSV SHA-256
  fc0e82445651ffdc254e5cecd7444db9e4a5bb1ab6876f759f319346adef516b
  (verified on the PC after scp; generator SHA-256 on PC
  1f4af0cab1df5486030bf449da47ff7f89f8a2204be5e79906634a193b38f9de,
  matching the staged file).

## Outcome

- Both approved items done. No builds/tests run (per lane mandate).
- The BARTER re-run verification (cargo test -p fo3_ui on w05) is now
  ready: merchant rows and all price rows now encode canon, so the
  golden differential is expected to pass in full.
- Scratch: ~/workspace/openfallout3/step2-scratch-barter-goldenfix2/
  (fix_gen.py, regen_price.py, before/after copies of both files).
