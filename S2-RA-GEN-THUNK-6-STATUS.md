# S2-RA-GEN-THUNK-6 STATUS — independent re-audit of GEN-THUNK-6 slice 6 TAIL

Lane: S2-RA-GEN-THUNK-6 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit 01cb09954a5d9b400ee3db06e10846949ae7cd8a on PC
A:\Project\openfo3-s2-w30 (required parent 0ceb322ea4d43f617cd21bf4de15f7d4395e386f
= slice 5) — 22 generated G-A "Register" rows 501–522 of 522
(ledger-S025 lines 794–815, VAs 0x00c9f7f0–0x00c9ffd0) appended to
crates/fo3_ui/src/setting_collection.rs.

## Scope + method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces).
- Own extractor (scratch step2-scratch-ra-gen-thunk-6/audit.py, capstone
  from the prep venv, adapted from the RA-GEN-THUNK-5 audit method,
  re-ranged to rows 501–522): for each row, disassemble the initializer
  body, take the object VA from the body push immediate, read the 12-byte
  .data record (vtable @+0, value @+4, name ptr @+8), read the name string
  byte-exact from .rdata; compare against the committed file text pulled
  from PC git show 01cb099.
- Checks: (1) row selection + family completeness (union slices 1–6);
  (2) per-row parameters for all 22, incl. the 0-string / 22-numeric claim
  verified per row from exe bytes; (3) skeleton fidelity ensure → Register
  → exit-cleanup + one shared vtable word + prefix property (slices 1–5
  unchanged, insertions + header counts only, total 522 initializers);
  (4) name overlap vs slices 1–5's 500 names AND vs w05 S026 set at PC w05
  commit 9b3c3e31; (5) naming grep over added lines.

## Verdict — PASS (22/22 rows; checks 1–5 all PASS; G-A family complete 522/522)

Commit identity verified from PC git: 01cb09954a5d9b400ee3db06e10846949ae7cd8a,
parent = 0ceb322ea4d43f617cd21bf4de15f7d4395e386f (slice 5, as required).
Committed file pulled via git show 01cb099 (SHA-256, CRLF-normalised =
no CRLF present) abed4bca8528dec0258f1cc10a8d96da4e29fec87e58688c0ccf78d853c72211
— identical to the lane's recorded hash abed4bca…. The slice-5 base file
likewise matches its recorded hash
(f483107125fcbbec6aac11f1999e1328f19ac640c42799e3310317562300a229).
Commit diff: 199 added lines, 2 deleted lines, 1 file
(crates/fo3_ui/src/setting_collection.rs only) — matches the lane record.

### Check 1 — Row selection + FAMILY COMPLETENESS: PASS
- The prep binary sweep contains exactly 522 G-A-skeleton rows; rows
  501–522 are exactly the 22 VAs 0x00c9f7f0 (first) through 0x00c9ffd0
  (last), in ledger order.
- Ledger cross-check (independent of the sweep): ledger-S025.tsv lines
  for these VAs are exactly lines 794–815 in order (per-row verified),
  all 22 verdicts = 関数がない未実装. ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 22. ✓
- VA overlap with slices 1–5's 500 rows: ∅. ✓
- **Family completeness: union of slices 1–6 = exactly the 522 sweep
  G-A VAs, no gaps, no duplicates (500 + 22 = 522, union size 522 =
  sweep total 522). The G-A Register family is fully covered.** ✓

### Check 2 — Per-row parameters (all 22, from exe bytes): PASS 22/22
For every row this lane independently disassembled the body (call pattern
in all 22 bodies is exactly call 0x403080 → call edx ([vtable+4]
Register) → call 0xc00d1f, singleton loaded from [0x10701a8] in 22/22),
took the object VA from the push immediate before `call edx`, read the
12-byte record, and compared name + value against the committed code:
- **Type split independently counted from exe bytes: 0 string + 22
  numeric — exactly the lane's claim.** No string row hides in the tail:
  for every row the value slot @+4 is NOT an .rdata string pointer
  (checked per row: value word does not resolve to a printable .rdata
  c-string for an `s`-prefixed name), and every name is byte-exact vs
  .rdata. Names (all sneak/detection): fSneakBootWeightBase,
  fSneakBootWeightMult, fSneakSkillMult, fSneakSoundLosMult,
  fSneakRunningMult, fSneakLightMult, fSneakSoundsMult, fSneakSizeBase,
  fSneakActionMult, fDetectionSneakLightMod, fSneakLightMoveMult,
  fSneakLightRunMult, fSneakSleepBonus, fSneakAlertMod,
  fSneakPerceptionSkillMin, fSneakPerceptionSkillMax,
  fSneakExteriorDistanceMult, fSneakDistanceAttenuationExponent,
  fSneakStealthBoyMult, fDetectionViewCone, fActorAlertSoundTimer,
  iSoundLevelSilent.
- For all 22 numeric rows the generated bits equal the raw value word
  @+4 in the exe exactly (including the three 0x0 rows
  fDetectionSneakLightMod / fSneakStealthBoyMult / iSoundLevelSilent).
- Extracted object/thunk VAs, names, values and ledger lines also match
  the lane's ga_slice6.json for all 22 rows (secondary consistency
  check only; the verdict rests on the exe-vs-code comparison).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-6/
audit-out.json (22 rows, ok=true ×22). The lane's 8/8 sample self-check
was not relied on.

### Check 3 — Skeleton fidelity + prefix integrity: PASS
- Binary side: all 22 bodies share the identical call sequence
  ensure-singleton (0x403080) → Register via singleton vtable+4 →
  onexit wrapper (0xc00d1f) with the per-row dtor thunk pushed.
- One shared vtable word across all 22 records, read from the exe:
  0x00db3a94 (single distinct value, same as slices 1–5). ✓
- Generated side: the shared `initialize_setting` body performs
  ensure_setting_collection() → collection.register(...) →
  register_setting_exit_cleanup(...) in that order; 522 per-setting
  initializer functions total, each calling it; exit cleanups run in
  reverse (LIFO) order and remove the setting. No phantom Setting ctor
  anywhere (D1 avoided; grep count 0). ✓
- Prefix property: in the 0ceb322→01cb099 diff the only deleted lines
  are the 2 module-header lines (500 件 / 20 ブロック → 522 件 /
  20 ブロック + 最終 22 件 count text); everything else is pure
  insertion (199 added). Slices 1–5's first 500 entries and first 500
  initializer functions are byte-identical and in the same order in
  both files. Total initializers = 522. ✓

### Check 4 — Overlap: PASS (disjoint both ways)
- Slice-6 22 names (all distinct) vs slices 1–5's 500 names:
  intersection = ∅.
- Slice-6 22 names vs the w05 setting_collection.rs at PC w05 commit
  9b3c3e31ce92c201c4f18338661746d2a1b59046 (CA-51; 1,275 distinct setting
  names extracted by this lane): intersection = ∅.

### Check 5 — Naming grep over added lines: PASS
Commit diff (199 added lines) grepped for FUN_ / DAT_ / Cls_ /
GlobalObjectO2 and canon-address patterns (0x00c…/0x00d…/0x00f…-style):
zero hits. (Hex literals present are only the settings' own value bit
patterns.)

### Note
PC test counts (61→65/0) are the lane's claim and were not re-run by this
read-only lane; the audit verdict rests on the exe-bytes vs committed-code
comparison above. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-6/
(audit.py, audit-out.json, w30 01cb099/0ceb322 + w05 9b3c3e31 file copies,
commit_diff.txt). No code changes, no ledger edits, no commits made by
this lane.
