# S2-RA-GEN-THUNK-1 STATUS — independent re-audit of GEN-THUNK-1 slice 1

Lane: S2-RA-GEN-THUNK-1 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit 5feb52940763f3306ed803d45d8d5f05cff22cea on PC
A:\Project\openfo3-s2-w30 (parent e9cf7ad) — 100 generated G-A "Register"
rows (ledger-S025, canon src/f3staging/f3blk_00c80000_o2.cpp) in new
crates/fo3_ui/src/setting_collection.rs.

## Method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces).
- Own extractor (scratch step2-scratch-ra-gen-thunk-1/audit.py, capstone
  from the prep venv): for each row, disassemble the initializer body,
  take the object VA from the body push immediate, read the 12-byte .data
  record (vtable @+0, value @+4, name ptr @+8), read name/default strings
  byte-exact from .rdata; compare against the committed file text pulled
  from PC git show 5feb529 (byte-identical to the lane scratch copy —
  verified by diff).
- Checks: (1) row selection = first 100 G-A rows in ledger order per the
  prep binary sweep (sweep.json skeleton classification), all non-合格 at
  generation, bespoke VAs 0x00c85c80/0x00c955d0/0x00c99510 excluded;
  (2) per-row parameters for all 100; (3) skeleton fidelity
  ensure → Register → exit-cleanup + one shared vtable word;
  (4) name overlap vs w05 S026 setting_collection.rs at PC w05 HEAD
  3b3ce99 (git show, pulled to scratch); (5) naming grep over the
  commit's added lines.

## Verdict — PASS (100/100 rows; checks 1, 3, 4, 5 all PASS)

### Check 1 — Row selection: PASS
- The prep binary sweep (sweep.json) contains exactly 522 rows matching
  the G-A skeleton (24 insns, SEH, indirect call, call targets
  0x403080 + 0xc00d1f). Its first 100 rows in ledger order are exactly the
  100 VAs in the lane's target list (VA sequence compared 1:1 — identical,
  from 0x00c828a0 through 0x00c87370) and exactly the 100 entries of the
  generated file, in the same order.
- All 100 verdicts at generation time = 関数がない未実装 (non-合格). ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 100. ✓

### Check 2 — Per-row parameters (all 100, from exe bytes): PASS 100/100
For every row this lane independently disassembled the body (call pattern
in all 100 bodies is exactly call 0x403080 → call edx ([vtable+4]
Register) → call 0xc00d1f, with the singleton loaded from [0x10701a8]),
took the object VA from the push immediate before `call edx`, read the
12-byte record, and compared name + value against the committed code:
- 62 string rows (name prefix `s`): name and default string both
  byte-exact vs .rdata, including the trailing/leading-space strings —
  row 19 "Requires " (9 bytes, trailing space), row 20 " Skill of "
  (11 bytes, leading+trailing spaces), row 22 sMagicCastOKText = ""
  (empty). Byte counts verified, not visual equality.
- 38 numeric rows (indices 29, 58–75, 82–100): name byte-exact and the
  generated `GameSetting::new(0x…)` bits equal the raw value word @+4.
- Extracted object/thunk VAs also match the lane's ga_first100.json for
  all 100 rows (secondary consistency check only; the verdict rests on
  the exe-vs-code comparison above).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-1/
audit-out.json (every row individually recorded with obj/thunk/record/
name/value and ok=true).

### Check 3 — Skeleton fidelity: PASS
- Binary side: all 100 bodies share the identical call sequence
  ensure-singleton (0x403080) → Register via singleton vtable+4 →
  onexit wrapper (0xc00d1f) with the per-row dtor thunk pushed.
- One shared vtable word across all 100 records, read from the exe:
  0x00db3a94 (single distinct value in the set). ✓
- Generated side: the shared `initialize_setting` body performs
  ensure_setting_collection() → collection.register(...) →
  register_setting_exit_cleanup(...) in that order; exactly 100
  per-setting initializer functions each call it; exit cleanups run in
  reverse (LIFO) order and remove the setting from the collection —
  matching the prep report's binary skeleton (ensure → Register →
  exit-cleanup). No phantom Setting ctor anywhere (D1 avoided). ✓

### Check 4 — Overlap vs w05 S026: PASS (disjoint)
Generated 100 names vs the w05 setting_collection.rs at PC w05 HEAD
3b3ce99 (1,175 distinct setting names extracted): intersection = ∅.
No name collisions; no integration defect of this kind.

### Check 5 — Naming grep over added lines: PASS
Commit diff (1,147 added lines, 2 files — matches the lane record)
grepped for FUN_ / DAT_ / Cls_ / GlobalObjectO2 and canon-address
patterns (0x00c…-style addresses): zero hits. (Hex literals present are
only the settings' own value bit patterns, e.g. 0x447a_0000.)

### Note
The lane's 11/11 sample self-check was not relied on; this audit
re-derived all 100 rows from the exe with its own extractor.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-1/
(audit.py, audit-out.json, w30/w05 file copies, commit_diff.txt).
No code changes, no ledger edits, no commits made by this lane.
