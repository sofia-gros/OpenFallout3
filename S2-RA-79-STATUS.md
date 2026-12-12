# S2-RA-79 STATUS — independent re-audit of VV-70 trait-id registry (rows 0065d590 / 0065d860 / 0065d890)
- Lane: RA-79 (re-audit, NOT implementer). Started 2026-12-07 20:54 JST.
- Owner pre-authorization applies (project's own git/build/test). No flags so far.
- Scope: judge each row by full variable/computation trace vs canon (f3_decomp), incl. the key-source element. No ledger flip, no push, no port-code edits.

## Progress
- 20:54 read S2-VV-70-STATUS.md and inv-11/evidence.txt in full.
- Canon verified first-hand: registrar FUN_00becd70 (f3blk_00be0000_o2.cpp:25475-25488): existing→stored id; id==-1 → id = DAT_0106a3a8++ (post-increment: assign current value THEN increment; counter init 10000 per INV-11 binary .data read); insert+return only if id>=10000 && FUN_00bea6e0(name) qualifies ('_'/"&_" prefix); else return 0x80000000. Lookup FUN_00bea9e0 (:25760): int id = 0x80000000 pre-seed, GetValueAt overwrites only on hit, read-only, never registers. MapMenu ctor (f3blk_00660000_o2.cpp:17572, inside MapMenu::MapMenu()): plain value stores DAT_01076b98=lookup("_selected"), DAT_01076bac=lookup("_Magnification"). Rows: 0065d590 (:5524) tile->FUN_00bee190(DAT_01076b98, 0.0f, true), no gate; 0065d860 (:5609) if(holder) holder->m_pTile->FUN_00bee190(DAT_01076bac, value, 1); 0065d890 (:1770) if(holder!=0) holder->unk38->FUN_00bee190(DAT_01076bac, param_1, 1).
- Port read: nw_b111_traits.rs register/lookup/snapshot as claimed; core rows push exactly (key, 0.0, true) and (key, value, true) under holder gate.
- Scope hygiene: diff vs vm-drafts/b111 copies — only nw_b111_core.rs (exactly the two row functions), nw_b111_tests.rs (append-only block at line 229+), lib.rs (module line), new nw_b111_traits.rs differ; all other nw_b111_*.rs byte-identical. No FUN_/DAT_ decompiler identifiers in nw_b111_traits.rs / nw_b111_core.rs (grep empty).
- Noted mechanism elements outside these rows' exercised trace: port register() has no explicit-id parameter and omits canon's FUN_00bea6e0 qualification gate (canon consumes the counter value then returns sentinel for non-qualifying names) and FUN_00bebcb0's counter-raise on explicit-id insert. Neither "_selected" nor "_Magnification" can reach those branches (both qualify; canon's parser path pre-filters on the same prefix test), so the values these rows observe are unaffected.
- Own test run: `cargo test` in step2-scratch-nextwave-b111/crate under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=~/workspace/openfallout3/ra-79/target (deleted after). Log read from disk: ~/workspace/openfallout3/ra-79/test.log — **15 passed, 0 failed, exit 0** (all 6 new trait tests listed ok). VV-70's claim confirmed independently.

## VERDICTS
- 0065d590: **PASS** — trace: single tile-set call, key = snapshot value copy of lookup("_selected") taken at MapMenu construction, other args exactly 0.0f / true, no gate. Canon identical element-for-element.
- 0065d860: **PASS** — holder gate, then tile-set (snapshot "_Magnification" key, function's own float value passed through unchanged, 1/true). Canon identical.
- 0065d890: **PASS** — same shared form as 0065d860. Canon's two rows differ only in the target field (m_pTile @0x30 vs unk38 @0x38), which the crate's pre-existing ops-log abstraction does not model for either row; the call shape (gate, key global, value passthrough, update=1) is identical, so the shared function flattens nothing the abstraction represents.
- Caveat (not a row blocker): port register() omits two canon registrar branches never reachable for these rows' names — the FUN_00bea6e0 qualification gate (with counter consumption on reject) and FUN_00bebcb0's counter-raise on explicit-id insert; register() also has no explicit-id form. If TraitIdRegistry is later reused as the general trait registrar, those elements must be added. For "_selected"/"_Magnification" (both qualify, both enter only via the -1/first-encounter path) the port's register/lookup/snapshot traces are exactly canon's.
- Flip-readiness: all three rows flip-ready on this evidence.

## Status: COMPLETE
