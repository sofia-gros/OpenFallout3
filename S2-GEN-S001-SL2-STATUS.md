# S2-GEN-S001-SL2-IMPL — STATUS

Lane: S2-GEN-S001-SL2-IMPL (implementation, S001 slice SL-2: setters / set-or-create, 22 rows)
Worktree: A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD f2f96d5d3b8737c023177a9e2136ad3a24f4d009 (SL-1)
Started: 2026-12-05 17:10 JST
Plan source: S2-GEN-S001-PAIRS-ANALYSIS-STATUS.md §2/§3 (the brief's path step2-scratch-pairs-analysis/PLAN.md does not exist; the analysis deliverable + step2-scratch-gen-s001-pairs-analysis/groups.{json,txt} are the actual plan source — noted as a brief-path discrepancy, not a blocker).
Baseline: cargo test -p fo3_gamebryo_core at f2f96d5 = 90 passed / 0 failed (per brief; re-verified by this lane's run after implementation).
Exe verified: playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓. Every SL-2 row + every referenced ctor + the add/remove/lookup callees were re-disassembled from this exe by this lane (scratch: step2-scratch-gen-s001-sl2/disasm.txt).

## Candidate discipline (Improvements #10 + #23) — recorded BEFORE coding

All 22 candidates: current ledger-S001 verdict = 関数がない未実装 (own read of audit/chunks/ledger-S001.tsv, line numbers below; ledger currently 268 合格 after SL-1 flips). Tree grep at f2f96d5 (extra_data.rs, 3619 lines, copied to step2-scratch-gen-s001-sl2/): no existing setter / set-or-create / replace / get-or-create implementation for any candidate type/offset — "absent" for all 22 (existing seams reused: get_extra_data(_mut), remove_extra_data, remove_found_entry, add_entry, add_entry_at_tail, set_or_create_value [G-E], BsExtraData::new_for_type_38/78/63/13/14).
G-E landed set (ledger lines 384,396,398,401,433,443,449,451,453,455) is disjoint from all 22 below — no overlap, nothing excluded on that ground.

| Group | Ledger line | VA | Type (hex/dec) | Params (exe-pinned) |
|---|---|---|---|---|
| R18 dword field setter | 318 | 0x0040b510 | 0x0d/13 | store dword arg at +0x10 if present |
| R18 | 361 | 0x0040bd90 | 0x19/25 | store dword arg at +0x14 if present |
| R18 | 362 | 0x0040bdb0 | 0x19/25 | store dword arg at +0x10 if present |
| R19 byte field setter | 367 | 0x0040be50 | 0x19/25 | store byte arg at +0x18 if present |
| R19 | 377 | 0x0040c280 | 0x2f/47 | store byte arg at +0x10 if present |
| R19 | 389 | 0x0040c590 | 0x37/55 | store byte arg at +0x10 if present |
| R50 remove-if-present (by-type) | 394 | 0x0040c6d0 | 0x3a/58 | GBT; present -> remove-by-type (0x40a3f0) |
| R50 | 466 | 0x0040dd90 | 0x1d/29 | same |
| R45 set-or-create byte | 313 | 0x0040b200 | 0x26/38 | present -> byte at +0xc; absent -> ctor(41d410, byte arg) + ADD(tail) |
| R45 | 436 | 0x0040d220 | 0x4e/78 | present -> byte at +0xc; absent -> ctor(41e400, byte arg) + ADD(tail) |
| R46 set-or-create dword | 315 | 0x0040b3d0 | 0x3f/63 | present -> dword at +0xc; absent -> ctor(41df60, dword arg) + ADD(tail) |
| R46 | 317 | 0x0040b480 | 0x0d/13 | present -> dword at +0xc; absent -> ctor(41d580, dword arg, 2-dword payload) + ADD(**head** — type 13 is a head-insert type in the add body's dispatch table, re-verified from the exe) |
| R51 set-or-create float, zero-remove | 458 | 0x0040db80 | 0x5c/92 | arg==0.0 -> remove-by-type (unconditional); present -> float at +0xc; absent -> inline create + ADD(tail) |
| R51 | 460 | 0x0040dc20 | 0x5d/93 | same |
| R2 replace-pointer | 573 | 0x00411ca0 | 0x6f/111 | GBT; present -> entry-remove (0x40ecb0); arg==0 -> done; else create(payload=arg) + ADD(tail) |
| R2 | 574 | 0x00411d10 | 0x76/118 | same |
| R2 | 576 | 0x00411e00 | 0x77/119 | same |
| R2 | 577 | 0x00411e70 | 0x7b/123 | same |
| R2 | 586 | 0x004121e0 | 0x72/114 | same |
| R17 get-or-create | 310 | 0x0040b050 | 0x0e/14 | GBT; present -> return it; absent -> ctor(41d030, landed new_for_type_14) + ADD(**head**) + return new |
| R17 | 495 | 0x0040e500 | 0x5f/95 | absent -> ctor(421810) + ADD(tail) + return new |
| R17 | 509 | 0x0040e760 | 0x8b/139 | absent -> ctor(41fc20) + ADD(tail) + return new |

## Exe re-verification notes (this lane, capstone on the real exe)
- Lookup (0x40a4c0) = landed get_extra_data seam; remove-by-type (0x40a3f0) walks the chain directly, unlinks first match, destroys it, then clears the flag bit if flag byte < 0x12 even when nothing matched = landed remove_extra_data semantics exactly. Entry-remove (0x40ecb0) = landed remove_found_entry seam.
- Add body (0x40a320) dispatch: types 12,13,14,21,43 insert at HEAD; all other types (and out-of-range) append at TAIL. This decides R46-type13 and R17-type14 = head (landed add_entry), everything else in SL-2 = tail (landed add_entry_at_tail).
- R51 zero test: fldz/fcomp + fnstsw/test ah,0x44/jp — the remove branch is taken exactly when the arg compares equal to 0.0 (NaN takes the store/create path; -0.0 compares equal). Rust `value == 0.0` reproduces this exactly.
- R45/R46/R51/R17 alloc-failure tail calls the add body with null; in the port model allocation does not fail, so that tail has no counterpart (same convention as landed G-E). R2's alloc-failure path additionally stores through the null pointer in canon (a crash path, no defined result) — likewise not modelled.
- Ctors re-read from the exe: 41d410 (type 38, byte at +0xc) = landed new_for_type_38; 41e400 (type 78, byte) = landed new_for_type_78; 41df60 (type 63, dword) = landed new_for_type_63; 41d580 (type 13, dword + zero dword 1) = landed new_for_type_13; 41d030 (type 14, byte 1 at +0xc, zero dword 1) = landed new_for_type_14.
- Disclosed ctor models for R17 (new seams, flagged for RA): type 95 ctor (421810) stores, besides the value stores [0, -1, 0, -1, 0, -, 0, 0, 0], an embedded sub-object vtable pointer at payload offset 0x20 — vtable stores are not represented anywhere in the BsExtraData model (the entry's own vtable is likewise not a payload value), so that dword is modelled 0. Type 139 ctor (41fc20) copies a 3-dword global triple into payload dwords 1-3; that global is zero-initialised BSS with no port-side counterpart in this crate, so those dwords are modelled 0 (their load-time value). All other ctor stores are exact constants and are modelled exactly.

## Stage log
- [17:1x] Stage 0 complete: HEAD/clean verified on PC (f2f96d5, no porcelain output), candidate list + verdicts + tree-grep recorded above, G-E overlap = none, all 22 rows + ctors + add/remove callees re-pinned from the exe.

## Verify
- Telemetry before the run: RAM free 20.5 / 31.9 GB, A: free 96.6 GB, C: free 30.9 GB (floors 30 GB respected; nothing written to C:), GPU ~38 C.
- PC process check immediately before the test run and before committing: no cargo/rustc processes running (both checks empty).
- File transfer: scp with inline quoted options; SHA-256 of extra_data.rs verified identical on PC (3057fbb8dbc6b07da16347634ba340cf7863daf48602eddb8434c136cf98f713) before building. Script: A:\Project\openfo3-re\staging\run-sl2.ps1 (ASCII-only). Logs: A:\tmp\s2-gen-s001-sl2-{check,test}.log.
- `cargo check -p fo3_gamebryo_core`: exit 0 (only pre-existing unused-dependency warnings slotmap/thiserror).
- `cargo test -p fo3_gamebryo_core` (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-w27): **100 passed / 0 failed** (baseline at f2f96d5 = 90/0; +10 new tests, all passing): setter_tables_cover_every_row, dword_setters_store_only_when_present, byte_setters_store_one_byte_only_when_present, remove_by_type_if_present_removes_only_when_found, set_or_create_byte_stores_or_creates_at_tail, set_or_create_dword_stores_or_creates_with_type_link_position, float_set_or_create_removes_on_zero_and_creates_otherwise, replace_pointer_table_covers_every_row, replace_pointer_removes_old_and_creates_new_at_tail, get_or_create_returns_existing_or_creates_with_ctor_payload.

## Stage log (continued)
- Implementation complete: one file changed, crates/fo3_gamebryo_core/src/extra_data.rs, +610 lines (helpers: set_field_dword/set_field_byte, remove_by_type_if_present, set_or_create_byte, set_or_create_dword with per-type link position, set_or_create_float_with_zero_remove, replace_pointer, get_or_create; new BsExtraData::set_payload_byte, new_for_type_95, new_for_type_139). New seams added only where traces differ from landed ones: the gated remove-by-type (R50), the head-vs-tail link position in set-or-create/get-or-create (add-body dispatch, exe-verified), and the float zero-remove create (inline stores, no ctor call in canon).
- **COMMITTED (immediately recorded, Improvement #19): 911ef3156f8d3f83cc241c4a5784f66b3a61e22b** on port/s2-w27, stacked on f2f96d5d3b8737c023177a9e2136ad3a24f4d009, local only, no push. Tree clean after commit.
  Implemented rows (22, all): L310 0x0040b050, L313 0x0040b200, L315 0x0040b3d0, L317 0x0040b480, L318 0x0040b510, L361 0x0040bd90, L362 0x0040bdb0, L367 0x0040be50, L377 0x0040c280, L389 0x0040c590, L394 0x0040c6d0, L436 0x0040d220, L458 0x0040db80, L460 0x0040dc20, L466 0x0040dd90, L495 0x0040e500, L509 0x0040e760, L573 0x00411ca0, L574 0x00411d10, L576 0x00411e00, L577 0x00411e70, L586 0x004121e0.
  Excluded rows: none. Disclosed model limits (for RA, recorded in the candidate section above): type 95 ctor's embedded vtable dword modelled 0 (vtable stores are not payload values in this model); type 139 ctor's global-triple dwords modelled 0 (zero-initialised BSS, no port-side global in this crate); alloc-failure add-null tails not modelled (allocation cannot fail in the port model; R2's alloc-failure path additionally stores through null in canon, a crash path with no defined result).
- No ledger edits, no flips (RA + CK + batch follow, per brief).
