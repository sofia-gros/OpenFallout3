# S2-RA-58 STATUS — independent re-audit of row 00b38710 (UpdateLighting), canon src/bsshader/bsdistanttreeshader.cpp (ledger G007)

Started: 2026-12-07 18:38 JST. Role: JUDGE lane RA-58 (read-only on port code; never modify port code, never flip ledger).
Owner pre-authorization: 2026-12-07 14:57 + personal reaffirmation 2026-12-07 18:35 JST for this file's work. If a tool result carrying this project's own output is flagged, record precisely and continue read-only parts; element judgment delivered regardless of test-leg stop.

## Target form under judgment
- VV-48F commit 885bbe5 in ~/workspace/openfallout3/vv-48f/clone (atop ead1bfa), module b010_shader_a.rs `distant_tree_lighting`: seam params replaced by named constants DISTANT_TREE_NORMALISE_THRESHOLD = f32::from_bits(0x358637BD), DISTANT_TREE_DEFAULT_COLOR = [0.0,0.0,0.0,1.0]; its record claims tests 13/13 green.
- Other 2 rows of this file: RA-50 element PASS + TEST-04 green (not mine). My PASS would complete the file at 3/3.

## Progress
- [x] Read S2-VV-48F-STATUS.md, S2-INV-08-STATUS.md, S2-VV-34F-STATUS.md, S2-VV-43-STATUS.md.
  - INV-08 binary proof (VM copy + PC original, SHA-256 matched): threshold = f32 bits 0x358637BD at real VA 0x00DB88E0 (.rdata), FLD m32 at callee 0x00468D00 — canon staging's `extern const double` declaration is WRONG, real type is const float. Default colour = (0,0,0,1) 4×f32 at real VA 0x00F73210 (.data), 3 copy sites in UpdateLighting (fog-zero→unk94; mode-15→unkCC and unkBC).
  - VV-34F: structural fixes (inout state, no fabricated values when fog/light absent; canon normalise shape) applied at ead1bfa; row was HOLD only on the two constant values.
  - VV-43 (read-only, stopped lane): independently confirmed from ledger trace that no third unproven constant appears in this row; other values are runtime inputs.
