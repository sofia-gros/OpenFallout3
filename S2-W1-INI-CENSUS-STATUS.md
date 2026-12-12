# S2-W1-INI-CENSUS status — diagnosis + fix (w08, port/s2-w08)

Verdict: **STALE GOLDEN convicted; port data is canon-correct. Fix committed
3d05053 on A:\Project\openfo3-s2-w08 (branch port/s2-w08, local only, no
push): crates/fo3_ui/tests/golden_ini.tsv `referenced` 535 -> 572 (1 line).
No builds/tests run in this lane (per brief); CK + scoped re-audit
confirmation + PC batch re-run are the coordinator's follow-ups. No ledger
rows flipped by this lane.**

## 1. What the failing test counts (reproduced from the sources)

Test: `default_ini_census_matches_golden`, crates/fo3_ui/tests/golden_real_data.rs.
It parses the REAL game file `Fallout_default.ini` (data dir parent) with the
port's `IniDocument::parse`, then asserts two numbers from
crates/fo3_ui/tests/golden_ini.tsv:

- line 115: `doc.key_count()` vs golden `total_keys` — PASSED (722 == 722).
- line 116 (the panic site, BATCH-8 verbatim left 572 / right 535):
  `count_referenced(&doc)` vs golden `referenced`.
  `count_referenced` (fo3_ui/src/ini.rs:167) counts parsed INI entries whose
  (section, key) is in `INI_REGISTRY` via `referenced_by_binary` — i.e. the
  number of default.ini keys the binary is registered as referencing.
  Left 572 = the port's count with the CURRENT registry; right 535 = the
  golden file's stored value.

Independent reproduction (VM, this lane's own script, golden_gen.py's exact
cp1252 census logic; local Fallout_default.ini copy SHA-256
140841a1… verified byte-identical to the real file on the PC):

- registry as of the OLD ini_registry.rs (1036 entries, pre-W1): referenced = **535**
- registry as of w08 @ 0312e13 (1115 entries): referenced = **572**
- total_keys = 722 under both.

So the two census numbers differ only because the registry changed between
golden generation and the W1-INI rebuild; the INI file and the test logic
are unchanged.

## 2. Which side canon convicts: the golden

The golden's 535 was produced by golden_gen.py, whose INI section reads the
registry out of the port's own `../src/ini_registry.rs` — the golden is a
snapshot of the OLD (pre-canon-fix) registry, not an independent canon
measurement. The W1-INI lane rebuilt the registry from canon sources
(422 binary .rdata pairs / ledger-S038, 140 registrations / ledger-S025,
G036 names; gen_registry.py in step2-scratch-ini), and S2-V-INI section 1
independently verified the result mechanically (INI_DEFAULTS 1028 entries:
0 missing / 0 differing f32-exact vs the 422 canon pairs, 0 duplicates;
INI_REGISTRY 1115 unique).

The delta is exactly accountable: registry 1036 -> 1115 (+81 added, −2
removed). The 2 removed entries are the corrupted names the re-audit
confirmed (the "BbDisableCombatDialogue" typo and the spurious-leading-'A'
BudgetCaps key); neither occurs in Fallout_default.ini, so they do not
affect the count. Of the added pairs, exactly **37** match a key present in
the real Fallout_default.ini, and **every one of the 37 is canon-attested
independently of the port**:

- **33 / 37** are literally in audit/rdata-f004_0-values.txt — the 422
  (section, key) pairs extracted from Fallout3.exe .rdata/.data (ledger-S038
  canon dump): e.g. (BlurShaderHDR, fBrightScale), (Display, fGammaMax),
  (Grass, fGrassFadeRange), (LOD, fLODFadeOutPercent),
  (TerrainManager, fSplitDistanceMult), (RenderedTerminal, fRaceSexMenuScale).
- **4 / 37** are ledger-S025 canon registration traces from
  f3blk_00c80000_o2.cpp bodies: (General, uInterior Cell Buffer) — trace
  literal registration call with default 3; (General, uExterior Cell
  Buffer) — registered, default computed (uGridsToLoad+2)*uGridsToLoad+1;
  (HAVOK, iEntityBatchRemoveRate) — S025 registration, default 100;
  (MAIN, iLastHDRSetting) — ledger-S025 row 0x00c8d800 registration call
  with default −1 (the old port registry was recorded ABSENT for this entry
  in that very ledger row).

572 = 535 + 37, with all 37 additions traced to the binary's own data /
registration traces. The port side (572) is canon-correct; the golden (535)
is stale. This is the known stale-golden pattern, not a port defect and
not a test-logic defect (the test counts exactly what its golden defines;
total_keys still passes).

## 3. BATCH-9 comparison (why the same-named test passed elsewhere)

BATCH-9 ran on a DIFFERENT worktree, A:\Project\openfo3-s2-w05 @ 37e53e8
(BARTER lane), not on w08. Verified on the PC this lane:

- golden_real_data.rs is byte-identical in w05 and w08
  (SHA-256 DBD499C4… both).
- golden_ini.tsv is identical in both (total_keys 722, referenced 535).
- The ONLY differing input is ini_registry.rs: w05 carries the OLD
  1036-entry registry (SHA-256 D4EA5CFA…), w08 carries the canon-rebuilt
  1115-entry registry (SHA-256 58EF19E2…, matching the hash S2-V-INI
  recorded for the audited file).

With the old registry, count_referenced computes 535, which matches the
stale golden — so w05 passes 2/2 while w08 fails. The w05 pass is
consistent with, and further evidence for, the stale-golden diagnosis:
the golden matches the pre-fix registry wherever that registry survives.

## 4. Fix (canon-derived, not port-derived)

Regenerated golden_ini.tsv using golden_gen.py's own INI census logic
(independent Python parser, cp1252) over the real Fallout_default.ini
(byte-identical copy, hash above) with the canon-verified registry —
yielding total_keys 722 (unchanged) and referenced **572**. The value 572
is independently grounded in section 2: it is the old canon census 535
plus exactly the 37 canon-attested registrations, each traced above to
the binary dump or the S025 traces — not merely "whatever the port now
outputs".

- Commit: **3d05053a38542e47386b02a9362c0ef4f70cc0dd** on port/s2-w08
  (sofia-gros <sofiagros4@gmail.com>), 1 file, 1 insertion / 1 deletion;
  worktree clean after commit.
- Naming: git diff added lines contain zero decompiler identifiers
  (grep count 0, checked on the PC over the diff).
- Scratch: ~/workspace/openfallout3/step2-scratch-ini-census/
  (golden_ini.tsv regenerated copy, count_registry.ps1, commit_fix.ps1;
  staged PC scripts at A:\Project\openfo3-re\staging\s2-ini-census-*.ps1,
  SHA-256 verified for count_registry.ps1: e32832bd…).

## 5. Follow-ups for the coordinator (not done here, per brief)

- CK + scoped re-audit confirmation of w08 @ 3d05053, then a PC batch
  re-run of `cargo test -p fo3_ui` — on a full PASS, the INI defaults
  scope and the 12 token_reader G350 rows held by S2-BATCH-8 become
  flippable per the batch protocol (this lane flips nothing).
- Note for golden hygiene: golden_gen.py derives `referenced` from the
  port registry file, so any future canon registry change silently
  stales this golden again; the census value should be re-derived (as
  here) whenever the registry is rebuilt.
