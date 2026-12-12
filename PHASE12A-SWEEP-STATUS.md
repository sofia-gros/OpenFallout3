# OpenFallout3 — Phase 12-A Sweep (steps 1–3 + step-4 prep) — STATUS

Lane started 2026-12-04 12:34 JST. Analysis only — no port code changes,
no git writes, no builds. Approach per PHASE12-PLAN.md §12-A (5 steps);
this lane executes steps 1–3 and prepares (does not execute) step 4.

## Inputs (verified on the VM, 2026-12-04)

| Export | Rows | Content |
|---|---|---|
| exports/functions.tsv | 49,356 | entry, name, namespace, body_size, is_thunk, is_external |
| exports/func_clusters.tsv | 49,356 | entry, name, subsystem, tier (uncategorized = 20,466, tier "-") |
| exports/call_edges.tsv | 166,808 | internal caller→callee edges |
| exports/func_refs.tsv | 49,356 | per-function referenced strings + called import APIs |
| exports/imports.tsv | 313 | library, api_name |
| exports/strings.tsv | 22,530 | defined strings |

Baseline reconciliation target: uncategorized set = **20,466** (41.47%).

## Progress log

- 12:34 JST — lane start; plan §12-A + partA-ghidra.md method read; exports verified.

## Step 1 — mechanical reduction — DONE (12:41 JST)

Script: `phase12a/step1_mechanical.py`; output: `phase12a/step1_labels.tsv`,
`phase12a/step1_summary.json`.

