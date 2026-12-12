# S2-BATCH-LOADSAVE-T2-3 — status

Lane: PC snapshot batch for Load/SaveBinary Tier-2 slice 3, audited commit afdd65c9ef14ae5535dee71e635083c8e32b882f, PC worktree A:\Project\openfo3-s2-w13.
Started 2026-12-05 09:42 JST.

## Pre-flight (VM, done)
- RA record: 3 PASS (00ad20a0 G072, 00abfb50 G073, 008a39f0 G074). CK record: CHECK-PASS, fo3_nif 50/0.
- UNPROVEN-MARKER GATE: scanned RA + CK + implementation (S2-W) records for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Only hit: "unproven" in RA's discussion of 008f7ea0 (G348) — a DO-NOT-FLIP row; scoped out per brief. GATE PASS for the 3 flip rows. Base-as-callback seam judged NON-BLOCKING by RA precedent.
- Ledger baselines verified from disk (own read): G072 = 91 合格, G073 = 1, G074 = 0 — all match coordinator baselines. Flip rows confirmed present with verdict 関数あるが中身が違う in each ledger.

## Running
- Telemetry pre-run: RAM free 22.1 / 31.9 GB (used ~31%, ≤85% OK); GPU 38°C; A: free 110.5 GB; C: free 32,091,103,232 bytes (~32.1 GB) — all ≥30 GB OK. Another lane's `cargo test -p fo3_esm` (PID 3088) running in a different tree — not in A:\tmp\s2snap-w13, so no snapshot-dir serialization conflict.
- Snapshot: worktree HEAD verified afdd65c9ef14ae5535dee71e635083c8e32b882f. Stale prior snapshot (09:28) wiped; fresh `git archive` of afdd65c extracted to A:\tmp\s2snap-w13 (378 files, matches RA count); ALL extracted files' mtimes reset to now; target dir A:\tmp\s2t-snap-w13 fresh.
- 09:46 JST: cargo check -p fo3_nif running (then cargo test -p fo3_nif), CARGO_BUILD_JOBS=3, logs A:\tmp\s2-batch-t2-3-check.log / -test.log, windowless via SSH session.

## PC snapshot build/test result
- cargo check -p fo3_nif: PASS (Finished dev profile in 9.89s; 1 pre-existing manifest warning re fo3_gamebryo_core dependency).
- cargo test -p fo3_nif: **50 passed / 0 failed**; doc-tests 0/0. TRIPWIRE PASS — count is 50, not the parent-baseline 47 (no stale binary), and all 3 new tests present and ok: boolean_key_load_reads_time_then_value_byte, psys_collider_load_reads_fields_then_three_epilogues, psys_sphere_emitter_load_reads_bound_radius_after_volume_chain.
- Telemetry post-run: RAM free 22.4 GB (healthy throughout).

## Ledger flips (ONLY these 3 rows; verdict field 5 only, all 8 fields preserved, verified from disk)
- ledger-G072.tsv: 00ad20a0 (NiPSysCollider Load) → 合格. Per-ledger count: 91 → **92**.
- ledger-G073.tsv: 00abfb50 (NiPSysSphereEmitter Load) → 合格. Per-ledger count: 1 → **2**.
- ledger-G074.tsv: 008a39f0 (BooleanKey Load) → 合格. Per-ledger count: 0 → **1**.
- NOT flipped (per brief): 00eb5410 (G068), 00c2cf90 (G072 — verified still 関数がない未実装), 00c430d0 (G347), 008f7ea0 (G348). No other ledger rows touched.

## Verdict: BATCH COMPLETE — snapshot 50/0, gate passed, 3 flips applied and verified.
