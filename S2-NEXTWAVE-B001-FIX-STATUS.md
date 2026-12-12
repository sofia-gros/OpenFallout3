# S2-NEXTWAVE-B001-FIX — STATUS: COMPLETE (VM fix lane, no PC)

- Worktree: step2-scratch-nextwave-b001/work, branch `nextwave-b001-draft`.
  Tree clean. Commits on top of e198acd:
  f83e285 (G011:7), ba1b4f5 (G014 nav), e6b0739 (G006:5 + G007:17),
  e39cd07 (G007 image-space group + partials), 163a871 (G012 group +
  serializer test split), 750ec02 (draft-test tag literals + line trim).
- Tests: `cargo test -p fo3_gamebryo_core --lib` under flock,
  CARGO_BUILD_JOBS=2, private target in step2-scratch-nextwave-b001-fix/
  (CARGO_INCREMENTAL=0, test debug=0 to stay under the shared disk quota —
  quota errors from parallel lanes were hit and recovered twice):
  **1088 passed / 0 failed** = baseline 1013 + 64 B001 draft + 11 net new/fixed
  assertions groups. Warnings in touched b001 files: 0 (the 13 lib-test
  warnings are pre-existing, in non-b001 files).
- Pre-fix failure verification: the 7 same-signature tests were added BEFORE
  the fixes and run against the pre-fix code: exactly those 7 FAILED
  (1084 total, 1077 passed) — save_corrected_tags, save_seed_kind49_lookup,
  nav_research_after_stepping_past_disabled, hdr_slot11_clears_only_flag2,
  cube_camera_face5_has_no_image_space_pass, cube_normal_face3_byte_order,
  anim_weight_scan (corrected expectation). Signature-changing fixes
  (set_arrays, add_value, owner_check, condition out-params, scanline
  release param) and new-event fixes (blur byte56, VATS clear flags / magic
  item, water flag clears, decal h writes) fail on pre-fix code at compile
  level (new API/events do not exist there); each asserts independent
  trace literals.

## Per-defect outcomes (17 FAIL rows)

