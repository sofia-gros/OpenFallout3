# S2-RA-GEN-THUNK-5 STATUS — independent re-audit of GEN-THUNK-5 slice 5

Lane: S2-RA-GEN-THUNK-5 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit 0ceb322ea4d43f617cd21bf4de15f7d4395e386f on PC
A:\Project\openfo3-s2-w30 (required parent f46313e62b4d6271d7d1d4eaeb3e816dcca68361
= slice 4) — 100 generated G-A "Register" rows 401–500 of 522
(ledger-S025 lines 552–793, VAs 0x00c94480–0x00c9f790) appended to
crates/fo3_ui/src/setting_collection.rs.

## Scope + method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces).
- Own extractor (scratch step2-scratch-ra-gen-thunk-5/audit.py, capstone
  from the prep venv, adapted from the RA-GEN-THUNK-4 audit method,
  re-ranged to rows 401–500): for each row, disassemble the initializer
  body, take the object VA from the body push immediate, read the 12-byte
  .data record (vtable @+0, value @+4, name ptr @+8), read the name string
  byte-exact from .rdata; compare against the committed file text pulled
  from PC git show 0ceb322.
- Checks: (1) row selection = G-A rows 401–500 in ledger order per the
  prep binary sweep classification, all 関数がない未実装, bespoke VAs
  excluded, disjoint from slices 1–4; (2) per-row parameters for all 100,
  incl. the 8-string / 92-numeric claim verified per row from exe bytes;
  (3) skeleton fidelity ensure → Register → exit-cleanup + one shared
  vtable word + prefix property (slices 1–4 unchanged, insertions +
  header counts only); (4) name overlap vs slices 1–4's 400 names AND vs
  w05 S026 set at PC w05 HEAD 9a40e5c; (5) naming grep over added lines.

## Verdict — PASS (100/100 rows; checks 1–5 all PASS)

Commit identity verified from PC git: 0ceb322ea4d43f617cd21bf4de15f7d4395e386f,
parent = f46313e62b4d6271d7d1d4eaeb3e816dcca68361 (slice 4, as required).
Committed file pulled via git show 0ceb322 (SHA-256, CRLF-normalised =
no CRLF present) f483107125fcbbec6aac11f1999e1328f19ac640c42799e3310317562300a229
— identical to the lane's recorded hash f4831071…. The slice-4 base file
likewise matches its recorded hash
(f6ef4038cbe3d2c589754e82c95d9c707a27157f959581252118fa4b15287a6d).
Commit diff: 789 added lines, 2 deleted lines, 1 file
(crates/fo3_ui/src/setting_collection.rs only) — matches the lane record.

### Check 1 — Row selection: PASS
- The prep binary sweep contains exactly 522 G-A-skeleton rows; rows
  401–500 are exactly the 100 VAs 0x00c94480 (first) through 0x00c9f790
  (last), in ledger order.
- Ledger cross-check (independent of the sweep): ledger-S025.tsv lines
  for these VAs span exactly lines 552–793 (min/max verified per row),
  all 100 verdicts = 関数がない未実装, and every VA's ledger line matches
  the lane's recorded line. ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 100. ✓
- VA overlap with slices 1–4's 400 rows: ∅. ✓

### Check 2 — Per-row parameters (all 100, from exe bytes): PASS 100/100
For every row this lane independently disassembled the body (call pattern
in all 100 bodies is exactly call 0x403080 → call edx ([vtable+4]
Register) → call 0xc00d1f, singleton loaded from [0x10701a8] in 100/100),
took the object VA from the push immediate before `call edx`, read the
12-byte record, and compared name + value against the committed code:
- **Type split independently counted from exe bytes: 8 string + 92
  numeric — exactly the lane's claim.** For each of the 8 string rows the
  value slot @+4 IS the .rdata pointer and the string bytes match the
  generated `GameSetting::new_string(...)` byte-exactly:
  sArmorWeightLight='Light', sArmorWeightHeavy='Heavy',
  sRandomDoorTeleportFailureMessage='This door leads nowhere.' (24 B),
  sDefaultCellName='Wilderness', sSpecNameCombat='Combat',
  sSpecNameMagic='Magic', sSpecNameStealth='Stealth',
  sNoviceSkillLevelText='You have a basic understanding of this skill.'
  (45 B).
- For all 92 numeric rows the generated bits equal the raw value word
  @+4 in the exe exactly; each name is byte-exact vs .rdata.
- Extracted object/thunk VAs, names, values and ledger lines also match
  the lane's ga_slice5.json for all 100 rows (secondary consistency
  check only; the verdict rests on the exe-vs-code comparison).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-5/
audit-out.json (100 rows, ok=true ×100). The lane's 11/11 sample
self-check was not relied on.

### Check 3 — Skeleton fidelity + prefix property: PASS
- Binary side: all 100 bodies share the identical call sequence
  ensure-singleton (0x403080) → Register via singleton vtable+4 →
  onexit wrapper (0xc00d1f) with the per-row dtor thunk pushed.
- One shared vtable word across all 100 records, read from the exe:
  0x00db3a94 (single distinct value). ✓
- Generated side: the shared `initialize_setting` body performs
  ensure_setting_collection() → collection.register(...) →
  register_setting_exit_cleanup(...) in that order; 500 per-setting
  initializer functions total, each calling it; exit cleanups run in
  reverse (LIFO) order and remove the setting. No phantom Setting ctor
  anywhere (D1 avoided). ✓
- Prefix property: in the f46313e→0ceb322 diff the only deleted lines
  are the 2 module-header lines (400→500 件 / 16→20 ブロック count text);
  everything else is pure insertion (789 added). Slices 1–4's first 400
  entries and first 400 initializer functions are byte-identical and in
  the same order in both files. ✓

### Check 4 — Overlap: PASS (disjoint both ways)
- Slice-5 100 names (all distinct) vs slices 1–4's 400 names:
  intersection = ∅.
- Slice-5 100 names vs the w05 setting_collection.rs at PC w05 commit
  9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (CA-50; 1,250 distinct setting
  names extracted by this lane): intersection = ∅.

### Check 5 — Naming grep over added lines: PASS
Commit diff (789 added lines) grepped for FUN_ / DAT_ / Cls_ /
GlobalObjectO2 and canon-address patterns (0x00c…/0x00d…/0x00f4…-style):
zero hits. (Hex literals present are only the settings' own value bit
patterns.)

### Note
PC test counts (56→61/0) are the lane's claim and were not re-run by this
read-only lane; the audit verdict rests on the exe-bytes vs committed-code
comparison above. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-5/
(audit.py, audit-out.json, w30 0ceb322/f46313e + w05 9a40e5c file copies,
commit_diff.txt). No code changes, no ledger edits, no commits made by
this lane.
