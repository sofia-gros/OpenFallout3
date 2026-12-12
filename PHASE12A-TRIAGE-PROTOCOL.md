# OpenFallout3 — Phase 12-A Step 4: Differential-Driven Triage Protocol

**Status: PREPARED, NOT EXECUTED** (Phase 12-A sweep lane, 2026-12-04).
Execution waits for the post-integration-round-5 `port/main` tree
(step 4 cross-checks port behaviour; steps 1–3 were binary-side only).

Inputs produced by steps 1–3 (all under `~/workspace/openfallout3/phase12a/`):
`step1_labels.tsv`, `step2b_labels.tsv`, `islands.tsv`,
`island_members.tsv`, `giant_census.json`, `fid_existing_coverage.json`,
`mf_anchors.json`, plus the step-3 FunctionID results in
`PHASE12A-SWEEP-STATUS.md`.

## 0. The decision rule (from PHASE12-PLAN.md §12-A step 4)

A work unit is **port work** only if BOTH hold:

1. its behaviour is **observable** (it can change something a player, a
   test harness, or a save file could ever show), AND
2. that behaviour is **not already owned** — i.e. no completed phase's
   differential evidence already proves the port matches the original
   on that surface.

Everything else is closed with a stated reason. Nothing is silently
omitted (PLAN.md rule). Every one of the 20,466 uncategorized functions
must end step 4 (and step 5) accounted for exactly once.

## 1. Work units (inventory, measured by steps 1–2)

| ID | Unit | Size | Notes |
|---|---|---|---|
| W1 | Giant component I0000, split by entry cluster | 10,821 fns / 1.42 MB | §2 |
| W2 | MASTERFILE anchors inside the giant + neighbourhoods | 14 anchor fns | §3 |
| W3 | Non-singleton small islands, bytes-descending | 752 islands / 2,952 fns | §4 |
| W4 | Threading-hypothesis islands | 19 islands / 24 fns | §5 |
| W5 | Deferred thunks/delegates | 1,611 fns | inherit target's verdict, §6 |
| W6 | Zero-edge singletons | 1,598 fns | vtable/data-xref route, §7 |
| W7 | Weak-vote singletons | 2,405 fns | bulk rule, §7 |

Order of execution: W2 and W1 first (largest hidden-subsystem risk),
then W3 by size, W4 alongside Phase 12-H, W5 mechanically last,
W6/W7 with step 5.

## 2. W1 — the giant, by entry cluster

The giant is the game's shared core (refcount/TLS/sync/container layer,
per its KERNEL32-only API surface) welded to everything that touches
it; it has 1,502 entry points from categorized code. Do NOT triage it
as one unit. Procedure per categorized subsystem S (24 of them;
edge counts in `giant_census.json`):

1. Entry set E(S) = giant members called directly by S-labelled code.
2. Forward-reachable set F(S) = members reachable from E(S) inside the
   giant (BFS over internal edges; overlaps between subsystems are
   expected and recorded, not resolved by fiat).
3. Residual = giant members in no F(S) (reachable only from other
   giant members / uncategorized callers). Report its size; it gets
   the step-5 sampling treatment plus the >200 B rule of §4.3.
4. Apply the §8 test battery to each F(S) as a unit, with S's owning
   phase as the ownership candidate.

