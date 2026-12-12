# S2-ANIMCTL-FIX-SENTINEL — fix ledger-G061 VA 008b73b0 (IsColorConstant)

Lane started 2026-12-05 21:23 JST. Worktree: A:\Project\openfo3-s2-w21 (PC). Crate: fo3_gamebryo_core (to confirm from tree).
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane ✓

## Stage log
- 21:23 status file created; RA record read (S2-RA-ANIMCTL-PEND-STATUS.md).
- RA claim to verify: canon returns value != sentinel; sentinel @0x00F79348 = 0xFF7FFFFF x4 = -f32::MAX x4; port returns value == (0,0,0,0) (wrong constant + inverted polarity). Fix: return color_value.not_equal(&INVALID), INVALID = -f32::MAX x4; DEFAULT_VALUE's only use is this row (verify by grep).

## Canon (binary-verified this lane, disas.py in scratch)
- 008b73b0: `cmp dword [ecx+0x1c],0; je ->compare; xor al,al; ret 4` (key data present -> false).
  Else: `push 0xf79348; lea ecx,[this+0xc]; call 0x7ff810; test al,al; sete al; ret 4`.
- Helper 0x7ff810 disassembled: per-component IEEE fucompp equality over 4 floats, returns 1 iff all equal.
  So canon returns (compare == 0) = **value != sentinel**.
- Sentinel @0x00F79348 bytes: ff7fffff x4 = four f32s of bits 0xFF7FFFFF = **-f32::MAX x4** (verified: struct.unpack gives -3.4028234663852886e+38 x4; -f32::MAX bits = 0xff7fffff).
- RA record description MATCHES the binary exactly.

## Port (pre-edit)
- File: crates/fo3_render/src/geom_morpher.rs (PC tree A:\Project\openfo3-s2-w21, HEAD 1aedccf, branch port/s2-w21, clean).
  NOTE: crate is **fo3_render**, not fo3_gamebryo_core (task brief said confirm from tree; RA record + tree both say fo3_render).
- PC file content identical to VM ck copy @1aedccf modulo line endings (MD5 match after CR strip).
- `ColorInterpolator::is_color_constant` (line ~109): color_data.is_some() -> false (matches canon); else
  `!self.color_value.not_equal(&RgbaColor::DEFAULT_VALUE)` = value == (0,0,0,0). TWO errors confirmed: wrong constant, inverted polarity.
- Grep on PC tree: RgbaColor::DEFAULT_VALUE used ONLY at its definition (line 47) and this compare (line 113) -> RA claim verified (fo3_ui `default_value` fn is unrelated).

## Fix applied
- Replace DEFAULT_VALUE (0,0,0,0) with INVALID_VALUE = -f32::MAX x4; is_color_constant returns
  `self.color_value.not_equal(&RgbaColor::INVALID_VALUE)`; doc comments updated to match.
- Tests appended as inline #[cfg(test)] module (crate convention): sentinel exact bits (0xFF7FFFFF x4),
  value==sentinel -> false, value!=sentinel (zero and a real color) -> true, key-data present -> false.

## Test expectation (stated BEFORE running)
- Baseline from RA record at 1aedccf: cargo test -p fo3_render = 42 passed / 0 failed / 1 ignored.
- Expectation after fix: 46 passed / 0 failed / 1 ignored (42 + 4 new tests), cargo check clean.

## CONCURRENT-LANE COLLISION (2026-12-05 21:2x JST)
- S2-ANIMCTL-FIX-MORPH (row 008b5000, same file geom_morpher.rs, same worktree) started simultaneously.
  Its overlap check ran while the tree was still clean (before this lane's scp); it then overwrote
  geom_morpher.rs at 21:25:11 with its own version (original + MORPH fix + 7 tests), clobbering this
  lane's first scp (whose SHA-256 had verified on the PC minutes earlier).
- This lane's first cargo run therefore compiled the MORPH tree: lib 48 passed / 0 failed, integration
  1 passed, doc 1 ignored — that run is MORPH's evidence, NOT this lane's (my 4 tests were absent).
- Resolution: this lane re-applied its fix + 4 tests ON TOP of the current PC file (MORPH fix intact),
  tests inserted into the existing #[cfg(test)] module. Revised expectation: scoped geom_morpher run =
  11 tests pass (7 MORPH + 4 sentinel); full fo3_render lib = 52 passed / 0 failed.
- Commit coordination: re-check git log/status immediately before committing; if MORPH has committed
  first, this lane's commit carries only the sentinel delta.

## Results — DONE
- **Commit: 0923d3a** on branch port/s2-w21 (parent 3211843 = MORPH lane's 008b5000 commit, parent of that 1aedccf).
  "S2 ANIMCTL sentinel fix: color-constant check compares against the invalid color sentinel (ledger-G061 008b73b0)"
  1 file changed, 75 insertions(+), 10 deletions(-); worktree clean after commit. Local only, no push.
- Tests (PC, cargo test -p fo3_render, CARGO_BUILD_JOBS=2, private target A:\tmp\s2t-w21-animfix1, deleted after):
  - Baseline @1aedccf (RA record): 42 passed / 0 failed / 1 ignored.
  - On MORPH tree (3211843 content, run accidentally during the collision): lib 48 passed / 0 failed; integration 1 passed; doc 1 ignored.
  - FINAL on the committed tree: **lib 52 passed / 0 failed / 0 ignored; integration 1 passed; doc-tests 1 ignored.**
    Delta vs MORPH tree = +4 = exactly this lane's 4 new tests, all passing by name:
    invalid_color_value_has_exact_sentinel_bits, color_equal_to_invalid_value_is_not_constant,
    color_different_from_invalid_value_is_constant, color_with_key_data_is_not_constant.
- Telemetry: before RAM free 21.8 GB / A: 115.1 GB / C: 32.5 GB; mid-run RAM free 22.3 GB. No anomalies.
- RA record accuracy: every element matched the binary (constant, polarity, only-use grep). One brief
  discrepancy: the task brief named crate fo3_gamebryo_core; the record and the tree both place the row
  in **fo3_render** (crates/fo3_render/src/geom_morpher.rs).
- No ledger edits made by this lane.