Baseline reconciliation (all match the plan's measured slices):
total uncategorized **20,466**; body bytes **2,255,868** (≈2.26 MB);
boundary set (called by ≥1 categorized fn) **4,226**. Slice note: the
plan's size buckets (≤16 B = 3,953; 17–200 B = 14,456) are size-only;
slicing thunks first gives 320 thunks (319 of them ≤16 B, 1 of 17–200 B)
+ 3,634 non-thunk ≤16 B + 14,455 non-thunk 17–200 B + 2,057 >200 B —
same total, reconciled exactly.

| Cut | Count | Disposition |
|---|---:|---|
| thunk → categorized callee (inherit label) | 122 | labelled (a) |
| thunk → uncategorized callee | 198 | deferred — resolves with target's island |
| ≤16 B, single categorized callee (inherit) | 176 | labelled (a) |
| ≤16 B, categorized-caller majority | 60 | labelled (a) |
| ≤16 B, single uncategorized callee (delegate) | 1,425 | deferred — resolves with target's island |
| ≤16 B, no decisive evidence | 1,973 | accessor/stub class (b) |
| **Labelled at step 1** | **358** | |
| **Accessor-dismissed** | **1,973** | |
| **Deferred to islands** | **1,623** | |
| **Remaining unknown → step 2** | **18,135** | |

Step-1 labels by subsystem: renderer_gamebryo 112, eh_stub 57, havok 57,
save_load 39, ui_menus 23, world_cell_terrain 20, memory_alloc 14,
renderer_d3d9 13, ai_pathing 11, combat_gameplay 4, quests_dialogue 4,
scripting 2, esm_loading 1, input 1.

Export gap found: ~700 functions in the 0x00A8xxxx–0x00AAExxx band have
no row in func_refs.tsv (no string/API evidence available for them);
quantified per island in step 2.

## Step 2 — island clustering — DONE (12:52 JST)

Scripts: `phase12a/step2_islands.py`, `phase12a/step2b_names_singletons_giant.py`.
Outputs: `islands.tsv`, `island_members.tsv`, `islands_summary.json`,
`step2b_labels.tsv`, `giant_census.json`.

**Structural verdict: the unknown mass is not a set of separate islands.**
Over the 18,135 post-step-1 unknowns (15,584 internal edges), the
undirected call graph yields **5,115 components**:

| Component class | Count | Functions |
|---|---:|---:|
| **Giant component I0000** | 1 | **10,821** (1,422,094 B) |
| 101–500 fns | 2 | 340 |
| 21–100 fns | 7 | ~290 |
| 6–20 fns | 77 | ~880 |
| 2–5 fns | 666 | ~1,440 |
| Singletons | 4,362 | 4,362 |

**Giant census (I0000)** — entered from *every* categorized subsystem
(1,502 distinct entry points; caller edges: eh_stub 5,840,
renderer_gamebryo 4,081, ui_menus 1,851, combat 1,070, world 1,052,
havok 619, save_load 600, ai 590, facegen 433, …). Its direct API
surface is almost purely KERNEL32 utility: InterlockedDecrement ×420,
InterlockedIncrement ×136, TlsGetValue ×117, InterlockedCompareExchange
×34, critical-section calls ×~78, WaitForSingleObject ×9, semaphores/
events ×~14. String anchors are nearly absent (MASTERFILE members: 14;
source paths: 2). Reading: **the giant is the game's shared core utility
layer** (intrusive refcounting — the ×420 InterlockedDecrement is the
NiPointer-style refcount — TLS, sync primitives, containers/strings),
plus everything welded to it; 1,207 members are >200 B and are where
genuinely hidden logic would sit. The ESM data layer is *not* in the
giant by string evidence (only 14 MASTERFILE anchors — named for step 4).

**Step-2b labels** (from the 317 named members + singletons):
named thunks 196 (10 inherit a categorized target; 186 point into the
unknown mass), CRT/MFC by name 97, pre-existing FID-conflict names 4,
singleton boundary-majority labels 286, singleton own-evidence labels
18. Deliberately NOT name-classified: `CreateObject` ×19 and
`GetFormatID` (ambiguous). Singleton votes that failed the majority
rule: 2,405 (recorded in step2b_labels.tsv, not labelled); singletons
with no categorized neighbour at all: 1,598.

**Running reconciliation:** (a) labelled 672 · (b) library/accessor
2,074 · **resolved 2,746 / 20,466** · remaining 17,720 (giant 10,821 +
weak/isolated singletons 4,003 + small islands/deferred ~2,896).

## Step 3 — FunctionID bulk identification — DONE (13:14 JST)

Method: the original `fallout3` project was NOT touched. It was copied
(570 MB) to `A:\Project\openfo3-re\staging\fidproj\` (left in place;
manager may delete) and `analyzeHeadless` processed the copy with the
default analyzer set incl. FunctionID (FID libraries on disk:
vs2012/2015/2017/2019 + vsOlder, x86+x64), `ExportNames.java` as
post-script. Analysis time 593 s. Diff computed by
`phase12a/step3_diff.py` (`fid_diff_summary.json`, `fid_new_names.tsv`).

**Result: incremental FID yield over the whole binary = 1 rename**
(`__seh_longjmp_unwind4@4`, an SEH/CRT helper, in the unknown mass).
Per-cluster hit rates:

| Cluster | Pre-existing library/FID naming | Fresh-pass yield |
|---|---:|---:|
| Giant I0000 (10,821) | 91 (0.8%) | 0 |
| Singletons (4,362) | 55 (1.3%) | 0 |
| Islands 2–100 (2,612) | 113 (4.3%) | 1 |
| Islands 101–500 (340) | 58 (17%, mostly named thunks) | 0 |
| Step-1-resolved (2,331) | 127 (5.4%) | 0 |

**Verdict: FunctionID is exhausted for this binary.** The CRT/library
code FID can recognize by hash was already named in the project's
original analysis (the named CRT band sits mostly in already-categorized
space; the 4 `FID_conflict:` names in the mass prove that pass ran).
The remaining unknown mass is game/vendor code that does not hash-match
the shipped VS libraries — steps 4–5, not FID, are where it gets decided.

Side observation (outside this lane's frame, for the manager): the
copy's re-analysis reports 52,808 functions vs 49,356 in the exports of
record (+3,452 function starts found by the fresher analysis). The
20,466 reconciliation in this lane is against the exports of record;
if the canonical project is ever re-exported, the census baseline
moves. The canonical project was not modified.

## Final reconciliation (steps 1–3, overlay)

`phase12a/func_clusters_overlay.tsv` — one row per function, outcomes:

| Outcome | Count |
|---|---:|
| labelled with a subsystem (a) | 672 |
| CRT/library by name (b) | 101 |
| CRT/library by fresh FID (b) | 1 |
| accessor/stub class (b) | 1,973 |
| deferred — inherits island verdict at step 4 | 1,611 |
| island members awaiting step-4 triage | 16,108 |
| **Total** | **20,466** ✓ |

Resolved outright by steps 1–3: **2,747** (13.4%). The remaining
17,719 are fully inventoried (island id + hypothesis + evidence per
function) for step 4, whose protocol is written and waiting on the
post-round-5 tree. Step 5 (residue sampling) not started, per brief.

## Deliverables

- `PHASE12A-SWEEP-STATUS.md` (this file)
- `PHASE12A-TRIAGE-PROTOCOL.md` — step-4 protocol (prepared, not executed)
- `phase12a/` — scripts (step1/step2/step2b/step3_diff/step3b_overlay),
  `step1_labels.tsv`, `step2b_labels.tsv`, `islands.tsv`,
  `island_members.tsv`, `giant_census.json`, `mf_anchors.json`,
  `fid_existing_coverage.json`, `fid_diff_summary.json`,
  `fid_new_names.tsv`, `func_clusters_overlay.tsv`, summaries.

## Open questions

- Q1: Would a *forced* FunctionID run with every .fidbf explicitly
  enabled differ from the default-set pass? Expected marginal (the
  default set is what produced the existing CRT naming, and yields
  have flatlined at 1), but not proven; a forced run needs GUI option
  changes or a fresh-import analysis — heavier PC time, schedule when
  the owner is not playing.
- Q2: The +3,452 function starts in the copy's re-analysis — do any
  fall inside the address ranges of the 20,466 and change island
  structure? Answering needs a call-edge re-export from the copy;
  only worth it if the manager decides to re-baseline the census.
- Q3: 363 R members (143 in the giant) have no func_refs row and the
  ~700-function 0x00A8xxxx–0x00AAExxx band is missing from
  func_refs.tsv entirely — an export gap, not a binary fact. Step 4's
  W6 data-reference export would close it as a by-product.

## Step 4 — triage protocol (PREP) — DONE (13:05 JST)

Protocol written: `PHASE12A-TRIAGE-PROTOCOL.md` (sibling file).
Contents: the decision rule (observable AND unowned ⇒ work), seven
work units with measured inventories — W1 giant-by-entry-cluster
(1,502 entry points; per-subsystem forward-reach sets), W2 the 14
MASTERFILE anchors (form-resolution error sites; ownership candidate
Phase 1, deciding differential stated), W3 752 small islands
bytes-descending (top-10 table included), W4 threading islands →
12-H, W5 deferred thunks/delegates (1,809) inherit target verdicts,
W6 zero-edge singletons (1,598) need a data-reference/vtable export
(specified, not run), W7 weak-vote singletons (2,405) bulk-group rule —
plus the per-unit test battery T1–T4 (surface → ownership →
port-presence → needs-RE), the recording format, and the exact-20,466
reconciliation requirement. No verdicts recorded; execution waits for
the post-round-5 tree, as specified. (W5 count corrected to 1,611 in
the protocol — the step reports double-counted 186 thunks.)