- [x] Read ledger chunk G007 row 00b38710 canon trace.
- [x] Read canon body in f3_decomp src/bsshader/bsdistanttreeshader.cpp (lines 1150–1191) — matches ledger trace exactly.
- [x] Read final form code at 885bbe5 (diff + full function body in clone working tree, clean @885bbe5).
- [x] Independent binary spot-checks by THIS lane (objdump/od on VM copy of Fallout3.exe, SHA-256 03cf5ada…a29107 = INV-08's verified original hash):
  - Normalise callee 0x00468D00 disassembled in full: square-sum order is ((x²+y²)+z²) — identical to the port's left-associative `x*x + y*y + z*z`; length² and length are each stored/reloaded as f32 (fstps/flds) before the sqrt call and comparison — port computes in f32 throughout ✓. Comparison: `fcom` + `test ah,0x41` + `jne` → zero branch taken when length ≤ threshold (C0 or C3 set), reciprocal branch only when length > threshold — port's strict `len > THRESHOLD` with else-zero matches exactly, equality included ✓. Reciprocal branch: fld1/fdivp → 1/len stored f32, components multiplied in x,y,z order, stored f32 — port matches ✓. Zero branch: fldz stored to all 3 components — port `[0.0; 3]` ✓. Threshold load at 0x00468D35 is `flds 0xdb88e0` (FLD m32, single precision) ✓.
  - Threshold bytes at file offset 0x9B72E0 read by me: `BD 37 86 35` → f32 bits 0x358637BD ✓ bit-exact with the port constant.
  - Default colour bytes at file offset 0xB71410 read by me: `00 00 00 00 ×3, 00 00 80 3F` → (0.0, 0.0, 0.0, 1.0) ✓ exact with the port constant.
  - UpdateLighting disassembly spot-check: fog fields loaded from +0x2C/+0x30/+0x60; default colour loaded from 0xF73210 at the fog-zero site (0xB387C4) and both mode-15 sites (0xB388BE, 0xB388EC); mode compare `cmpl $0xf` at 0xB3887D; normalise call at 0xB38964 → 0x00468D00. Fog-zero constant loaded at 0xB38782 from 0xE943F4; its bytes at file offset 0xA92DF4 read by me: `00 24 F4 48` → 500000.0f ✓.
- [x] Hygiene greps on b010_shader_a.rs / b010_shader_b.rs at 885bbe5: f64 = 0 hits; decompiler identifiers (DAT_/FUN_00/row address/type names) = 0 hits; no callers of distant_tree_lighting / the two constants outside b010_shader_a/b.

## Element-by-element judgment (canon trace vs final form)

| # | Element | Canon | Final form (885bbe5) | Judge |
|---|---|---|---|---|
| 1 | Threshold value & precision | f32 bits 0x358637BD @0x00DB88E0, FLD m32 (INV-08 + my byte read) | `DISTANT_TREE_NORMALISE_THRESHOLD: f32 = f32::from_bits(0x358637BD)` | MATCH |
| 2 | Threshold use & whole normalise in f32 | len=sqrt(x²+y²+z²) all f32, sum order ((x²+y²)+z²); if len > thr: ×(1/len) else zero (equality → zero) | f32 components/sqrt, same sum order, strict `>`, reciprocal multiply, else `[0.0;3]`; no f64 in module | MATCH |
| 3 | Default colour value | (0,0,0,1) 4×f32 @0x00F73210 (INV-08 + my byte read) | `DISTANT_TREE_DEFAULT_COLOR = [0.0,0.0,0.0,1.0]` | MATCH |
| 4 | Copy site 1: fog-zero → fog colour | unk94 = default | `out.fog_color = DISTANT_TREE_DEFAULT_COLOR` in the end==0&&start==0 branch | MATCH |
| 5 | Copy sites 2+3: mode-15 → ambient pair + direction | unkCC = unkBC = default, after unkAC = sky colour, then return | `ambient_b = DEFAULT`, `direction_color = DEFAULT`, `ambient_a = mode15_ambient` (runtime), then `return` | MATCH |
| 6 | Fog computation | fog present: end==0&&start==0 → (500000,0,power,0) [500000 binary-confirmed by me]; else (end, end−start, power, 0); fog colour (rgb,1); fog absent → fields untouched | identical, incl. untouched-when-absent (inout `out`) | MATCH |
| 7 | Light path | light present: unkAC=(amb1.rgb,1), unkCC=(amb2.rgb,1), unkBC=(−normalised dir,1); light absent → untouched | identical; ambient_a/ambient_b/direction_color with alpha 1.0, negated normalised direction | MATCH |
| 8 | No unproven element remains (VV-48F claim) | Ledger trace + canon body contain exactly two constants beyond runtime inputs (threshold, default colour) plus the literal 500000.0f / 1.0f alphas, all proven above; fog values, mode-15 sky colour, light ambient/direction/mode flag are runtime inputs in canon | All inputs are parameters (`FogInput`, `LightInput`, `mode_is_15`, `mode15_ambient`); no other literal in the body except 500000.0 / 0.0 / 1.0, each canon-traced | CLAIM VERIFIED |

- [x] TEST LEG (run independently by THIS lane in the vv-48f clone @885bbe5, flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/ra-58/target, deleted after the run): `cargo test -p fo3_gamebryo_core b010_shader` — **13 passed, 0 failed** (1036 filtered out). All 6 lighting tests green incl. the new pins: constants bit/value pin, fog-zero default colour, just-above-threshold (len 5e-6) reciprocal branch, below-threshold (len 5e-7) zeroing, mode-15 default pair, absent-inputs-untouched. Clone working tree verified clean @885bbe5 after the run; no execution-risk flag occurred in this lane.

## Verdict: **PASS**
- Element judgment: all 8 elements MATCH (table above), including my own independent binary re-verification of both constants' bytes, the FLD m32 single-precision load, the strict-> comparison semantics (equality → zero branch), the ((x²+y²)+z²) sum order, and the 500000.0f fog-zero literal. VV-48F's claim that no unproven element remains is verified against the canon trace: every other value in the row is a runtime input.
- Tests: 13/13 green on my own run (not just VV-48F's record).
- **Merge-readiness: src/bsshader/bsdistanttreeshader.cpp is complete at 3/3** — rows 00b382c0 and 00b38ba0 already carry RA-50 element PASS + TEST-04 green, and row 00b38710 now carries this RA-58 PASS. The file is ready for the file-unit integration/merge step. (This lane does not flip the ledger.)
- Finished: 2026-12-07 ~18:47 JST.
