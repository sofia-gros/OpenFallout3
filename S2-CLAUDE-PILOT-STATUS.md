# S2-CLAUDE-PILOT — Claude CLI (PC, clauderipple, Haiku 5.5) draft pilot

Lane: manager-dispatched pilot (2026-12-06). Owner approval: 2026-12-06 11:59 JST
("claude+Haiku5.5を何かに割り当てて並列化しよう" — coding pilot; inspection use also approved).
Purpose: measure Claude-Haiku drafting speed/quality against the VM draft lanes on one
NEXTWAVE bundle. Output goes through the normal independent RA + CK stack afterwards.
NO flips, NO integration from this lane.

## Working invocation (verified 2026-12-06 12:0x JST)

Binary (Claude Code, bundled with the clauderipple package's Agent SDK):

```
C:\Users\metal\.clauderipple\node_modules\clauderipple\node_modules\@anthropic-ai\claude-agent-sdk-win32-x64\claude.exe
```

- `--version` → `2.1.283 (Claude Code)` (exit 0).
- Router: `clauderipple.cmd status` → settings.json points at ClaudeRipple, scheduled task
  running, app proxy http://127.0.0.1:8790, probe ok. (clauderipple itself is only the
  router/manager; the headless CLI is the SDK-bundled claude.exe above, and ~/.claude
  settings route it through the local router automatically.)
- Model id for the owner's "Haiku 5.5": **`claude-haiku-5-5`** (from
  `C:\Users\metal\.clauderipple\claude-models-offered.json`, offered list).
- Headless one-shot test (cwd A:\tmp, stdin closed via `echo. |`):
  `claude.exe -p "Reply with exactly this token and nothing else: PILOT-OK" --model claude-haiku-5-5`
  → stdout `PILOT-OK`, exit 0, ~10 s wall.
  stderr note (verbatim, non-fatal): `"claude-haiku-5-5" isn't described by this version's
  model catalog; update Claude Code, or map it with behavesAs … Until then auto-compact
  keeps this session within 200k tokens …` + `[claude-code:unrecognized_model]
  {"model":"claude-haiku-5-5","query_source":"sdk"}`. The router answered the request;
  the warning only concerns the CLI's own context-window bookkeeping.

Full pilot run shape (cwd = worktree, brief in a file, permissions for the bounded run):

```
cd /d A:\Project\openfo3-claude-pilot && echo. | "<claude.exe path>" -p "<short pointer prompt>" --model claude-haiku-5-5 --dangerously-skip-permissions
```

## Assignment: NEXTWAVE bundle B006 (reserved for this pilot per STEP2-STATUS 12:01 entry)

- 51 canon files, 80 in-scope rows (78 関数がない未実装 + 2 関数あるが中身が違う),
  expected holds 0, named-owner rows 49/80, body-sweep-error rows 10.
- Extracted spec (VM): `~/workspace/openfallout3/step2-scratch-claude-pilot-b006/`
  — `rows.json` (81 rows incl. 1 flagged EXCLUDED), `traces.txt`, `canon/` (all 51
  f3_decomp canon sources, copied from ~/workspace/openfallout3/f3_decomp/).
- 1 extracted row is OUT OF SCOPE: ledger-G345.tsv:101 (データ差異, VA "-") in
  `src/staging/blk_00a40000_o2_noehsc_variant.cpp` — belongs to the DATALAYOUT
  exclusion set; Claude must not draft it.
- 2 rows' VAs do not appear in their file's f3_decomp unit function list
  (queuedfiles_o2_variant.cpp 0063fa10; blk_00da0000…cpp 00da7180) — the same-named
  canon source file is present in canon/ and the ledger trace is the primary spec.

## PC working copy

- `A:\Project\openfo3-claude-pilot` — `git clone --local` from `A:\Project\openfo3-int6`
  (origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git), then fetched
  8cd9ea5 from `A:\Project\openfo3-s2-w120` (int6 does not carry it) and branched
  `claude-pilot-b006` at 8cd9ea5c669f2a2a6a2e47fa0d570b39cbdb8a7f
  (= the PC commit whose tree is byte-identical to the VM draft base da77641).
  git identity set (sofia-gros <sofiagros4@gmail.com>). Tree clean at start.
