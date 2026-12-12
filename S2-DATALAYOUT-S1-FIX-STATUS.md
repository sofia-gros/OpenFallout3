# S2-DATALAYOUT-S1-FIX — STATUS (final)

Lane: S2-DATALAYOUT-S1-FIX (VM only, PC untouched — owner gaming ban respected).
Target: branch `datalayout-s1-draft` (worktree
~/workspace/openfallout3/step2-scratch-datalayout-s1-draft/work), fixes on top
of 1fa1266, local commit only. Basis: RA-DATALAYOUT-S1-STATUS.md.
No landed port values changed (ini_registry.rs untouched by this lane).

## Fixes applied

1. **Extractor bounding (extract_ini.py):** function extents are now bounded
   by the next VA of the global function set (canon decomp set
   audit/canon-index.tsv, 63,681 VAs, unioned with all audit ledger VAs),
   not by the next VA of the S025 ledger alone. Thunk bodies (no `ret`) no
   longer overrun into twin-file neighbours. S028 scans use the same global
   bound. A new `find_registration_by_object` resolves a computed default's
   source registration outside the S025 file set by its object VA, attributed
   to its true containing function.
2. **Regenerated outputs** (canon_s025_registrations.tsv, canon_s028_registrations.tsv,
   canon_g036_strings.txt, canon_census.json, extraction_anomalies.txt) +
   diff reports. Re-running the fixed extractor reproduces all five outputs
   byte-identically (verified). Corrected census matches the RA's independent
   attributed census element-for-element (all 140 S025 call sites; the one
   apparent value delta was TSV CRLF escaping only, census JSON is exact).
3. **Census test regenerated:** 159 → **157** registration pins (140 S025 +
   17 S028); phantom pins (General,uGridsToLoad,"5") and (Display,iAdapter,"0")
   removed from REGISTERED_DEFAULTS; G036 186 name pins unchanged (iAdapter
   stays as a G036 extern name). Mutation re-check: changing sCharGenQuest
   "00014E85"→"0001DEAD" makes the census test FAIL (2 passed, 1 failed);
   restored file passes 3/3 — discrimination preserved.
4. **Provenance:** uExterior Cell Buffer note now cites CRT slot **0xd9c510**
   (real initializer FUN_00c8be50); 0xd9c50c holds the thunk 0x00c8be40.
   Ordering conclusion and value 1 unchanged.
5. **Draft STATUS correction section appended** to
   ~/workspace/openfallout3/S2-DATALAYOUT-S1-DRAFT-STATUS.md (original claims
   preserved; ledger explicitly cleared — ledger-S025.tsv:302/:305 thunk
   labels are correct, no ledger repair owed).

## Before / after counts

| Census | Before (draft) | After (fixed) |
|---|---|---|
| S025 registrations | 142 (84/12/46) | **140 (83/11/46)** |
| S028 registrations | 17 | 17 |
| G036 extern names | 186 | 186 |
| Total elements | 345 | **343** |
| Census test registration pins | 159 | **157** |
| Element diff vs port (BASE → landed) | 19 → 0 (over 142) | **19 → 0 (over the 140 true elements; before-report problem lines identical, only S025 total line 142→140)** |

## Verification actually run (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private target dir step2-scratch-datalayout-s1-draft/target, toolchain 1.99.1)

- `cargo test -p fo3_ui --lib`: **450 passed, 0 failed**.
- `cargo test -p fo3_ui --test ini_registration_census`: **3 passed, 0 failed**.
- Extractor re-run: S025 140 / S028 17 / G036 186, anomalies 0; all outputs byte-identical across runs.
- diff_ini.py: after = 0 problems (S025 140/140, S028 17/17, G036 186/186); before (vs BASE ini_registry.rs) = 19 problems.
