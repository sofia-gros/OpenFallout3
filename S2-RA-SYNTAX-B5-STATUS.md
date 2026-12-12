# S2-RA-SYNTAX-B5 — independent element re-audit, SYNTAX-RECHECK class B5 (VM, READ-ONLY)

- Lane: S2-RA-SYNTAX-B5. Date: 2026-12-05. VM only. No commits, no ledger edits, no builds/tests.
- Standard: owner 2026-12-05 09:35 trace-not-syntax ruling — PASS only if every element proven trace-equal (same intermediate values, rounding, loop counts) from the BINARY.
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (verified by this lane).
- Port: crates/fo3_render/src/image_convert.rs @ w30 e9cf7ad (copy in step2-scratch-ra-imgconvert-fix/, sha256 b39d3e48… per S2-RA-IMGCONVERT-FIX; re-verified by this lane below).

## Exact scope — the 7 B5 rows (ledger-G067.tsv, stated BEFORE auditing)

| # | Ledger line | VA | Canon symbol (ledger field 2) |
|---|---|---|---|
| 1 | G067 line 299 | 00857670 | ?FUN_00a8c7a0@@YAXPAUBinaryStreamView@@PAUPixelDataView@@VNiPixelFormat@@2II@Z (DDS Convert32) |
| 2 | G067 line 300 | 00857b00 | ?FUN_00a8cc40@fnv_00a8cc40@@YAXPAUNiBinaryStream@1@PAUNiPixelData@1@VNiPixelFormat@@2II@Z (DDS Convert16) |
| 3 | G067 line 301 | 00857f90 | ?ReadPixelData@DDSReader@@QAEPAUPixelData@@PAUImageStream@@PAU2@@Z |
| 4 | G067 line 345 | 00842720 | ?GenerateMipmaps@Converter@Mipmap@@QAEPAUImage@2@PAU32@0@Z |
| 5 | G067 line 346 | 00842c30 | ?FUN_00a78570@ImageConverterBase@@QAEPAVNiPixelData@@HHABV2@H@Z (ConvertImageData) |
| 6 | G067 line 361 | 00844970 | ?FUN_00a7a280@NiDevImageConverterEx@@QAEPAVNiPixelData@@ABV2@ABVNiPixelFormat@@PAV2@_N@Z (ConvertImageDataEx) |
| 7 | G067 line 362 | 00844be0 | ?ConvertMipLevel@NiDevImageConverter@@UAE_NAAVNiPixelData@@ABV2@H@Z |

All 7 currently verdicted 関数がない未実装 in the ledger; held from the IMGCONVERT 52-row flip scope by S2-RA-IMGCONVERT-FIX item 8's UNPROVEN per-face offset stride sub-element: canon allocation (0x859ef0) sizes the pixel region faces × align4(total_level_bytes); port PixelData::new allocates total × faces and pixels_offset = offsets[level] + face × offsets[levels] (unaligned total).

## Stage log
- [x] Scope stated (above), binary MD5 verified, port file located (sha256 b39d3e48a3afc48d93814e75129f648174ab2a1131f8a51874e60e11c427cca0, matches the e9cf7ad record).
- [x] Binary disassembly (capstone, this lane; scratch disas.py + *.txt in step2-scratch-ra-syntax-b5/).
- [x] Exhaustive sweep of align4-vs-unaligned divergence inputs.
- [x] Per-row verdicts (below).

## Binary evidence — the face-offset computation (all addresses real VAs in Fallout3.exe)

PixelData layout (from alloc routine 0x859ef0 + ctor 0x846990): +0x50 pixels base, +0x54 widths, +0x58 heights, +0x5c offsets array, +0x60 levels, +0x64 pixel_stride.

1. **Allocation 0x859ef0**: `eax = arg_total + 3; eax &= ~3; edi = faces × align4(total); alloc(faces×align4(total) + levels×12 + 4)`; stores pixels=+0x50, widths=+0x54 (= base + faces×align4(total)), heights=+0x58, offsets=+0x5c. **align4(total) appears ONLY here, as the allocation size.** No padded-stride field is stored anywhere in the object (ctor fields +0x50..+0x68 only).
2. **Ctor 0x846990** (call site 0x846b35): passes (levels, faces, total=stack offsets[levels]) to 0x859ef0, then memcpy's the widths/heights/offsets arrays (levels×4, levels×4, levels×4+4 bytes) into the block. The offsets array stored is the raw cumulative level sizes — offsets[levels] = total, unaligned.
3. **Every face-offset USE site in all 7 functions computes `pixels + offsets[level] + face × offsets[levels]` — the UNALIGNED total — never face × align4(total):**
   - 00857670 Convert32 @0x857687–0x85769c: `esi = [offsets + levels*4]; imul esi, face; esi += pixels + offsets[level]`; read size = offsets[level+1] − offsets[level].
   - 00857b00 Convert16 @0x857b27–0x857b3e: identical pattern (`offsets[levels] × face + offsets[mip] + pixels`).
   - 00857f90 ReadPixelData direct-read loop @0x8580e0–0x8580f8: `eax = offsets[levels]; imul eax, faceIndex; += offsets[mip] + pixels`; size = offsets[mip+1] − offsets[mip]. (Its converter branch delegates to Convert32/24/16 above.)
   - 00842720 GenerateMipmaps @0x842840–0x84285f and @0x842a02–0x842a21 (both RGB and RGBA branches): `eax = offsets[levels]; imul eax, face; src/dst = pixels + that + offsets[level∓1]`.
   - 00844be0 ConvertMipLevel — ALL face blocks (@0x844c80, 0x844e00, 0x844ee0, 0x845000, 0x845160, 0x8454e0, for both src and dst objects): `edx = offsets[levels]; imul edx, face; += offsets[level] + pixels`. A full-function scan (0x844be0–0x847be0) finds `and ~3` ONLY inside the ctor 0x846990's dimension rounding ((w+3)&~3 — the already-PASS level-size element), never in a face-offset computation.
   - 00842c30 ConvertImageData / 00844970 ConvertImageDataEx: no direct pixel addressing; both construct PixelData via ctor 0x846990 (calls @0x842cba / @0x844af3) and convert via ConvertMipLevel — their face offsets are exactly the ctor + ConvertMipLevel elements above.
