# S2-VV-52 STATUS — verification lane VV-52 (WAVE-C thick wave)

- File: `src/f3staging/f3blk_007c0000_o2.cpp` (canon: f3_decomp, 56,998 lines)
- Ledger: `audit/chunks/ledger-G021.tsv` — 353 rows for this file (unique VAs 353).
  Landscape target says 346, drafted.tsv (wv-b13) says 343 drafted + 1 VA-less data
  row + 1 tail-verification note (0x007df970). Count discrepancy 353 vs 346 noted,
  not guess-filled; work proceeds on the 353 ledger rows.
- Draft location: clone `vm-drafts/wv-b13` @ b8e9652, modules
  `crates/fo3_combat/src/wv_b13/{a..av}.rs` (48 files, 15,890 lines).
  Port functions carry `// 0xVA:` header comments → VA→fn map is mechanical.
- My clone: `~/workspace/openfallout3/vv-52/clone` (git clone --local --branch
  wv-b13 from vm-drafts/wv-b13; origin re-pointed to GitHub; identity set).
- Started: 2026-12-07 18:54 JST.

## Progress
- (setup done; batch work below)

## Holds
- (none yet)

## Tests
- (pending)

## Coordinator notice (2026-12-07 18:56) — 「バグ修正済み」 special classification
Recorded: a row whose ONLY divergence is a canon bug may be PROPOSED (not marked
by me) as a バグ修正済み candidate when (1) canon-origin is proven with canon-side
evidence, (2) a concrete non-reproduction reason exists (named Rust/env spec, or
stated effort rationale), (3) kept distinct from PASS. NiSprintf-class rows are
NOT eligible. I will list any candidates in a dedicated section with evidence.

## Mechcheck pre-check (all 353 rows, 2026-12-07 ~19:00)
- Map: 341 VA→port-fn entries (334 single + combined-comment siblings).
- Markers: STRONG 225 rows, weak 112 rows, 16 rows no STRONG flag.
  (Tool orders attention only; every row is judged element-by-element by me.)
- 9 ledger VAs have NO port draft (canon body exists in scratch bodies/):
  007c3280, 007c3510, 007c35f0, 007c36a0, 007c4610, 007cbe80, 007d66f0,
  007ddb80, 007dfab0 → HOLD (draft gap) unless implemented as fixes below.
- 1 VA-less ledger row ('-') → HOLD (data-difference row, no canon function body;
  matches wv-b13 named_holds row 1).

## Batch A (module a.rs, 14 rows) — DONE 2026-12-07 ~19:05
All 14 drafted-match, element-by-element vs canon bodies (scratch bodies/ +
canon file): 007c1090, 007c10d0, 007c1140, 007c1160, 007c1c80, 007c1cb0,
007c1d90, 007c1db0, 007c1e00, 007c2750, 007c3260, 007c3290, 007c35b0, 007c3640.
Details: vv-52/dispositions.tsv. No fixes needed.

## Batch B (module b.rs, 14 rows) — DONE 2026-12-07 ~19:12
All 14 drafted-match: 007c3730, 007c4300, 007c4350, 007c44c0, 007c4590,
007c45e0, 007c4ea0, 007c4f60, 007c6960, 007c6d70, 007c7240, 007c7270,
007c7480, 007c7960. Details: vv-52/dispositions.tsv.
Running total: 28 judged, 28 drafted-match, 0 fixes, 10 holds (9 undrafted + 1 VA-less).

## Coordinator notice (2026-12-07 18:58) — "bug" definition (owner, binding)
Recorded: "bug" = ONLY (1) no path exists, (2) not reproducible, (3) crashes.
Everything else is normal canon behaviour to reproduce. バグ修正済み proposals
only for divergences of those 3 kinds + proven canon-origin + spec-impossible
or effort-not-worth reason. NiSprintf-overflow termination never qualifies.

## Batch C (module c.rs, 15 rows) — DONE 2026-12-07 ~19:20
14 drafted-match + 1 mismatch-fixed:
- FIX 007c7990 (commit 04479b8): canon computes sweep phase in double
  ((double)(i/(float)count) * sweep + phase, narrowed to float); port had
  cast sweep to f32 before multiplying. Fixed to the f64 path.
Running total: 43 judged = 42 drafted-match + 1 fixed; 10 holds pending.
Pace so far: ~43 rows in ~26 min of judging ≈ 99 rows/h (incl. setup ~85/h overall).

