# S2-V-BARTER-RERUN status — verification of w05 stack 059debd + 5251671 + cfe69d8 + 42410c3

- Lane: S2-V-BARTER-RERUN (verification only, NO code fixes, NO commits).
  Worktree A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD **42410c3**
  (verified via git log on PC: 42410c3 on cfe69d8 on 5251671 on 059debd on
  2413b32; tree clean). PC disk before build: A: 133,464,309,760 B free
  (~124 GB) / C: 35,071,062,016 B free (~32.7 GB) — floor 30 GB OK.

## 1. Independent element re-audit (done FIRST)

### Item 1 — barter.rs merchant factors vs ledger-S011 rows 102–103: PASS
Read the full committed barter.rs (HEAD) and the stack diff:
- Buy (00585530): `capped = skill as f64 > 100.0 ? 100.0 : skill as f64`;
  value = (f32)(BuyBase_f64 − sqrt(200.0 − capped) × BuyMult_f64 −
  disp_term × DispBase_f64) — sqrt restored, canon operand order
  (200.0 − capped), all composition in f64, single f32 cast of the composed
  value BEFORE the ×0.01, result (f32)((f64)value × 0.01). MATCH.
- Sell (005855b0): canon step order exactly — cap (f64) → t = 200.0 − t →
  t = sqrt(t) → t ×= SellMult → t += SellBase → t += disp_term × DispBase →
  f = (f32)t → (f32)((f64)f × 0.01). MATCH.
- ftol truncation: ABSENT from both merchant functions (conv::ftol_trunc
  remains only in round_price, a separate canon function). MATCH.
- price() composition (barter_price): UNCHANGED in the stack diff — the
  only barter.rs test-line change is the branch-B expectation 40.0 → 5.0.
  Branch A = buy factor × value → round_price → floor at value; branch B =
  sell factor × value → condition_adjusted_value → round_price → caps at
  value and merchant gold; final ≤0 → 0. Same as the verified form. MATCH.

### Item 2 — regenerated TSV rows, INDEPENDENT recomputation: PASS
Scratch script /tmp/recompute_barter.py written from the ledger-S011 canon
traces directly (does NOT import or call golden_gen.py; GMST live values
BuyBase 1.55 / SellBase 0.45 / BuyMult −0.45 / SellMult 0.45 / DispBase 1.5
as f32 widened to f64; cond GMSTs for the price composition):
- **Merchant rows: 98/98 exact repr match** (all rows, not just a sample).
- **Price rows: 243/243 exact match** (all modes; cond_raw = 100.0 per the
  generator grid), including all 54 regenerated mode-2 rows.
- Sample spanning the extremes (mine = TSV = generator):
  buy(0,−50)=0.22913961112499237; sell(0,−50)=−0.08186039328575134;
  buy(0,50)=0.07913961261510849; sell(100,50)=0.0494999997317791;
  buy(120,100)=−0.014500001445412636; sell(120,−50)=−0.10050000250339508;
  buy(25,100)=2.940244485216681e-05; sell(50,0)=−0.015386482700705528;
  price mode-2 spots: line 579 (10.0,s0,d0,g40)=0.0, line 661
  (100.0,s0,d0,g100000)=0.0, line 666 (100.0,s0,d100,g40)=14.0,
  line 745 (250.0,s0,d50,g100000)=17.0, line 766 (250.0,s100,d100,
  g100000)=31.0 — all agree with the GOLDENFIX-2 lane's listed values.
- TSV SHA-256 on PC: FC0E82445651FFDC254E5CECD7444DB9E4A5BB1AB6876F759F319346ADEF516B
  — matches the GOLDENFIX-2 record.

### Item 3 — diff scope: PASS
`git diff 2413b32..HEAD --numstat`: ONLY 3 files —
crates/fo3_ui/src/barter.rs (45/32), crates/fo3_ui/tests/golden_formulas.tsv
(152/152), crates/fo3_ui/tests/golden_gen.py (32/13). Line-wise old→new TSV
diff = exactly 152 differing lines: 49 merchant_buy + 49 merchant_sell +
54 price, **all 54 price changes are mode 2; mode-0 changed 0, mode-1
changed 0 → mode-1 price rows byte-identical to the pre-fix TSV.** PASS.

### Item 4 — naming rule: **FAIL (2 lines)**
Added lines in the stack diff were grepped for FUN_/DAT_/Cls_:
- barter.rs added lines: CLEAN (the rewritten sections removed the old
  FUN_ references). TSV: 0 identifiers.
- **golden_gen.py (commit cfe69d8) added lines contain decompiler
  identifiers in 2 docstrings:**
  - `"""FUN_00585530 (canon, ledger-S011 row 102): GMST inputs are f32 values …`
  - `"""FUN_005855b0 (canon, ledger-S011 row 103): steps in f64 with GMST …`
  These are new text written by GOLDENFIX-2 that retained the decompiler
  identifiers, contrary to the naming rule (descriptive names only;
  decompiler identifiers never enter port code/comments — cf. NAMING-A,
  which renamed exactly these .py docstrings in its tree). All other
  FUN_ occurrences in golden_gen.py are pre-existing unchanged lines,
  not in this stack's diff.

## 2. Scoped build+test (PC, windowless) — PASS
Env: CARGO_TARGET_DIR=A:\tmp\s2t-w05 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree openfo3-s2-w05.
- `cargo check -p fo3_ui`: PASS (CHECK_EXIT=0; only pre-existing fo3_esm
  warnings).
- `cargo test -p fo3_ui`: PASS (TEST_EXIT=0) — **36 passed / 0 failed**:
  unit 33/33, golden_formulas_differential 1/1 (the previously failing
  differential now passes in full), golden_real_data 2/2, doc 0.

## Verdict: NOT flipped (one re-audit element fails)
Protocol: PASS only if re-audit matches AND all tests pass. Items 1–3
PASS and build+test PASS 36/36, but item 4 (naming) FAILS on the 2
golden_gen.py docstring lines above. The S011 barter rows therefore stay
中身が違う in STEP2-STATUS.md — NOT flipped to verified-PASS.
Fix needed (trivial, coordinator lane): rewrite those 2 docstrings in
crates/fo3_ui/tests/golden_gen.py to descriptive names (e.g. "merchant
buy factor (canon, ledger-S011 row 102)"), no code or TSV change; the
docstring-only change cannot affect the Rust tests, but a short
confirmation re-run of `cargo test -p fo3_ui` should accompany the flip.

## Note on the brief's row reference
The brief said to flip "S011 006de2a0 divergent + price rows": no row
006de2a0 exists in ledger-S011.tsv or any status file (grep-verified).
The barter rows are S011 rows 102–103 (00585530 / 005855b0); the price
rows are golden-TSV data rows, not ledger rows. Coordinator to confirm
the intended flip targets when the naming fix lands.