- Brief package on PC: `A:\tmp\claude-pilot-b006\` (BRIEF.md, rows.json, traces.txt,
  canon\ with all 51 canon sources). Transferred as a tar.gz via scp (options inline),
  SHA-256 verified identical on the PC:
  `208fa13f85067755e8a0dd8bb86a34f8b0786afd3a1df7e6408c9567bf78c2f4`.
- Brief (VM copy): `~/workspace/claude-briefs/claude-pilot-b006-brief.md`.

## Run record

- **Started**: 2026-12-06 12:06:35 JST. **Finished**: ~12:13:52 JST. **Claude process
  wall-clock: 431 s ≈ 7.2 min** (one headless invocation, no restarts, exit 0).
  Raw speed is far ahead of a VM lane's per-bundle elapsed time; yield is the problem
  (below).
- **Result split** (Claude's own PILOT-RESULT.md; VM copy at
  `~/workspace/openfallout3/step2-scratch-claude-pilot-b006/PILOT-RESULT.md`):
  of 80 in-scope rows — **3 fully implemented** (G350:51 length-band rescale;
  G011:36 form-type list; G017:95 slot index), **1 partial** (G011:23 kind filter —
  the `Item1117::kind26` field binding not landed, width unverified), **76 HOLD**.
  Both divergent rows (G007:317, G012:302) are HOLDs: Claude could not locate an
  existing port function to fix (greps in fo3_gamebryo_core empty; it flags the grep
  scope may have missed one).
- **Commits** (verified on the PC after the run; tree clean): `b1a2261` (part 1:
  G350:51) and `68f2273` (part 2: G011:36, G017:95, G011:23 partial) on branch
  `claude-pilot-b006` over base `8cd9ea5`. Diff: 2 new modules (`b006_math.rs`,
  `b006_lookup_tables.rs`) + lib.rs registration, 147 insertions. Nothing pushed.
- **Claude's own test results** (private target dir A:\tmp\claude-pilot-b006\target):
  `cargo test -p fo3_gamebryo_core b006` → 6 passed / 0 failed; full crate
  `cargo test -p fo3_gamebryo_core` → 1,019 passed / 0 failed (1,013 pre-existing + 6 new).
- **Failure modes / quality notes**:
  1. **Hold rate far above VM lanes**: B001 landed 68 full + 4 partial / 8 holds;
     B003 42 + 4 / 33 holds. Claude-Haiku held 76/80. Dominant causes it named:
     stand-in owners with no identified holder (rule 8), unmodelled callees,
     unresolved globals — the same categories the VM lanes worked through by
     modelling stand-ins and reading canon bodies (GEN-ACC precedent). Claude
     applied the hold rules strictly but did much less of that unlocking work.
  2. **Canon reading was minimal**: by its own report it read canon C++ for only
     2 files (bsfogproperty.cpp, the blk_00d60000 function); all other hold reasons
     rest on the ledger traces alone, and holder searches were "not exhaustive"
     (its G350:341 hold is self-flagged as possibly wrong — the copy is fully
     determined by the trace but it did not search the tree for a holder).
  3. **Honesty was good**: no fake stubs, no partial presented as complete; the one
     partial is explicitly scoped; uncertainties are enumerated (9 items),
     including the possibly-wrong hold and the G351:364 loop-bound question.
     Landed code is small, descriptively named, Japanese doc comments, tests use
     canon/trace constants.
  4. **Environment quirks**: stderr carries the unrecognized-model catalog warning
     (non-fatal; router answered) and a benign SessionEnd hook failure from the
     owner's CCE config (`cce_hook.cmd: Is a directory`) at exit — neither
     affected the run.
- **Disposition**: pilot output stays on branch `claude-pilot-b006` in
  `A:\Project\openfo3-claude-pilot`, unintegrated, awaiting the normal independent
  RA + CK stack if the manager wants the 3 full + 1 partial rows. The 76 holds
  return to the normal NEXTWAVE pool (B006's rows are NOT consumed by this pilot
  beyond the 4 landed).

## Round 2 — retry of the 76 holds with a revised brief (2026-12-06)

- **Brief**: `~/workspace/claude-briefs/claude-pilot-b006-round2-brief.md`
  (PC copy `A:\tmp\claude-pilot-b006\BRIEF2.md`, SHA-256
  `d921abaf1d6d8ec001baab9da909fde6b0d25dce1f733e968cec3631e08190a1` verified
  identical on the PC). Revisions vs round 1: R1 mandatory canon-body reading
  before any hold; R2 exhaustive whole-tree search before any
  callee/holder/owner hold; R3 GEN-ACC stand-in permission (model the
  unmodelled callee/owner as a trace-faithful stand-in, honestly marked,
  undetermined behaviour as explicit inputs — never invented); R4 honest
  holds retained; scope = the 76 round-1 holds only, round-1's 4 landed rows
  untouchable.
- **⚠ Brief delivery defect (manager-side, found after the run)**: the brief
  file itself is truncated at 132 lines — it ends mid-R3 (inside the stand-in
  requirements list). The write that produced the file cut the content; the
  scp transfer and hash check were faithful to the truncated file, so the PC
  received exactly the truncated brief. Claude therefore received R1, R2 and
  the head of R3 only; R4/R5, the standing rules and the Process section
  never arrived, and Claude fell back to the round-1 BRIEF.md rules 1–9 for
  the rest (it reported this itself, accurately). **The round-2 measurement
  is confounded by this defect**: it measures "revised-brief headline rules
  (R1/R2/R3-head) + round-1 fallback", not the full revised brief.
- **Run**: one headless invocation, same verified shape as round 1
  (`--model claude-haiku-5-5`). Started 2026-12-06 12:29:25 JST (PC clock),
  finished ~12:44 JST. **Wall-clock ≈ 901 s ≈ 15.0 min** (round 1: 431 s).
  Exit 0. Same non-fatal stderr (unrecognized-model catalog warning; CCE
  SessionEnd hook failure at exit).
- **Result split** (Claude's PILOT-RESULT2.md; VM copy at
  `~/workspace/openfallout3/step2-scratch-claude-pilot-b006/PILOT-RESULT2.md`):
  of the 76 retried holds — **2 newly FULL** (G350:341 stand-in copy —
  exactly the hold round 1 self-flagged as possibly wrong; G353:17 stand-in
  record read), **3 newly PARTIAL** (G007:118 query update with `PollQuery`
  injected as a closure; G015:61 tile alpha with reset/setter injected;
  G017:55 slot table, `entries` ctor has no canon body), **71 HOLD again**.
  B006 cumulative after round 2: **5 full / 4 partial / 71 hold** of 80.
- **Commit** (verified on the PC; tree clean, nothing pushed): `ef76dca`
  "B006 draft part 3: stand-in copy, record read, query update, tile alpha,
  slot table (5 rows…)" on top of `68f2273`. Diff: new module
  `crates/fo3_gamebryo_core/src/b006_stand_ins.rs` (281 lines) + 1 lib.rs
  registration line, 282 insertions. Round-1 files (`b006_math.rs`,
  `b006_lookup_tables.rs`) untouched, as required. Spot check: no
  `FUN_`/`DAT_`/`Cls_` identifiers in the new module.
- **Tests** (independently re-run by this lane on the PC after the run):
  `cargo test -p fo3_gamebryo_core b006` → **15 passed / 0 failed** (6
  round-1 + 9 new; 1,013 filtered out). Claude did NOT re-run the full crate
  suite this round (round 1's full run was 1,019 passed; the +9 new tests
  are inside the 15 above, but a full-suite confirmation is still owed by
  the RA/CK stack).
- **Compliance self-report (Claude's own caveats, all material)**:
  canon read claimed for all 76 rows but several reads are explicitly
  **partial** (only listed line ranges); R2 searches were **cluster-level,
  not per-row exhaustive**, and generic-token hits were not inspected
  line-by-line; the divergent-row port-function search (G007:317, G012:302)
  was NOT re-run across all crates (round-1's fo3_gamebryo_core-only grep
  stands); G012:380 / G344:359 hold reasons rest on earlier searches.
- **Why the other 71 still hold** (from PILOT-RESULT2's per-row table): the
  dominant causes are now genuinely undetermined inputs rather than
  un-attempted unlocking — unresolved `DAT_` globals whose values exist
  nowhere in the inputs (fog distances, image-space constants, sentinel
  values), callees with no body in canon or tree, virtual-slot identities,
  and one scope choice (G344:359: a real holder WAS found in
  `fo3_render::controller_sequence::NiControllerSequence`, held because the
  field mapping + sentinel are unresolved and the change is cross-crate).
  Two stand-in candidates were identified but left unlanded "for time"
  (G007:385, G007:404). Side finding: G351:364's suspicious `1 <= j` loop
  bound is present in the canon source itself, not a trace artifact.
- **Verdict on the brief revision**: yield improved, but modestly —
  holds 76 → 71 (5 rows landed: 2 full + 3 partial) at ~2.1× round 1's
  wall-clock. The stand-in permission (R3) is directly responsible for all
  5 landings. However, because of the brief truncation and Claude's
  cluster-level (not exhaustive) R2 execution, this run does NOT cleanly
  separate "Haiku's ceiling on this bundle" from "incomplete brief delivery
  + partial compliance". A clean re-measurement would need the full brief
  delivered intact (split the write / verify line count before transfer).
- **Disposition**: round-2 output stays on branch `claude-pilot-b006`,
  unintegrated, no flips. The 5 newly landed rows (2 full + 3 partial) join
  round 1's 4 as RA + CK candidates. The 71 remaining holds return to the
  normal NEXTWAVE pool.

## Round 3 — decision re-measurement on a NORMAL bundle (2026-12-06, owner decision 12:49)

- **Assignment: NEXTWAVE bundle B012** (reserved for this pilot — coordinator:
  do not dispatch B012 to another lane). Chosen because B006 was dominated by
  f3staging/staging blk fragments (38/51 files, 56/80 rows) and is not
  representative; B012 is all named canon sources.
- **B012 composition**: 26 canon files, **78 rows** (76 関数がない未実装 +
  2 関数あるが中身が違う — both in `nipsysemitter.cpp`), 3 rows per file.
  Files: 8 nimain + 13 niparticle (Gamebryo 2.2 corelibs) + 5 Havok
  (hkaanimation, hkqstransform, hkquaternion, hkclassmember, hkostream).
  Staging-fragment files: **0**. Named-owner rows 41/78, body-sweep-error
  rows 11, expected holds **1**.
- **Pre-identified hold**: ledger-G068.tsv:403 (`nishaderfactory.cpp`,
  VA 007f9230) is in NEXTWAVE's named-hold set (queue.tsv held_rows=1 for
  that file; typefamily family ACC-CONSTRET, HELD — identity resolution
  pending). The result split will be reported both with and without this row.
- **GEN overlap check**: typefamily census families in B012 = HAND 73 /
  SET-FLOAD 4 / ACC-CONSTRET 1 (held). **GEN-CLEAR rows in B012: 0** — no
  conflict with the S2-TYPEFAMILY-GEN lane's ownership.
- **Input package (VM)**: `~/workspace/openfallout3/step2-scratch-claude-pilot3-b012/`
  — `rows.json` (exactly the 78 queue rows, rebuilt from the queue row set,
  NOT the raw ledger scan which finds 101 work rows in these files),
  `traces.txt`, `canon/` (all 26 f3_decomp sources).
  Note: `nipixelformat_h_unit.cpp` canon is a 52-byte header-unit stub — for
  its 3 rows the ledger trace is the primary spec.
- **Brief integrity protocol** (round-2 defect countermeasure): brief written
  in append chunks; line count + last line verified on the VM, then SHA-256
  + last-line verified again on the PC before launch. Total line count to be
  recorded below.
- **PC working copy**: `A:\Project\openfo3-claude-pilot3` — `git clone --local`
  from `A:\Project\openfo3-claude-pilot`, branch `claude-pilot3-b012` at
  8cd9ea5 (the da77641-lineage base, same as rounds 1–2), origin re-pointed,
  git identity set, tree clean at start. Package at `A:\tmp\claude-pilot3-b012\`.
- **Brief**: `~/workspace/claude-briefs/claude-pilot-b012-round3-brief.md` —
  round-2 brief's revised rules (R1 canon reading / R2 exhaustive search /
  R3 stand-ins) completed in full + round-1 standing rules, adapted to B012
  (incl. the G068:403 pre-hold note, the nipixelformat stub note, and the
  Havok-math-in-scope note). **Integrity verified**: written in append
  chunks; VM = **229 lines**, SHA-256
  `1c1e6a46112c8a1ea9950da25b2e336f66ff14a268b00fc1d28c46759ae5d55b`;
  package tar.gz SHA-256
  `9847a4da6db85fda23c6a0c25e1a044d628f88bc383c51c6fcda41694cfe8ccd`
  matched on the PC after transfer, BRIEF.md hash matched byte-identically,
  and the final line ("goes through the independent re-audit afterwards.")
  confirmed present on the PC. (PC Get-Content reports 226 lines — a
  counting-method difference; the byte hash is authoritative.) Canon files
  on PC: 26/26.
- **Comparison baseline**: in-house B001 = 68 full / 4 partial / 8 hold of 80.
- **Run 1 (interrupted)**: headless invocation, same verified shape as
  rounds 1–2 (`--model claude-haiku-5-5`, cwd
  `A:\Project\openfo3-claude-pilot3`), started 2026-12-06 12:53:17 JST
  (PC clock). The supervising ssh/exec session died at ~547 s (exit 255)
  and the Claude process exited at ~13:02–13:03 **without writing
  PILOT-RESULT3.md** — an infrastructure failure, not a work rejection.
  Before dying it had committed **5 commits covering 19 rows**
  (`d7cee15` G067:6/7/8; `80960de` G068:11/12/15; `0071a47` G068:79
  partial + 80 + 463; `4184603` G068:251/252/253; `29b9906` G068:28/30/460
  + 207/208/209 + G072:209) — 5 new modules + tests, 939 insertions,
  tree clean. Segment wall-clock ≈ 9.6 min for 19 rows attempted.
- **Run 2 (resume)**: first detached launch attempt (13:04:31 JST, PID
  3692) died within seconds with empty logs — PS 5.1 `Start-Process
  -ArgumentList` array form split the prompt into separate arguments.
  Fixed by passing a single quoted argument string; relaunched detached
  (survives ssh/session death) at **2026-12-06 13:05:19 JST, PID 7708**,
  alive at +25 s, with
  `BRIEF-RESUME.md` (`~/workspace/claude-briefs/claude-pilot-b012-round3-resume-brief.md`,
  88 lines, SHA-256
  `2c9dc48ff36511340f80325ec72b6598c5a4a5650aede1c300c3d743117b8b32`
  verified on the PC, final line confirmed present). BRIEF.md governs in
  full; the resume brief assigns the remaining 59 rows and requires the
  full-suite test run + PILOT-RESULT3.md covering all 78 rows.
- **Run 2 outcome (failed, no output)**: the detached session started
  ~13:06 (a successor PID — the SDK binary re-execs) and died before
  13:18 with **zero new commits, no result file, empty stdout log**;
  stderr shows only the startup model-catalog warning. Root cause not
  established (long detached session dropped, possibly compounded by the
  200k auto-compact context assumption vs. the full-package reading
  load). Recovery: the resume is split into **chunked foreground
  invocations** (rounds 1–2's proven shape), one file group per chunk,
  each scoped to read only its own files' rows/canon, committing per
  chunk and appending records to `RESULT-PARTS.md`; a final chunk runs
  the full suite and assembles PILOT-RESULT3.md.
- **Chunked execution record** (each chunk = one foreground invocation in
  rounds 1–2's proven shape, scoped reads, per-chunk commits):
  chunk 1 (ninifimagereader + nishaderfactory, 6 rows) 361 s → `80c80cc`
  (5 full, G068:403 held as pre-identified); chunk 2 (bsstrip remainder +
  niparticleinfo + nipsysemitter + emitterctlr, 11 rows) 456 s → `60ac577`
  (9 full; divergent G072:185/G072:188 held under R5); chunk 3 (four
  emitter ctlr files, 12 rows) 323 s → `587fccf` + `e9974c1` (12 full;
  e9974c1 is Claude's own fix removing decompiler names it had put in
  three doc comments); chunk 4 (five ctlr files, 15 rows) 341 s →
  `172e081` (15 full; the ssh connection died at the very end, after the
  commit — chunk 4's record append to RESULT-PARTS.md was lost and its
  records were later reconstructed; one 0-byte stray file `m_fTarget`
  from a redirect accident was found in the worktree and deleted by this
  lane); chunk 5 (five Havok files, 15 rows) 770 s → `abfe2ca` (10 full,
  2 partial, 3 hold); final chunk 390 s → PILOT-RESULT3.md assembled,
  full suite re-run, no code changes.
- **FINAL RESULT (bundle B012, 78 rows): 68 FULL / 4 PARTIAL / 6 HOLD.**
  Partials: G068:79, G068:208 (reclassified full→partial at assembly —
  its `SetDataConsistency(0)` constant and `this+0xb8` lookup are not in
  the port; honest catch by the assembly session), G092:5, G116:9.
  Holds: G068:403 (the pre-identified hold), G072:185 + G072:188 (the two
  divergent rows, R5), G093:5, G111:37, G116:4.
  Excluding the pre-identified hold: 68 / 4 / 5 of 77.
  **Comparison: in-house B001 = 68 full / 4 partial / 8 hold of 80** —
  round 3 lands in the same band (rounds 1–2 on B006 ended at
  5 / 4 / 71 of 80). Bundle difficulty differs (B012 expected holds 1,
  B001 expected 0), so this is a band comparison, not an identity.
- **Commits**: 11 over base 8cd9ea5 (`d7cee15`, `80960de`, `0071a47`,
  `4184603`, `29b9906`, `80c80cc`, `60ac577`, `587fccf`, `e9974c1`,
  `172e081`, `abfe2ca`); 43 files changed, 3,697 insertions; tree clean;
  nothing pushed.
- **Tests — independently re-run by this lane on the PC**:
  `cargo test -p fo3_gamebryo_core` (pilot target dir) →
  **1138 passed / 0 failed / 0 ignored**, matching Claude's claim
  (1,013 base + 125 new B012 tests). Nothing flipped, nothing integrated.
- **Wall-clock**: productive Claude time ≈ 54 min (session 1 ≈9.6 min +
  chunks ≈44 min) for 78 rows; ≈12 min wasted in the failed detached
  run 2; total elapsed 12:53→~14:10 JST including supervision and
  verification. Per-row drafting cost is far below a VM lane's
  per-bundle elapsed time, at B001-band yield.
- **Quality caveats (for the RA/fix stack)**:
  1. **Naming-rule deviations**: 76 lines matching `FUN_`/`fun_00`/`DAT_`
     across 13 b012 files — including real `fun_00…` function names in
     session-1 / chunk-1–2 modules (`b012_integer_extra_data.rs`,
     `b012_particle_ctlr.rs`, `b012_particle_strings.rs`,
     `b012_plane_sphere.rs`, `b012_render_gate.rs` + tests and doc
     comments). Chunks 4–5 are clean; chunk 3 self-corrected. A
     mechanical rename pass is owed before this output is RA-ready.
  2. **34 of 78 per-row records are reconstructed** (19 session-1 + 15
     chunk-4), explicitly marked RECONSTRUCTED in PILOT-RESULT3.md —
     weaker evidence than contemporaneous records.
  3. Chunk 5 overwrote an untracked, never-committed
     `b012_havok_animation.rs` present at its session start; prior
     content unrecoverable (flagged by Claude itself).
  4. Recurring canon-annotation vs ledger-VA mismatches were reported by
     several chunks (bodies matched by trace/symbol); left for RA.
- **Result files**: `A:\tmp\claude-pilot3-b012\PILOT-RESULT3.md`
  (VM copy: `~/workspace/openfallout3/step2-scratch-claude-pilot3-b012/PILOT-RESULT3.md`),
  `RESULT-PARTS.md` alongside it (VM copy in the same scratch dir).
- **Disposition**: round-3 output stays on branch `claude-pilot3-b012`
  in `A:\Project\openfo3-claude-pilot3`, unintegrated, no flips — it goes
  through the normal independent RA + CK stack (after the rename pass)
  if the manager adopts it. B012's rows are consumed by this pilot only
  to the extent the RA confirms them.
