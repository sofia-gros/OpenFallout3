# S2-RA-GEN-THUNK-3 STATUS — independent re-audit of GEN-THUNK-3 slice 3

Lane: S2-RA-GEN-THUNK-3 (VM, read-only audit; no code changes, no ledger
edits, no commits).
Target: commit 3a4fbac1e886aae6f82654789a7625878e0253e9 on PC
A:\Project\openfo3-s2-w30 (required parent 8476fe4 = slice 2) — 100
generated G-A "Register" rows 201–300 of 522 (ledger-S025 lines 253–451,
VAs 0x00c8aa90–0x00c91ea0) appended to
crates/fo3_ui/src/setting_collection.rs.

## Scope + method (independent of the lane's own scripts/sample claim)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified
  by this lane = cca1519163124089e768cfe336c416a5 (matches required value).
- Verification basis is the EXE BYTES + the prep report's binary skeleton
  (step2-scratch-gen-thunk-prep/PREP-REPORT.md), never the ledger traces
  (defect D1: phantom Setting ctor in all 522 G-A traces; D2–D6 honoured:
  byte-exact strings incl. "-Server 10-." trailing period and the
  backslash path default, trailing spaces/periods, shared "-" key, AL
  byte-width — the latter two do not arise in this G-A range).
- Own extractor (scratch step2-scratch-ra-gen-thunk-3/audit.py, capstone
  from the prep venv, adapted from the slice-1/2 audit method but
  re-ranged to rows 201–300 and re-derived independently): for each row,
  disassemble the initializer body, take the object VA from the body push
  immediate, read the 12-byte .data record (vtable @+0, value @+4, name
  ptr @+8), read name/default strings byte-exact from .rdata (Rust string
  literals unescaped byte-wise, so the HandToHand backslash path literal
  is compared byte-for-byte, escapes included); compare against the
  committed file text pulled from PC git show 3a4fbac.
- Checks: (1) row selection = G-A rows 201–300 in ledger order per the
  prep binary sweep classification, all non-合格 at generation, bespoke
  VAs 0x00c85c80/0x00c955d0/0x00c99510 excluded, no overlap with slices
  1–2 (names AND VAs); (2) per-row parameters for all 100; (3) skeleton
  fidelity ensure → Register → exit-cleanup + one shared vtable word
  0x00db3a94 + prefix property (slices 1–2's generated content unchanged
  in the 8476fe4→3a4fbac diff, insertions + header counts only);
  (4) name overlap vs slices 1–2's 200 names AND vs w05 S026 set at PC
  w05 HEAD 376ae2a (1,225 names claimed); (5) naming grep over the
  commit's added lines.

## Verdict — PASS (100/100 rows; checks 1, 3, 4, 5 all PASS)

Commit identity verified from PC git: 3a4fbac1e886aae6f82654789a7625878e0253e9,
parent = 8476fe4b8b0e9e4e172718734c11f6aa0f2b815e (slice 2, as required).
Committed file pulled via git show 3a4fbac (SHA-256
cd8ca8469f14a8f34fcf3518c75bf04eaf1eceaf93b244341c3868222908f6f3) is
byte-identical (cmp) to the lane's scratch copy. Commit diff: 828 added
lines, 2 deleted lines (the module-header count lines only), 1 file.

### Check 1 — Row selection: PASS
- The prep binary sweep contains exactly 522 G-A-skeleton rows; rows
  201–300 in ledger order are exactly the 100 VAs 0x00c8aa90 (first)
  through 0x00c91ea0 (last), identical 1:1 to the lane's ga_slice3.json
  VA sequence, whose ledger lines run 253–451 in ascending ledger order.
- All 100 verdicts at generation time = 関数がない未実装 (non-合格). ✓
- Bespoke VAs 0x00c85c80 / 0x00c955d0 / 0x00c99510: none among the 100. ✓
- VA overlap with slices 1–2's 200 rows: ∅. ✓

### Check 2 — Per-row parameters (all 100, from exe bytes): PASS 100/100
For every row this lane independently disassembled the body (call pattern
in all 100 bodies is exactly call 0x403080 → call edx ([vtable+4] Register)
→ call 0xc00d1f, with the singleton loaded from [0x10701a8] in 100/100),
took the object VA from the push immediate before `call edx`, read the
12-byte record, and compared name + value against the committed code:
- 53 string rows: name and default string both byte-exact vs .rdata
  (byte counts compared, not visual equality). The two flagged cases:
  - `sTerminalServerText10` (row 54): exe default = `-Server 10-.`
    (12 bytes, trailing period present); committed literal
    `"-Server 10-."` matches byte-for-byte. ✓
  - `sHandToHandIcon` (row 4): exe default = `Icons\Weapons\HandToHand.dds`
    (28 bytes, single backslashes); the committed literal at file line
    1937 is `"Icons\\Weapons\\HandToHand.dds"` (escaped) and the test
    literal at line 2823 likewise — both unescape to the exact exe
    bytes. The generator escaping bug the lane disclosed is confirmed
    fixed in the committed text. ✓
  - Apostrophe strings ("South Wind's Prayer", "Jester's Day", etc.)
    also byte-exact.
- 47 numeric rows (fSpray* ×2, iSprayDecalsDebug, fHackLevelMult,
  iMaxArrowsInQuiver = 0x14, and the 42 fFurnitureMarker01–14 DeltaX/Y/Z
  rows, all 0x0): name byte-exact and the generated `GameSetting::new(0x…)`
  bits equal the raw value word @+4.
- Extracted object/thunk VAs also match the lane's ga_slice3.json for all
  100 rows (secondary consistency check only; the verdict rests on the
  exe-vs-code comparison above).
No FAIL rows. Full per-row evidence: step2-scratch-ra-gen-thunk-3/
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
  register_setting_exit_cleanup(...) in that order; 300 per-setting
  initializer functions total, each calling it; exit cleanups run in
  reverse (LIFO) order and remove the setting — matching the prep
  skeleton. No phantom Setting ctor anywhere (D1 avoided). ✓
- Prefix property: in the 8476fe4→3a4fbac diff the only deleted lines are
  the 2 module-header lines (200→300 count text); everything else is
  pure insertion. Slices 1–2's first 200 entries and first 200
  initializer functions are byte-identical and in the same order in
  both files. ✓

### Check 4 — Overlap: PASS (disjoint both ways)
- Slice-3 100 names vs slices 1–2's 200 names: intersection = ∅.
- Slice-3 100 names vs the w05 setting_collection.rs at PC w05 commit
  376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (1,225 distinct setting names
  extracted by this lane — matches the brief's count): intersection = ∅.

### Check 5 — Naming grep over added lines: PASS
Commit diff (828 added lines — matches the lane record) grepped for
FUN_ / DAT_ / Cls_ / GlobalObjectO2 and canon-address patterns
(0x00c…/0x00d…/0x00f4…-style addresses): zero hits. (Hex literals present
are only the settings' own value bit patterns.)

### Note
PC test counts (46→51/0) are the lane's claim and were not re-run by this
read-only lane; the audit verdict rests on the exe-bytes vs committed-code
comparison above. Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-thunk-3/
(audit.py, audit-out.json, w30 3a4f/8476 + w05 file copies, commit_diff.txt).
No code changes, no ledger edits, no commits made by this lane.
