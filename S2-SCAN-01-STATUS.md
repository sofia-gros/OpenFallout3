# S2-SCAN-01 STATUS — NiSprintf / bounded-sprintf overflow-termination class: full ledger sweep (手順⑦の②)

Lane: SCAN-01 (scan only — no port code modified, no ledger flipped).
Date: 2026-12-07 (JST). Basis: INV-09 (byte-proven: NiSprintf 0x007ff7e0 = vsprintf_s wrapper;
overflow ⇒ invalid-parameter handler, no custom handler in the binary ⇒ process termination;
fits iff formatted length L ≤ size−1), RA-51 (nicolor), RA-56 (%g of finite f32 ≤ 13 chars,
verified by 200k-sample sweep).
Method: parsed all 353 ledger chunks (26,470 rows) for sprintf-family traces → 131 candidate rows;
read every candidate's full canon trace; resolved unresolved format strings from the shipped exe's
.rdata (VM copy, same hash as INV-09) and units.json. Scratch: scan-01/ (candidates.json,
candidates_concise.tsv, nisprintf_full.txt, bounded_other.txt, extract*.py, read_strings.py, read2.py).
No execution-risk flag was hit in this lane.

## HEADLINE — flipped （合格） rows in the REACHABLE / UNBOUNDED classes (potential false passes)

These rows are currently 合格 in the ledger. On the witness inputs canon TERMINATES (INV-09);
a port that returns the full string on those inputs does not match. Route via CORR-style re-examination.

| # | file | row | disposition | size formula | worst case L | class |
|---|------|-----|-------------|--------------|--------------|-------|
| F1 | src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp | 00823bc0 | 合格 | size = strlen(name) + 128 (alloc = size) | L = P + 19 (literals) + Σ9×%g ≤ 13 each = P + 136 | **OVERFLOW-REACHABLE**: overflow iff Σ%g ≥ 109; witness all nine = −9.99999e+037 (13 ch each, Σ=117) ⇒ L = P+136 ≥ size for every P |
| F2 | src/gamebryo2.2/corelibs/nimain/niobjectnet.cpp | 00824920 | 合格 | fixed size 6 (stack pcSuffix[6]) | "ED%03d" of unsigned short (0..65535): L = 2 + digits; ≤999 ⇒ L=5 (fits); 1000–9999 ⇒ L=6; 10000–65535 ⇒ L=7 | **OVERFLOW-REACHABLE**: overflow iff the ushort field at this+0x14 ≥ 1000 |
| F3 | src/fallout_shared/tesobjectrefr_o2_variant.cpp | 008f9fc0 | 合格 | fixed size 0x80 = 128 (stack buf) | "%s: 0x%8X": L = len(RTTI name) + 4 + 8 | **UNBOUNDED-%s**: %s (RTTI class name) is not counted in any size formula; overflow iff name ≥ 116 chars. Callee SprintfS: declaration-only in canon; units.json resolves ?SprintfS@@… to 0x00403230, the same target as ?_sprintf_s@@… in the same units — same bounded-_s contract family |
| F4 | src/gamebryo2.2/corelibs/nimain/niskinpartition.cpp | 0084fdb0 | 合格 | fixed size 32 (acTemp) | "Partition %d = %d bones": L = 19 + d(i) + d(boneCount), boneCount = ushort ≤ 5 digits | **OVERFLOW-REACHABLE (formal, extreme witness)**: overflow iff d(i)+d(bones) ≥ 13, minimal witness i = 10,000,000 (8 digits) with boneCount = 10,000 (5 digits) ⇒ L = 32 ≥ 32. Practically implausible (needs ≥10⁷ partitions); arithmetic shown so the coordinator can weigh it. Callee SkinSprintf likewise resolves to 0x00403230 in units.json |

Flipped rows checked and found SAFE on this class (bound inert — not false passes):
- 00833cd0 nitexturingproperty.cpp 合格 — size = P + 0x14 (20); worst branch "%s = CLAMP_S_CLAMP_T" ⇒ L = P + 18 ≤ P + 19. UNREACHABLE.
- 00833d90 nitexturingproperty.cpp 合格 — size = P + 30; worst branch "%s = FILTER_NEAREST_MIPNEAREST" ⇒ L = P + 28 ≤ P + 29. UNREACHABLE.
- 00835e10 nitexturingproperty.cpp 合格 — fixed 64; format strings read from exe .rdata:
  "ApplyMode " (L=10), "MultiTexture Decal Map %d" (23 + %d ≤ 11 ⇒ ≤34), "m_spTexture " (12),
  "Clamp Mode " (11), "Filter Mode" (11), "Texture Coord Index " (20). All ≤ 63. UNREACHABLE.

