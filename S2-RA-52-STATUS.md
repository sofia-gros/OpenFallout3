# S2-RA-52 — independent re-audit of row 00ac5c50 (GetViewerStrings), bsstrippsysdata.cpp (ledger G072)

Lane: RA-52 (independent re-audit, step 2 / 手順⑦の②). Date: 2026-12-07 (JST).
Scope: EXACTLY ONE row — 00ac5c50. Judged cold; this lane did not write the code.
Subject: VV-41 final form, commit afc7fdb (clone lineage ~/workspace/openfallout3/vv-41/repo),
`crates/fo3_gamebryo_core/src/b057_strip_data.rs` `append_strip_strings` + `format_viewer_float_g`.
Owner pre-authorization for git/build/test on project worktrees noted (2026-12-07 14:57).

## Verdict: PASS (element judgment) — TEST LEG STOPPED by an execution-risk flag (see below)

Every element of the port's final form matches the canon behaviour proven by INV-06's
byte-verified evidence. However, this lane's own scoped test leg was NOT run: the
`git clone --local` exec result was flagged by an execution-risk check, with an explicit
instruction not to build/test/run anything inside that cloned content. Per the lane brief,
this is recorded precisely rather than parked silently: **the coordinator should dispatch a
test finisher** to run `cargo test -p fo3_gamebryo_core --lib b057` on the afc7fdb lineage.
VV-41's own record reports that same scoped leg green (30 passed, 0 failed, incl. both
viewer-string tests), but RA-52 does not count another lane's run as its own.
Consequently: bsstrippsysdata.cpp becomes 15/15 flip-ready and enters the merge queue
**once the finisher's test leg on afc7fdb is green**; RA-52 flips nothing.

## Sources read by this lane

- Canon body: f3_decomp `src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp`,
  `FUN_00c26630` @f3 0x00ac5c50 — base call `FUN_00c255b0(a)` first, then Add of
  `FUN_00a7d330(g_01202680)`, `FUN_00a7d490(str_010be5ec, m80)`,
  `FUN_00a7d550(str_010be5dc, m84)`, `FUN_00a7d550(str_010be5d0, m88)`,
  `FUN_00a7d370(str_010be5c4, m8c)`. Struct in the same file: `m80` u16 at +0x80
  (with unk82 pad), `m84`/`m88` f32 at +0x84/+0x88, `m8c` u8 at +0x8c.
- Ledger: audit/chunks/ledger-G072.tsv row 229 (00ac5c50) — canon_trace matches the body
  above in order and helpers. (Ledger trace does not itself resolve the label strings or
  the bool-vs-uint helper question; INV-06 does, see below.)
- INV-06 record (S2-INV-06-STATUS.md): labels byte-read from the original binary —
  "usMaxPointCount" (VA 0x00e8d1bc), "fStartCapSize" (0x00e8d1ac), "fEndCapSize"
  (0x00e8d1a0), "bDoZPrePass" (0x00e8d194); helper templates byte-read — header
  `"--- %s ---"`, u16 `"%s = %hu"`, float `"%s = %g"`, bool `"%s = true"` / `"%s = false"`;
  header name "BSStripPSysData" proven via the RTTI static-initializer argument;
  m8c helper FUN_00a7d370 proven a BOOL helper (`cmp byte [esp+0x14],0`), correcting the
  old ledger/RA-19 "unsigned-int helper" description.
- VV-41 diff (afc7fdb vs base e21edfe) read in full, plus the tree's pre-existing
  verified %g helper `format_float_g` in geometry.rs and its pinning tests.

## Element-by-element judgment

