# S2-BATCH-LOADSAVE-T2-2 — status (COMPLETE)

Lane: PC snapshot batch for Load/Save Tier-2 slice 2, commit b893cd4c025568a4791dc7001d549c131fe9fd92.
No tool result flagged.

## Snapshot protocol (with mtime hardening)
- Snapshot: git archive of b893cd4 from A:\Project\openfo3-s2-w13 extracted into A:\tmp\s2snap-w13, target A:\tmp\s2t-snap-w13 — live w13 worktree never built.
- Archive tar: SHA-256 F6165817A01855765D496DF14031A3AF33066FFC4CB04A92229EB069E38CB2FA, 10,209,280 bytes — matches CK-recorded value exactly. 378 files extracted.
- MTIME HARDENING DONE: after extraction, ALL extracted files' LastWriteTime reset to now (sample Cargo.toml = 2026-12-05T09:28:08+09:00) before building.

## Telemetry
- Before: RAM 28.2% used (≤85% line OK), GPU 37°C, A: 110.7 GB free, C: 32.4 GB free (both ≥30 GB).
- Mid-run (before cargo check): RAM 28.5%.
- After: RAM 29.0%, A: 110.7 GB, C: 32.4 GB, GPU 37°C.

## Build/test (PC, windowless, cargo C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=3)
- `cargo check -p fo3_nif`: PASS (CHECK_EXIT=0).
- `cargo test -p fo3_nif`: PASS (TEST_EXIT=0) — **47 passed / 0 failed** (lib 47, doc 0). Exact expected count; NOT the 39 stale-binary signature.

## Unproven-marker gate
- Grep over the whole T2-2 verification record (W implementation status S2-W-LOADSAVE-T2-2-STATUS.md + RA status S2-RA-LOADSAVE-T2-2-STATUS.md + CK status) for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named — ZERO matches. Gate clear.

## Ledger flips (verdict field only, all 8 fields preserved per row; verified from disk post-flip, all rows still 8 fields)
- ledger-G060.tsv: pre 合格=22 (matches coordinator baseline) → post 合格=26. Flipped: 008cbc10, 008d0540, 008d1ca0, 008d1d80.
- ledger-G067.tsv: pre 合格=139 (matches coordinator baseline) → post 合格=143. Flipped: 0083baa0, 00849c40, 00851810, 00851850.
(Only this lane's flip list + pre/post counts per ledger recorded, per Improvement #13 — no cumulative total.)