1. **G011:7 serializer — FIXED, with a DELTA beyond the RA list.** Every tag
   in the switch was mechanically LE-decoded from the trace hex
   (0x54434158 → "XACT", etc.) and compared: the RA's 8 wrong kinds
   (14 XCAT→XACT, 44 XRKP→XMRK, 68 XRTG→XTRG, 99 XMRB→XMBR, 107 XRMP→XPRM,
   110 XMAT→XAMT + XMAC→XAMC, 111 XRDX→XPRD, 118 XROD→XORD) plus **6 more
   the RA's machine check missed**: kind 3 XGWT→XCWT, kind 7 XMCO→XCMO,
   kind 38 XSUE→XUSE, kind 40 XGHC→XCHG, kind 123 element tag XRLM→XLRM,
   kind 128 XBIS→XIBS. All other tags proven correct by the same decoding.
   Kind 111's second call now carries its trace tag XPPA (SaveText event,
   was an untagged SaveObject seam). Kind 49: writes the byte of the first
   type-49 node found by lookup in the list, 255 if none (was: current
   node's field_16). Two draft tests that encoded wrong tags (XBIS, XRLM)
   were corrected to the trace literals.
   NOTE on the brief: its example said kind 14 is "XCAT" per LE decoding —
   that is reversed; LE decoding of 0x54434158 gives "XACT" (RA agrees).
   The trace hex was followed.
2. **G014:363/365/367 nav — FIXED.** Shared core now implements canon's
   WHILE(true): on a disabled tile, step in the delta direction; only on
   overshoot (past last / below 0) run the GetAt scan-back/scan-forward and
   break; otherwise loop and re-search at the new position. Scan loops use
   literal GetAt semantics (result = tile at position regardless of
   enabled; loop while result missing or disabled).
3. **G006:5 — FIXED.** set_arrays takes usVertices and assigns
   `vertex_count = usVertices` in trace position (after the releases);
   the fabricated `vertex_count = 0` and the separate set_vertex_count
   helper are gone.
4. **G007:17 — FIXED with real values.** DAT_0101ffa0 is a double =
   0.10000000149011612, DAT_0101e2bc is a float = 0.1f (definitions in
   f3_decomp: havok TU `extern const double DAT_0101ffa0 =
   0.10000000149011612`, staging TU `static const float DAT_0101e2bc =
   0.1f`; the exe .data slots are runtime-initialised, raw bytes are not
   the values). Single `upper_limit` parameter removed; both constants
   restored in their trace roles.
5. **G007:18 — FIXED.** Face 5 emits no ImageSpacePass; face 4 emits the
   pass with no rotation; faces 0–3 with their angles.
6. **G007:388 — FIXED.** HDR slot 11 clears flag[2] only (the spurious
   ClearTextureFlag(11, 1) is gone).
7. **G007:389 — FIXED.** Both constant blocks are fully built first, then
   Assign(0), Assign(1), SetEntryRanges(0), SetEntryRanges(1), then the
   binds. ReleasePipboyTexture is emitted only when a new
   `pipboy_texture_present` input is true (canon's null check).
8. **G007:383 — FIXED.** setup_blur emits ClearParamByte56(2) after the
   second param's Allocate, before its Vector4 (trace order).
   **G007:408 — FIXED.** setup_vats_scan emits SetSelectedMagicItem(3, 3)
   after slot 3's texture set, and SetParamClearFlags(1) after
   Allocate(0, 3) (canon's m_eClearFlags = 1).
   **G007:415 — FIXED.** setup_water_fft emits ClearParamFlag(0, 55) after
   the reference vector, and ClearParamFlag(2, 56) / ClearParamFlag(3, 56)
   in trace position.
9. **G012:325 — FIXED.** owner_check rebuilt to the trace: gate-out →
   Matches(tag); helper value MATCH → 0x42/0x43 return the self predicate,
   0x3a..0x40 return self_pred && reference exists && !reference_pred;
   NON-match → Matches(helperValue). The discarded reference_value
   parameter is replaced by reference_exists + explicit matches_helper /
   matches_tag seam inputs.
10. **G012:339/340/341 — FIXED.** All three condition functions now take
    `result: &mut f64`, write 0.0 unconditionally at entry, and accumulate
    the fallthrough score into it on every path (print flag only gates
    the true return). Tables unchanged (verified correct by RA).
11. **G012:388 — FIXED.** Dispatch moved inside the !loaded block: load
    and dispatch happen in the same step, so only the first qualifying
    weight is ever dispatched. The draft test that encoded the old
    reading was corrected to the trace expectation.

## Partial caveat adjudications

- **G007:230 face 3 — IMPLEMENTED (supported reading).** The trace's
  literal v listing (-64, 64-row, col-64) as (x, y, z) agrees with the
  byte-matched decomp (bsshadermanager_nogf_variant face-3 block:
  components -64 / 64-row / col-64, bytes written in (y, x, z) order with
  the col-64 component last). The draft's (col-64, 64-row, -64) +
  (z, y, x) matched neither. Code now: v = (-64, 64-row, col-64), write
  order (y, x, z); test asserts bytes (217, 37, 127, 0) at row 0, col 64
  (failed pre-fix with (37, 217, 127, 0)).
- **G007:338 — PROVEN, no code change needed.** f3_decomp debugshader.cpp
  defines `Second(a, b) { return a > b ? a : b; }`, identical to Larger:
  Second = max. The existing max interpretation is correct; a new
  ratio > 1 test (vertical = 0.5 at ratio 2) locks the reading (a min
  reading would give 1.0).
- **G007:369 — IMPLEMENTED.** decal_h_writes(power_input, unk28) =
  [1 - pow10(power_input), unk28], the trace's h[0] / h[1] assignments.

## Not touched
The 51 PASS rows and the 8 holds are unchanged. All files ≤ 400 lines
(serializer tests split into b001_serializer_tests.rs to keep the rule).
