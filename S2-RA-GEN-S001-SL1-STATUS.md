# S2-RA-GEN-S001-SL1 — independent element-level re-audit of S001 slice SL-1 (24 extra-list getter rows)

Lane: S2-RA-GEN-S001-SL1 (VM, read-only). Impl under audit: GEN-S001-SL1-IMPL @ f2f96d5d3b8737c023177a9e2136ad3a24f4d009 on port/s2-w27 (stacked on d4b9d74), one file crates/fo3_gamebryo_core/src/extra_data.rs, +384 insertions only.

## Scope
24 rows: R6 (4) / R42 (2) / R21 (3) / R7 (4) / R41 (2) / R20 (3) / R43 (2) / R44 (2) / R49 (2) — VAs 0x0040ac00–0x0040e710, ledger-S001 lines 286–506. Every element re-derived independently: type byte to GetByType 0x0040a4c0, payload displacement, default kind + exact value/source, return width, absent-path value. Seams judged against ALL callers. 9 new tests judged for discrimination. No code changes, no flips.

## Method
Script-assisted full-element comparison: capstone disassembly of all 24 bodies (incl. absent-branch targets) from the real exe (VM copy, MD5 cca1519163124089e768cfe336c416a5 — re-verified by this lane), direct exe-byte read of shared pointee 0x00db38b8, mechanical extraction of port getters/seams from f2f96d5's extra_data.rs, element-by-element diff; judgement concentrated on exceptions/seams/tests. Ledger lines checked directly. Naming grep over the new code incl. tests/comments.

## Evidence anchors (independently derived)
- Exe: imagebase 0x400000; pointee at 0x00db38b8 read from exe data by this lane: bytes `00 00 80 bf` = **-1.0f (bits 0xBF800000)** ✓ matches impl claim.
- Every one of the 24 bodies = `push <type>; call 0x0040a4c0` + group tail (full disassembly in scratch log). Absent tails verified at their branch targets, incl. R20's `mov eax,esi(=0); pop esi; ret` at 0x40c5e3/0x40e6c3/0x40e6e3 and R44's bare `ret` (eax = GetByType result = 0/null).
- Port blob identity: `git ls-tree f2f96d5` blob `d6bbdb643a962d947de132fdd9670a9f2b942571` == SHA-1 of LF-normalized fetched file (fetched copy had 0 CRLF). Diff d4b9d74→f2f96d5 re-verified locally: **+384 / −0, insertions only**, single file.
- Ledger: all 24 rows checked by VA at the recorded file lines (286,287,288,292,296,306,307,347,348,354,366,368,369,378,387,388,391,412,446,459,461,502,503,506) — VA field matches and verdict currently reads **関数がない未実装** on all 24 ✓.
- Naming grep over all 384 added lines (code, tests, comments): **no** `FUN_`/`DAT_`/`Cls_`/`GlobalObjectO2`, no canon addresses (no 0x0040…, no 0x00db38b8). Only hex literals present are test data (0xAABB_CCDD etc.) and the float-bits assert 0xBF80_0000 — clean.

## Per-row verdicts (binary element → port element)

