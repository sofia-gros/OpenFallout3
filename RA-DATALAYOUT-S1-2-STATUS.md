# RA-DATALAYOUT-S1-2 — confirmation re-audit STATUS (READ-ONLY) — FINAL

Lane: RA-DATALAYOUT-S1-2 (VM only, PC untouched — owner gaming ban respected).
Target: FIX commit 7b774cc on branch `datalayout-s1-draft`,
worktree ~/workspace/openfallout3/step2-scratch-datalayout-s1-draft/work.
Canon exe MD5 re-verified by this lane: `cca1519163124089e768cfe336c416a5` ✓.
Scratch: ~/workspace/openfallout3/ra-datalayout-s1-2/ (own PE reader
`mycheck.py`, extractor re-run `rerun/`, own diff run, mutation clone
`mutclone/`). No code, ledger, or draft files were modified by this lane.

## Overall verdict

**PASS — DL-S1's 19 rows are now fully audit-clean.** The FIX lane's five
claims all reproduce independently. RA-1 had already passed 18 rows outright
plus S025:820's data; this audit closes the remaining census-claim defect:
the corrected census (343 elements), the bounded extractor, the 157-pin
census test, the provenance slot correction, and the draft STATUS
correction section are all as stated. No port values were changed by the
fix (commit 7b774cc touches only the extractor, its outputs, the two diff
reports, and the census test — verified from `git show --stat`).

## Item 1 — Corrected census & 0 element diff vs port — PASS

- Committed `canon_census.json` (7b774cc): S025 **140** with ctor split
  **83 / 11 / 46** (0x43b7f0 / 0x491570 / 0x5752c0, counted by this lane),
  S028 **17**, G036 **186**, total **343**.
- Cross-checked element-for-element against RA-1's *independent* census
  (different method: whole-.text call-site scan + true-function
  attribution, `ra-datalayout-s1/attributed2.json` + `s028_mine.json`):
  S025 sets identical (140 = 140, empty symmetric difference) except the
  uExterior Cell Buffer value representation — RA left the computed
  default unevaluated, the fixed extractor evaluates it to **1**, which
  this lane verified from the binary (see Item 4). S028 sets identical
  (17 = 17, empty symdiff). G036 name lists byte-identical in order
  (186 = 186). No phantom uGridsToLoad / iAdapter in either S025 set.
- Element diff vs the port, re-run by this lane (`diff_ini.py` against my
  own re-extracted outputs and the committed `ini_registry.rs`):
  S025 140/140, S028 17/17, G036 186/186, **0 problems**.

## Item 2 — Extractor genuinely bounded + byte-identical re-run — PASS

- Code: `disasm_function` caps the scan at `min(0x400, end_va − va)`, and
  `main` now passes `end = next_function_va(va)` from the **global**
  function set (canon-index.tsv ∪ all audit ledgers), not the next S025
  ledger VA. For thunk 0x00c8be40 the next global function VA is
  0x00c8be50, so its scan window is 16 bytes — the thunk body
  (`mov ecx,…; jmp …`, no ctor call) cannot reach the neighbour's
  registration. S028 scans use the same global bound.
- Empirical: this lane re-ran the committed extractor (only OUT_DIR
  redirected to my scratch): output "S025 140 / S028 17 / G036 186,
  anomalies 0", and all five outputs (canon_census.json,
  canon_s025_registrations.tsv, canon_s028_registrations.tsv,
  canon_g036_strings.txt, extraction_anomalies.txt) are **byte-identical**
  (`cmp`) to the committed copies.

## Item 3 — Census test pins exactly 157, no phantoms, discriminates — PASS

- `ini_registration_census.rs`: REGISTERED_DEFAULTS block contains exactly
  **157** tuple lines (140 S025 + 17 S028); the test also asserts
  `REGISTERED_DEFAULTS.len() == 157` and `EXTERN_NAMES.len() == 186`.
  No duplicate pins. Phantom pins absent: no ("General","uGridsToLoad","5")
  and no ("Display","iAdapter","0") triple; iAdapter remains only as the
  legitimate G036 extern pair ("Display","iAdapter").
- Discrimination re-proven in this lane's own local clone of 7b774cc
  (flock + CARGO_BUILD_JOBS=2, private target dir, toolchain 1.99.1):
  unmutated `cargo test -p fo3_ui --test ini_registration_census` =
  **3 passed, 0 failed**; after mutating the port default sCharGenQuest
  "00014E85"→"0001DEAD" = **2 passed, 1 failed**
  (`registered_defaults_match_canon_census`). The test still catches a
  wrong default.

## Item 4 — Provenance correction (0xd9c510 / 0xd9c50c) — PASS

Verified directly from the canon exe with this lane's own PE reader:
- CRT slot **0xd9c50c contains 0x00c8be40** — the thunk
  (`mov ecx, 0x106ea04; jmp 0x8a8440`, disassembled by this lane).
- CRT slot **0xd9c510 contains 0x00c8be50** — FUN_00c8be50, whose body
  begins `push 5; push 0xdc0b80; mov ecx, 0x106e9c8; …` (the real
  uGridsToLoad registration). Slot 0xd9ba28 contains 0x00c85c80 (the
  uExterior initializer), so the ordering conclusion and value 1 stand.
- Stated correctly in the committed artifacts: the extractor's
  computed-default note in canon_s025_registrations.tsv cites
  "slot 0xd9c510 > 0xd9ba28", extract_ini.py documents that 0xd9c50c is
  the thunk's own slot and must not be cited for the initializer, the
  7b774cc commit message states the same, and the draft STATUS correction
  section repeats it.

## Item 5 — Draft STATUS correction section — PASS

`~/workspace/openfallout3/S2-DATALAYOUT-S1-DRAFT-STATUS.md`: the original
claims are **preserved verbatim** (the "345 elements / S025 142 /
mislabelled thunks" passage is still present at lines 18–19), and the
appended "Correction (S2-DATALAYOUT-S1-FIX, after RA-DATALAYOUT-S1
re-audit)" section accurately states:
- census corrected 345 → 343, S025 142 → 140 (83/11/46);
- root cause = extractor thunk overrun (scan bounded by next S025-ledger
  VA only; thunk bodies have no `ret`), naming both phantoms and their
  true owners (FUN_00c8be50 / FUN_00c8c530, twin files);
- census test pins 159 → 157, G036 186 unchanged, mutation discrimination
  preserved;
- provenance slot corrected 0xd9c50c → 0xd9c510, value 1 unchanged;
- **the ledger was correct** — ledger-S025.tsv:302/:305 thunk labels are
  proper, no ledger repair owed, the draft's census-correction claim is
  explicitly retracted;
- no landed port values changed by the fix.

## Bottom line for the parent

All five confirmation items PASS. Combined with RA-1's outright passes
(18 rows + S025:820's data), **DL-S1's 19 rows are fully audit-clean**:
343 true elements, 0 diffs vs the port, census/test/provenance artifacts
corrected and independently reproducible. Nothing further is owed on this
slice.