4. **Port** (image_convert.rs @e9cf7ad): `pixels_offset(level, face) = offsets[level] + face × offsets[mipmap_levels]` (line 820) and `pixels_range` derived from it — **instruction-for-instruction the same computation as every binary site above**, same operands, same order, same intermediate values.

## Sweep (exhaustive, this lane)

- Feared hypothesis (canon stride = align4(total)) vs port: offsets would diverge for 450,000 of 700,000 (total ∈ [0,100000), face ∈ [0,7)) pairs — i.e. IF the binary used the aligned stride, the port would be wrong on most non-multiple-of-4 totals. **The binary does not use it at any use site** (evidence §3), so the actual divergence count between canon and port face offsets is **0 for all inputs**.
- When total % 4 == 0 the two strides coincide anyway; when total % 4 != 0 canon still uses the unaligned total (proof: the imul operands above are loaded from offsets[levels] with no +3/&~3 anywhere on the path).

## Residual difference — named, NOT part of the B5 offset element

- **Allocation size**: canon allocates faces × align4(total) pixel bytes (0x859ef0); port `PixelData::new` allocates faces × total bytes (image_convert.rs line ~792, `total * faces.max(1)`). Slack = faces × (align4(total) − total) bytes (0–3 bytes/face; e.g. faces=6, total=1 → 18 bytes). This is an element of the PixelData ctor/allocation (0x846990 / 0x859ef0 — neither is one of the 7 B5 rows, and 0x846990 has no row in ledger-G067), NOT of any of the 7 rows' computations: no instruction in any of the 7 functions reads the allocation size or the slack, and every access they compute is bounded by (faces−1)×total + level_size ≤ faces×total, inside both buffers. S2-RA-IMGCONVERT-FIX item 8 already disclosed this allocation trace in full and held the rows ONLY on the offset-stride question. **Coordinator decision point**: if allocation-byte-count is treated as a trace element of PixelData::new, it belongs to that function's own audit, not to these 7 rows; it does not change any offset, value, loop count or side effect in the 7 rows.

## Per-row verdicts — B5 element (per-face offset stride)

All 7 rows: **PASS on the held B5 element** — the port's stride/offset arithmetic is trace-equal to the binary at every use site; the SYNTAX-RECHECK-1 B5 exclusion reason ("the offset values differ / actually-different offsets") is **refuted by the binary**. (All other elements of these rows were proven in S2-RA-IMGCONVERT-FIX items 1–9; this lane audited only the held sub-element, per scope.)

| # | VA | Row | B5-element verdict |
|---|---|---|---|
| 1 | 00857670 | DDS Convert32 | PASS — binary @0x857687 uses face × offsets[levels] (unaligned) = port pixels_offset |
| 2 | 00857b00 | DDS Convert16 | PASS — binary @0x857b27 same |
| 3 | 00857f90 | DDS ReadPixelData | PASS — binary @0x8580e0 same; converter branch reuses rows 1–2 |
| 4 | 00842720 | GenerateMipmaps | PASS — binary @0x842840 / @0x842a02 same |
| 5 | 00842c30 | ConvertImageData | PASS — no own addressing; ctor + ConvertMipLevel elements proven |
| 6 | 00844970 | ConvertImageDataEx | PASS — same as row 5 (ctor call @0x844af3) |
| 7 | 00844be0 | ConvertMipLevel | PASS — all 6+ face blocks use face × offsets[levels] (unaligned), src and dst |

**Bottom line: B5 = 7/7 PASS on the held element.** The align4 stride exists in the binary only as allocation slack in 0x859ef0; the computation trace of every face offset in all 7 functions is identical to the port. One residual named for the coordinator (allocation byte count in PixelData::new — outside the 7 rows, unobservable by them). No ledger edits, no flips, no builds/tests by this lane.

S2-RA-SYNTAX-B5 done.
