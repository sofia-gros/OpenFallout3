# S2-GEN-LOADSAVE-PREP — status (2026-12-05, COMPLETE)

Lane: generation-prep for GEN-FAMILIES-1 family #5, NiObject Load/SaveBinary pairs.
VM-side only. No ledger edits, no worktree edits, no PC work. Nothing flagged.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-loadsave/

## 1. Row-set definition (operational)
Census claimed 267 rows / 26 ledgers; that count does NOT reproduce from the
current ledgers under any clean predicate (ledgers moved since the census —
intervening batches flipped rows). Measured today on audit/chunks/ledger-*.tsv:
- any LoadBinary/SaveBinary mention (symbol or trace): 261 total, 231 remaining
  (未実装 172 + 中身が違う 59), 24 ledgers — but this pool includes helpers and
  factories that merely CALL a LoadBinary (e.g. a Volume factory, a Havok
  constraint saver), which are NOT themselves Load/SaveBinary functions.
- merged/ continuation ledgers add 70 more remaining mention-rows (re-records).
OPERATIONAL SET adopted (per brief's fallback rule): a remaining row whose canon
function IS a class's LoadBinary/SaveBinary, identified by the canon_trace SIG
line or canon_symbol naming LoadBinary/SaveBinary (incl. "(LoadBinary)"
annotations on FUN_ symbols). **95 rows / 15 ledgers** (89 named gamebryo2.2
files, 4 staging, 2 other). List: scratch/operational_set.tsv.
Of the 95, exactly 3 are coverage-gap marker rows, not functions (see §2).

## 2. VA-space verdict — REAL exe space (evidence basis: REAL-exe)
Evidence basis: **REAL-exe** — VAs were checked against the actual binary
~/workspace/openfallout3/playercam-work/Fallout3.exe (PE imagebase 0x400000),
not only the twin. 92/95 ledger VAs are exact function entries in the twin's
function_index.json (twin VA space = exe VA space; twin is a byte-identical
rebuild of this exe v1.7.0.3). 16-row stratified sample disassembled from the
REAL exe (capstone): every sample shows a plausible thiscall prologue, and call
targets cross-confirm the ledger traces (e.g. NiSingleInterpController::LoadBinary
@008b2710 calls 0x8a8500 = NiInterpController::LoadBinary, its recorded base).
The 3 non-bound VAs (00eb5410 NiSphere::SaveBinary, 00c2cf90
NiPSysColorModifier::LoadBinary, 00c430d0) are exactly the rows whose ledger
traces are coverage-gap marker notes — not real functions; excluded, not guessed.
Unlike family #1 (NiRTTI), there is NO VA-space shift for this family: ledger
VAs hold the expected bodies in the real exe. Scratch: va_check_results.tsv.

## 3. Structural analysis — what a pair actually does
Per class (from traces + twin sources, e.g. nipoint2.cpp, geometry data):
1. Call the base class's LoadBinary/SaveBinary (57/95 traces show it explicitly).
2. A sequence of typed primitive stream reads/writes (float/u32/bool/byte,
   fixed arrays) and sub-object LoadBinary/SaveBinary calls, in field order.
3. Deviations: stream-version gates (18/95, e.g. `version >= 0x14000002`),
   other conditionals (34/95 have any IF), count-driven loops over arrays
   (13/95), object-link resolution / DeserializeObject / SaveLinkID (14/95),
   endian swap handling (1/95), pointer-vs-bool presence gates + allocation
   (geometry-data family — the extreme case, NiTriBasedGeomData::LoadBinary
   trace alone is 30 tokens with nested version/presence logic).
Trace size: median 6 tokens, max 30. Only 2 classes have both Load and Save
sides inside the remaining set — most pairs are split (mate already PASS/合格
or in another ledger), so generation is per-function, not per-pair.

## 4. Generatability assessment (main deliverable) — LESS uniform than RTTI/F004
- **Tier 1 — machine-generatable: 31/95 rows.** Straight-line traces (no IF /
  loop / endian / link) whose every op is one of: base call, typed primitive
  field read/write, sub-object Load/SaveBinary, constant-assign, raw fixed-size
  buffer op, stream epilogue. Full parameter table extracted mechanically:
  scratch/parameter_table.tsv (per row: ordered op/field sequence).
- **Draft: 23 of the 31** survive clean naming + payload validation and are in
  scratch/load_save_specs.rs (spec table, descriptive names only, grep for
  FUN_/DAT_/Cls_/GlobalObjectO2 = 0 hits, census tests included). 8 dropped at
  draft stage, named in generate_draft.py output and below: 00ac00d0, 008baab0,
  008ccb60, 0061aa60, 0083fa20, 00833ab0, 00abfea0, 00abbc00 — reasons: field
  payload not cleanly extractable (bare x/y members, stream-member grabbed) or
  class name only available as a twin placeholder. They stay in
  parameter_table.tsv for hand-checked generation; parameters were NOT guessed.
- **Tier 2 — bespoke-but-small: 23/95 rows.** Straight-line, but with link-ID
  writes, DeserializeObject resolution, or idiosyncratic helper calls
  (spline AssignSplineObject, SaveLinkID, color helpers). Hand implementation,
  short bodies. Listed in scratch/excluded_rows.tsv (reason "unclassified ops").
- **Tier 3 — bespoke: 41/95 rows.** Version gates / conditionals / loops /
  endian / presence-gate allocation logic. Hand implementation from the trace,
  geometry-data rows first-class examples. Listed in excluded_rows.tsv with
  per-row reasons. Includes the 3 coverage-gap marker rows (not functions).

## 5. Recommended integration shape (follow-up lane)
- Crate: **fo3_nif** — the port's NiStream already lives there
  (crates/fo3_nif/src/stream.rs, BATCH-21/26 NISTREAM precedent, which flipped
  rows in that crate). Add module `crates/fo3_nif/src/stream_load_save.rs`
  holding the LOAD_SAVE_SPECS table + per-class functions written against
  NifStream; if a class's port type lives in fo3_gamebryo_core, implement that
  row there against the same spec table instead (decide per row at integration;
  fo3_nif already depends on fo3_gamebryo_core).
- Worktree: any free pool tree (port/s2-wNN) from openfo3-int6 base, per
  STEP2-STATUS pool rules; PC build/test, private CARGO_TARGET_DIR on A:.
- Slice sizes: Tier 1 in 2 slices (~12 rows each, mirroring the 23-row draft,
  +8 hand-checked rows as a third small slice); Tier 2 in slices of ~8;
  Tier 3 per-file (work unit = canon source file, per RULES.md), no batching
  across files. Independent re-audit per slice before any flip, as usual.
- Expected yield if Tier 1 lands fully: 31 rows; do NOT promise Tier 2/3 as
  generation — they are ordinary hand-implementation work with good traces.

## Artifacts (all in ~/workspace/openfallout3/step2-scratch-gen-loadsave/)
operational_set.tsv (95 rows) · structure_table.tsv (per-row shape flags) ·
parameter_table.tsv (31 Tier-1 rows, field sequences) · excluded_rows.tsv
(64 rows with reasons) · load_save_specs.rs (23-row draft) ·
va_check_results.tsv · all_loadsave_rows.tsv / remaining_rows.tsv (mention pool)
· scripts: extract_rows.py, va_check.py, va_check2.py, analyze.py,
extract_params.py, generate_draft.py
