# S2-VV-30F-STATUS — verification finisher lane VV-30F (successor of VV-30)

File: src/f3staging/f3blk_004e0000_o2_2.cpp (ledger-G012)
Queue: 4 rows: 004e2320, 004e7690, 004f18c0, 004f85a0. (1 現代化層 row 004fecc0 out of scope.)
Plain description: 物理ワールドの大域生成、参照オブジェクトの追加データ再帰探索、参照への問い合わせ応答生成、参照の物理ボディ生成を集めた断片群の検証仕上げ。

## Execution-risk flag note
A tool result in this lane carried an execution-risk notice attached to this project's own output (the canon-clone location search). Per the owner's explicit pre-authorization (2026-12-07 14:57 JST; builds/tests/git on this project's worktrees are pre-authorized) and the standing rule in AGENTS.md, the flag is noted here and work continued; the lane did not park.

## Setup (measured)
- Fresh LOCAL clone: `git clone --local --branch nextwave-b014-draft ~/workspace/openfallout3/vm-drafts/b014 ~/workspace/openfallout3/vm-drafts/vv-30f`, base 8432c5a; origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; git identity sofia-gros <sofiagros4@gmail.com>. Never pushed.
- Canon verified by reading the canon file directly (f3_decomp/src/f3staging/f3blk_004e0000_o2_2.cpp, lines 144–181 for 004e7690 and 240–592 for 004f85a0) before editing.

## Constant evidence (for 004f85a0 sub-items iii/iv — obtained, not guessed)
- Double scale constant (canon DAT_00dbe7c0):
  - f3_decomp/build/units.json: symbol `__real@3fc249c8e0000000` maps to address 0x00dbe7c0 (units 150/159/161/185).
  - Canon binary data section (playercam-work/Fallout3.exe, PE .rdata, VA 0x00dbe7c0): bytes `00 00 00 e0 c8 49 c2 3f` → f64 bits 0x3fc249c8e0000000 = 0.1428767293691635. Both sources agree.
  - Port: `BOUND_SCALE: f64 = f64::from_bits(0x3fc2_49c8_e000_0000)` in b014_game_c.rs.
- Box second argument (canon DAT_00f7ad9c, a float global; the same address is named hkConvexShapeDefaultRadius in canon unit 369):
  - Canon binary data section (VA 0x00f7ad9c): bytes `cd cc 4c 3d` → f32 bits 0x3d4ccccd = 0.05000000074505806.
  - Port: `BOX_RADIUS: f32 = f32::from_bits(0x3d4c_cccd)`, passed as the box construction's second argument.

## Fixes applied (both verified element-by-element against the canon bodies)

### 004e7690 — find_extra_recursive (b014_game_b.rs) — class (b)
Canon: result := extra.get_typed(0x2a); if !result { holder := extra.holder_lookup(); if holder && holder.parent_getter() { parent := holder.parent_getter(); result := recurse(parent) } } — the parent getter is called TWICE.
Fix: split the merged seam into `ExtraChain::holder()` (holder lookup, own null check) and `ExtraHolder::parent()` (parent getter); the port now calls the parent getter once for the truthiness check and a second time to take the value, recursing on the second result. Exact canon order and short-circuit preserved (second call only when the first returns Some).

### 004f85a0 — create_physics_body (b014_game_c.rs) — class (b)
All five VV-30 mismatch items fixed:
1. Bound retrieval first: `seam.retrieve_bound()` is now the first call, before the cell check; the draft's added `bound_present: bool` guard parameter is removed (no added null guard).
2. prepare_scene split into the canon call sequence, each element-visible in port code: prepare_unit(1.0) → set_scene_scale(1.0f32.abs()) → update_scene() → compute_transform() (result unused) → position() with result discarded.
3. Double-precision scaling: half and position components are `(value as f64 * BOUND_SCALE) as f32` (was f32*f32 via a seam factor; the scale_factor seam is gone).
4. Box construction now passes the canon second argument BOX_RADIUS (evidence above); the aux creation and shape wrapping are separate seam calls (create_box → create_aux → wrap_shape) in canon order.
5. create_body split into the canon tail sequence: construct_body(info) → construct_collision() → construct_extra() → set_extra_flag2(extra) → attach_extra_to_scene(extra) → attach_collision_to_body(collision, body) → body_scene_call(body, 0) → add_world(body, world) only if body != 0.
Also preserved from the draft (already matching): world branch on cell flags&1 (cell world vs global cached world), world==0 return, motion=7, filter=0x50015, rotation built before position is taken, info assignment order (shape, motion, filter, position, rotation).
Note: canon reads the position twice (once discarded during preparation, once for the info); the port seam `position()` is likewise called twice. Canon's half-extents Vec4 w component is uninitialised in the original (undefined behaviour, out of scope per RULES); the port keeps the draft's [f32; 3] representation.

## Tests (measured, this lane)
Scoped runs under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (deleted after the runs), rustup toolchain 1.99.1 bin prepended to PATH:
- `cargo test -p fo3_gamebryo_core b014` → 18 passed / 0 failed (lib tests; this is the missing gate leg for the two (a) rows).
- `cargo test -p fo3_gamebryo_core --test b014_vv30f` → 2 passed / 0 failed. New integration tests (crates/fo3_gamebryo_core/tests/b014_vv30f.rs) assert: the parent getter is called exactly twice on the found path and once on the absent path; the full create_physics_body seam call sequence in canon order (bound first, preparation sequence, box with the radius argument, tail sequence, AddWorld last); and the double-precision scaling result (7.0 → 1.0001371).
- First compile attempt failed on a recursive mock type in the new test (E0072); fixed with a boxed parent in the mock and re-run green. One earlier test invocation was SIGTERM-killed while waiting on the shared flock (no compile/test had started); re-run completed normally.
- The new tests were placed in an integration test file so both touched source files stay under the repo's 400-line limit (b014_game_b.rs 393 lines, b014_game_c.rs 387 lines).

## Commit
- 0aff76f "VV-30F: f3blk_004e0000_o2_2 fixes 004e7690/004f85a0 (G012)" on branch nextwave-b014-draft in vm-drafts/vv-30f (3 files: b014_game_b.rs, b014_game_c.rs, tests/b014_vv30f.rs). No push.
- Decompiler identifiers (FUN_/DAT_) appear nowhere in the port code or comments (grep-verified); canon identifiers live only in this status file.

## Totals
- (a) matched as drafted (flip-ready — VV-30's independent element-v1 audit plus this lane's scoped tests now green, completing the VERIFICATION.md gate legs): 2 — 004e2320, 004f18c0
- (b) fixed by this lane — needs independent re-audit before any flip (never flip-ready on the fixer's own word): 2 — 004e7690, 004f85a0
- (c) named holds: 0 — the two constants VV-30 flagged as must-not-guess were both obtained from canon evidence (units.json bit-pattern name and the canon binary's .rdata, agreeing), so no sub-item was left undone.
