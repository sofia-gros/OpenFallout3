# S2-RA-GEN-THUNK-2 STATUS — independent re-audit of GEN-THUNK-2 slice 2

Lane: S2-RA-GEN-THUNK-2 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit 8476fe4b8b0e9e4e172718734c11f6aa0f2b815e on PC
A:\Project\openfo3-s2-w30 (required parent 5feb529 = slice 1) — 100 generated
G-A "Register" rows 101–200 of 522 (ledger-S025 lines 141–241, VAs
0x00c873d0–0x00c89ac0) appended to crates/fo3_ui/src/setting_collection.rs.

## Scope + method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces; D2–D6 honoured:
  byte-exact strings incl. trailing spaces / dual spellings, shared "-"
  key, AL byte-width — the latter two do not arise in this G-A range).
- Own extractor (scratch step2-scratch-ra-gen-thunk-2/audit.py, capstone
  from the prep venv, adapted from the slice-1 audit method but re-ranged
  to rows 101–200 and re-derived independently): for each row, disassemble
  the initializer body, take the object VA from the body push immediate,
  read the 12-byte .data record (vtable @+0, value @+4, name ptr @+8),
  read name/default strings byte-exact from .rdata; compare against the
  committed file text pulled from PC git show 8476fe4.
- Checks: (1) row selection = G-A rows 101–200 in ledger order per the
  prep binary sweep classification, all non-合格 at generation, bespoke
  VAs 0x00c85c80/0x00c955d0/0x00c99510 excluded, no overlap with slice 1
  (names AND VAs); (2) per-row parameters for all 100; (3) skeleton
  fidelity ensure → Register → exit-cleanup + one shared vtable word
  0x00db3a94 + prefix property (slice 1's generated content unchanged,
  new initializers appended after slice 1's 100); (4) name overlap vs
  slice 1's 100 names AND vs w05 S026 set at PC w05 HEAD 785349e
  (1,200 names claimed); (5) naming grep over the commit's added lines.

## Verdict — PASS (100/100 rows; checks 1, 3, 4, 5 all PASS)

Commit identity verified from PC git: 8476fe4b8b0e9e4e172718734c11f6aa0f2b815e,
parent = 5feb52940763f3306ed803d45d8d5f05cff22cea (slice 1, as required).
Committed file pulled via git show 8476fe4 (SHA-256
4ef2298f69fa9e9a93d080a87032d112f54d2cfeef08718ee94b15b20cc35ddf) is
byte-identical (cmp) to the lane's scratch copy. Commit diff: 866 added
lines, 2 deleted lines (the module-header count lines only), 1 file.

### Check 1 — Row selection: PASS
- The prep binary sweep contains exactly 522 G-A-skeleton rows; rows
  101–200 in ledger order are exactly the 100 VAs 0x00c873d0 (first) through
  0x00c89ac0 (last), identical 1:1 to the lane's ga_next100.json VA sequence
  and ledger lines 141–241 (line 236 is a non-G-A row, hence absent).
- All 100 verdicts at generation time = 関数がない未実装 (non-合格). ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 100. ✓
- VA overlap with slice 1's 100 rows: ∅. ✓

### Check 2 — Per-row parameters (all 100, from exe bytes): PASS 100/100
For every row this lane independently disassembled the body (call pattern
in all 100 bodies is exactly call 0x403080 → call edx ([vtable+4] Register)
→ call 0xc00d1f, with the singleton loaded from [0x10701a8] in 100/100),
took the object VA from the push immediate before `call edx`, read the
12-byte record, and compared name + value against the committed code:
- 90 string rows (name prefix `s`, rows 6–95 of the slice — the
  sKarmicTitle{Good,Neutral,Evil}01–30 sets): name and default string both
  byte-exact vs .rdata (byte counts compared, not visual equality; no
  trailing-space or empty-string cases occur in this slice).
- 10 numeric rows (rows 1–5: fAlign*Karma; rows 96–100: fConfidence*):
  name byte-exact and the generated `GameSetting::new(0x…)` bits equal the
  raw value word @+4 (e.g. row 96 fConfidenceFoolhardy = 0x00000000,
  row 100 fConfidenceCowardly = 0x447a0000).
- Extracted object/thunk VAs also match the lane's ga_next100.json for all
  100 rows (secondary consistency check only; the verdict rests on the
  exe-vs-code comparison above).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-2/
audit-out.json (every row individually recorded with obj/thunk/record/
name/value and ok=true; 100 ok, 0 not-ok). Lane's claim of 90 string +
10 float rows confirmed; its 11/11 sample self-check was not relied on.

### Check 3 — Skeleton fidelity + prefix property: PASS
- Binary side: all 100 bodies share the identical call sequence
  ensure-singleton (0x403080) → Register via singleton vtable+4 →
  onexit wrapper (0xc00d1f) with the per-row dtor thunk pushed.
- One shared vtable word across all 100 records, read from the exe:
  0x00db3a94 (single distinct value in the set). ✓
- Generated side: the shared `initialize_setting` body performs
  ensure_setting_collection() → collection.register(...) →
  register_setting_exit_cleanup(...) in that order; 200 per-setting
  initializer functions total, each calling it; exit cleanups run in
  reverse (LIFO) order and remove the setting — matching the prep
  skeleton. No phantom Setting ctor anywhere (D1 avoided). ✓
- Prefix property: diff of the 5feb529 file vs the 8476fe4 file has
  exactly three hunks — the 2 module-header lines (100→200 count), one
  pure insertion block (lines 1099–1924: slice-2 statics + initializers),
  and one pure insertion block (lines 1967–2004: new tests). Slice 1's
  first 100 entries and first 100 initializer functions are byte-identical
  and in the same order in both files. ✓

### Check 4 — Overlap: PASS (disjoint both ways)
- Slice-2 100 names vs slice 1's 100 names: intersection = ∅.
- Slice-2 100 names vs the w05 setting_collection.rs at PC w05 commit
  785349e (1,200 distinct setting names extracted by this lane — matches
  the brief's count): intersection = ∅.

### Check 5 — Naming grep over added lines: PASS
Commit diff (866 added lines — matches the lane record) grepped for
FUN_ / DAT_ / Cls_ / GlobalObjectO2 and canon-address patterns
(0x00c…/0x00d…/0x00f4…-style addresses): zero hits. (Hex literals present
are only the settings' own value bit patterns, e.g. 0x447a_0000.)

### Note
PC test counts (41→46/0) are the lane's claim and were not re-run by this
read-only lane; the audit verdict rests on the exe-bytes vs committed-code
comparison above. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-2/
(audit.py, audit-out.json, w30 8476/5feb + w05 file copies, commit_diff.txt).
No code changes, no ledger edits, no commits made by this lane.
