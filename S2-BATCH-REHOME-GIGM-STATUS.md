# S2-BATCH-REHOME-GIGM — Status

Lane: S2-BATCH-REHOME-GIGM (PC batch, RECORD-ONLY re-point of 27 already-flipped rows; NO new flips, NO census change, NO ledger edits)
Started: 2026-12-05 17:40 JST
Basis commit: 4c289f33e144bd493e3d6dca9d2582d3415a5fff (port/s2-w36, int6 lineage @ 23d1ba9)
Evidence on record: IMPL S2-REHOME-GIGM-STATUS.md (27 rows implemented, 23 new tests), RA S2-RA-REHOME-GIGM-STATUS.md (PASS 27/27), CK S2-CK-REHOME-GIGM-STATUS.md (PASS, cargo check exit 0, extra_data.rs blob 65bd1956dc8a220bd6a6469e63abc186a31f8553)

## Stages
- [x] Stage 1: verify 27 rows are 合格 in canonical ledger-S001.tsv (field 5) + pre-count = 312 — DONE 17:41: all 27 lines VA-match IMPL record AND field 5 = 合格; total 合格 = 312 (844 lines incl. header). STAY rows 300/536/781 also 合格 (info only).
- [ ] Stage 2: PC snapshot build (git archive -o of 4c289f3 → A:\tmp\s2snap-w36, target A:\tmp\s2t-snap-w36, lock file, mtime reset), cargo check + cargo test -p fo3_gamebryo_core, telemetry — IN PROGRESS: telemetry pre-run RAM 40.6%, GPU ~37 C, A: 93.9 GB / C: 33.3 GB free (floors OK); w36 HEAD=4c289f3 clean; lock A:\tmp\s2snap-w36.lock-S2-BATCH-REHOME-GIGM created; archive tar 15,144,960 bytes (== CK lane tar size); extracted; ALL mtimes reset to 2026-12-05 17:41:01 (= now). cargo check running since ~17:42 JST.
- [x] Stage 2: PC snapshot build — DONE: cargo check exit 0; cargo test exit 0 (logs A:\tmp\s2snap-w36-check.log / A:\tmp\s2snap-w36-test.log on PC). Telemetry post-run: RAM 41%, GPU ~40 C, A: 93.5 GB / C: 33.3 GB free — no anomalies.
- [x] Stage 3: tripwire — PASS EXACT: test result 107 passed / 0 failed (main binary; second binary 0 tests) AND all 23 gi_gj_gk1_gl_gm_rehome::* test names present in log, each "... ok" (list saved to step2-scratch-batch-rehome-gigm/rehome-test-names.txt). NOT the stale 84 total.
- [x] Stage 4: post-count = 312 (recount of canonical ledger-S001.tsv field 5 = 合格 after the run: 312 — identical to pre-count). Lock file A:\tmp\s2snap-w36.lock-S2-BATCH-REHOME-GIGM REMOVED (verified absent).

## RE-POINT STATEMENT (record-only; NO verdicts changed, NO ledger edits by this lane)

The verification basis of the following 27 ledger-S001 rows (all currently 合格, verified by this lane pre- and post-run) is re-pointed from the w27 basis to the int6-lineage commit **4c289f33e144bd493e3d6dca9d2582d3415a5fff** (branch port/s2-w36, parent int6 23d1ba9), as implemented by REHOME-GIGM-IMPL, re-audited PASS 27/27 by S2-RA-REHOME-GIGM, cargo-check PASS by S2-CK-REHOME-GIGM, and confirmed by this lane's independent snapshot build of 4c289f3 (git archive snapshot A:\tmp\s2snap-w36, own target dir A:\tmp\s2t-snap-w36, all extracted mtimes reset to now): **cargo check exit 0; cargo test -p fo3_gamebryo_core = 107 passed / 0 failed**, with all 23 new tests (extra_data::gi_gj_gk1_gl_gm_rehome_tests::*) present and passing.

- G-I triple copy-out (5): line 297 (VA 0x0040ad40), line 298 (VA 0x0040ad80), line 299 (VA 0x0040adc0), line 301 (VA 0x0040ae40), line 302 (VA 0x0040ae80)
- G-J set-or-create triple (5): line 534 (VA 0x004103e0), line 535 (VA 0x004104d0), line 537 (VA 0x004106b0), line 538 (VA 0x004107a0), line 539 (VA 0x00410890)
- G-K1 type-only ctors (6): line 716 (VA 0x0041d670), line 717 (VA 0x0041d690), line 718 (VA 0x0041d6b0), line 719 (VA 0x0041d6d0), line 796 (VA 0x0041eaf0), line 810 (VA 0x0041f010)
- G-L direct cast-compares (6): line 746 (VA 0x0041dd80), line 748 (VA 0x0041dde0), line 751 (VA 0x0041de60), line 753 (VA 0x0041dec0), line 757 (VA 0x0041df80), line 792 (VA 0x0041e9f0)
- G-M 3-arg ctors (5): line 778 (VA 0x0041e420), line 779 (VA 0x0041e450), line 780 (VA 0x0041e480), line 782 (VA 0x0041e4e0), line 783 (VA 0x0041e510)

The 3 type-131 rows — **line 300 (VA 0x0040ae00), line 536 (VA 0x004105c0), line 781 (VA 0x0041e4b0)** — are NOT part of this re-point and **remain on the w27 basis @ 5395d44** (adjudication Q-A; structurally pinned as excluded by test excluded_triple_type_131_is_not_claimed).

**NO verdicts changed**: ledger-S001 合格 count = **312 before** this lane's run and **312 after** (both counted by this lane from the canonical ledger file). This lane made no ledger edits and no code changes; the re-point is a basis-record change only, for the coordinator to enter into STEP2-STATUS.md.

## Flags encountered
- None. No tool output was flagged; PC access succeeded on every attempt (no "proxy closed connection").

## Log
- 17:40 lane started; IMPL/RA/CK status files read. 27-row list extracted from IMPL record (lines+VAs below).
- 17:52 COMPLETE: snapshot check+test PASS, tripwire exact, re-point statement recorded above, lock removed, S001 312 -> 312.