| Row | VA | Ledger | Type | Read (binary) | Absent (binary) | Port | Verdict |
|---|---|---|---|---|---|---|---|
| R41-1 | 0x0040ac00 | L286 | 0x23=35 | eax = dword [eax+0xC] | `or eax,-1` → −1 | field_or_minus_one_for_type_35_at_dword_0 → (35, 0xc) i32 | **PASS** |
| R6-1 | 0x0040ac20 | L287 | 0x25=37 | fld dword [eax+0xC] | fld dword [0x00db38b8] = −1.0f | float_for_type_37_at_dword_0 → (37, 0xc, SHARED_FLOAT_DEFAULT=−1.0) | **PASS** |
| R7-1 | 0x0040ac40 | L288 | 0x26=38 | al = byte [eax+0xC] | `xor al,al` → 0 | byte_for_type_38_at_byte_0 → (38, 0xc, 0) | **PASS** |
| R6-2 | 0x0040aca0 | L292 | 0x28=40 | fld dword [eax+0xC] | fld [pointee] −1.0f | float_for_type_40_at_dword_0 → (40, 0xc, SHARED) | **PASS** |
| R42-1 | 0x0040ad20 | L296 | 0x30=48 | fld dword [eax+0xC] | `fld1` → 1.0 | float_for_type_48_at_dword_0 → (48, 0xc, 1.0) | **PASS** |
| R43-1 | 0x0040af10 | L306 | 0x31=49 | al = byte [eax+0xC] (jne path) | `or al,0xff` → 0xFF | byte_or_full_for_type_49_at_byte_0 → (49, 0xc, 0xFF) | **PASS** |
| R44-1 | 0x0040af30 | L307 | 0x18=24 | `add eax,0xc` → payload addr | ret eax (=0, null) | field_ref_shared_for_type_24_at_dword_0 → Option<&u32> @0xc / None | **PASS** |
| R42-2 | 0x0040bb30 | L347 | 0x7A=122 | fld dword [eax+0xC] | `fld1` → 1.0 | float_for_type_122_at_dword_0 → (122, 0xc, 1.0) | **PASS** |
| R6-3 | 0x0040bb50 | L348 | 0x56=86 | fld dword [eax+0xC] | fld [pointee] −1.0f | float_for_type_86_at_dword_0 → (86, 0xc, SHARED) | **PASS** |
| R43-2 | 0x0040bc20 | L354 | 0x50=80 | al = byte [eax+0xD] | `or al,0xff` → 0xFF | byte_or_full_for_type_80_at_byte_1 → (80, 0xd, 0xFF) | **PASS** |
| R7-2 | 0x0040be30 | L366 | 0x19=25 | al = byte [eax+0x18] | `xor al,al` → 0 | byte_for_type_25_at_byte_12 → (25, 0x18, 0) | **PASS** |
| R7-3 | 0x0040be70 | L368 | 0x19=25 | al = byte [eax+0x19] | 0 | byte_for_type_25_at_byte_13 → (25, 0x19, 0) | **PASS** |
| R7-4 | 0x0040be90 | L369 | 0x19=25 | al = byte [eax+0x1A] | 0 | byte_for_type_25_at_byte_14 → (25, 0x1a, 0) | **PASS** |
| R41-2 | 0x0040c2a0 | L378 | 0x2F=47 | eax = dword [eax+0xC] | −1 | field_or_minus_one_for_type_47_at_dword_0 → (47, 0xc) i32 | **PASS** |
| R49-1 | 0x0040c550 | L387 | 0x37=55 | al = byte [eax+0x10]; `shr al,1; and al,1` | `xor al,al` → 0 | flag_bit_1_for_type_55 → byte_bit_or_zero(55, 0x10, shift 1) | **PASS** |
| R49-2 | 0x0040c570 | L388 | 0x37=55 | al = byte [eax+0x10]; `shr al,2; and al,1` | 0 | flag_bit_2_for_type_55 → (55, 0x10, shift 2) | **PASS** |
| R20-1 | 0x0040c5d0 | L391 | 0x39=57 | eax = dword [eax+0xC] | eax = esi = 0 | field_for_type_57_at_dword_0 → field_dword_or_zero(57, 0xc) | **PASS** |
| R6-4 | 0x0040cc20 | L412 | 0x54=84 | fld dword [eax+0x14] | fld [pointee] −1.0f | float_for_type_84_at_dword_2 → (84, 0x14, SHARED) | **PASS** |
| R21-1 | 0x0040d5b0 | L446 | 0x43=67 | fld dword [eax+0xC] | `fldz` → 0.0 | float_for_type_67_at_dword_0 → (67, 0xc, 0.0) | **PASS** |
| R21-2 | 0x0040dc00 | L459 | 0x5C=92 | fld dword [eax+0xC] | `fldz` → 0.0 | float_for_type_92_at_dword_0 → (92, 0xc, 0.0) | **PASS** |
| R21-3 | 0x0040dca0 | L461 | 0x5D=93 | fld dword [eax+0xC] | `fldz` → 0.0 | float_for_type_93_at_dword_0 → (93, 0xc, 0.0) | **PASS** |
| R20-2 | 0x0040e6b0 | L502 | 0x75=117 | eax = dword [eax+0x10] | 0 | field_for_type_117_at_dword_1 → field_dword_or_zero(117, 0x10) | **PASS** |
| R20-3 | 0x0040e6d0 | L503 | 0x75=117 | eax = dword [eax+0xC] | 0 | field_for_type_117_at_dword_0 → field_dword_or_zero(117, 0xc) | **PASS** |
| R44-2 | 0x0040e710 | L506 | 0x7E=126 | `add eax,0xc` → payload addr | ret eax (=0, null) | field_ref_shared_for_type_126_at_dword_0 → Option<&u32> @0xc / None | **PASS** |

**Total: 24 PASS / 0 FAIL.** Every element (type byte, displacement, default kind + exact value/source, return width — x87 f32 / eax dword / al byte — and absent-path value) proven per row from my own disassembly.

Notes (not divergences): R20 rows return the raw dword bit pattern; port uses the established u32 seam (canon SIG for 0x40e6d0 spells `int`, but the trace is an uninterpreted dword copy — bit-identical). R43's binary `or al,0xff` touches only al, matching the port's u8 return width. R44's binary returns a raw payload pointer; the port's `Option<&u32>` is the model's established shared-ref form of exactly that trace (present → reference to payload dword 0, absent → None), same shape as the previously landed &mut form.