## FULL TABLE A — NiSprintf call-site rows (46 rows incl. the definition row)

Class key: R = OVERFLOW-REACHABLE, U = OVERFLOW-UNREACHABLE (bound inert), B = UNBOUNDED-%s.
%g worst = 13 (RA-56). %5.3f worst for finite f32 = 43 (39 integer digits at |x|≈3.4e38 + '.' + 3 decimals).
Fits iff L ≤ size−1. P = strlen(prefix/name).

### A1. Already known (coordinator's two caught files)
| file | row | disp. | size formula | worst case | class |
|------|-----|-------|--------------|-----------|-------|
| nimain/nicolor.cpp | 0083f960 | 未実装 (RA-51 MISMATCH) | P + 34 | skeleton 7 + 3×%5.3f; witness 12345.678×3 ⇒ L = P+34 ≥ size; abs. worst P+136 | R |
| nimain/nicolor.cpp | 0083f9c0 | 未実装 (RA-51 MISMATCH) | P + 0x24 (36) | skeleton 8 + 4×%5.3f; witness 123.456×4 ⇒ L = P+36 ≥ size | R |
| nimain/niplane.cpp | 00833040 | 未実装 (RA-56 MISMATCH) | P + 0x38 (56) | 6 + 4×13 = 58 ⇒ overflow iff P ≤ 2 | R |

### A2. Unflipped NiSprintf rows — REACHABLE (watchlist, priority)
| file | row | disp. | size formula | worst case (arithmetic) | class |
|------|-----|-------|--------------|--------------------------|-------|
| nimain/nifrustum.cpp | 0083bfa0 | 未実装 | P + 0x50 (80) | literals 25 + 6×%g (≤13) + %u of bool (1) ⇒ L ≤ P+104; overflow iff Σ%g + %u ≥ 55 — six extreme values (13 each) give 79 | R |
| nimain/nicamera.cpp (NiRectFloat) | 0083b400 | 未実装 | P + 64 | literals 16 + 4×%g ⇒ L ≤ P+68; overflow iff Σ%g ≥ 48 — e.g. four × "−0.000999999" (12 each) ⇒ L = P+64 ≥ size | R |
| nimain/nivectorextradata.cpp | 0085e0f0 | 未実装 | fixed 0x37 (55) | literals 14 + 4×%5.3f; overflow iff Σ%5.3f ≥ 41 — components ≈1234567.891 (11 ch each) ⇒ L = 58 ≥ 55; components ≳1e6 magnitude suffice | R |
| nimain/nitimecontroller.cpp | 00837d70 | 未実装 | P + 11 | named branches fit (LOOP P+7, REVERSE P+10, CLAMP P+8) but **default branch** "%s = UNKNOWN!!!" ⇒ L = P+13 ≥ P+11 for ANY out-of-range eType | R (default branch only) |

### A3. Unflipped NiSprintf rows — UNBOUNDED-%s (all 現代化層； fixed buffer, %s not in size formula)
| file | row | disp. | size formula | worst case | class |
|------|-----|-------|--------------|-----------|-------|
| niconsolerenderer/niconsolerenderer.cpp | 00871bb0 | 現代化層 | fixed 0x200 (512) | "%s (%s-%s)": device-description %s + vertex-processing-flags %s, both caller/runtime strings | B |
| niconsolerenderer/nid3dshaderfactory.cpp | 0089b4d0 | 現代化層 | fixed 260 | "%s%d": pcName %s + %d ≤ 11; overflow iff len(pcName) + digits ≥ 260 | B |
| niconsolerenderer/nid3dshaderfactory.cpp | 0089b6f0 | 現代化層 | sizeof(acFullName) (260) | same "%s%d" pattern | B |
| niconsolerenderer/nid3dshaderfactory.cpp | 0089bb50 | 現代化層 | fixed 260 | format $SG6456 read from exe = "%s%d"; %s = shader filename | B |

