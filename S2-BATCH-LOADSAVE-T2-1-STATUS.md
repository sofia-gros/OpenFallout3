# S2-BATCH-LOADSAVE-T2-1 — PC snapshot batch status — COMPLETE

Lane: S2-BATCH-LOADSAVE-T2-1, PC snapshot batch for Load/Save Tier-2 slice 1, commit 268bfb6702809e193cc30b52dd683d3ad537ad93, worktree A:\Project\openfo3-s2-w13, snapshot A:\tmp\s2snap-w13 / target A:\tmp\s2t-snap-w13. Local only, no pushes.

## Telemetry
- BEFORE: RAM used 28.8% (≤85% line OK), GPU temp ~38C, A: free 110.8 GB, C: free 32.4 GB (both ≥30 GB OK).
- MID-RUN (before cargo test): RAM used 28.5%, GPU temp ~39C, A: free 110.8 GB, C: free 32.4 GB. All within limits.

## Snapshot protocol (Improvement #20 + mtime hardening)
- git archive of 268bfb6702809e193cc30b52dd683d3ad537ad93 from A:\Project\openfo3-s2-w13 (HEAD confirmed = 268bfb6) → A:\tmp\s2snap-w13.tar: SHA-256 BF703426497568EB3D877BD0665BCF4BB7DE6235B31D2C819B8AD8D51D17C132, 10,188,800 bytes — MATCHES CK-LOADSAVE-T2-1 record.
- Extracted into A:\tmp\s2snap-w13 (NEVER the live w13 worktree). MANDATORY mtime reset applied: ALL extracted files' LastWriteTime reset to now before building.
- cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh, CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w13.

## Build / test (snapshot)
- `cargo check -p fo3_nif`: PASS (CHECK_EXIT=0; only pre-existing unused-dependency warning for fo3_gamebryo_core).
- `cargo test -p fo3_nif`: **39 passed / 0 failed** (TEST_EXIT=0; doc-tests 0/0). EXACT expected count — NOT the 31 stale-binary signature; fo3_nif visibly recompiled in the snapshot, confirming the mtime hardening worked.

## UNPROVEN-MARKER GATE
- Grep of the whole T2-1 verification record (S2-W-LOADSAVE-T2-1 implementation status + S2-RA-LOADSAVE-T2-1 RA status, CK status also checked) for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named — ZERO hits. Gate PASS, no blocking seams.

## Ledger flip (ledger-G060 only, Improvement #13/#18)
- Pre-edit own read: 合格 count = **14** — matches coordinator baseline 14.
- Flipped ONLY the 8 RA-PASS rows, verdict field only, all 8 fields preserved per row:
  - 008b18f0 (関数がない未実装 → 合格)
  - 008b7450 (関数あるが中身が違う → 合格)
  - 008b74e0 (関数がない未実装 → 合格)
  - 008baaf0 (関数がない未実装 → 合格)
  - 008cb030 (関数がない未実装 → 合格)
  - 008cb560 (関数がない未実装 → 合格)
  - 008cb7f0 (関数がない未実装 → 合格)
  - 008cbb80 (関数がない未実装 → 合格)
- 008cab10 NOT flipped (verified still 関数がない未実装), per RA adjudication.
- Post-flip count verified from disk: 合格 = **22** (14 → 22 exactly).

Result: **BATCH COMPLETE — 8/8 rows flipped, ledger-G060 14 → 22.**