## Coordinator notice (2026-12-07 18:59) — NiSprintf overflow class re-ruled
Recorded: REPLACES abort() modelling. A row whose ONLY divergence is a
NiSprintf-style bounded-format overflow (canon terminates, port returns the
string) is proposed as a バグ修正済み candidate (with size arithmetic), NOT
fixed to abort. Other elements judged normally. None encountered yet in
batches A–D.

## Batch D (module d.rs, 14 rows) — DONE 2026-12-07 ~19:28
13 drafted-match + 1 mismatch-fixed:
- FIX 007d1870 (see dispositions): both-null pointer equality edge.
Running total: 57 judged = 55 drafted-match + 2 fixed; 10 holds pending.

## Batch E (module e.rs, 14 rows) — DONE 2026-12-07 ~19:36
All 14 drafted-match. Running total: 71 judged = 69 drafted-match + 2 fixed; 10 holds.

## Batch F (module f.rs, 14 rows) — DONE 2026-12-07 ~19:45
11 drafted-match + 3 mismatch-fixed (seam-log placement only; state traces
were already identical): 007d3910, 007d46e0, 007d4ba0 logged guard/context
query calls only on one branch outcome, canon calls them unconditionally at
those points. Fixed.
Running total: 85 judged = 80 drafted-match + 5 fixed; 10 holds.

## Batch G (module g.rs, 14 rows) — DONE 2026-12-07 ~19:53
11 drafted-match + 3 mismatch-fixed (007d78b0, 007d7910, 007d7970: float
product precision path, one shared fix in g.rs).
Running total: 99 judged = 91 drafted-match + 8 fixed; 10 holds.
Pace: 99 rows / ~59 min from start ≈ 100 rows/h.

## Batch H (module h.rs, 14 rows) — DONE 2026-12-07 ~20:00
All 14 drafted-match. Running total: 113 judged = 105 drafted-match + 8 fixed; 10 holds.

## Batch I (module i.rs, 10 rows) — DONE 2026-12-07 ~20:08
9 drafted-match + 1 mismatch-fixed (007c1640 delete-node log gating; test
updated to canon trace).
Running total: 123 judged = 114 drafted-match + 9 fixed; 10 holds.

## Batch J (module j.rs, 12 rows) — DONE 2026-12-07 ~20:17
11 drafted-match + 1 mismatch-fixed (007c7af0 seam-log placement).
Running total: 135 judged = 125 drafted-match + 10 fixed; 10 holds.

## Batch K (module k.rs, 12 rows) — DONE 2026-12-07 ~20:26
10 drafted-match + 2 mismatch-fixed (seam-log placement: 007c7f40, 007c7fa0).
Running total: 147 judged = 135 drafted-match + 12 fixed; 10 holds.
Pace: 147 rows / ~92 min ≈ 96 rows/h.

## Batch M (module m.rs, 12 rows) — DONE 2026-12-07 ~20:52
All 12 drafted-match. Running total: 171 judged = 156 drafted-match + 15 fixed; 10 holds.
(Note: the batch-L cargo test run went to background under flock contention;
result to be recorded when delivered.)

## Batch N (module n.rs, 12 rows) — DONE 2026-12-07 ~21:00
All 12 drafted-match. Running total: 183 judged = 168 drafted-match + 15 fixed; 10 holds.

## Batch O (module o.rs, 25 rows) — DONE 2026-12-07 ~21:10
All 25 drafted-match. Running total: 208 judged = 193 drafted-match + 15 fixed; 10 holds.

## Batch P (module p.rs, 8 rows) — DONE 2026-12-07 ~21:16
All 8 drafted-match. Running total: 216 judged = 201 drafted-match + 15 fixed; 10 holds.

## Batch L (module l.rs, 12 rows) — DONE 2026-12-07 ~20:40
9 drafted-match + 3 mismatch-fixed (007d0710 real side-effect gap;
007d3460 precision + log; 007d5780 log). Tests after fix: see below.
Running total: 159 judged = 144 drafted-match + 15 fixed; 10 holds.

