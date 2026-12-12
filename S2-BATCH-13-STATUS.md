# S2-BATCH-13 STATUS — PC build/test-only batch (slot: IMGCONVERT fix)

Lane: S2-BATCH-13-IMGCONVERT (PC build/test only; NO code changes,
no re-audit, no commits, no pushes). CARGO_BUILD_JOBS=5, cargo =
C:\Users\metal\.cargo\bin\cargo.exe, private CARGO_TARGET_DIR=
A:\tmp\s2t-w30. Script staged ASCII-only at
A:\Project\openfo3-re\staging\s2-batch13-run.ps1 (SHA-256
34fadba4bb60ad07701c5f3b5ef4921a1a715d88d5caab8a311f1dbf887fc0ba,
verified identical on PC); main log
A:\Project\openfo3-re\staging\s2-batch13-log.txt; per-crate logs
s2-batch13-check-fo3_render.log / s2-batch13-test-fo3_render.log
in the same staging folder.

## Telemetry (overnight safety mode)

- BEFORE first build: memory used 27.1%, commit charge
  12,822,249,472 / 35,352,170,496 bytes, CPU load 2.6%, GPU temp
  36.48 C / util 0% / power [N/A] / 1061 MiB (nvidia-smi), disk
  A: 102.56 GB / C: 32.63 GB (floor 30 GB each — OK).
- END: memory used 27.5%, commit 12,831,035,392 bytes, CPU load
  1.6%, GPU temp 36.79 C / util 0% / 1061 MiB, disk A: 102.54 GB /
  C: 32.63 GB.
- No ANOMALY (no WHEA / driver reset / odd job death observed).

## Item — IMGCONVERT fix (w30 @ e9cf7ad, crate fo3_render)

- HEAD verified: e9cf7ad2231ec81d9f5611c20bd92280b8f0bf9f, branch
  port/s2-w30, tree clean (git status --porcelain = 0 entries).
- Records on file before this run: scoped re-audit
  S2-RA-IMGCONVERT-FIX — items 1–7 and 9 PASS; item 8 PASS except
  the per-face offset stride sub-element (UNPROVEN); certified
  flip scope = 45 of the 52 reverted G067 rows. VM cargo-check
  PASS S2-CK-IMGCONVERT-FIX at this HEAD.
- `cargo check -p fo3_render` exit **0** (13 pre-existing
  fo3_render lib warnings, incl. the 5 known image_convert.rs
  style warnings: unused_parens ×2, unused_assignments ×3; plus
  1 manifest warning for unused dependency pollster).
- `cargo test -p fo3_render` exit **0** — **42 passed / 0 failed /
  1 ignored** (41 lib unit tests + 1 shadow_stability integration
  test; doc-tests 0 passed / 1 ignored). Test log shows a genuine
  `Compiling fo3_render v0.1.0 (A:\Project\openfo3-s2-w30\crates\fo3_render)`.
- **Result: full PASS.**

## Flips (both flip conditions on record for every row below)

**FLIPPED 45 rows to verified-PASS** — copied verbatim from the
flip-scope list in S2-RA-IMGCONVERT-FIX-STATUS.md:

- niddsreader.cpp (18): 00856f40, 00856f60, 00856f80, 00856ff0,
  008570a0, 00858370, 008583b0, 008583f0, 00858460, 008584d0,
  00858550, 008585a0, 00858600, 00858640, 00858be0, 00859020,
  008592f0, 00859310.
- nidevimageconverter.cpp (27): 00841fd0, 00842010, 00842040,
  00842170, 00842260, 008423a0, 008424d0, 008426a0, 008426e0,
  00842ce0, 00842d90, 00842fc0, 00843100, 00843290, 00843620,
  008438a0, 008439e0, 00843cb0, 00843fa0, 008441c0, 00844500,
  008445e0, 00844850, 00845570, 008457b0, 008457c0, 00845940.

**NOT flipped (stay pending):** the 7 rows depending on the
UNPROVEN per-face offset stride sub-element of item 8 —
00857670, 00857b00, 00857f90, 00842720, 00842c30, 00844970,
00844be0. They flip only when the GetPixels accessor body or an
equivalent binary call-site trace proves the face-offset
computation (canon allocation stride is align4(total_level_bytes);
the port uses the unaligned total).

## Totals

- Batch flips: **45 PASS rows**.
- Step-2 PASS flips: the live totals line in STEP2-STATUS.md was
  read at flip time (Improvement #3 — the brief carried no trusted
  number). It had advanced while this batch ran: 483 at lane start
  → **575 standing** at flip time (the completed S2-RR re-flips,
  +105 over the 470 post-revert base, landed in between).
  575 + 45 = **620**. Remaining = 29,907 − 620 = **29,287**.
- STEP2-STATUS.md totals line + IMGCONVERT per-file entry updated.
  PC slot released.