## Seam judgements (each checked against ALL its callers' binary bodies)
- `payload_byte` (NEW primitive): little-endian byte extraction from the containing payload dword — matches every byte caller: R7 (0xC/0x18/0x19/0x1A), R43 (0xC/0xD), R49 (0x10). Element-exact. (Its assert on offset ≥ 0xC is model-internal; all callers pass ≥ 0xC.)
- `float_field_or` + `SHARED_FLOAT_DEFAULT` (−1.0, exe-read by this lane): one seam, three distinct call-site default arguments (−1.0 shared / 1.0 fld1 / 0.0 fldz) — each of the 9 float callers' trace matches, incl. R6-4's dword-2 offset 0x14. Element-exact.
- `byte_field_or`: default is a per-caller argument (0 for R7, 0xFF for R43) — both groups' traces match. Element-exact.
- `field_or_minus_one`: `as i32` reinterpretation + −1 absent — matches both R41 callers (present path is a plain dword copy, absent `or eax,-1`). Element-exact.
- `field_dword_or_zero` (reused, landed): Some→payload_dword / None→0 matches all 3 R20 callers incl. the esi-prologue form (absent value is the pre-zeroed esi). Element-exact.
- `field_ref_shared_or_none` + `payload_dword_ref` (NEW): shared (&) form of the landed &mut `field_ref_or_none`; both R44 callers are non-mut pointer returns (binary never writes through it), so the shared form is the correct trace; offset 0xC = payload dword 0 for both. Element-exact.
- `byte_bit_or_zero`: `(byte >> shift) & 1`, absent→0 — matches both R49 callers (shifts 1 and 2 at type 55 byte +0x10; binary `shr al,n; and al,1` is the identical computation, high bits discarded the same way). Element-exact.

## Test assessment (9 new tests) — all discriminating, none vacuous
- `float_getter_table_covers_every_row`: pins table size 9, (type,offset) uniqueness, and SHARED_FLOAT_DEFAULT == −1.0 with exact bits 0xBF80_0000. Weakest of the nine: it cannot by itself catch a type byte that is wrong in both wrapper and table — but the table and wrappers carry independent literals, and the other two float tests cross-check them. Not vacuous.
- `every_float_getter_returns_planted_field_value`: plants three distinct values (1.5/2.5/3.25) at all dwords and checks each getter reads only its own offset — catches offset errors incl. type 84 dword 2. Discriminating.
- `every_float_getter_returns_its_default_kind_when_absent`: checks all three default kinds on an empty list AND with an unrelated type (0x7E) present — catches default-kind confusion and wrong-type hits. Discriminating (expected values come from the table literal, getters from wrapper literals — a single-site error fails).
- `byte_getters_read_the_addressed_byte`: distinct bytes 0x11/0x22/0x33 at positions 12/13/14 of type 25, 0xDD at type 38 byte 0, absent→0 for all four. Discriminating on byte position.
- `byte_getters_with_full_default_read_and_default`: present 0xDD (byte 0) vs 0xCC (byte 1), absent→0xFF for both R43 rows. Discriminating.
- `minus_one_getters_return_signed_value_or_minus_one`: planted −2 (≠ default −1) and +42 present; −1 absent for both R41 rows. Discriminating on signedness and default.
- `dword_getters_for_type_117_read_both_offsets`: distinct values at dword 0/1 for type 117 plus type 57, absent→0. Discriminating.
- `shared_ref_getters_return_payload_reference_or_none`: distinct planted values per type, Some vs None. Discriminating (compares pointee values; reference identity itself is not asserted, which is sufficient for this trace).
- `flag_bit_getters_extract_the_addressed_bit`: bit-1-only and bit-2-only plantings cross-checked both ways, high-bit leakage case (0b1111_1001 → both 0), absent→0. Discriminating on shift selection and masking.

## Verdict
**SL-1 re-audit: 24/24 PASS, 0 FAIL.** Seams: all 7 (6 new/reused groups) element-exact across all callers. Tests: 9/9 discriminating (one noted relative weakness in the table-coverage test, mitigated by cross-literal checks in its sibling tests). Impl record's claims (24 rows, +384 insertions only, pointee −1.0f, 90/0 test run) are consistent with everything this lane independently re-derived; the test run itself was not re-executed (VM read-only lane; PC-side run is the impl lane's record).

## Stage log
- [17:03] Started; scope+method recorded early.
- [17:04] Binary: all 24 bodies + absent tails disassembled; pointee read = −1.0f; ledger 24/24 lines = 未実装 confirmed.
- [17:05] Port: blob identity verified (d6bbdb64…), diff +384/−0 re-verified; all getters/seams/tests extracted and compared element by element; naming grep clean.
- Complete: verdict table + seam judgements + test assessment recorded above. No code changes, no flips.