### A4. Unflipped NiSprintf rows — UNREACHABLE (bound inert; 29 rows)
| file | row | size formula | worst case vs fits bound (size−1) |
|------|-----|--------------|-----------------------------------|
| nianimation/niflipcontroller.cpp | 008c9320 | fixed 15 | "%d" of uint ≤ 11 ⇒ L ≤ 11 ≤ 14 |
| nianimation/nitexturetransformcontroller.cpp | 008c0490 | fixed 0x32 (50) | literals 15 + %d ≤ 11 + %d ≤ 11 ⇒ L ≤ 37 ≤ 49 (bool arg is 0/1 in practice ⇒ ≤ 27) |
| nianimation/nitextkeyextradata.cpp | 008c1060 | strlen(time)+strlen(text)+4 (both %s counted) | "%s : %s" ⇒ L = t+x+3 = size−1, exact fit |
| nicollision/nicollisiondata.cpp | 0080fc20 | P + 0x11 (17) | worst suffix " = USE_NIBOUND" 13 ⇒ L = P+13 ≤ P+16 |
| nimain/nibound.cpp | 00849a50 | P + 0x41 (65) | literals 12 + 4×13 = P+64 = size−1, exact worst-case fit |
| nimain/nialphaproperty.cpp | 00825da0 | P + 0x16 (22) | worst " = ALPHA_INVDESTCOLOR" 19 / " = ALPHA_INVDESTALPHA" 20 ⇒ L ≤ P+20 ≤ P+21 |
| nimain/nialphaproperty.cpp | 00825f20 | len + 0x16 (22) | worst " = TEST_GREATEREQUAL" 18 ⇒ L ≤ len+18 ≤ len+21 |
| nimain/nifogproperty.cpp | 008640b0 | P + 20 | worst " = FOG_VERTEX_ALPHA" 18 ⇒ L = P+18 ≤ P+19 |
| nimain/nidynamiceffect.cpp | 00833550 | fixed 64 | "unaffected node[%d]" ⇒ L ≤ 17 + 10 = 27 ≤ 63 |
| nimain/nipoint3.cpp | 00823dc0 | P + 0x40 (64) | literals 7 + 3×13 ⇒ L ≤ P+46 ≤ P+63 |
| nimain/niquaternion.cpp | 008374b0 | P + 0x80 (128) | literals 15 + 4×13 ⇒ L ≤ P+67 ≤ P+127 |
| nimain/nitimecontroller.cpp | 00837d00 | P + 12 | " = APP_TIME"/" = APP_INIT" ⇒ L = P+11 = size−1, exact fit |
| nimain/nistencilproperty_o2_variant.cpp | 00839560 | P + 22 | worst " = TEST_GREATEREQUAL" 18 ⇒ L ≤ P+18 ≤ P+21 |
| nimain/nistencilproperty_o2_variant.cpp | 00839690 | P + 22 | worst " = ACTION_INCREMENT"/" = ACTION_DECREMENT" 18 ⇒ L ≤ P+18 ≤ P+21 |
| nimain/nistencilproperty_o2_variant.cpp | 00839780 | P + 0x16 (22) | worst " = DRAW_CCW_OR_BOTH" 19 ⇒ L ≤ P+19 ≤ P+21 |
| nimain/nitextureeffect.cpp | 0085e810 | P + 0x19 (25) | worst " = PROJECTED_SHADOW" 19 ⇒ L ≤ P+19 ≤ P+24 |
| nimain/nitextureeffect.cpp | 0085e8c0 | P + 25 | worst " = WORLD_PERSPECTIVE" 20 ⇒ L ≤ P+20 ≤ P+24 |
| nimain/nivertexcolorproperty.cpp | 00829940 | P + 0x1a (26) | worst " = SOURCE_EMISSIVE"/" = SOURCE_AMB_DIFF" 18 ⇒ L ≤ P+18 ≤ P+25 |
| nimain/niviewerstrings.cpp | 00847b50 | P + 9 | "--- %s ---" ⇒ L = P+8 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847b90 | P + 9 | "%s = false" ⇒ L = P+8 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847bf0 | P + 5 | "%s = %c" ⇒ L = P+4 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847c40 | P + 7 | "%s = %u" of uchar ≤ 255 (3) ⇒ L = P+6 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847c90 | P + 10 | "%s = %hd" of short ≥ −32768 (6) ⇒ L = P+9 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847ce0 | P + 9 | "%s = %hu" of ushort ≤ 65535 (5) ⇒ L = P+8 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847d30 | P + 0xf (15) | "%s = %d" of int ≥ −2147483648 (11) ⇒ L = P+14 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847d80 | P + 14 | "%s = %u" of uint ≤ 4294967295 (10) ⇒ L = P+13 = size−1, exact fit |
| nimain/niviewerstrings.cpp | 00847dd0 | P + 20 | "%s = %g" ⇒ L ≤ P+3+13 = P+16 ≤ P+19 — **this is the shared format_float_g viewer-string helper (FUN_00a7d550); its bound is inert** |
| nimain/niviewerstrings.cpp | 00847e20 | P + 16 | "%s = %p" (%p = 8 hex digits, 32-bit) ⇒ L = P+11 ≤ P+15 |
| nimain/niviewerstrings.cpp | 00847e70 | branch1: nlen+vlen+4; branch2: nlen+8 (both %s counted in branch1) | "%s = %s" ⇒ L = n+v+3 = size−1 exact; "%s = NULL" ⇒ L = n+7 = size−1 exact |

