# S2-RA-56 STATUS — independent re-audit of src/gamebryo_core/niplane.cpp (ledger G068), final form by VV-38F

Lane: RA-56 (re-audit / judge, step2 ②). Started 2026-12-07 18:32 JST.
Scope: ONLY the 2 rows implemented by finisher VV-38F in crates/fo3_nif/src/plane.rs,
commit 57f6486, clone ~/workspace/openfallout3/vv-38f/clone.
- 00832f20 NiPlane ctor → port Plane::new()
- 00833040 viewer-string fn → port Plane::viewer_string(prefix)
Out of scope: 008181c0 (already (a) drafted-match, VV-38), 00eb5410 (ledger VA-defect marker).
This lane never modifies port code and never flips the ledger.

Owner pre-authorization (2026-12-07 14:57; standing rule 2026-11-26): git/build/test on this
project's own worktrees is pre-authorized. No execution-risk flag has been hit so far in this
lane; if the test leg is flagged, the flag will be recorded here precisely and the element
judgment still delivered.

## Canon (read directly by me)
- f3_decomp niplane.cpp: ctor = member-init normal(NiPoint3::ZERO), constant(0.0f), empty body.
  Viewer fn: uiPrefixLen = strlen(pPrefix); pBuffer = _NiMalloc(uiPrefixLen + 0x38);
  _NiSprintf(pBuffer, uiPrefixLen + 0x38, "(%g,%g,%g), %g", m_f0, m_f4, m_f8, m_fC); return pBuffer.
- units.json unit 1136 = niplane.cpp (vs2005, /MT): exactly 3 functions (008181c0, 00832f20,
  00833040); imports ?_NiSprintf@@YAHPADIPBDZZ at VA 0x007ff7e0 and ?_NiMalloc at 0x0089e810.
- Ledger G068 rows 79/80 record the same traces; row 00832f20/00833040 were 未実装 pre-VV-38F.

## Port (read directly by me, commit 57f6486)
- plane.rs (136 lines): Plane::new() sets normal (0.0,0.0,0.0), constant 0.0 (+ Default = new()).
- viewer_string: capacity = prefix.len() + 0x38 via String::with_capacity; formats
  "({},{},{}), {}" over format_float_g(normal.x), (normal.y), (normal.z), (constant) in order;
  prefix text not in result. format_float_g + trim_trailing_zeros in plane.rs are BYTE-IDENTICAL
  to the verified copies in fo3_gamebryo_core/src/geometry.rs (verified by diff in ra-56 scratch).

## Truncation question — RESOLVED: output CAN exceed the minimum capacity; callee identified

### (i) Worst-case arithmetic (empirically verified with the port's exact formatter code)
Per-%g maximum length for a finite f32 under the verified format_float_g algorithm
(6 significant digits, trailing-zero trim, exponent rendered e±NNN, always 3 digits = 5 chars):
- Scientific style: mantissa worst "9.99999" (7 chars) + exponent field (5) + sign (1) = 13.
  Witnesses (actual runs of the extracted formatter): -9.99999e37 → "-9.99999e+037" (13);
  -3.39999e38 → "-3.39999e+038" (13); -1.23456e-40 → "-1.23456e-040" (13).
- Fixed style: worst is exponent -4 with sign: "-0.000999999" = 12; exponent 5: "-999999" = 7.
- A 200,000-sample sweep over random finite f32 bit patterns found NO rendering longer
  than 13. So per-value max = 13 chars.
Format "(%g,%g,%g), %g" literal characters: '(' ',' ',' ')' ',' ' ' = 6.
TOTAL MAX FORMATTED LENGTH = 4×13 + 6 = 58 chars (witness run: all four fields
-9.99999e37 → "(-9.99999e+037,-9.99999e+037,-9.99999e+037), -9.99999e+037", len 58).
Minimum capacity = prefix_len + 0x38 with prefix possibly empty = 56 bytes, which holds at
most 55 chars + NUL. 58 > 55 ⇒ OVERFLOW IS REACHABLE for prefix_len ∈ {0, 1, 2}
(overflow iff formatted_len ≥ prefix_len + 56; fits for all inputs only when prefix_len ≥ 3).
Truncation/overflow is therefore NOT unreachable — branch (ii) applies.

### (ii) The callee, from canon/units data
- units.json unit 1136 (niplane.cpp) imports ?_NiSprintf@@YAHPADIPBDZZ at VA 0x007ff7e0.
- That VA is DEFINED in unit 1321 (nisystem/console/nisystem_h_unit.cpp) as
  ?NiSprintf@@YAHPADIPBDZZ, size 47 bytes.
- The only NiSprintf body in the whole canon tree is nisystem/console/nisystem.inl
  (@fnv 0x00a305b0): `if (!size) return 1; result = vsprintf_s(buffer, size, format, args);
  buffer[size - 1] = 0; return result;`
- So the callee is a vsprintf_s wrapper (unit compiler: vs2005, /MT per units.json).
  vsprintf_s overflow semantics: when the output + NUL does not fit, it does NOT write a
  truncated string and NEVER the full text — it invokes the invalid-parameter handler; if
  execution were allowed to continue it would set buffer[0] = 0 (empty string) and return -1
  (the row ignores the return value and returns the buffer). A grep of the entire canon tree
  finds NO _set_invalid_parameter_handler registration anywhere, i.e. no canon evidence of a
  custom handler; the VS2005 default handler terminates the process (_invoke_watson).
