# S2-DATALAYOUT-S2-DRAFT — STATUS (finisher-ready)

Lane: S2-DATALAYOUT-S2-DRAFT (VM only, PC untouched). DL-S2 CONST slice: 50 rows.
Exe MD5 asserted: `cca1519163124089e768cfe336c416a5` ✓ (~/workspace/openfallout3/p12-3-scratch/Fallout3.exe).
Worktree: ~/workspace/openfallout3/step2-scratch-datalayout-s2-draft/work, branch `datalayout-s2-draft`, base da77641, **commit a2e10e7** (local only, no push).

## Scope reconciliation (50 rows)
- final_groups.json DL-CONST = 48 rows.
- SPEC §1/§2.3 explicitly names G062:208 (NiTransformInterpolator pose defaults) and S023:609 (AFEventTriple zero datum) as DL-CONST, but the generator classified both DL-RESIDUAL → 48+2 = **50** ✓ matches SPEC §5 DL-S2 count.
- Note: SPEC §1 also mentions G166:5 (Havok solver epsilons) as a DL-CONST example, but final_groups.json assigns it to DL-FILESCOPE-GENERIC (DL-S6 scope) — left there, not double-counted.

## Deliverables (all in commit a2e10e7)
- Extractor: `tools-datalayout-s2/extract_consts.py` — MD5-asserts the exe, parses the PE section table itself, dumps raw hex + decoded values + exact float bit patterns, capstone-disassembles the two .text-immediate functions, parses the canon nifloatkey.cpp enum. Re-run reproduces `tools-datalayout-s2/extract_out.txt` **byte-identically** (verified with cmp).
- Generator: `tools-datalayout-s2/gen_port.py` — every port literal is parsed out of extract_out.txt (no hand-typed values); re-running reproduces the 5 generated modules byte-identically (verified with md5sum -c).
- Port modules (all < 400 lines, Japanese doc comments, descriptive names only):
  - `crates/fo3_gamebryo_core/src/binary_scalar_constants.rs` (70 lines)
  - `crates/fo3_physics/src/havok_file_scope_data.rs` (304 lines) — manifest test re-reads the committed extractor output via include_str! and element-diffs the full manifest.
  - `crates/fo3_ui/src/interface_constants.rs`, `crates/fo3_render/src/particle_pool.rs`, `crates/fo3_nif/src/animation_key_data.rs`
  - `crates/fo3_nif/src/types.rs`: KeyType gains NoInterp = 0 (from_u32(0) no longer Unknown) + NiQuatTransform::is_invalid() with canon semantics.

## Extracted canon values (from extractor output, bit-exact)
- Twins f64: 0x00DB3698 bits 0x3ff0014620000000 = 1.000311017036438; 0x00DB36A0 bits 0x3feeb0ab20000000 = 0.9590659737586975; 0x00DB36A8 bits 0xbfe0000000000000 = -0.5.
- Staging: 0x00DC2D08 f64 bits 0x3f70101020000000 = 0.003921568859368563 (1/255); 0x00DCF7DC f32 bits 0x42480000 = 50.0; 0x00DB38B8 f32 bits 0xbf800000 = -1.0; 0x00DC27F8 f32 bits 0x461c4000 = 10000.0; 0x00E09584 f32 bits 0x3f060a92 = 0.5235987901687622 (trace decimal 0.5235988 verified in the generator to parse to exactly these f32 bits).
- S023:609: .data section offset 0x148c68 ≥ raw size 0x126800 → zero-fill, 12 zero bytes ✓ (extractor prints the arithmetic).
- G008:410: disasm @0x00B27590 in this exe: `cmp [0x116efb0],2; setl; and eax,0x34; add eax,0x1a` → count = 26 + (level<2 ? 0 : 52) ✓ formula constants extracted from .text, not the trace.
- G077:3: kNegOne f64 found by byte scan at VA 0x00DE7340, bits 0xc7effffdc0000000 = -3.402820018375656e+38.
- G046:13/14: "UIPipBoyStatic" at 0x00E0905C (.rdata); "Meshes" at 0x00DBE3E4 (.rdata).
- G061:450: KeyType enum NOINTERP/LINKEY/BEZKEY/TCBKEY/EULERKEY/STEPKEY = 0..5 parsed from canon nifloatkey.cpp; float-key size[0] = 8 from the same file's registration assignment.
- Havok file-scope: 134 (row, VA) entries dumped with section + initial 8 bytes: .data ×96, .rdata ×15, .rsrc ×16, .reloc ×6, unmapped ×1 (85 unique VAs). .rsrc/.reloc-section addresses are recorded as the bytes at that VA in this exe with the section named — no semantic claim (see held notes).

