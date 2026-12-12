# S2-CLAUDE-FLEET — Claude CLI (PC, clauderipple, Haiku 5.5) draft fleet, first deployment

Lane: manager-dispatched fleet operations lane (2026-12-06). Owner decision 2026-12-06 12:57 JST:
coding (drafting) is parallelized and finished first — Claude CLI joins as a drafting-only
worker; tests/verification (RA/CK/flip) chase afterwards. NO flips, NO integration, NO RA/CK
from this lane. Output stays on per-bundle PC branches as RA+CK candidates.

Invocation (verified by the pilot lanes, not re-investigated):
`C:\Users\metal\.clauderipple\node_modules\clauderipple\node_modules\@anthropic-ai\claude-agent-sdk-win32-x64\claude.exe`
run in the worktree as `echo. | "<claude.exe>" -p "<pointer to BRIEF.md>" --model claude-haiku-5-5 --dangerously-skip-permissions`.

## Bundle selection (recorded BEFORE any work, for coordinator deconfliction)

Chosen 2026-12-06 by this lane. Avoided: B006 (pilot rounds 1–2), B012 (pilot round 3,
running), B001–B005, B007–B011 (already assigned/running in-house). Selection rule from the
task: unassigned bundles dominated by named canon source files (no f3staging/staging blk
fragments). Queue row sets reconstructed with the build_queue.py rule (WORK rows in the
bundle's files minus resolved_sets.json non-hold sets) — validated by reproducing pilot 3's
B012 rows.json exactly (78/78 rows, held flag identical).

| fleet slot | bundle | files | queue rows | held (in queue) | GEN-CLEAR rows (excluded, GEN lane owns) | in-scope for Claude | composition |
|---|---|---|---|---|---|---|---|
| F1 | B013 | 26 | 78 | 2 | 6 | 72 | all `src/havok/…` named sources |
| F2 | B016 | 20 | 80 | 0 | 0 | 80 | all `src/gamebryo2.2/…` named sources |
| F3 | B017 | 19 | 76 | 2 | 5 | 71 | 18 `src/havok/…` + 1 `src/unmapped/…` named sources |

Coordinator: B013, B016, B017 are reserved for the Claude fleet — do not dispatch them
to another lane. (GEN-CLEAR rows inside them stay with the S2-TYPEFAMILY-GEN lane,
per the standing rule; the fleet briefs list them as out of scope.)

## Worktrees / branches / packages

Input packages built on the VM (rows.json = in-scope queue rows only, traces.txt,
canon/ with all canon sources present, excluded_genclear.json):
- `~/workspace/openfallout3/step2-scratch-claude-fleet-b013/` — 72 in-scope (2 held: G261:4, G270:2), 6 GEN-CLEAR excluded
- `~/workspace/openfallout3/step2-scratch-claude-fleet-b016/` — 80 in-scope (0 held; 5 divergent rows: G061:67/68/70, G062:160, G074:46), 0 GEN-CLEAR excluded
- `~/workspace/openfallout3/step2-scratch-claude-fleet-b017/` — 71 in-scope (2 held: G251:2, G251:3), 5 GEN-CLEAR excluded

PC clones created 2026-12-06 ~13:0x JST via `git clone --local` from
`A:\Project\openfo3-claude-pilot` (HEAD ef76dca; the da77641-lineage base 8cd9ea5 is in
its history): `A:\Project\openfo3-claude-f1`, `…-f2`, `…-f3` all exist as git clones.

## ⚠ BLOCKED — execution-risk stop (2026-12-06) → RESOLVED by finisher re-dispatch

After the f1 re-clone, a system execution-risk notice was raised on the tool result
carrying the clone output, and the predecessor lane stopped. Per the 2026-11-26
standing rule the manager re-dispatched a finisher lane with the owner's approval
stated explicitly (owner's direct order 2026-12-06 12:57 to run Claude CLI drafting
in parallel + the 2026-12-06 11:48 plain-words go-ahead). The finisher resumed from
the branch-setup step on 2026-12-06 ~13:0x JST:

- Branches created at base 8cd9ea5 in all three clones (`claude-fleet-b013` in f1,
  `claude-fleet-b016` in f2, `claude-fleet-b017` in f3); origin re-pointed to
  https://github.com/sofia-gros/OpenFallout3.git; git identity set
  (sofia-gros <sofiagros4@gmail.com>); all trees clean at setup.
- Input packages transferred as tar.gz via scp and SHA-256 verified identical on
  the PC (b013 e2a73fdb…, b016 d023c706…, b017 9054bc55…), extracted to
  `A:\tmp\claude-fleet-b013|b016|b017\` (rows.json / traces.txt / canon /
  excluded_genclear.json).
- Briefs written from the pilot-3 template (split appends, line count + tail
  verified on the VM, SHA-256 + tail-line verified again on the PC):
  B013 233 lines (1589b82d…), B016 224 lines (8bd5b2f5…), B017 232 lines
  (91bfebe4…); PC copies at `A:\tmp\claude-fleet-<bundle>\BRIEF.md`.
  VM originals: `~/workspace/claude-briefs/claude-fleet-b013|b016|b017-brief.md`.

## Run records

Launched 2026-12-06 13:06 JST, all three in parallel (router accepted 3 concurrent
sessions; claude.exe PIDs 18264 / 9032 / 18336 started 13:06:00–13:06:03 JST).
Run logs: `A:\tmp\claude-fleet-<bundle>\run.log`.

(per bundle — wall-clock, full/partial/hold split, commit hashes, Claude's own
test results — filled in as each run finishes. No RA/CK this lane.)

### F3 = B017 — finished 13:13 JST, wall-clock ≈7.3 min (13:06:03–13:13)

- **Split: 4 full / 2 files partial-unmapped / 67 not implemented.**
  Claude stopped early on its own despite the brief's "finish the whole bundle"
  instruction. Landed: `src/unmapped/sincos.cpp` 4 rows (commit **9ac0016**,
  `b017_sincos.rs`, 6 tests). Partial helpers for hkpsphereboxagent /
  hkpspherecapsuleagent written in `b017_agents_sphere.rs` but explicitly NOT
  tied to verdict rows by Claude itself ("must not be counted as rows
  completed"). The remaining 67 rows (incl. the 2 pre-identified G251 holds)
  were not attempted beyond canon location for a few files.
- Tests (Claude's own, per its result file): filtered `b017_` 14 passed / 0
  failed; full `cargo test -p fo3_physics` 57 passed / 0 failed.
- Result file copy: `~/workspace/openfallout3/step2-scratch-claude-fleet-transfer/FLEET-RESULT-B017.md`
  (original `A:\tmp\claude-fleet-b017\FLEET-RESULT-B017.md`).
- Honesty was good: early stop and the unmapped partials are self-declared;
  no invented constant values (DAT_* without canon values were exposed as
  parameters). Yield on this bundle is nevertheless very low — the run is a
  data point that Haiku terminates long bundles early.

### F1 = B013 — finished 13:16 JST, wall-clock ≈10.0 min (13:06:02–13:16)

- **Split: ~31 rows with code / ~41 not attempted** (Claude's own count;
  per-row full/partial/hold split inside the 31 was not recorded — the result
  file is coarser than the brief required). Commit **5ccd1ca** on
  `claude-fleet-b013`, 10 new `b013_*` modules in fo3_physics + lib.rs
  registration, tree clean afterwards. The 2 pre-identified holds (G261:4,
  G270:2) were among the unattempted.
- Tests (Claude's own, per its result file): full `cargo test -p fo3_physics`
  85 passed / 0 failed (+ integration tests 1/1, 2/2). Two test expectations
  were corrected against the trace during the run (self-reported).
- Stand-ins per R3 documented (closures for validity predicates / populate
  callee / rsqrt estimate / release callee), with one named uncertainty
  (dot-product addition order in `extend_ray` unconfirmed).
- Result file copy: `~/workspace/openfallout3/step2-scratch-claude-fleet-transfer/FLEET-RESULT-B013.md`.
- Same pattern as F3: honest self-declared incomplete, stopped well before
  covering the whole bundle.

### F2 = B016 — finished 13:18 JST, wall-clock ≈12.2 min (13:06:00–13:18)

- **Split: 6/80 rows ported (3 full: G068:248/249/250; 3 partial: G068:247,
  G069:294/295), 7 named HOLDs (G069:297/456, divergent G061:67/68/70,
  G062:160, G074:46), ~72 not started.** Commits **2f5c338** + **3797bcd** on
  `claude-fleet-b016` (`b016_pixel_format.rs`, `b016_transform.rs`), tree
  clean afterwards.
- Tests (Claude's own, per its result file): full `cargo test -p
  fo3_gamebryo_core` **1,034 passed / 0 failed** (21 new B016 tests).
- Notable audit material recorded by Claude itself: a trace/canon conflict on
  G062:32 (trace 2 reads vs canon 1 read — held, correctly not guessed), a
  canon type-confusion flag on G061:375, canon-UB (null-deref after failed
  allocation) noted on 2 clone rows. R2 search logs present for the holds;
  R3 stand-ins expose undetermined constants/comparators as caller inputs.
- Result file copy: `~/workspace/openfallout3/step2-scratch-claude-fleet-transfer/FLEET-RESULT-B016.md`.

## Fleet summary (first deployment, 2026-12-06)

| slot | bundle | wall-clock | landed | partial | hold (named) | not attempted | commits | own full-suite tests |
|---|---|---|---|---|---|---|---|---|
| F1 | B013 (72) | ≈10.0 min | ~31 with code (split unrecorded) | — | — | ~41 | 5ccd1ca | fo3_physics 85/0 |
| F2 | B016 (80) | ≈12.2 min | 3 | 3 | 7 | ~72 | 2f5c338, 3797bcd | fo3_gamebryo_core 1,034/0 |
| F3 | B017 (71) | ≈7.3 min | 4 | 2 files (unmapped) | 0 recorded | 67 | 9ac0016 | fo3_physics 57/0 |

- **The router handled 3 parallel sessions without error** — no concurrency
  fallback to sequential was needed. All three runs overlapped fully
  (13:06–13:18 JST window).
- **All three runs stopped early on their own**, covering 4–31 of 71–80 rows
  despite the brief's explicit "no fixed wall-clock limit, finish the whole
  bundle" instruction. Haiku's per-run endurance, not the router, is the
  throughput limit; the remaining rows of B013/B016/B017 stay in the queue for
  follow-up runs (in-house lanes or further Claude runs with narrower scopes).
- Quality of what landed is consistent with the pilots: honest self-reporting
  (every run self-declared INCOMPLETE/PARTIAL), no invented values
  (undetermined constants exposed as inputs per R3), tests derived from
  canon/trace, no decompiler identifiers reported in new code, no flips, no
  integration, no pushes. All output remains RA+CK candidate material only.
- Finisher lane completed all predecessor-pending steps: branch/origin/identity
  setup, package transfer + hash verification, brief writing + integrity
  verification, 3-parallel launch, result collection.