### A5. Definition row (not a call site)
| file | row | disp. | note |
|------|-----|-------|------|
| nisystem/console/nisystem_h_unit.cpp | 007ff7e0 | 現代化層 | NiSprintf itself (vsprintf_s wrapper, nisystem.inl) — the class origin, excluded from call-site counts |

## FULL TABLE B — direct bounded-sprintf rows (sprintf_s / _sprintf_s / SprintfS / SkinSprintf / vsprintf_s), 64 rows

Same CRT contract family as NiSprintf (INV-09 §2–3: sprintf_s is the same bounded chain;
SprintfS/SkinSprintf resolve to the _sprintf_s target 0x00403230 in units.json).

### B1. Flipped — see HEADLINE F3 (008f9fc0, B) and F4 (0084fdb0, R-formal).

### B2. Unflipped — UNBOUNDED-%s (19 rows; %s of caller/file/runtime string, fixed or parameter size)
0086a8b0 bsmenu/shader_o2_variant.cpp (未実装； vsprintf_s(buf, 0x800, fmt, args) — format itself caller-supplied, log forwarder) ·
00ad5a70 bsshadermanager.cpp （現代化層； 260, "Data\\%s%s%s") · 00adbc30 bsshadermanager.cpp （未実装； 500, texture filename %s) ·
00addeb0 bsshadermanager.cpp （未実装； 1000, "ERROR: %s …" object name) · 00b860f0 staging/blk_00c00000_o2.cpp （現代化層； 0x104, "IS%s.vso") ·
00447390 f3blk_00440000_o2_2.cpp （未実装； MAX_PATH, "%s" name) · 00464600 f3blk_00460000_o2.cpp （未実装； 260, "%s\\%s\\%s") ·
00470a30 f3blk_00460000_o2.cpp （未実装； 0x104, "Data\\%s\\%s") · 0048d8b0 f3blk_00480000_o2.cpp （現代化層； 256, "%s: %s, Count: %d, Blend: %0.2f") ·
0048df10 f3blk_00480000_o2.cpp （現代化層； 0x100, "Interp: %d, Target:%s") · 0048e020 f3blk_00480000_o2.cpp （現代化層； 260, "%s \"%s\" (%.0f,%.0f,%.0f)") ·
005fd1e0 f3blk_005e0000_o2.cpp （未実装； size is a caller parameter, "%s, Tri %d, %.2f %.2f %.2f") ·
00674aa0 f3blk_00660000_o2_2.cpp （未実装； caption sizeof, format read from exe = "%s %s?") ·
006deb90 f3blk_006c0000_o2_2.cpp （未実装； 0x104, "%s%s%s.ess") · 00711770 f3blk_00700000_o2.cpp （未実装； 0x104, "%s_%08X_%08X", dest is the name buffer itself) ·
007d3970 f3blk_007c0000_o2.cpp （未実装； 100, "%s %.2f/%.2f") · 008fd620 staging/blk_00c80000_o2.cpp （未実装； 1000, "HAVOK: %s contains …") ·
**format-unresolved (2 of the 19)**: 00b636d0 bsshader.cpp （現代化層； format = DAT_010bc82c, a writable .data buffer whose at-rest bytes are not a string — format is filled at runtime; call passes apFilename, so a %s conversion is implied) ·
00b5ce20 bsshaderpplightingproperty_passes_1x.cpp （未実装； format = DAT_010bc5f4, same situation; two node-name args passed).

