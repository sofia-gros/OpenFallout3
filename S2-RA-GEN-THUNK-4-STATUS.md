# S2-RA-GEN-THUNK-4 STATUS — independent re-audit of GEN-THUNK-4 slice 4

Lane: S2-RA-GEN-THUNK-4 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit f46313e62b4d6271d7d1d4eaeb3e816dcca68361 on PC
A:\Project\openfo3-s2-w30 (required parent 3a4fbac = slice 3) — 100
generated G-A "Register" rows 301–400 of 522 (ledger-S025 lines 452–551,
VAs 0x00c91f00–0x00c94420) appended to
crates/fo3_ui/src/setting_collection.rs.

## Scope + method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces).
- Own extractor (scratch step2-scratch-ra-gen-thunk-4/audit.py, capstone
  from the prep venv, adapted from the RA-GEN-THUNK-3 audit method but
  re-ranged to rows 301–400): for each row, disassemble the initializer
  body, take the object VA from the body push immediate, read the 12-byte
  .data record (vtable @+0, value @+4, name ptr @+8), read the name string
  byte-exact from .rdata; compare against the committed file text pulled
  from PC git show f46313e.
- Checks: (1) row selection = G-A rows 301–400 in ledger order per the
  prep binary sweep classification, all non-合格 at generation, bespoke
  VAs excluded, no overlap with slices 1–3 (names AND VAs); (2) per-row
  parameters for all 100, incl. verifying the all-numeric / value-bits
  0x0 claim per row from exe bytes; (3) skeleton fidelity ensure →
  Register → exit-cleanup + one shared vtable word + prefix property
  (slices 1–3's generated content unchanged in the 3a4fbac→f46313e diff,
  insertions + header counts only); (4) name overlap vs slices 1–3's 300
  names AND vs w05 S026 set at PC w05 HEAD 376ae2a; (5) naming grep over
  the commit's added lines.

## Verdict — PASS (100/100 rows; checks 1–5 all PASS)

Commit identity verified from PC git: f46313e62b4d6271d7d1d4eaeb3e816dcca68361,
parent = 3a4fbac1e886aae6f82654789a7625878e0253e9 (slice 3, as required),
on branch port/s2-w30. Committed file pulled via git show f46313e
(SHA-256 f6ef4038cbe3d2c589754e82c95d9c707a27157f959581252118fa4b15287a6d,
CRLF-normalised) is identical to the lane's recorded hash; the slice-3
base file likewise matches its recorded hash
(cd8ca8469f14a8f34fcf3518c75bf04eaf1eceaf93b244341c3868222908f6f3).
Commit diff: 776 added lines, 2 deleted lines, 1 file
(crates/fo3_ui/src/setting_collection.rs only) — matches the lane record.

### Check 1 — Row selection: PASS
- The prep binary sweep contains exactly 522 G-A-skeleton rows; rows
  301–400 in ledger order are exactly the 100 VAs 0x00c91f00 (first)
  through 0x00c94420 (last).
- Ledger cross-check (independent of the sweep): file lines 452–551 of
  audit/chunks/ledger-S025.tsv carry exactly these 100 VAs in the same
  order, and all 100 verdicts = 関数がない未実装 (non-合格). ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 100. ✓
- VA overlap with slices 1–3's 300 rows: ∅. ✓

### Check 2 — Per-row parameters (all 100, from exe bytes): PASS 100/100
For every row this lane independently disassembled the body (call pattern
in all 100 bodies is exactly call 0x403080 → call edx ([vtable+4]
Register) → call 0xc00d1f, with the singleton loaded from [0x10701a8] in
100/100), took the object VA from the push immediate before `call edx`,
read the 12-byte record, and compared name + value against the committed
code:
- **All 100 rows are numeric** (0 string rows) and **every row's raw
  value word @+4 in the exe is exactly 0x0** — the lane's "all numeric,
  bits 0x0" claim is verified per row from exe bytes; no nonzero or
  string row hides in the range. Each generated `GameSetting::new(0x0,
  "<name>")` bits equal the exe value word, and each name is byte-exact
  vs .rdata (fFurnitureMarker15–40 DeltaX/Y/Z, then
  fFurnitureMarker01–22 HeadingDelta).
- Extracted object/thunk VAs also match the lane's ga_slice4.json for all
  100 rows (secondary consistency check only; the verdict rests on the
  exe-vs-code comparison above).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-4/
audit-out.json (every row individually recorded with obj/thunk/record/
name/value and ok=true; 100 ok, 0 not-ok). The lane's 11/11 sample
self-check was not relied on.

### Check 3 — Skeleton fidelity + prefix property: PASS
- Binary side: all 100 bodies share the identical call sequence
  ensure-singleton (0x403080) → Register via singleton vtable+4 →
  onexit wrapper (0xc00d1f) with the per-row dtor thunk pushed.
- One shared vtable word across all 100 records, read from the exe:
  0x00db3a94 (single distinct value in the set). ✓
- Generated side: the shared `initialize_setting` body performs
  ensure_setting_collection() → collection.register(...) →
  register_setting_exit_cleanup(...) in that order; 400 per-setting
  initializer functions total, each calling it; exit cleanups run in
  reverse (LIFO) order and remove the setting — matching the prep
  skeleton. No phantom Setting ctor anywhere (D1 avoided). ✓
- Prefix property: in the 3a4fbac→f46313e diff the only deleted lines are
  the 2 module-header lines (300→400 count text); everything else is
  pure insertion. Slices 1–3's first 300 entries and first 300
  initializer functions are byte-identical and in the same order in
  both files. ✓

### Check 4 — Overlap: PASS (disjoint both ways)
- Slice-4 100 names (all distinct) vs slices 1–3's 300 names:
  intersection = ∅.
- Slice-4 100 names vs the w05 setting_collection.rs at PC w05 commit
  376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (1,225 distinct setting names
  extracted by this lane — matches the brief's count): intersection = ∅.

### Check 5 — Naming grep over added lines: PASS
Commit diff (776 added lines — matches the lane record) grepped for
FUN_ / DAT_ / Cls_ / GlobalObjectO2 and canon-address patterns
(0x00c…/0x00d…/0x00f4…-style addresses): zero hits. (Hex literals present
are only the settings' own value bit patterns.)

### Note
PC test counts (51→56/0) are the lane's claim and were not re-run by this
read-only lane; the audit verdict rests on the exe-bytes vs committed-code
comparison above. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-4/
(audit.py, audit-out.json, w30 f463/3a4f + w05 file copies, commit_diff.txt).
No code changes, no ledger edits, no commits made by this lane.