Expected outcome (hypothesis, to be falsified): most F(S) close by
reference to S's phase — the giant is the plumbing those phases already
exercised differentially end-to-end (a record load, a save round-trip,
a script run all pass through this layer; the differentials covered
the observable behaviour, not the plumbing's internals).

## 3. W2 — MASTERFILE anchors (form-resolution core)

The 14 anchor functions (list in `mf_anchors.json`) are the
error-reporting sites of the original's form-ID resolution machinery
("Could not find leveled list / quest / ability / sound / texture set /
impact data … for %08X"). Their happy-path neighbours inside the giant
are the resolver itself. Test:

1. Extract each anchor's 2-hop neighbourhood inside the giant.
2. Ownership candidate: Phase 1 (load order / record loading,
   932,168 records, 0 unexplained) + Phase 4 (record semantics).
3. Deciding differential: does the port's form resolution ever
   observably differ — e.g. unresolved-form handling, load-order index
   remapping, leveled-list resolution — on any real ESM content?
   Phase 1's census already walked every record of all 6 ESMs; if the
   resolver semantics differed observably, the census/differentials
   would have shown it. If the step-4 lane confirms that coverage,
   W2 closes by reference; any resolver behaviour NOT exercised by the
   census (e.g. runtime form lookup by editor ID during scripts —
   check Phase 2/3 coverage) becomes a named mini-phase candidate.

## 4. W3 — small islands (752)

Per island, apply the §8 battery. Priority = bytes descending; the
head of the queue (all string-less, so boundary + structure only):

| Island | fns | bytes | Step-2 hypothesis |
|---|---:|---:|---|
| I0001 | 214 | 25,566 | unlabelled |
| I0003 | 61 | 7,235 | havok utility? (agent-handling strings) |
| I0045 | 8 | 6,961 | havok utility? |
| I0019 | 12 | 6,954 | unlabelled |
| I0034 | 9 | 5,981 | unlabelled |
| I0015 | 15 | 5,730 | unlabelled |
| I0085 | 6 | 5,203 | havok utility? |
| I0002 | 126 | 5,059 | unlabelled |
| I0047 | 8 | 4,257 | unlabelled |
| I0004 | 55 | 4,014 | gamebryo utility? |

(Full list: `islands.tsv`.)

4.3 **>200 B rule:** any individual function >200 B inside any unit
gets at minimum a one-line structural note (what it calls, what calls
it) even when its unit closes by reference — large bodies are where
hidden subsystems live (2,057 in the whole mass; 1,207 in the giant).

## 5. W4 — threading islands

19 islands / 24 functions carry direct CreateThread-class or sync
primitive evidence (list in `islands.tsv`). These are inputs to
Phase 12-H (threading behaviour) and to the already-running threading
lane (THREADING-STATUS.md): step 4 does not triage them separately;
it records their verdicts from 12-H's outcome. The giant's sync-heavy
skeleton (§2) is likewise 12-H evidence, with the standing caution
from partA-ghidra.md: Interlocked/TLS/critical-section *use* is
pervasive utility, not proof of a threading subsystem — the observable
question for 12-H is load/streaming behaviour, not these helpers.

## 6. W5 — deferred thunks and delegates (1,611)

1,425 ≤16 B delegates + 186 thunks whose targets sit inside the
unknown mass (the 186 thunks appear in both the step-1 and step-2b
reports; the overlay counts each function once — 1,611 total).
Rule: when the target's
unit receives a verdict, the thunk/delegate inherits it mechanically
(scripted join on `step1_labels.tsv` / `step2b_labels.tsv` target
fields). No independent triage. Any whose target lands in a
mini-phase inherits the mini-phase.

## 7. W6/W7 — singletons

- **W6 zero-edge singletons (1,598):** no direct call edges in either
  direction in `call_edges.tsv` — they are reachable only indirectly
  (vtable slots, callbacks, function pointers), so the call graph
  cannot triage them. Required pre-step (binary-side, can run before
  round 5): a Ghidra export of **data references** to each zero-edge
  function's entry (the original export scanned 1,188,977 references;
  a targeted re-export is a small PC batch). Owning vtable/RTTI class
  names then label most of them (Gamebryo NiRTTI class names are
  descriptive); the §8 battery applies per vtable family.
- **W7 weak-vote singletons (2,405):** boundary votes exist but failed
  the majority rule (mixed neighbourhoods). Bulk rule: group by their
  top-vote subsystem; per group, sample per step-5 method and decide
  the group; groups whose sample shows observable unowned behaviour
  are promoted to W3-style islands.

## 8. Per-unit test battery (the deciding tests)

For each work unit, in order; stop at the first decisive test:

- **T1 — Surface test.** Does the unit touch an observable surface?
  Checklist: ESM record types or subrecords · script opcodes/condition
  functions · GMSTs · save-file bytes · file formats (NIF/KF/DDS/WAV…) ·
  rendering features · audio · input · UI strings/flows · physics
  results · load/streaming timing. Evidence: unit's strings, API
  calls, boundary subsystems, member names. No surface → verdict
  **(ii) no observable surface** (state which checklist items were
  checked).
- **T2 — Ownership test.** Is that surface already differentially
  verified? Cite phase + status file + harness result (e.g. "Phase 1:
  932,168 records, 0 unexplained drops"). Covered → verdict
  **(i) closed by reference** (cite the evidence; do not re-RE).
- **T3 — Port-presence test.** The original has observable behaviour
  the port does not implement (or implements differently) → verdict
  **(iii) mini-phase candidate**: name it, state the observable
  behaviour, name the phase that should have owned it, give a size
  estimate with its basis (unit size + surface complexity).
- **T4 — Insufficient evidence.** If T1–T3 cannot be decided from the
  exports, verdict **(iv) needs-RE**: state exactly what would decide
  it (decompile which function, run which differential) — never guess.

## 9. Recording format

One row per work unit in `phase12a/triage_table.tsv` (created by the
executing lane): unit_id · member_count · verdict · evidence_citation ·
mini_phase_name (if iii) · notes. Plus a reconciliation footer:
steps 1–5 outcomes must sum to exactly 20,466, each function counted
once, with W5 inheritance applied last.

## 10. What this prep deliberately did NOT do

No triage verdicts are recorded here. No port code was read for
ownership cross-checks (that is step 4 execution, post-round-5). The
giant's entry-cluster split (§2) is specified but not computed; the
W6 data-reference export is specified but not run.
