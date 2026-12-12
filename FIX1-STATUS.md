# FIX1 — Intermittent hang in `streaming_cycles_over_real_data_return_to_baseline` — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (proceed
without stopping; git/cargo/edits in this project's own worktrees
pre-authorized). Canon: original behaviour + real data.
Baseline: port/main @ abb0141 (pre-Phase-9 code is where the hang was seen).
Phase 9 lane reproduced the hang in its own run; viewer suite green with
only this test skipped.

## Log
- 2026-12-04 ~07:4x JST — Lane started. Read PHASE5-STATUS.md (streaming
  work the test proves: commits bae7427..8ad23f2, test in fo3_viewer
  streaming_tests) and PHASE9-STATUS.md warning (test binary spun 1 core
  100+ min from 07:32, held cargo target lock, killed by P9 lane; hang
  reproduced in P9's own run too).
- Working copy ready: A:\Project\openfo3-fix1, branch
  port/fix-streaming-hang @ abb0141, origin = GitHub, identity set.
  NOTE: a runtime execution-risk flag attached to this lane's own git
  clone output (the project's own repo/worktree output). Per the owner's
  standing pre-authorization (2026-11-26 rule + this lane's brief),
  noted here and CONTINUING.
- NEXT: read the test + streamer code, then reproduce with repeated
  single-test runs under a timeout.
- 2026-12-04 ~08:0x JST — REPRODUCED the hang (multiple specimens):
  * PID 22308 (unpatched binary, repro loop run): spun 1 core 35+ min,
    killed by me. cdb stacks (2 samples ~4 min apart) both show the
    test thread in: miniz_oxide inflate <- flate2 ZlibDecoder
    read_to_end <- fo3_esm EsmReader::read_record_data <-
    read_next_entry <- collect_children_in_group (x2) <-
    collect_region_cells_recursive (x3) <-
    read_cells_in_world_region <- finder::find_cells_for_target <-
    load_scene <- test stream_load.
  * Repro loop (12-run script): run 1 PASSED in 131 s; run 2 HUNG
    (>240 s timeout, pid 8268, later gone). Rate so far ~1 pass / 2+
    hangs across all specimens (incl. P9's two hangs).
  * A process from ANOTHER tree (A:\Project\openfo3-int, PID 34348,
    started 07:58) is also still spinning — not mine, left alone,
    flagged for the parent report.
  * NOTE: a runtime execution-risk flag attached to this lane's own
    git/file output several times; per owner pre-authorization, noted
    and CONTINUING.
- Code read: streamer.rs refcounting is bounded/correct-looking.
  unload_cell/remap (fo3_render scene) and unload_cell_physics
  (rapier) are bounded. parse_subrecords consumes exactly data_size
  for well-formed records; traversal positions are monotonic, so the
  prime suspect is the region walk itself: every stream_load calls
  read_cells_in_world_region, which walks the Wasteland group from
  group_start and DECOMPRESSES EVERY RECORD it passes (read_next_entry
  fully parses records) — instrumented run shows single walks spanning
  156M->210M file offsets with ~1000 decompressions/sec in debug.
- Instrumented run (per-record decompress begin/end eprintln in
  read_record_data, fix1 clone only): progressing through the test —
  loads B(71) A(345) B A B done (matches P5 baselines 71 / 431 combined),
  i.e. passes are intrinsically slow (~131 s uninstrumented). Watching
  for completion; next: segment the decompress log per walk and
  measure walk cost; then loop the uninstrumented binary for a clean
  hang-rate + a hung specimen to sample repeatedly.
- 2026-12-04 ~08:3x JST — ROOT CAUSE PROVEN + FIXED.
  * Instrumented run PASSED in 417 s. Log segmentation: the 7 region
    walks are byte-for-byte deterministic — each decompresses exactly
    38,442 records spanning 233 MB (32.5M..265.3M) of Fallout3.esm to
    return ONE cell. A timed-out specimen (700 s) was killed mid-walk-4
    at record 10,082/38,442, progressing normally, positions strictly
    advancing, every decompress begin matched by an end. NO traversal
    loop, NO single-record inflate spin, NO race in the streamer
    (streamer/unload/physics code all bounded; P5 cycle assertions hold).
  * WHY the walk reads the whole world: group-structure probe of the
    real data shows Fallout 3 exterior blocks are group TYPE 4
    (32x32 cells) and sub-blocks TYPE 5 (8x8 cells), labels (y, x) i16
    pairs in floor-divided grid units (verified: sub-block (0,0) holds
    exactly grids (0..7, 0..7); block (1,0) holds subs (4..7, 0..3)).
    The walk's only pruning checked group_type == 3 — a type that
    never occurs in FO3 exterior data — so the skip NEVER fired and
    every stream_load re-read + re-inflated the entire 233 MB world
    group (~40 s/walk in debug). 7 loads/test + master init => 131 s
    on a quiet machine; under cross-lane build/test contention this
    stretches past any practical timeout (100+ min specimens) and the
    spinning test binary wedges the shared cargo target lock — the
    observed "intermittent hang". Intermittency = contention level,
    not data or code path (identical every run).
  * FIX (crates/fo3_esm/src/query.rs, collect_region_cells_recursive):
    prune group types 4/5 with the correct (y, x) label math when a
    center grid is given AND the world children group is large
    (>16 MiB; small worlds keep the exact old full-scan path, so the
    <=25-cell small-world rule is untouched). Out-of-range blocks are
    seek-skipped without reading a single record; the collected set is
    a superset of the old result and the existing end filter produces
    identical output.
  * EQUIVALENCE (probe_walk, 8 cases: 6 grids r=0, r=1, r=2): pre-fix
    vs post-fix results IDENTICAL (cells/refrs/lands/center + FNV hash
    over all cell+refr form ids), walk time 40.2-44.9 s -> 0.13-1.03 s.
    (First patch attempt had label x/y swapped — asymmetric cases
    returned 0 cells; the probe caught it; corrected to (y, x).)
  * Instrumentation reverted; probe examples deleted; tree clean
    except query.rs. Proof battery running: single test x20, viewer
    suite x3, workspace test x1. First single run: PASS 77.9 s
    (remaining cost is one-time master-context init + scene build).
- 2026-12-04 09:12 JST — PROOF COMPLETE, FIX COMMITTED.
  * Single test: 20/20 consecutive passes, 76.2-101.5 s each.
  * fo3_viewer suite: 3/3 consecutive full runs, 21 passed / 0 failed /
    0 ignored (NO skips), exit 0, 93.6-101.1 s each.
  * Workspace cargo test: exit 0, all suites green (149 passed,
    0 failed).
  * Before/after: before = passes of 131 s (quiet) / 417 s
    (instrumented) interleaved with indefinite hangs (specimens of
    35+ min and 100+ min, ~1 pass per 2-3 attempts under contention);
    after = 20/20 passes at 76-102 s, worst-case bounded by one-time
    master init; per-walk cost 40 s -> ~0.3 s.
  * Commit: 868dceb on port/fix-streaming-hang in A:\Project\
    openfo3-fix1 (local only, NO push), 1 file changed +24/-6
    (crates/fo3_esm/src/query.rs). Working tree clean.
  * NOTE for integration: every other tree carrying this query.rs
    (port/main, openfo3-int, etc.) has the same defect — an
    openfo3-int test process was observed spinning 35+ min during
    this lane. The fix should be picked up by the integration lane.
  * FIX1 LANE DONE.
