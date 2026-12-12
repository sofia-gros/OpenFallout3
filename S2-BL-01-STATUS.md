# S2-BL-01 STATUS — BUILD lane (persistent)

## Role (changed 2026-12-07 16:11, owner decision)
Swap verified parts into the EXECUTION tree and build. Flow: verification complete → MG-01 merges into main → BL-01 swaps the verified payload into the execution tree (replacing the draft version of the same part) and builds to confirm. Swap ONLY verified parts. Build break on swap → HOLD that file, record as connection-side inconsistency, do NOT doubt the part, do NOT ad-hoc patch. No counterpart in execution tree → main-only accumulation （蓄積のみ), not a swap target. Final full rebuild (viewer scaffold removal) is NOT this lane's job.

## Readiness check — 2026-12-07 16:06 JST
- PC integrate tree: `A:\Project\openfo3-integrate`, branch `integrate`, tip `e061b3b` ✅, status clean ✅
- Cargo: `cargo 1.100.1` at `C:\Users\metal\.cargo\bin\cargo.exe` ✅
- (Note: at 16:1x re-check the integrate tree was on branch `main` @3088410 — MG-01 catch-up merge in progress, as expected.)

## Execution tree identification — 2026-12-07 16:12 JST
**Execution tree = `A:\Project\openfo3-int6`** (branch `port/int-20261205` @417d80b)
Evidence:
- Has `target\release\fo3_viewer.exe` — this is the tree whose build produces the running viewer/game binary (owner's milestone exe shortcut points at `A:\Project\openfo3-int6\target\release\fo3_viewer.exe` per MEMORY.md).
- Full workspace incl. `crates/fo3_viewer`, fo3_gamebryo_core (37 src files), fo3_physics (11 src files), fo3_save, fo3_combat etc. — draft modules wired in.
- Ruled out: `A:\Project\openfo3-integrate` = verification accumulation tree (main/integrate), not the running tree. `A:\Project\OpenFallout3` = canonical repo tree (branch port/staged-changeset @f2ad34e); also carries a fo3_viewer.exe but is the staged-changeset source tree, not the int-line execution tree.

## 38-file derivation — DISCREPANCY FLAGGED 2026-12-07 16:12 JST
Derived from VM audit ledgers (~/workspace/openfallout3/audit/chunks/ledger-G*.tsv, current state):
- Strict rule (every row verdict = 合格）: **37 files** all-合格.
- Rule incl. 現代化層 as out-of-scope (every row ∈ {合格，現代化層}, ≥1 合格）: **55 files**.
- Neither reproduces the coordinator's 38 = 31 frozen step-1 PASS + 7 new. The current VM ledgers already carry step-2 verification flips, and no frozen step-1 ledger snapshot exists on the VM (audit/backups holds only G032/G033 partials), so the exact 31-file frozen list is NOT reconstructible from the ledgers alone. **Coordinator: please supply the frozen 31-file list (or the derivation rule used). No swaps of pre-existing files will be made until the list is exact — swapping a wrong file would break scope fidelity.**
- The 7 new files ARE confirmed exactly (step2-verify-coord/assignments.tsv, all state=done-integrated):
  1. src/fallout/misc/main.cpp — G049, 4 rows — payload int-main (wb1_a.rs)
  2. src/f3staging/f3blk_005c0000_o2_2.cpp — G013, 6 rows — payload int-005c (b022_search*.rs)
  3. src/f3staging/f3blk_009a0000_o2.cpp — G029, 52 rows — payload int-009a (b078_*.rs)
  4. src/f3staging/f3blk_00a20000_od.cpp — G031, 17 rows — payload int-00a2 (b054_*.rs, fo3_physics)
  5. src/f3staging/f3blk_00a80000_od.cpp — G032, 9 rows — payload int-00a8 (b034_*.rs)
  6. src/f3staging/f3blk_00840000_o2.cpp — G022, 19 rows — payload int-0084 (b055_*.rs, staging_m46_*.rs)
  7. src/f3staging/f3blk_00780000_o2_2.cpp — G020, 8 rows — payload int-0078 (b031_staging_*.rs)

## Swap results
### Block 1 — the 7 verification-phase files (2026-12-07)
Counterpart check in execution tree openfo3-int6 (fo3_gamebryo_core/src + fo3_physics/src, patterns b022*/b031*/b055*/b078*/b034*/wb1*/staging_m46*/b054*): **zero hits for every pattern** — all 7 payloads are NEW modules with no draft counterpart in the execution tree (also absent from OpenFallout3 tree). Per the standing rule:
| # | canon file | chunk | result |
|---|---|---|---|
| 1 | src/fallout/misc/main.cpp | G049 | 対象外（蓄積のみ) — no counterpart in execution tree |
| 2 | src/f3staging/f3blk_005c0000_o2_2.cpp | G013 | 対象外（蓄積のみ) |
| 3 | src/f3staging/f3blk_009a0000_o2.cpp | G029 | 対象外（蓄積のみ) |
| 4 | src/f3staging/f3blk_00a20000_od.cpp | G031 | 対象外（蓄積のみ) |
| 5 | src/f3staging/f3blk_00a80000_od.cpp | G032 | 対象外（蓄積のみ) |
| 6 | src/f3staging/f3blk_00840000_o2.cpp | G022 | 対象外（蓄積のみ) |
| 7 | src/f3staging/f3blk_00780000_o2_2.cpp | G020 | 対象外（蓄積のみ) |

### Block 2 — the 31 pre-existing files
PENDING: exact frozen list requested from coordinator (see derivation discrepancy above). No swaps attempted yet.
