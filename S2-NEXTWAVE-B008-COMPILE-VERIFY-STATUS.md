# S2-NEXTWAVE-B008-COMPILE-VERIFY — STATUS

Lane: VM compile-verify of bundle B008 drafts. Tree: ~/workspace/openfallout3/vm-drafts/b008
(branch nextwave-b008-draft, base da77641, draft commits 6fd5f28 / 43ed048 / 88b99c7).
Scope: 70 drafted rows (full 10 + partial 60); 10 named holds out of scope.
Touched crates: fo3_gamebryo_core (nw_b008_animation/collision/main/particle),
fo3_physics (nw_b008_havok_math, nw_b008_havok_anim).
Method: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
CARGO_TARGET_DIR=~/workspace/openfallout3/step2-scratch-nextwave-b008/target (private, deleted at end).

## Log
- 13:16 start. Prior lane was blocked by EDQUOT; retest: 5 MiB dd write OK, df 56G free. Proceeding.
- Running cargo check on both crates.
- check1: cargo check -p fo3_gamebryo_core -p fo3_physics = OK (58s). Warnings: 11 total, none in nw_b008 files (all pre-existing elsewhere).
- test1: fo3_gamebryo_core lib-test compile error E0594 in nw_b008_animation test (Fn closure capturing mut seen_factor). Fixed test-side with Cell (expectations unchanged).
- test2: gamebryo nw_b008 = 19 passed / 0 failed. physics nw_b008 = 8 passed / 1 failed:
  float_to_int_known_values panicked "shift right with overflow" at nw_b008_havok_math.rs:24.
  Root cause vs ledger trace (ledger-G095.tsv:2/3): trace `fracMask >>= (0x17 & sign) - rshift`
  is x86 5-bit-masked shift; impl masked all other shifts with & 31 but missed this one in both
  variants. Fixed impl (added & 31), test expectations untouched.
- Re-running scoped tests.
- test3 (scoped nw_b008, after fixes): fo3_gamebryo_core 19 passed / 0 failed;
  fo3_physics 9 passed / 0 failed.
- test_full (--lib, both touched crates): fo3_gamebryo_core 1032 passed / 0 failed;
  fo3_physics 49 passed / 0 failed. No regressions.
- Fix commit: 2e8c3ac (local only, not pushed).
  1. nw_b008_animation.rs test: Fn-closure capture fixed via Cell<f32> (expectations unchanged).
  2. nw_b008_havok_math.rs float_to_int_variant_a/b: fracMask shift now & 31 masked,
     matching ledger-G095.tsv:2/3 trace x86 shift semantics and the file's own convention.
- Note for RA: nw_b008_collision.rs (428 lines), nw_b008_main.rs (477), nw_b008_havok_anim.rs (510)
  exceed the repo AGENTS.md 400-line file limit; left as-is in this verify lane (no split done).
- Private target dir deleted at end of lane per disk discipline.
## DONE — all drafted B008 code compiles; scoped + full lib tests green.
