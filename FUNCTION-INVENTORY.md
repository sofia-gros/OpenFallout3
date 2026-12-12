# OpenFallout3 — Function Inventory (working ledger for the body-match pass)

Scaffold built 2026-12-04 under the owner's corrected definition
(Phase 12 plan, amendment #3). Regenerable with
`build_function_inventory.py`.

## Organization: BY CANON SOURCE FILE (owner rule)

The unit of this inventory is the **canon source file** — an
f3_decomp unit from `f3_decomp/build/units.json` — not the
feature or subsystem. Feature-by-feature accounting forgets
the seams where features mesh; file-by-file covers them by
construction. Structure:

- `FUNCTION-INVENTORY-BY-FILE.tsv` — one row per canon file:
  its function counts by state, its **file state**, the owner
  phases the triage assigned inside it, and `port_files` —
  the port-side files that implement this canon file, recorded
  per canon file by the body-match pass (blank at scaffold).
- `FUNCTION-INVENTORY.tsv` — one row per function (49,356),
  sorted by canon file, then VA: the functions of each file
  with their individual states.

units.json defines 2,139 build units over **1,712 distinct
source files** (some files build as several units under
different flags); the rollup is per source file: 1,712 canon
files + 1 pseudo-file for Ghidra functions with no unit
binding = **1,713 rollup rows**.

## The standard

100% is the Horizon/Sunrise standard: the **full function
inventory at difference zero**. Every function of the original
binary is in scope — gameplay-reachable or not; nothing is
discarded, there is no reachability scoping, no
measured-residue category, and no identity-only classification
as a final state. "Match" means the function's **insides**
match the original's source: same computation, branches,
constants and order — not merely the same outputs on tested
inputs. Working texts: f3_decomp (byte-matching decompilation
of the canon binary; VAs resolved via its `build/units.json`)
and our Ghidra project; the binary is canon on any
disagreement.

## Function states (the only four)

- **implemented-and-body-matched** — a port counterpart exists
  AND its body has been read against the original's body and
  matched (computation, branches, constants, order).
- **implemented-not-body-verified** — a port counterpart
  implements the behaviour and the surface was differentially
  verified, but the body has never been compared line-by-line.
- **divergence-open** — a known gap/mismatch is filed against
  this function (an O-item or equivalent).
- **not-yet-read** — nobody has read the body for matching
  purposes. Identity/reachability classifications land here.

**File state** rolls its functions up: `complete` = no
f3-only VAs pending and every function body-matched;
`has-open-divergence` = at least one divergence-open function;
`not-started` = every function not-yet-read (or no function
rows yet); otherwise `partial`.

## Row universe and sources

One row per function of the binary: all **49,356** Ghidra
functions (`exports/functions.tsv`), merged from:

| Source | Rows | What it contributes |
|---|---:|---|
| `f3_decomp/build/units.json` | 36,212 of 49,356 bound | canon file + symbol per VA (cross-checked against `phase12a/bridge.tsv`: 0 disagreements) |
| `phase12a/member_verdicts.tsv` (P12-1 triage) | 20,466 | verdict, owner phase, evidence — **starting map only** |
| `exports/func_clusters.tsv` (partA) | 49,356 | subsystem + tier (provenance columns, not the organization) |

Function-row columns: `va, canon_file, name, ghidra_name,
subsystem, tier, body_size, is_thunk, source_set,
triage_verdict, owner, state, evidence`. `name` is the
f3_decomp symbol where a unit binding exists, else the Ghidra
name.

## Scaffold mapping rules (how the starting states were set)

- Triage verdict (i) VERIFIED-owned (13,984) →
  implemented-not-body-verified. The named phase verified the
  surface differentially; it did not compare bodies.
- Triage verdict (ii) NOT-IN-PLAY (6,478) → not-yet-read.
  Under the corrected standard this verdict is not a final
  state; these functions are in scope like all others.
- Triage verdict (iii) WORK-filed (4) → divergence-open
  (VAs 004bf910 → O3, 00508c90 → O24, 00658360 + 00ce86e0 → O5).
- partA-categorized functions (28,890) → implemented-not-body-verified,
  except the three classes with **no port counterpart at all**
  — `eh_stub` (12,472, compiler exception-handling stubs),
  `memory_alloc` (200), `network_winsock` (24) → not-yet-read.
- **implemented-and-body-matched = 0 at scaffold time.**
  Individual lane arbitrations did read specific original
  functions (save producer/consumer pairs, the AV registrar,
  the NiControllerSequence writer, and similar), but no per-VA
  ledger of a *completed body comparison* exists, so no row is
  promoted on that basis. The pass promotes rows as it performs
  the comparisons; P12-1's classification reads (step-5 samples,
  P12-1b's 10 deep reads) are recorded in each row's triage
  evidence text, not in its state.

## Counts (2026-12-04 scaffold)

Function states:

| State | Triage set (20,466) | partA set (28,890) | Total (49,356) |
|---|---:|---:|---:|
| implemented-and-body-matched | 0 | 0 | **0** |
| implemented-not-body-verified | 13,984 | 16,194 | **30,178** |
| divergence-open | 4 | 0 | **4** |
| not-yet-read | 6,478 | 12,696 | **19,174** |

File states (1,713 rollup rows): **complete 0 · partial 1,509 ·
not-started 200 · has-open-divergence 4.**

Canon coverage: 36,212 / 49,356 functions (73.4%) are bound to
a canon file; of the triage set, 20,198 / 20,466 (98.7%). The
remaining 13,144 functions sit in the pseudo-file
`(no f3 unit binding - Ghidra-only)` until the pass binds or
reads them in Ghidra.

**Reconciliation item for the pass:** units.json binds
**27,469 VAs that have no Ghidra function row** (f3_decomp
splits some functions Ghidra merged, and may cover functions
Ghidra did not find). They are counted per canon file in the
rollup's `f3_only_vas_pending` column. Any that prove to be
distinct functions join `FUNCTION-INVENTORY.tsv` as new rows;
a canon file cannot be `complete` while it has any pending.

## How the following pass uses this ledger

Work **file by file**: take a canon file, read every function's
original body (the f3 source; Ghidra on disagreement or no
binding), compare against the port counterpart's body, record
the port files in the rollup's `port_files`, then either
promote each function to implemented-and-body-matched, or file
the divergence, fix it, and re-verify the row. A function with
no port counterpart gets one implemented, or a filed
divergence until it does. The pass is complete — and 12-GATE
precondition 5 is met — when every canon file is `complete`.