- The port returns the FULL formatted text unconditionally. On the reachable witness inputs
  (prefix_len ≤ 2, extreme finite f32 values) canon's returned string is therefore never the
  port's string, under either handler disposition. This is a defined canon behaviour
  (CRT contract), not undefined behaviour, so the owner's UB exclusion does not apply.
- Sub-element folded into the same difference: canon sizes the buffer by strlen(pPrefix)
  (stops at an interior NUL) while the port uses prefix.len() (full byte length); in the port
  capacity has no observable effect outside this same overflow path.
- Exact canon-side manifestation (process abort vs empty-string return) is NOT proven by
  canon data; it decides the FIX shape, not the verdict. Proof needed from a
  binary-investigation lane: in the real Fallout3.exe, (a) confirm the body at 0x007ff7e0 is
  the vsprintf_s wrapper (units.json + nisystem.inl already tie this; binary confirmation is
  for completeness), and (b) prove whether any code in the exe registers a custom invalid
  parameter handler for the statically linked VS2005 CRT (imports/rodata scan for
  _set_invalid_parameter_handler and its argument), i.e. overflow → abort or → empty string.

## Element judgments

### Row 00832f20 — NiPlane ctor → Plane::new() : PASS
- Canon trace: member-init normal = NiPoint3::ZERO, constant = 0.0f; empty body. No other
  elements (no calls, no branches, no other assignments).
- Port trace: normal = Vector3 { 0.0, 0.0, 0.0 }, constant = 0.0; Default delegates to new().
  Element-for-element identical. Tests pass (see below).

### Row 00833040 — viewer-string fn → Plane::viewer_string(prefix) : MISMATCH
Matching elements: allocation size prefix_len + 0x38 (port: String::with_capacity of exactly
that value); prefix text not in the result; format literal sequence "(%g,%g,%g), %g";
argument order normal.x, normal.y, normal.z, constant; %g formatter byte-identical to the
verified format_float_g (diff-proven); return of the produced string. On every input whose
formatted length fits the buffer, the traces are identical.
DIFFERING ELEMENT (one): the bounded-sprintf OVERFLOW behaviour. When the formatted text
would exceed prefix_len + 0x38 bytes (reachable: max 58 chars vs 56-byte minimum buffer,
prefix_len ≤ 2), canon's callee NiSprintf→vsprintf_s never yields the full text (default:
process abort via the invalid-parameter handler; permissive-handler case: empty string),
while the port returns the full text. All other elements match; tests pass but do not cover
the overflow region (the 4 port tests use only short ordinary values).

### Observation (not a differing element of these rows; for the coordinator)
Canon MSVC %g renders non-finite values in the "1.#INF" / "-1.#INF" / "1.#QNAN" style,
whereas the shared verified format_float_g returns Rust-style "inf" / "-inf" / "NaN".
Lengths are ≤ 13 chars either way, so this does not affect the truncation arithmetic.
The port's copy is byte-identical to that shared verified formatter, so any question here
belongs to the formatter's own verification record (it is used by many viewer-string rows),
not to VV-38F's implementation of these two rows. Flagged, not judged here.

## Test leg (independent, run by me in the vv-38f clone)
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR under ~/workspace/openfallout3/ra-56/ (deleted after the run):
  `cargo test -p fo3_nif plane::` → 4 passed; 0 failed (268 filtered out; consistent with
  VV-38F's full-crate 272). Tests: new_plane_has_zero_normal_and_zero_constant,
  viewer_string_formats_four_floats_in_order, viewer_string_prefix_does_not_change_text,
  viewer_string_uses_g_format_exponent_rules — all ok. Clone left clean at 57f6486.
- No execution-risk flag was hit in this lane.

## File status (precise)
- niplane.cpp rows: 008181c0 = (a) drafted-match (VV-38, not re-judged here);
  00832f20 = PASS (this lane); 00833040 = MISMATCH (one differing element, above);
  00eb5410 = ledger VA-defect marker under ledger-repair, not a real row, untouched.
- The file is therefore NOT fully mergeable on this lane's judgment: row 00833040 needs a
  correction (shape decided by the binary-investigation proof named above) plus re-audit.
  This lane does not modify port code and does not flip the ledger.

## Progress
- [x] VV-38 / VV-38F status files, RULES.md, ledger rows, canon bodies + decls read.
- [x] Port plane.rs read; formatter identity vs verified geometry.rs formatter proven by diff.
- [x] Callee chain proven from units.json (import 0x007ff7e0 → unit 1321 definition;
      nisystem.inl body = vsprintf_s wrapper).
- [x] Empirical worst-case %g length check (scratch copy of the formatter): max 13/value,
      58 total > 56-byte minimum capacity; overflow reachable for prefix_len ≤ 2.
- [x] Scoped test leg: cargo test -p fo3_nif plane:: → 4/4 passed; private target deleted.
- [x] Per-row verdicts: 00832f20 PASS; 00833040 MISMATCH (overflow element only).
