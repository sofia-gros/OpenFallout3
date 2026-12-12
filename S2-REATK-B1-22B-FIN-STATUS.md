# S2-REATK-B1-22B-FIN STATUS (FIN lane: integration)

Lane: B1-22b FIN — place f3blk_00be0000 remaining 2 VAs into integration clone.
Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-be0000b/
Clone: ~/workspace/openfallout3/vm-drafts/reatk-b1-be0000b (branch reatk-b1-be0000b)

## Pre-flight (measured 2026-12-07)
- Clone HEAD = da77641 ("VM draft base: snapshot tree of INI2 commit 8cd9ea5c..."), git status clean, branch reatk-b1-be0000b, identity sofia-gros / sofiagros4@gmail.com. Matches brief.
- drafted.tsv is authoritative: 2 VAs — 00be8850 (g2a, 1869 canon body lines), 00be8fd0 (g2b, 1867). PLACEMENT VA list agrees (no discrepancy).

## PLACEMENT claims vs grep measurement (before placement)
- Claim: `grep -rn "crate::" src/` hits only src/tests.rs imports. MEASURED: tests.rs lines 2,3 (use crate::g2a / crate::g2b) and line 151 (`crate::g2b::poll_input(s, q)` — a call, not an import). Substance holds: no crate:: refs inside g2a.rs/g2b.rs.
- Claim: no cross-references between g2a.rs and g2b.rs. MEASURED: grep g2a|g2b in both files = 0 hits. TRUE.
- Claim: 9 pub items in g2a+g2b. MEASURED: 9 (g2a: BINDING_TABLE_LEN, BINDING_ROW_LEN, apply_bindings; g2b: GamepadState, PollDevice, KbSlot, PollState, PollState::add_keyboard, poll_input). TRUE.
- Claim: parent g1h (00be9e80) -> 00be8850 recorded as data `apply_arg = 4`, not a call. MEASURED in sibling clone reatk-b1-be0000: g1h.rs line 136 `pub apply_arg: i32`, line 186 `st.apply_arg = 4;` — data field only. TRUE. NOTE: g1h is NOT present in this clone's BASE tree (grep apply_arg over this clone = no relevant hit); the parent lane lives in the sibling clone. Per brief, NO wiring is performed in this FIN: the modelled call stays data; wiring g1h's apply_arg=4 to g2a::apply_bindings is carried forward as a verification-phase decision item.
- PLACEMENT "Placement path rewrites to apply" (g2b PollDevice trait methods -> real device-interface wrappers in fo3_ui input module; gamepad closure -> platform query; g2a params bind to handler fields at 0x1b94/0x04): NOT APPLIED. Per brief instruction 2 and B1-21-FIN/B1-22-FIN precedent, no rewrite of modelled calls/seams is done in FIN; files are placed byte-identical with seams (PollDevice trait, gamepad query closure) intact. This discrepancy between PLACEMENT text and the FIN brief is disclosed here; the brief governs. Carried to verification phase as decision items.
- Claim: 00be8fd0 has no canon callers among parent targets — accepted as recorded; not independently re-derived (parent MAPPING is in sibling scratch), no impact on byte-identical placement.

## Placement plan
- src/g2a.rs -> crates/fo3_ui/src/g2a.rs (byte-identical)
- src/g2b.rs -> crates/fo3_ui/src/g2b.rs (byte-identical)
- src/tests.rs -> crates/fo3_ui/src/tests_reatk_b1_be0000b.rs (byte-identical; crate-internal test module, `crate::` kept per E0433 rule)
- lib.rs: register `pub mod g2a; pub mod g2b;` and `#[cfg(test)] mod tests_reatk_b1_be0000b;`
- No split->aggregate change needed: both modules + tests land in the single crate fo3_ui exactly as PLACEMENT specifies; no path rewrites, so no separate adjustment commit is expected (lib.rs registration is part of the placement commit, as in B1-22 sibling).

## Carried forward (not fixed in FIN)
- PollDevice seam / gamepad query closure: modelled seams, wiring to real device wrappers is a verification/integration-phase decision.
- g1h apply_arg=4 -> g2a::apply_bindings wiring: verification-phase decision item.
- UB records (2, from MAPPING): (1) 00be8850 param<0 negative-offset write — outside tested domain; (2) 00be8fd0 keyboard loop unchecked count — modelled with Vec whose length is the count. Placed as-is.

## Placement result (done)
- g2a.rs -> crates/fo3_ui/src/g2a.rs: cmp OK, sha256 9fa5b76ef531ae5cae616c562eef0c6023c3cede641f1033dc94f930538e6ede (identical both sides)
- g2b.rs -> crates/fo3_ui/src/g2b.rs: cmp OK, sha256 331fd2636cfe3e985d09bcf3d91ecc86c561b259c2ff5195dcdf707827680b28
- tests.rs -> crates/fo3_ui/src/tests_reatk_b1_be0000b.rs: cmp OK, sha256 a78fcb28b55c5487cfd42381739efd25f1ddae1225976396f829d2d5eafa3d56
- lib.rs: added `pub mod g2a; pub mod g2b;` + `#[cfg(test)] mod tests_reatk_b1_be0000b;`
- Path rewrites: NONE (no adjustment commit). tests kept as crate-internal test module with `crate::` unchanged (E0433 rule).
- Forbidden-identifier grep on the 3 new files (comments included): 0 hits for FUN_/DAT_/Cls_/GlobalObjectO2 + lowercase variants. Pre-placement scratch grep also 0. Disclosure only: BASE pre-existing files (barter.rs, conv.rs, gamepad.rs, hacking.rs, lib.rs, lockpick.rs, settings.rs) contain FUN_ mentions from before this lane — not touched, not counted.

## Commit
- Placement commit: 74f7ddc "B1-22b: place f3blk_00be0000 remainder drafts (2 VA, g2a+g2b) into fo3_ui, byte-identical" (4 files, +453). No adjustment commit (no path rewrites). Not pushed.

## Tests (attempt 1 of 1 — passed first try)
- flock: requested 2026-12-06T18:47:02Z, acquired 2026-12-06T18:47:02Z, released 18:47:47Z (single acquisition; log: vm-drafts/reatk-b1-be0000b-fin-flock.log). Run script: vm-drafts/reatk-b1-be0000b-fin-run.sh. Test log: vm-drafts/reatk-b1-be0000b-fin-test.log.
- Cargo.lock: clone had none; temporarily copied the generated lock from sibling clone b019 (same source as B1-22 FIN, Window 118 procedure), deleted after the run. Private CARGO_TARGET_DIR .target-b1-22b deleted after the run. git status clean afterwards.
- cargo check --offline --tests -p fo3_ui: CHECK_EXIT=0.
- cargo test --offline -p fo3_ui: TEST_EXIT=0. Totals from the log output lines: lib unit tests 462 passed / 0 failed; integration suites 1 passed, 2 passed, 0 passed — crate total 465 passed / 0 failed.
- This lane's tests (tests_reatk_b1_be0000b::*, counted from log lines): 12 passed / 0 failed — matches the draft-side measurement (12 passed / 0 failed) exactly.
- hk_string_ptr failure: none observed (no record-only flake entry needed this run).

## Stages
- [x] Placement + byte-identity (cmp/sha256)
- [x] Forbidden-identifier grep (post-placement)
- [x] Local commit (74f7ddc)
- [x] Tests (flock, cargo check/test -p fo3_ui) — all green

FIN COMPLETE.
