# S2-BATCH-CA-14 status — PC batch build/test + ledger flip, F3BLK-CA-14 (25 rows) — Improvement #20 snapshot trial

- Lane: S2-BATCH-CA-14. Target commit 2d8a9aad9b3c185537a2fefc5ff53f0744a49e43 on port/s2-w05 (A:\Project\openfo3-s2-w05).
- Build protocol: Improvement #20 — built from a `git archive` snapshot in A:\tmp\s2snap-w05 with own target dir A:\tmp\s2t-snap-w05, NOT the live worktree. CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via ssh-pc.sh.

## Pre-checks / wait
- Ledger-S026 baseline on arrival = 300 合格 (CA-13 flip not yet landed) → waited per protocol. After BATCH-CA-13 completed (~09:00 JST), own re-read = **325** — matches expected pre-flip count. Post-flip expected 350.
- UNPROVEN-MARKER GATE: grep of S2-RA-F3BLK-CA-14-STATUS.md → ONE hit: "shared disclosed seams settled in slices 1–13" in the Flip-ready line. RA explicitly re-judges each seam for these 25 rows with reasons (Standing seams section, all ✓, incl. binary proof 0x53-gate unreachable for all 25 names), verdicts 25/25 PASS. Judged NON-BLOCKING per protocol. No other hits. **GATE PASS.**

## Snapshot creation + verification (Improvement #20)
- On PC in A:\Project\openfo3-s2-w05: `git archive --format=tar -o A:\tmp\s2snap-ca14.tar 2d8a9aa…`, extracted fresh into A:\tmp\s2snap-w05 (dir created new; tar -xf exit 0).
- Verification method (three independent anchors):
  1. Archive tar SHA-256 = **5A3F88869DE2FAC049841B2E8C9666930BB3C93663E214BB08009C5B1E92A6FF** — identical to the RA lane's independently recorded hash for its own 2d8a9aa archive.
  2. Extracted `crates/fo3_ui/src/setting_collection.rs`: raw SHA-256 differs from `git show 2d8a9aa:…` output (2955AF2C…) only by CRLF (Windows tar extraction artifact, same as RA observed); after CR normalization the extracted file's SHA-256 = **2955AF2CA51F320321653A0B92ECBE87F48D856BC1C5F308323FF7E7AD0C81AB**, exactly equal to the `git show` hash AND to the implementation record's file hash.
  3. Content spot-check: FOURTEENTH_BLOCK_SETTINGS present (8 refs), FIFTEENTH refs = 0 — the snapshot is exactly the fourteenth block, no descendant content.
- Snapshot verified = commit 2d8a9aa tree (modulo CRLF line endings, which do not affect compilation).

## Build / test (in snapshot dir A:\tmp\s2snap-w05, target A:\tmp\s2t-snap-w05)
- `cargo check -p fo3_ui` → exit 0 (warnings only, pre-existing fo3_esm unused_mut class).
- `cargo test -p fo3_ui` → exit 0: lib 66 passed / 0 failed, golden_formulas 1/0, golden_real_data 2/0, doc-tests 0/0. **Total 69/0 — exactly the expected count for 2d8a9aa, no fold-forward reconciliation needed.** Logs: A:\tmp\s2-batch-ca14-check.log / A:\tmp\s2-batch-ca14-test.log on PC.

## HEAD-moved-during-run observation (for the Improvement #20 judgement)
- Live w05 worktree at run start: HEAD = 302cfb84e3370a5972de31bc84341bac273ddb55 (CA-15), tree DIRTY (lib.rs + setting_collection.rs modified — next slice being edited live).
- Mid-run: HEAD still 302cfb8. Post-run: HEAD = **70633b2d72a3dbca62cfcee366f3936c28c4be87** — HEAD MOVED during the run (a further commit landed while the snapshot build/test ran).
- Judgement input: under the old live-worktree protocol this movement (plus the dirty tree) would have made the run unattributable — exactly the CA-12 failure mode. Under #20 the evidence is unaffected: the built tree was the hash-verified archive of 2d8a9aa, and the test count came out at exactly the snapshot's expected 69/0. **Improvement #20 worked as designed on its first trial.**

## Telemetry (all nominal, no anomaly)
- Pre-run: RAM 31.0%, GPU 36.93°C / 0% util / 1079 MiB, A: 111.3 GB free, C: 32.4 GB free.
- Mid-run: RAM 28.3%, GPU 36.98°C / 0% / 1079 MiB, A: 111.2 GB, C: 32.4 GB.
- Post-run: RAM 29.5%, A: 111.0 GB, C: 32.4 GB.

## Ledger flip
- **FLIP DONE**: ledger-S026.tsv, exactly the 25 CA-14 rows flipped 関数がない未実装 → 合格, all 8 fields per row preserved, each row's pre-flip verdict asserted before writing. Pre-flip 合格 = **325**, post-flip 合格 = **350** (325 + 25 exactly).
- Flip list: 0x00ca7bc0, 0x00ca7c20, 0x00ca7c80, 0x00ca7ce0, 0x00ca7d40, 0x00ca7da0, 0x00ca7e00, 0x00ca7e60, 0x00ca7ec0, 0x00ca7f20, 0x00ca7f80, 0x00ca7fe0, 0x00ca8040, 0x00ca80a0, 0x00ca8100, 0x00ca8160, 0x00ca81c0, 0x00ca8220, 0x00ca8280, 0x00ca82e0, 0x00ca8340, 0x00ca83a0, 0x00ca8400, 0x00ca8460, 0x00ca84c0.
- No pushes, no GitHub writes (PC snapshot test run + VM ledger edit only). Lane DONE 2026-12-05 ~09:1x JST.
