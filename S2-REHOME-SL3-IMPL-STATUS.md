# S2-REHOME-SL3-IMPL — STATUS / DELIVERABLE

Lane: S2-REHOME-SL3-IMPL (implementation, re-home 16 of 22 GEN-S001-SL3 mutator rows onto int6's real extra-data model)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl3-impl/

## COMMIT (recorded immediately after committing, Improvement #19)
**6a988820243c25fa34b0bcf3c3ec23203668e871** on branch port/s2-w39, stacked on int6 b791dd75a703ed2d7c824ec37639e5a94908c534 (INT-20). Local commit only, NO push. Tree clean after commit. One file changed: crates/fo3_gamebryo_core/src/extra_data.rs, +597 insertions / 0 deletions (purely additive; no existing body, arm, struct, or test modified; no new variant).

### The 16 re-homed rows (ledger-S001 line + VA + type)
| line | VA | group | type |
|---|---|---|---|
| 553 | 0x00411170 | R8 | 7 |
| 556 | 0x00411340 | R8 | 129 |
| 557 | 0x00411420 | R8 | 8 |
| 558 | 0x00411500 | R8 | 89 |
| 528 | 0x0040ff30 | R22 | 33 |
| 529 | 0x0040fff0 | R22 | 34 |
| 567 | 0x00411890 | R22 | 12 |
| 583 | 0x00412020 | R23 | 120 |
| 585 | 0x00412110 | R23 | 121 |
| 589 | 0x00412290 | R23 | 97 |
| 470 | 0x0040ddf0 | R52 | 66 |
| 474 | 0x0040df30 | R52 | 61 |
| 472 | 0x0040ded0 | R53 | 66 |
| 476 | 0x0040e010 | R53 | 61 |
| 568 | 0x00411950 | R54 | 20 |
| 569 | 0x00411a50 | R54 | 20 |

STAY (NOT implemented, per analysis / Q-ADJ-1): lines 617, 618, 619 (R24) and 646, 647, 648 (R25), types 56/58/82 — no add_child_key / remove_child_key wrapper, helper, or set arm for types 56/58/82 was created on int6; their flips remain on the w27 basis b90c0b1.

## Worktree setup record
- A:\Project\openfo3-s2-w39 created as a LOCAL clone of A:\Project\openfo3-int6 (git clone --local, never a network clone), checked out at b791dd75a703ed2d7c824ec37639e5a94908c534, branch port/s2-w39 created, git user.name/user.email set (sofia-gros <sofiagros4@gmail.com>), origin re-pointed at the GitHub URL (no pushes ever).
- Verified before editing: HEAD == b791dd7, clean tree (no porcelain output).
- Private target dir A:\tmp\s2t-w39. Scripts staged in A:\Project\openfo3-re\staging (run-w39-baseline.ps1, run-w39.ps1, ASCII-only). scp options inline + quoted on every call; file SHA-256 verified identical on PC before building (1d78cbbfe78817f25629d42f26b68a3a7c2fb130fad3327f74a474392c76e9f8).
- NOTE: the tool result for the w39 clone/checkout was flagged by an execution-risk check (the project's own git output). Per the owner's pre-authorization (2026-11-26 standing instruction; 2026-12-04 direct order) and the AGENTS.md rule for the project's own output, this was noted and work CONTINUED — the pipeline was not parked.

## Measured baseline
- cargo test -p fo3_gamebryo_core at b791dd7 in w39, measured by this lane BEFORE editing: **139 passed / 0 failed** — matches the brief's name-verified int6 baseline exactly (no discrepancy to diagnose).
- Telemetry at baseline run: RAM free 16.2 / 31.9 GB, A: free 93.1 GB, C: free 33.2 GB.

## Implementation (exactly per the analysis's seam specifications)
- 12 new set_payload_dword_at arms at byte offset 0xC: ExtraCellMusicType (7, value as i32), ExtraDataValue81 (129), ExtraCellClimate (8), ExtraCellImageSpace (89), ExtraOwnership (33), ExtraGlobal (34), ExtraIntValue0C (12, value as i32), ExtraDataValue78 (120), ExtraRoom (121), ExtraDataValue61 (97), ExtraSavedAnimation (66), ExtraSavedHavokData (61). Each arm's field is identical to the existing payload_dword_at 0xC read arm for that variant (the S-pin). NO arm for type 20 or types 56/58/82.
- 6 private helpers on ExtraDataList, composed from existing int6 primitives (get_by_type / get_by_type_mut / add / remove_by_type / remove_found_entry / set_payload_dword_at), keyed by type byte throughout:
  - set_or_remove_value_value_first (R8: value test first; zero -> lookup-gated remove_found_entry, NOT remove-by-type; flag-clear only on the found path, inside remove_found_entry)
  - set_or_remove_value_lookup_first (R22: lookup result tested first — kept structurally distinct from the value-first helper, NOT merged; type 12's head position is produced by add itself, no at_head parameter)
  - set_or_remove_container_pointer (R23: zero -> remove_by_type; found -> store; absent -> construct + store + add, assign-before-add)
  - set_or_remove_saved_pointer (R52: zero -> remove_by_type; found -> store; absent -> add then store, canon order)
  - take_saved_pointer (R53: read via existing payload_dword_at arm -> zero via new set arm -> remove_by_type -> true; absent -> false)
  - set_or_remove_paired_pointer (R54: found+nonzero leaves the entry completely untouched; found+0 -> remove_found_entry; absent+nonzero -> add(new_for_type_20()); absent+0 -> nothing)
- 16 wrappers with the w27 names verbatim: set_or_remove_value_for_type_{7,129,8,89,33,34,12}, set_or_remove_container_pointer_for_type_{120,121,97}, set_or_remove_saved_pointer_for_type_{66,61}, take_saved_pointer_for_type_{66,61}, set_or_remove_paired_value_for_type_20, set_or_remove_paired_object_for_type_20. R23 construction uses the variants' own ::new(0) inline (ExtraDataValue78 / ExtraRoom / ExtraDataValue61) per analysis S3 — no new_for_type_* added.
- Naming: no decompiler identifiers and no canon addresses anywhere in the added code, tests, or doc comments (grep-verified).

## Tests
- New in-file module sl3_rehome_tests, +8 tests, all passing: set_or_remove_tables_cover_every_row, set_or_remove_creates_stores_and_removes, set_or_remove_zero_keeps_entry_hidden_behind_flag_gate (the lookup-gated-remove discriminator, via add + mark_type(type,false) flag surgery per int6 idiom), container_pointer_set_or_remove (incl. the by-type flag-gate contrast), saved_pointer_set_remove_and_take, paired_pointer_set_or_remove (found+nonzero leaves a planted 0x5EED_0001 payload untouched), set_arms_store_bit_exact_for_every_rehomed_type (NEW pin: 0x89AB_CDEF round-trips bit-exactly through all 12 arms incl. the two i32 arms; also pins that type 20 has NO set arm), child_key_rows_are_not_claimed (NEW pin: no table carries 56/58/82; planted 56/58/82 entries return None / false at offset 0x10).
- Scoped PC run in w39 (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w39): cargo check -p fo3_gamebryo_core exit 0 (only the pre-existing unused-dependency warning); cargo test -p fo3_gamebryo_core = **147 passed / 0 failed** = measured baseline 139 + 8 new, exactly as expected.
- PC process check immediately before committing: no cargo/rustc process running against w39 (no cargo/rustc processes at all); pre-commit git status showed exactly one modified file, +597/0.
- Telemetry at the final run: RAM free 18.4 / 31.9 GB, A: free 93.0 GB, C: free 33.2 GB (30 GB floors respected), GPU ~46 C.

## Disclosures
- Store vehicle: stores go through the new set_payload_dword_at arms (int6's signed-field convention, bit-exact inverse of its read arms), NOT through a payload_dword_mut lending — exactly the analysis's forced substitution (types 7/12 hold i32 fields); stored bits are identical, no trace change.
- RA models: models 1, 3, 4, 5, 6 are carried over IDENTICALLY (the implementation performs the same payload-visible elements the RA judged on w27; nothing in any carried-over model was changed). Model 2 stays with the 6 STAY rows on w27 and is not claimed on int6. No re-opening condition arose.
- R23 construct idiom (Q-ADJ-2): inline variant ::new(0) via a non-capturing closure passed as the construct fn() -> ExtraData, per the analysis recommendation / precedent. Naming-only choice, no analysis impact.
- No deviations from the analysis were found; the binary did not need to be re-consulted for any element (the analysis's specs matched the int6 surface at b791dd7 in every particular this lane touched: all ctors, read arms, remove_found_entry, add's prepend set, and the 56/58/82 single-dword variants were re-verified in the fetched file).
- No ledger edits, no flips (fresh RA -> CK -> re-point batch follow, per the analysis).

## Stage log
- [x] Stage 0: early status written; inputs read (analysis = specification; w27 impl + RA records); worktree set up and verified; baseline measured 139/0.
- [x] Stage 1: implementation complete (+597/0, one file); naming grep clean; SHA-256 verified on PC.
- [x] Stage 2: PC check exit 0; test 147/0; process check clear; COMMITTED 6a988820243c25fa34b0bcf3c3ec23203668e871 (recorded above immediately after committing).