### B3. Unflipped — REACHABLE (3 rows)
| file | row | disp. | size | arithmetic |
|------|-----|-------|------|-----------|
| bsshadermanager.cpp | 00ad5de0 | 現代化層 | 10 | "??? %d": L = 4 + digits(aiShader); overflow iff %d renders ≥ 6 chars (aiShader ≥ 100000 or ≤ −10000) |
| f3blk_007e0000_o2.cpp | 007e1730 | 未実装 | 260 | " :detect %f" of double: %f worst = 317 ch (DBL_MAX: 309 digits + '.' + 6 frac) ⇒ L ≤ 326; overflow iff |x| ≳ 1e250 (formal) |
| staging/blk_00c80000_od_o2_nood_variant.cpp | 009152c0 | 未実装 | 64 | format read from exe = "Key%d: %.4f, %.4f, %.4f"; %.4f of f32-as-double ≤ 44 each; overflow iff Σ%.4f + %d ≥ ~52 — components ≈1e30 (≈35 ch each) already overflow |

### B4. Unflipped — UNREACHABLE (25 rows)
00b38070 bsdistanttreeshader.cpp （現代化層； 260, literal "DISTTREE.vso"/".pso") · 00b02870 bsshaderbloodsplatter.cpp （現代化層； 260, literals) ·
00b32380 / 00b32530 bsshaderdata.cpp （現代化層； 260, "PRECIP%03i.vso/.pso" worst 21) · 00adaf60 bsshadermanager.cpp （未実装； 255, format read from exe = 113-char literal, no conversions) ·
00b02720 bsshadermanager.cpp （現代化層； 100, "Data\\Shaders\\shaderpackage%03i.sdp" worst 41) ·
00adbfc0 bsshadermanager_nogf_variant.cpp （未実装； 260, "%seyereflection.dds" with the literal arg "Data\\Textures\\Effects\\" ⇒ L = 40, both strings exe-verified) ·
00b492e0 bsshadernolighting.cpp （現代化層； 260, "NOLIGHT%03i.vso") · 00b54d60 debugshader.cpp （現代化層； 260, "DEBUG.vso") ·
00b55d90 debugshader.cpp （現代化層； 0x104, "STFROND%03i.vso") · 00b4eb60 geometrydecalshader.cpp （現代化層； 0x104, "GDECAL.vso") ·
00724220 mtrenderingsystem_o2_variant.cpp （現代化層； 0x104, "AI Linear Task Thread DEF %i" worst 39) ·
00b0cf00 f3blk_00b00000_o2.cpp （現代化層； 0x104, "Rendering Task Thread DEF %i") ·
00b4d750 / 00b4d8c0 tileshader.cpp （現代化層； 260, "TILE1%03i.vso/.pso") · 00b572d0 speedtreefrondshader.cpp （現代化層； 0x104, "STB1%03i.pso") ·
00653d40 f3blk_00640000_o2.cpp （未実装； 0x40, "%d" ≤ 11) · 006551a0 f3blk_00640000_o2.cpp （未実装； 16, "%d" ≤ 11 ≤ 15) ·
008f7d50 / 008f8bb0 f3blk_008e0000_o2.cpp （現代化層； 32, "0x%08X" = 10) · 008f4230 blk_00c80000_o2.cpp （未実装； 64, "0x%08X") ·
008f6540 blk_00c80000_o2.cpp （未実装； sizeof(acBuffer), "0x%08X") · 008fd7e0 blk_00c80000_o2.cpp （未実装； 32, format read from exe = "Shape%d", worst 16) ·
00836b10 bsdismemberskininstance_o2_variant.cpp （未実装； 64, "%d = BodyPart %d [%s%s]" — both %s are ternary literals "Enabled"/"Disabled"/", State Change"/""; worst L = 10+12+5+2+8+14+1 = 52 ≤ 63) ·
(VA blank in ledger) blk_00c40000_od.cpp （未実装； 0x100, "%d" of a setting int ≤ 11).

