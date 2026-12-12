# S2-BATCH-LOADSAVE-T1-3 — status (COMPLETE)

Lane: PC batch build/test + ledger flips, Load/SaveBinary Tier-1 slice 3.

## HEAD built
- Worktree A:\Project\openfo3-s2-w13, branch port/s2-w13.
- HEAD re-verified immediately before the run: **ecc88e82b7911aa9c08fef95c1bc798731f59a83**, tree clean.
- No cargo/rustc process was running against w13 at check time.
- FIX-LOADSAVE-DUP had NOT landed (no descendant commit; its status file
  does not exist yet) — FOLD-FORWARD not needed; built ecc88e8 itself.

## Telemetry (PC, windowless via ssh-pc.sh)
- Before: RAM free 23.1 / 31.9 GB; GPU 37.32 °C, 0 % util; A: free 112 GB; C: free 32.4 GB.
- Mid-run (after tests): RAM free 23.1 GB. No anomalies.

## Build / test (PC, cargo = C:\Users\metal\.cargo\bin\cargo.exe,
## CARGO_TARGET_DIR=A:\tmp\s2t-w13, CARGO_BUILD_JOBS=3)
- `cargo check -p fo3_nif`: exit 0 (1 pre-existing manifest warning:
  unused dependency fo3_gamebryo_core — not a failure).
- `cargo test -p fo3_nif` (full crate): **32 passed / 0 failed** (lib
  unittests) + doc-tests 0/0. Exit 0.
- Reconciles exactly with S2-CK-LOADSAVE-T1-3 (32/0 @ ecc88e8).

## UNPROVEN-MARKER GATE
- Grep of S2-RA-LOADSAVE-T1-3-STATUS.md for unproven / modelled /
  modeled / disclosed / not element-proven / spot-check only /
  recorded-not-claimed / residual risk / could not be isolated /
  not isolated / risk named: **0 hits**. Gate PASS.
- RA seams are explicitly judged NON-BLOCKING with reasons (base/epilogue
  callbacks, volume-emitter chaining, NiTransform array reads) — do not block.
- Row 00abbc00 (G349) EXCLUDED per brief (proven ledger mismap, arbitration
  pending) — verified NOT flipped (still 関数がない未実装).

## Flips (verdict → 合格, all 8 fields preserved per row)
- ledger-G069.tsv: 008515e0 — pre 155 → post **156** ✓ (matches coordinator baseline)
- ledger-G072.tsv: 00abf740, 00abfea0, 00ac9be0, 00acc8e0 — pre 87 → post **91** ✓
- ledger-G073.tsv: 00ac6210 — pre 0 → post **1** ✓
- Total flipped this batch: 6 rows. (Per Improvement #13, no cumulative total recorded.)