## Batch Q (module q.rs, 9 rows) — DONE 2026-12-07 ~21:24
8 drafted-match + 1 mismatch-fixed (007c4aa0: spurious global-counter
increment removed — canon takes the new system group, not the counter).
Note: the batch-Q test/commit/disposition append was delegated to a
background command that stalled under flock contention for ~12 min and
was killed at 21:47 with nothing landed; the Q dispositions were
re-judged and recorded directly on 2026-12-07 (see dispositions.tsv),
and q.rs was committed as 118542a.
Running total: 225 judged = 209 drafted-match + 16 fixed; 10 holds.

## Batch R (module r.rs, 8 rows) — DONE
7 drafted-match + 1 mismatch-fixed (007c78e0: count-query gate inverted
vs canon, verified in the canon file at line 26286).
Running total: 233 judged = 216 drafted-match + 17 fixed; 10 holds.

## Batch S (module s.rs, 8 rows) — DONE
All 8 drafted-match (007c8790's registry tag later corrected in batch X).
Running total: 241 judged = 224 drafted-match + 17 fixed; 10 holds.

## Batch T (module t.rs, 8 rows) — DONE
7 drafted-match + 1 mismatch-fixed (007cf9b0: float grouping of the
per-component product changed the rounding path; restored canon grouping).
Running total: 249 judged = 231 drafted-match + 18 fixed; 10 holds.

## Batch U (module u.rs, 8 rows) — DONE
4 drafted-match + 4 mismatch-fixed (007d5d50 missing data-noise/print log;
007d61b0 reachedRange is a double in canon; 007d6300 done-test product
formed in double; 007d74e0 degrees printed in double).
Running total: 257 judged = 235 drafted-match + 22 fixed; 10 holds.

## Batch V (module v.rs, 8 rows) — DONE
7 drafted-match + 1 mismatch-fixed (007dace0: "Target:" debug line prints
the target's own position/form id in canon; port reused destination
position and hardcoded form id 0).
Running total: 265 judged = 242 drafted-match + 23 fixed; 10 holds.

## Batch W (module w.rs, 11 rows) — DONE
9 drafted-match + 2 mismatch-fixed (007defe0: tick conversion goes
through float then the float 0.001 promoted, per canon; 007df970: draft
implemented only the first four seam calls and no state writes — full
body verified in the canon file at line 30635 and reset_controller
rewritten with all state writes in canon order).
Running total: 276 judged = 251 drafted-match + 25 fixed; 10 holds.

## Batch X (module x.rs, 4 rows) — DONE
1 drafted-match + 3 mismatch-fixed (007c1210: registry seam tags swapped
— register/unregister helpers identified from 007c7060's canon body, same
correction applied to s.rs 007c8790; 007c1550: value computed whenever
node present, port returned early; 007c22a0: hitBoth gate needs both
owners present).
Running total: 280 judged = 252 drafted-match + 28 fixed; 10 holds.

## Batch Y (module y.rs, 4 rows) — DONE
3 drafted-match + 1 mismatch-fixed (007c2d10: weapon-condition scale is
the promoted float constant 0.1f, and the no-weapon bonus is formed in
double; port used the f64 literal / f32 product).
Running total: 284 judged = 255 drafted-match + 29 fixed; 10 holds.

## Batches Z–AK (modules z, aa, ab, ac, ad, ae, af, ag, ah, ai, aj, ak; 34 rows) — DONE
28 drafted-match + 6 mismatch-fixed: 007c8e70 (check-B gate logged but
not applied), 007c9290 (sibling log placement), 007cf5f0 (invented
inlined helper arithmetic remodelled as a seam), 007d1ae0 (tile actions'
second field collected/applied), 007d5860 (actor submit call common to
both branches), 007d5b00 (double threshold, same shared constant as
007d61b0).
Running total: 309 judged = 274 drafted-match + 35 fixed; 10 holds.

## Batches AL–AV (modules al, am, an, ao, ap, aq, ar, at, au, av; 25 rows) — DONE 2026-12-07 ~21:47
22 drafted-match + 3 mismatch-fixed: 007d5e20 (double threshold, verified
in canon body `double threshold = dist + DAT_00db38b0;`), 007d4ec0
(hold-time log order), 007d0ae0 (one-shot flag global conflated with the
recoil flag in the port's seam inputs — separated; kind-9 proc node
virtual is called twice in canon — verified in canon body).
Spot canon verifications this stretch: 007d68f0 (!can-past stop/reset is
inside case 3 only — port correct), 007d91b0 (moved/optimal re-check is
inside the state 3/4 block — port correct), 007db650 (avoid query is per
path point inside the walk loop — port correct), 007ce6e0 (processed=true
is per-iteration outside the flags block — port correct), 007c4aa0
(angle.y=0 is unconditional — port correct), 007c4fb0 (bounce else pairs
with the body gate; inverse-transform block is inside the body-type else
— port correct).
Noted for the re-audit lane (no state effect, not fixed): 007de400's
global-limit seam uses an f32::MAX placeholder feeding only a discarded
local; 007dc8b0 state-3 mesh neighbor limits compressed to one seam
input; 007cce80 per-surface last-surface dedup carried as an unused seam
field; 007cd9b0 second 3D re-read modelled with the pre-call value;
007ce6e0 jump valid-target check compressed into the jump seam input;
007ca9f0 debug-effect red case gated on the VATS-debug valid input.
FINAL TOTAL: 343 drafted rows judged = 305 drafted-match + 38
mismatch-fixed; 10 holds (9 undrafted VAs + 1 VA-less row). Ledger total
353 rows fully accounted in vv-52/dispositions.tsv (census rechecked by
set difference against ledger-G021.tsv: no row missing, none extra).

## Commits (local only, no push) — final set
- 118542a q.rs (007c4aa0)
- 872e1c7 r.rs, s.rs (007c78e0, 007c8790 tag)
- ec9ee31 t.rs, u.rs (007cf9b0, 007d5d50, 007d61b0, 007d6300, 007d74e0)
- 3ab8cb7 v.rs, w.rs (007dace0, 007defe0, 007df970)
- efbded8 x.rs, y.rs (007c1210, 007c1550, 007c22a0, 007c2d10)
- d6399fe ab.rs, ac.rs, ad.rs, af.rs, ai.rs (007c8e70, 007c9290, 007cf5f0, 007d1ae0, 007d5860, 007d5b00)
- eb3c7f1 ao.rs, ap.rs, ar.rs (007d5e20, 007d4ec0, 007d0ae0)
(plus batches C–L commits 04479b8, 765cc83, 86c42e1, 8460752, 19e35fa,
20a6c7e, 5151c8f, 80ac450 recorded earlier, and compile fix 1a5a0c4 for
u.rs — see the corrected final test record below)

## Final test record — CORRECTED 2026-12-07 ~22:05
First final run (after all fix commits): **FAILED TO COMPILE** — one error
at u.rs:406, introduced by the batch U fix for 007d6300: the expression
`(range - dist) as f64 < ctx as f64 * ...` is parsed by rustc as generic
arguments for f64. (An erroneous "192 passed" figure was briefly recorded
here from a garbled background-result delivery; the process log showed the
compile error, and the record is corrected from the actual log files.)
Fix: commit 1a5a0c4 parenthesizes the cast comparison — no semantic change
(the product is still formed in double, per canon).
Re-run (verified from vv-52/test-final.log, cargo exit 0):
`cargo test -p fo3_combat --lib -- wv_b13::` (flock-wrapped,
CARGO_BUILD_JOBS=2, private target vv-52/target): **146 passed, 0 failed**
— same count as the lane-start baseline, now covering all fix commits.
Private target directory deleted after the run, per lane rules.

## Lane summary
- File: src/f3staging/f3blk_007c0000_o2.cpp (ledger-G021.tsv, 353 rows).
- Judged: 343 drafted rows — 305 drafted-match, 38 mismatch-fixed (all fixes
  committed locally, no push; ledger NOT flipped by this lane).
- Holds: 10 — 9 undrafted VAs (007c3280, 007c3510, 007c35f0, 007c36a0,
  007c4610, 007cbe80, 007d66f0, 007ddb80, 007dfab0; canon bodies exist,
  no port draft in wv-b13) + 1 VA-less data-difference row.
- バグ修正済み proposals: none. NiSprintf-class rows: none encountered.
  Canon UB encountered (007c6dd0 null name deref; 007cb030 null killer
  deref) was already recorded as not-reproduced in the port headers,
  consistent with the owner's UB rule.
- Pace: 353 rows over ~3 h of lane time ≈ 100–115 rows/h sustained
  (batches of 8–25 rows, ~9–10 min per batch including canon spot-checks).
- Per-row element notes: ~/workspace/openfallout3/vv-52/dispositions.tsv
  (353 rows + header; census verified by set difference against the ledger).