### B5. Checked and excluded from Table B counts (15 rows)
- 0068f0d0 f3blk_00680000_o2.cpp （未実装） — sprintf_s *declaration* row, not a call site.
- Havok `Vsnprintf` rows (12): 00923280 hkstring.cpp (the definition — wraps FUN_00ecddf1, Havok's own
  string util, not the CRT _s chain), 00943910, 00e0bfe0 ×3 (three variant files, same VA),
  00943820, 00dbda20, 00985350, 00986190, 00943730, 00943780, 00943870. Different callee ⇒ the
  vsprintf_s termination contract is NOT established for these; they need their own callee proof if
  anyone wants them in this class. Not counted as reachable or safe here.
- `_vsnprintf` rows (2): 0068d080, 0068d420 (f3blk_00680000_o2.cpp) — _vsnprintf is the truncating
  CRT function (returns −1, no invalid-parameter handler) ⇒ different contract, excluded.

## Checked and excluded overall (21 rows)
Plain `sprintf` (no size argument at all — no bound exists in canon to model; overlong input is
heap/stack corruption, i.e. UB, outside the INV-09 contract) and member `.Sprintf(` on a growable
string class (no size argument): 21 ledger rows, incl. two flipped ones —
006e4240 fallout/misc/main.cpp 合格 (sprintf into buf[512], "Failed to initialize renderer.\n%s") and
00ac1470 niparticle/nimeshparticlesystem.cpp 合格 (sprintf, "File %s contains a mesh particle system! …").
These are NOT in the termination class; flagging them here only so nobody re-discovers them as
"missed NiSprintf rows". The 2 member-Sprintf rows: 00473c50, 0067e360 （未実装）.

## Canon cross-check
- grep of f3_decomp/src for NiSprintf: 31 files (incl. decl/variant files). Every canon NiSprintf
  call-site file has ledger rows in Table A — no canon NiSprintf site is missing from the ledger.
- No NiSprintfA exists in canon. No direct _snprintf_s / _snprintf call sites in ledger traces
  (canon's snprintf hits are the _vsnprintf / Havok Vsnprintf rows in B5). StringCbPrintf/StringCchPrintf: none in ledger traces.

## COUNT SUMMARY
- Ledger rows scanned: 26,470 (353 chunks). Sprintf-family candidate rows: 131.
- NiSprintf call sites (Table A, excl. definition row): 45 = flipped 5 (R 2 / U 3) + unflipped 40
  (R 7 incl. the 3 already-known MISMATCH rows / B 4 / U 29).
- Direct bounded-sprintf call sites (Table B, excl. definition + excluded-callee rows): 49 =
  flipped 2 (R-formal 1 / B 1) + unflipped 47 (B 19 incl. 2 format-unresolved / R 3 / U 25).
- **Flipped-and-exposed total: 4 rows — F1 00823bc0 (R), F2 00824920 (R), F3 008f9fc0 (B), F4 0084fdb0 (R-formal, extreme witness).**
- Unflipped watchlist: R 10 (7 NiSprintf + 3 sprintf_s), B 23 (4 NiSprintf + 19 sprintf_s).
- Excluded after checking: 21 plain-sprintf/member rows + 15 Table-B exclusions + 1 NiSprintf definition row.

## §4 — completed files (58) verification-gap check

Completed set = the coordinator's 58/1,267 verified-and-integrated files (STEP2-STATUS, 2026-12-07
19:01). The exact roster is coordinator-tracked; I verified every candidate-bearing file individually
against the ledger and its RA/VV record. Findings:

### GAP-1 (real, completed file): nimatrix3.cpp row 00823bc0 = F1
The file is completed and merged (MG-24 flip; STEP2-STATUS records the file at 15/15 and in the
completed count). Its judge RA-23 (S2-RA-23-STATUS.md §2) recorded the size element verbatim —
"`size = strlen(name) + 128`; NiMalloc buffer (allocator substrate, not a computation difference)" —
and then examined only the %g *rendering* exhaustively. The worst-case arithmetic was never done:
the size was named and dismissed as allocator substrate, the same dismissal pattern as VV-37 in
nicolor. Overflow is REACHABLE (worst L = P+136 > size P+128). **Completed-file row, bound
dismissed-not-examined, overflow reachable.**

