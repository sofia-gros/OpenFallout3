# S2-MECH-SMALLWAVES-DRAFT-FIN2 — STATUS (2026-12-06 12:0x JST) — COMPLETE

Lane: FIN2 finisher — REGCALL 36 + VTWRAP 24 + PREDWRAP 19 + PACK3CALL 17 + GLOBAL2CALL 15 = 111 rows.
Machine: VM only. PC untouched (owner gaming — full PC ban honoured).
Authorization: owner's direct go-ahead 2026-12-06 11:48 JST (「すすめてていいよ」) for git commits + flock-scoped cargo check/test in VM draft trees. No execution-risk notice blocked this lane; work proceeded throughout.

## Inventory (verified by this lane, first action)
- Clone: step2-scratch-mech-smallwaves-draft/work, branch `smallwaves-draft` @ da77641, clean tree, 0 lane commits — matched the coordinator record exactly. No discrepancy.
- Git identity: sofia-gros / sofiagros4@gmail.com — already set.
- Parameters: predecessor's per_row.md / disasm.json (all 111 bodies capstone-verified). Modules were generated from per_row.md by a scratch generator (step2-scratch-mech-smallwaves-draft/gen_modules.py) to eliminate transcription error; PACK3CALL generated from the row-VA column only (trap T1 honoured).

## Result — 111/111 implemented, 0 held
- REGCALL 36/36 — crates/fo3_gamebryo_core/src/regcall_wrappers.rs — commit c0265f7
  Trace model: lookup(argument) first (return value unused, as in the binary), then register(owner + field_offset, argument); seam trait LookupRegisterSeam; per-row (lookup, field_offset, register) table.
- VTWRAP 24/24 — crates/fo3_gamebryo_core/src/vtable_wrappers.rs — commit 81afd99
  Shape A (12): slot-offset call on the stack-arg object, `ret N` modelled as ignored_argument_bytes. Shape B (12): slot 0, pushes constant 0, plain ret. Seam VtableCallSeam.
- PREDWRAP 19/19 — crates/fo3_gamebryo_core/src/predicate_wrappers.rs — commit b1d4b8c
  Trace model element-exact: callee(argument); only the low byte is tested — result = (returned & 0xFFFFFF00) | (low_byte != 0). Upper bytes of the callee's return value are preserved, matching test al,al / setne al. Chains (0x008cb0c0→0x008ca9b0, 0x00aa0ac0→0x00aad610) resolve through the seam.
- PACK3CALL 17/17 — crates/fo3_physics/src/four_argument_forwards.rs — commit f386fdd
  All four stack arguments forwarded in original order to the cdecl callee; seam FourArgumentSeam.
- GLOBAL2CALL 15/15 — crates/fo3_gamebryo_core/src/global_const_calls.rs — commit 706c763
  (first, second, constant) argument order at the callee; class 1 constant = per-row global address with shared callee 0x00aa5580, class 2 constant = 1 with per-row callees. Seam ThreeArgumentSeam.

## Verification (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in lane scratch, rustup 1.99.1)
- Scoped tests at final HEAD: fo3_gamebryo_core 17 passed / 0 failed (new small-wave tests; earlier full filtered run 108 passed / 0 failed), fo3_physics 4 passed / 0 failed. Total new tests: 21, all passing.
- Tests use independent literals (spot-row expectations written as literals, never computed from the tables), recording seam doubles asserting call order/arguments, sentinel-filled vtable, both predicate branches, and the low-byte-only predicate semantics.
- Warnings in touched files: 0 (cargo check -p fo3_gamebryo_core -p fo3_physics, grep over the five new modules: empty).
- Decompiler identifiers (FUN_/DAT_/Cls_): none in any new file (grep clean). Addresses appear only as table keys/constants, per the address-keyed stand-in precedent.
- Held rows: none. No fake stubs: every row's own elements are modelled exactly; unmodelled callees sit behind the named seam traits, per the established seam-hook precedent.

## Commits (branch smallwaves-draft, on top of da77641)
c0265f7 REGCALL · 81afd99 VTWRAP · b1d4b8c PREDWRAP · f386fdd PACK3CALL · 706c763 GLOBAL2CALL. Working tree clean after the last commit.