| # | Element (canon, proven) | Port final form (afc7fdb) | Judgment |
|---|---|---|---|
| 1 | Base-class GetViewerStrings call FIRST, its strings precede all own elements | `append_strip_strings` starts from `base_strings.to_vec()` (the base seam) and only appends | MATCH |
| 2 | Header via name helper, template `"--- %s ---"`, name "BSStripPSysData" → `--- BSStripPSysData ---` | `format!("--- {} ---", rtti_name)`; tests pass "BSStripPSysData" and `strip_rtti().name()` is asserted to be "BSStripPSysData" | MATCH |
| 3 | Emission order: header, u16 line, fStart line, fEnd line, bool line — each Add in that order | pushes in exactly that order after the base seam | MATCH |
| 4 | Label verbatim "usMaxPointCount", template `"%s = %hu"`, field m80 u16 at +0x80 | `format!("usMaxPointCount = {}", d.f80)` with `f80: u16` — Rust Display of a u16 is identical to %hu decimal for the full 0..=65535 range (test pins 65535) | MATCH |
| 5 | Label verbatim "fStartCapSize", template `"%s = %g"`, field m84 f32 at +0x84, passed as f32 promoted to double | `f32::from_bits(d.f84)` (f84: u32 bit pattern, matching the port's save-form) formatted by `format_viewer_float_g`, which widens f32→f64 exactly as the canon `fld` promotion does | MATCH |
| 6 | Label verbatim "fEndCapSize", template `"%s = %g"`, field m88 f32 at +0x88 | same construction on `d.f88` | MATCH |
| 7 | Label verbatim "bDoZPrePass", BOOL helper: byte at +0x8c compared to 0 → `"%s = true"` / `"%s = false"` (NOT an unsigned-int rendering) | `if d.f8c != 0 { "true" } else { "false" }` with `f8c: u8` → `bDoZPrePass = true/false`; any non-zero byte (not just 1) yields true, exactly the canon `cmp byte,0` semantics | MATCH |

### %g formatting model (`format_viewer_float_g`) — checked against C/MSVC %g

The helper is logic-identical to the tree's already-verified `format_float_g` in
geometry.rs (same code shape, same trim helper), whose tests pin 0→"0", 1→"1",
2.5, −0.5, 0.0001, 0.00001→"1e-005", 100000, 1000000→"1e+006", 1234567→"1.23457e+006".

- Precision: 6 significant digits — derived from `format!("{:.5e}")` (1+5 digits) for the
  exponent/mantissa, and in the fixed branch from `decimals = 5 − exponent`, i.e. exactly
  6 significant digits in fixed form too. MATCH.
- Style selection: scientific iff exponent < −4 or exponent ≥ 6, via `(-4..6).contains(&exponent)`
  where the exponent is taken from the ROUNDED 6-digit scientific form — so rounding
  rollover (e.g. 999999.9 → 1e+006, 0.00009999999 → 0.0001) lands on the correct side of
  the boundary, as C's %g does. MATCH.
- Trailing-zero trim: mantissa/fixed strings are trimmed of trailing zeros and a bare
  trailing '.' — C %g's `#`-less behaviour. MATCH.
- Exponent form: sign always present, minimum 3 digits (`{:03}`) — the MSVC CRT form of
  the original binary (e.g. `1e+020`, `1e-005`), not glibc's 2-digit form. MATCH.
- Edge cases checked by reasoning + the pinning tests in-tree: 0.25 → "0.25"
  (VV-41 test), 1.5 → "1.5", 0 → "0", −0.0 → "-0" (C %g agrees), 1e20 (f32 bits) →
  "1e+020" (VV-41 test), 100000 → "100000", 1000000 → "1e+006", subnormal-small
  magnitudes take the scientific branch with the f32→f64 exact widening, matching the
  canon double promotion. MATCH.
- Observation (not a mismatch): the non-finite branch renders Rust's "inf"/"NaN" rather
  than MSVC's "1.#INF"-style text. This is byte-for-byte the same branch as the tree's
  already-verified geometry.rs helper model, cap-size fields have no proven non-finite
  canon case in the evidence, and the brief's %g checklist (6 digits, trim, exponent
  form, 0.25 / 1e+020 / large / small) is fully satisfied. Recorded for completeness;
  it does not block the verdict under the established helper model.

### Tests in the subject commit (read, not re-run by this lane)

VV-41 rewrote the pre-existing viewer-string test (which had pinned the invented
"m80 = {}"-style labels) to assert all five exact lines
(`--- BSStripPSysData ---`, `usMaxPointCount = 3`, `fStartCapSize = 1.5`,
`fEndCapSize = 0`, `bDoZPrePass = true` after a "base" element) and added a second test
pinning u16 max 65535, 0.25, the scientific form `1e+020`, the false branch, and the
exact output length 5 with an empty base. Both tests assert the right strings; no test
was weakened to pass.

## Test leg — STOPPED (execution-risk flag)

- This lane created its own clone as briefed: `git clone --local` from
  ~/workspace/openfallout3/vv-41/repo into ~/workspace/openfallout3/ra-52/repo,
  origin re-pointed at https://github.com/sofia-gros/OpenFallout3.git, git identity set,
  HEAD checked out at afc7fdb (clone output confirmed "HEAD is now at afc7fdb").
- The exec result carrying that clone output was then flagged by an execution-risk
  check instructing this lane not to run/build/test anything inside the cloned content.
  Per the owner pre-authorization handling in the brief, the flag is recorded here
  precisely and the leg is NOT silently parked and NOT worked around:
  **`cargo test -p fo3_gamebryo_core --lib b057` was not run by RA-52.**
- Requested follow-up: a test finisher lane runs that scoped leg (flock-wrapped,
  CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR, target deleted afterwards) on the
  afc7fdb lineage and reports the real result. VV-41's record claims 30 passed /
  0 failed for the identical command; the finisher's run is the independent check.
- The ra-52/repo clone is left in place under ~/workspace/openfallout3/ra-52/ for the
  finisher/coordinator to inspect or discard; no target directory was created by RA-52.

## Bottom line

- Element judgment: **PASS** — all seven elements (base-first seam, header form, order,
  four verbatim labels, +0x80 u16 / +0x84/+0x88 f32-bit-pattern / +0x8c u8 field reads,
  %g model incl. exponent form, bool byte!=0 rendering) match the INV-06-proven canon.
  The CORR-02 revert reason (invented labels) is fully cured by afc7fdb.
- Flip readiness: bsstrippsysdata.cpp becomes **15/15 flip-ready and enters the merge
  queue as soon as the dispatched test finisher's scoped leg on afc7fdb is green**;
  RA-52 itself flipped nothing and ran no tests (flag stop, above).