### GAP-2 (real, completed file): niobjectnet.cpp row 00824920 = F2
niobjectnet.cpp is a completed, state-(b) integrated file (STEP2-STATUS: (b) list, "全 NIF 読込の基底").
The implementing record (S2-W2-NIOBJECTNET) describes "ED%03d auto-naming" as a feature; the
re-audit record S2-RA-NIOBJECTNET-R-STATUS.md contains **no mention at all** of NiSprintf, ED%03d,
the suffix, or any size element (grep-verified over the full file). Overflow is REACHABLE
(ushort field ≥ 1000 ⇒ L ≥ 6 = size). **Completed-file row, bound never examined, overflow reachable.**

### Row-level gaps in files that are NOT in the completed set
- tesobjectrefr_o2_variant.cpp row 008f9fc0 = F3 (file has 4 rows still 未実装, so not completed):
  its judge S2-RA-TESOBJREFR-FIX-DEBUGSTR-STATUS.md **did notice** the bound — "Canon's sprintf
  buffer is a fixed 0x80-byte buffer (truncation bound at 127 chars + NUL); the port uses an
  unbounded heap String. No observable difference for any formatted line shorter than 128 bytes
  (all RTTI names), but the bound is not reproduced" — and the row was flipped anyway. Two defects
  in that reasoning under INV-09: (1) the premise is truncation, which INV-09 disproved (overflow ⇒
  termination, never a truncated string); (2) "all RTTI names fit" is an empirical assumption, not
  a proof — the %s is formally unbounded (overflow iff a name ≥ 116 chars existed).
- niskinpartition.cpp row 0084fdb0 = F4 (file has 1 row still 未実装, so not completed):
  S2-RA-NISKIN-FULL-STATUS.md §17 records the SkinSprintf call and passes the row because "the
  format string is in the ledger trace verbatim and the port's format! reproduces it exactly"
  (repeated at its line 511 contrast). The size-32 bound was never examined. Class R-formal
  (extreme witness, §F4).

### Checked, no consequential gap
- nitexturingproperty.cpp (completed; all 41 ledger rows terminal) rows 00833cd0 / 00833d90 /
  00835e10: the verification record S2-V-NIGEOMETRYDATA-STATUS.md contains no NiSprintf/size
  discussion (grep-verified) — the bound was not explicitly examined — but all three rows are
  class U by the arithmetic in Table A / the safe list, so no false pass results.
- **Shared viewer-string helpers**: every niviewerstrings.cpp helper row — FUN_00a7d330 (00847b50),
  FUN_00a7d370 (00847b90), FUN_00a7d410 (00847c40), FUN_00a7d450 (00847c90), FUN_00a7d490 (00847ce0),
  FUN_00a7d4d0 (00847d30), FUN_00a7d510 (00847d80), **FUN_00a7d550 = the format_float_g %g helper
  (00847dd0)**, FUN_00a7d5a0 (00847e20), FUN_00a7d5e0 (00847e70) — is class U, most of them exact
  worst-case fits by construction (the +N constant = literals + worst-case digits + NUL, shown in
  Table A4). Completed files' viewer-string rows call these helpers, but since overflow is
  unreachable in canon for every one of them, an unbounded port rendering matches canon on ALL
  inputs through this pattern. **No completed-file row is exposed via the shared format_float_g
  pattern.** (The helpers' own rows are all still 未実装; niviewerstrings.cpp is not a completed file.)
- nid3dshaderfactory.cpp / niconsolerenderer.cpp B-class rows (0089b4d0, 0089b6f0, 0089bb50,
  00871bb0) carry disposition 現代化層 — no port behaviour was certified for them, so they are not
  false passes; they become exposure only if those files are ever re-audited as game code.

## Lane conclusion
The class is now fully enumerated: 94 bounded-sprintf call-site rows (45 NiSprintf + 49 direct),
of which **4 flipped rows are exposed (F1–F4)** and 33 unflipped rows form the watchlist
(R 10 / B 23). The two completed-file verification gaps (GAP-1, GAP-2) are the same two strong
flipped-reachable rows F1/F2. This lane flipped nothing and modified no port code.
