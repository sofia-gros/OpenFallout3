# S2-NEXTWAVE-B002-FIX — STATUS (VM fix lane, NO PC work) — DONE

Branch: nextwave-b002-draft in ~/workspace/openfallout3/step2-scratch-nextwave-b002/work
Fix commit: **66d307d** "nextwave B002 fix: log unknown global data type as signed %i (3 dispatchers)"
Tree clean and committed; ready for the coordinator's light re-audit of the 3 rows.

## Defect (from RA-NEXTWAVE-B002)
3 FAIL rows (ledger-G017:314/315/316) shared one element: the Save / FinishLoad /
Revert GlobalData dispatchers formatted the unknown data_type as unsigned u32;
canon uses C **%i** (signed reinterpretation of the unsigned argument).

## Canon re-verification (this lane, before editing)
- audit/chunks/ledger-G017.tsv:314 (006d1320): `FUN_006cd570("DEFAULT: Unknown global data type %i in FinishLoadGlobalData()", type)`, type = unsigned int.
- :315 (006d1c50): `FUN_006cd570("SAVELOAD: Unknown global data type %i in SaveGlobalData()", type)`, type = unsigned.
- :316 (006d2250): `FUN_006cd570("DEFAULT: Unknown global data type %i in RevertGlobalData()", type)`, type = unsigned int.
- Canon bodies in step2-scratch-nextwave-b002/bodies/{006d1320,006d1c50,006d2250}.txt agree verbatim.
=> %i reading CONFIRMED independently: 0xFFFFFFFF -> "-1", 0x80000000 -> "-2147483648".

## Fix — 3 sites, no shared helper (each format! fixed individually)
File: crates/fo3_save/src/global_data_dispatch.rs (only file touched; 26 insertions, 3 deletions; 381 lines total)
- save_global_data (was line 98): `{data_type}` -> `{}`, `data_type as i32`
- finish_load_global_data (was line 134): same change
- revert_global_data (was line 170): same change
Nothing else touched: dispatch tables, order, return values, type-3 flag gate,
log templates unchanged. The 22 PASS rows and 55 holds untouched.

## Test added + pre-fix failure verification
New test `unknown_type_logs_signed_value` (same file, mod tests): pins all three
dispatchers with independent literals derived from %i semantics —
0xFFFFFFFF -> "-1" (Save, Revert), 0x80000000 -> "-2147483648" (FinishLoad, Revert),
asserting the full emitted log strings and false returns.

BEFORE (pre-fix code, flock, fo3_save global_data_dispatch filter): **FAILED as required** —
3 passed / 1 failed; assertion left (actual) =
["... type 4294967295 in SaveGlobalData()", "... type 2147483648 in FinishLoadGlobalData()",
 "... type 4294967295 in RevertGlobalData()", "... type 2147483648 in RevertGlobalData()"]
vs right (expected) = the "-1" / "-2147483648" strings. Exactly the named divergence.

AFTER (post-fix, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR
step2-scratch-nextwave-b002-fix/target, full `cargo test -p fo3_save`):
**27 passed / 0 failed** (22 lib incl. the new test + 5 integration roundtrip + 0 doc).
Warnings on the touched file/crate: **0** (only pre-existing fo3_esm warnings elsewhere).
Log: step2-scratch-nextwave-b002-fix/postfix-test.log (attempt 3; attempts 1–2 hit
transient VM-wide "Disk quota exceeded (os error 122)" / a linker bus error during
the shared-quota crunch — environment noise, not code; the successful run is complete
and green). The pre-fix run used the bundle-local ra-target after the fresh target
dir hit the same quota error; the post-fix run used the prescribed private target dir.

## Scope check
git diff = the one file above only. No other semantics changed.
