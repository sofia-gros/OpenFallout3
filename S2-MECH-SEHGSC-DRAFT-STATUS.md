# S2-MECH-SEHGSC-DRAFT — SEH-00ce GameSettingCollection draft (123 rows) — DRAFT COMMITTED

VM-local only. No PC access, no ledger edits, STEP2-STATUS.md untouched.
Scratch: ~/workspace/openfallout3/step2-scratch-mech-sehgsc-draft/
(verify.py + verify_out.txt, generate.py, section.rs/tests.rs intermediates, target/)
Draft clone: ~/workspace/openfallout3/step2-scratch-mech-sehgsc-draft/draft (branch sehgsc-draft)
**Commit: 48adbb8** on top of BASE da77641. Files: crates/fo3_ui/src/setting_collection.rs (+1222), crates/fo3_ui/src/lib.rs (+4).

## Spot-verification (own disassembly, exe md5 cca1519163124089e768cfe336c416a5 ✓)

13/13 sample rows PASS (5 int / 4 float / 4 string, spread across the table):
every check per row — direct call to singleton-ensure 0x00403080, vtable+4
load + `call edx`, push of own object, push of own atexit thunk + call
0x00c00d1f, thunk = `mov ecx,obj; jmp 0x00403170`, object record
{vtable 0x00db3a94, value bits == TSV raw bits (or string ptr → TSV default
string), name ptr → TSV name}, CRT$XCU slot dword == initializer VA.
Collection vtable: +4 = 0x00402ef0 (Register), +8 = 0x00402ba0 (Unregister) ✓.
Identification CONFIRMED — no contradiction found.

Register semantics read from the 0x00402ef0 body itself:
- setting == null or name == null → no-op.
- name already in map (at collection+0x10c) → prints
  "DEFAULT: Setting key '%s' already used in map.\nSetting keys must be unique.\n"
  and does NOT insert (first registration kept, no overwrite).
- otherwise inserts name → setting.
Unregister: null setting/name → no-op, else erase name from the same map.
Dtor trace: ensure singleton → unregister self → (name free only for
heap names beginning with 'S'; these static names are never freed).

## Placement decision

Extended `crates/fo3_ui/src/setting_collection.rs` instead of a new module.
Reasoning: that file already models this exact collection — the same
singleton ensure, the same Register (its doc already cites the duplicate
diagnostic verbatim), remove, and the atexit exit-cleanup seam
(`initialize_setting` = ensure → register → register exit cleanup), plus
1,882 static records in the same pattern. A parallel game_settings module
would have duplicated the singleton and could not reach the private
`initialize_setting` seam. The 123 names were verified absent from the
whole crate before drafting (0 collisions).

## What was drafted (grounded 123/123, held 0)

- `DYNAMIC_INIT_SETTING_CLASS_VTABLE = 0x00db_3a94` (this family's class identity).
- 123 literal statics via the existing `GameSetting::new_with_class` /
  `new_string_with_class` constructors (int ×62, float ×32 as raw bits,
  string ×29 as default strings) — committed table is literal data;
  the generator (generate.py) stays in scratch.
- `DYNAMIC_INIT_GAME_SETTINGS: [&'static GameSetting; 123]` in ascending
  initializer-VA order (= CRT$XCU ascending order; VA/slot/object
  monotonicity re-verified from the TSV).
- 123 `initialize_setting_dynamic_*` fns (one per row, doc-commented with
  the row's setting name) delegating to the existing seam, plus
  `initialize_all_dynamic_init_game_settings()` modelling the CRT walk.
- lib.rs re-exports for the block array, class vtable const, and the runner.

## Tests (measured, VM)

Toolchain: RUSTUP_HOME/CARGO_HOME under ~/workspace/.rustup-vm/.cargo-vm,
flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR in scratch.

- `cargo test -p fo3_ui --lib dynamic_init` → **4 passed / 0 failed**
  (full literal 123-row name/value table; independent spot literals for
  19 rows across the three kinds; CRT-order register of all 123 + LIFO
  remove to 0; duplicate registration keeps first, logs the verbatim
  diagnostic, re-register after remove works).
- `cargo test -p fo3_ui --lib setting_collection::` → **381 passed / 0 failed**.
- `cargo test -p fo3_ui --lib` (full crate) → 453 passed / 1 failed.
  The 1 failure is `hk_string_ptr::tests::assign_returns_the_holder_itself`
  (raw pointer-address assertion) — **pre-existing on clean BASE**:
  reproduced with the draft stashed (7 passed / 1 failed in hk_string_ptr
  scope at base da77641). Unrelated to this draft.
- `cargo check -p fo3_ui` → zero warnings in fo3_ui (2 pre-existing
  warnings in the fo3_esm dependency, untouched).

Global-seam note: the initialize fns share the existing global singleton
seam; the draft's tests deliberately use local collections (as do most
existing tests) because the suite's one global-count test (1,360 rows)
would race with any second global-state test under parallel test threads.
The seam functions themselves are unchanged and already covered there.

## Grounded / held

| Class | Rows |
|---|---|
| Grounded & drafted | 123 |
| Held | 0 |