## Per-row outcome (50/50 accounted)
**Transcribed & diff-clean (14):** G008:410, G035:245, G035:246, G046:13, G046:14, G077:3, S010:427, S010:428, S018:656, S018:657, S018:658, S023:609, S035:502, S036:502.
**Manifest-transcribed & diff-clean (23 Havok rows):** G313:17, G313:18, G313:19, G313:20, G313:21, G313:22, G314:4, G315:3, G316:5, G317:4, G318:6, G319:3, G320:6, G320:7, G322:9, G322:10, G323:8, G325:4, G325:5, G326:10, G326:11, G329:21, G329:22.
**Transcribed with named held sub-elements (7):**
- G061:450 — enum values + float-key size[0] transcribed; the three key-size tables (scale/position/rotation, 6 bytes each at 0x011F3758/5E/64 in the canon source) are HELD: in this exe those VAs fall inside .rsrc resource bytes (172, 12, 171, … — not plausible key sizes), so the decomp addressing does not map onto this build; no credible byte source.
- G062:208 — invalid marker (f32 bits 0xff7fffff) + IsInvalid semantics transcribed (NiQuatTransform::is_invalid); the full default transform is HELD: the canon source's three default globals (0x011A8400 / 0x011F3704 / 0x01096B8C) land in .rsrc bytes / .data zero-fill (scale would read 0.0, contradicting the marker semantics), and both candidate ctor addresses from the canon source (0x00494260, trace's 0x00A3FA30) land mid-function in this exe. Changing NiQuatTransform::default() on this evidence would be guessing.
- G316:4 (g_tlsIdx), G321:11 (g_tlsMemContext), G324:10 (g_hkQuadXYZMask), G329:20 (g_owner, g_value, g_sink, g_S00ceccf0_fp), G330:18 (g_DCD6A0GetAgentId) — all VA-named globals of these rows are in the manifest; the listed symbol-only globals carry no VA in the trace and no byte source exists for them in this exe.
**Held-named, no transcription possible (6):** G317:5, G326:9, G326:12, G327:10, G328:6, G330:17 — the traces name no globals at all ("(none named)"); there is no DAT_ VA, no .text region and no canon-file datum to extract. Per SPEC §4 these stay held-named, not dropped.

## Element-diff counts
- Element census: 22 scalar/string/formula elements (twins 3, staging 5, AF triple 1, strings 2, pool formula 2, KeyType values 6, float-key size 1, kNegOne 1, invalid marker 1) + 134 Havok manifest entries = **156 elements**.
- Before: 151 differing (all absent in port except KeyType values 1–5, which already matched as discriminants; value 0 differed).
- After: **0 differing** among transcribed elements, proven by the test suite below (the Havok manifest test diffs against the committed extractor output element-for-element; scalar tests assert to_bits equality, including decimal-literal bit checks).
- Held elements (not counted as diffs, named above): 18 key-size-table bytes, 8 NiQuatTransform default components, 8 symbol-only globals, 6 whole rows with no named data.

## Tests actually run (VM, flock + CARGO_BUILD_JOBS=2, private target dir)
`cargo test -p fo3_gamebryo_core -p fo3_ui -p fo3_render -p fo3_nif -p fo3_physics` → **exit 0; 1,859 passed, 0 failed** across the 5 crates' lib/doc test binaries.
New DL-S2 tests (10, all ok): binary_scalar_constants ×4 (shared doubles bit-exact, staging scalars bit-exact, event triple zero, wrap sentinel bit-exact), animation_key_data ×2, havok_file_scope_data manifest-vs-extractor diff ×1, particle_pool formula ×1, interface_constants strings ×1, plus KeyType/is_invalid covered via animation_key_data tests.
Warnings: **0 in all touched files**. Pre-existing warnings in untouched files (fo3_physics stdcall_noops.rs, fo3_gamebryo_core bs_simple_array_dtors.rs, fo3_render image_convert.rs, fo3_physics mopp/*) were left as-is.
