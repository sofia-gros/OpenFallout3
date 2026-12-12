# S2-INV-03 — extern double constants for f3blk_00a40000_o2_3.cpp (ledger-G031)

Lane: INV-03 (read-only investigation). Date: 2026-12-07 (JST).
No code, ledger, or tree was edited. The canon exe was read as data only, never executed.
Owner pre-authorization (2026-12-07 14:57 JST) applied; no execution-risk stop occurred.

## Verdict (summary)

**All three constants were obtained WITH EVIDENCE, from two independent canon sources that agree bit-for-bit:**

| Constant | VA | `__real@` bits (IEEE-754) | Decoded double (full precision, `.17g`) | Nominal value |
|---|---|---|---|---|
| `DAT_00dfc230` | `0x00dfc230` | `3ef0000000000000` | `1.52587890625e-05` | 2^-16 = 1/65536 |
| `DAT_00e01a58` | `0x00e01a58` | `3e7ad7f2a0000000` | `1.0000000116860974e-07` | ~1e-7 |
| `DAT_00db5748` | `0x00db5748` | `3f1a36e2e0000000` | `9.9999997473787516e-05` | ~1e-4 |

Source A = `units.json` `symbols` map (MSVC `__real@<hex>` name encodes the bit pattern directly).
Source B = raw bytes at the VA in the canon binary `Fallout3.exe` v1.7.0.3.
For all three, Source A's hex and Source B's byte-derived bits are **identical** — neither value is guessed.

---

## Source B — canon binary (applies to all three)

- File: `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe` on Gros's PC, accessed windowless/read-only via `~/workspace/horizon-pc-setup/ssh-pc.sh`.
- Identity check: `Length = 15038976`, `FileVersion = 1.7.0.3`, `ProductVersion = 1.7.0.3`,
  SHA-256 = `03CF5ADA02FCF789FCF4639E05127D545FF3F69363B926709B8F0C3F8AD29107`.
- PE header parsed in PowerShell (.NET `BitConverter`, byte-exact, no text pipeline):
  PE offset `0x118`, signature `PE`, 8 sections, optional-header magic `0x10B` (PE32), **image base `0x00400000`**.
- Relevant section: `.rdata` — VA `0x00D9B000`, VirtualSize `0x1AA67C`, PointerToRawData `0x999A00`, RawSize `0x1AA800`, Characteristics `0x40000040` (read-only data).
  All three VAs land inside `.rdata`, as expected for `extern const double`.
- Conversion used for each: `RVA = VA − 0x400000`; `fileOffset = RVA − 0xD9B000 + 0x999A00` (i.e. `VA − sectionVA + PointerToRawData`); 8 bytes read at that offset, interpreted little-endian IEEE-754 double.

## Source A — units.json (applies to all three)

- File: `~/workspace/openfallout3/f3_decomp/build/units.json`, per-unit `symbols` dictionary (name → address).
- Note on method: the `__real@` entries live in the units' `symbols` maps, not in the `functions` lists — a search of `functions[].symbol` alone finds none (5505 `__real@` occurrences exist in the file overall). This is the same mechanism as the RA-10 precedent for `DAT_00dc8080`.
- The target unit `src/f3staging/f3blk_00a40000_o2_3.cpp` itself also carries the typed symbols
  `?DAT_00dfc230@@3NB`, `?DAT_00e01a58@@3NB`, `?DAT_00db5748@@3NB` (mangled `const double`) mapped to exactly these VAs, confirming the type is `double`, not `float`.

---

## 1. DAT_00dfc230 — used by row 00a542a0

- **VA:** `0x00dfc230`
- **Source A (`units.json`):** `"__real@3ef0000000000000": "0x00dfc230"` — present in the `symbols` maps of units
  `src/f3staging/f3blk_00580000_o2.cpp` and `src/f3staging/f3blk_00a20000_o2.cpp` (2 hits, both mapping to `0x00dfc230`).
- **Source B (binary):** RVA `0x9FC230`, file offset `0x9FAC30` (10464304), section `.rdata`.
  Raw bytes: `00 00 00 00 00 00 F0 3E` → bits `0x3EF0000000000000` → double `1.52587890625E-05` (PowerShell `{0:R}` output).
  Independent local re-decode (Python `struct`, `<Q` → `<d`): `1.52587890625e-05`. **Bits match Source A exactly.**
- **Decoded value (full precision):** `1.52587890625e-05` — exactly 2^-16 (1/65536); the bit pattern is a clean power of two.
- **Canon usage:** `src/f3staging/f3blk_00a40000_o2_3.cpp:1257` declares `extern const double DAT_00dfc230;`;
  line 1289 (row 00a542a0, `CastA542::FUN_00a542a0`): `query.tolerance = object->center.w * DAT_00dfc230;`
  (the `/Od` twin at `f3blk_00a40000_od.cpp:310` writes the same computation as `query.m_FtoBoxScale = (float)(code->m_offset.w * DAT_00dfc230);`).
  Ledger-G031 trace for 00a542a0 records the same: `ASN query.tolerance = object->center.w * DAT_00dfc230`.
- **Plausibility:** PASS. A relative tolerance scale of 2^-16 (~1.5e-5) multiplied by the shape's centre `w`
  (and then also multiplied into the cast deltas, lines 1293–1294) is exactly the kind of small relative
  epsilon a MOPP long-ray cast query setup would use. Neighbouring `.rdata` qwords at ±8/±16 bytes decode to
  non-plausible garbage values, so the alignment/offset is not off by a slot — the clean power-of-two at
  exactly this VA is the intended constant.

## 2. DAT_00e01a58 — used by row 00a59540

- **VA:** `0x00e01a58`
- **Source A (`units.json`):** `"__real@3e7ad7f2a0000000": "0x00e01a58"` — 4 hits, all mapping to `0x00e01a58`,
  including **twice in the target unit itself** (`src/f3staging/f3blk_00a40000_o2_3.cpp`), plus
  `src/f3staging/f3blk_005c0000_o2.cpp` and `src/gamebryo2.2/corelibs/nicollision/niobbox.cpp`.
- **Source B (binary):** RVA `0xA01A58`, file offset `0xA00458` (10486872), section `.rdata`.
  Raw bytes: `00 00 00 A0 F2 D7 7A 3E` → bits `0x3E7AD7F2A0000000` → double `1.0000000116860974E-07` (PowerShell `{0:R}`).
  Local re-decode: `1.0000000116860974e-07`. **Bits match Source A exactly.**
- **Decoded value (full precision):** `1.0000000116860974e-07` — i.e. the double nearest the float-style
  constant 1e-7 (the truncated mantissa `…A0000000` is the characteristic signature of a constant that
  passed through single precision / a float literal table).
- **Canon usage:** `f3blk_00a40000_o2_3.cpp:3956` declares `extern const double DAT_00e01a58;`;
  lines 3994 and 4007 (row 00a59540, hull common-tangent hill-climb): `if (dot > DAT_00e01a58) { … }`
  in both the a-edges and b-edges loops. Ledger-G031 trace for 00a59540 records the same two
  `IF(dot>DAT_00e01a58)` tests.
- **Plausibility:** PASS. A strict-improvement threshold of ~1e-7 on a dot product is the classic
  hill-climb epsilon: a candidate vertex is only accepted if it improves the projection by more than
  this amount, which is what makes the `changed` flag (and therefore loop termination) well-defined.
  Neighbouring doubles are also sane table values (at −16: `50.123878018856047`, at −8: `0.0078319404116792713`,
  at +8: `1.0010000000474975`), consistent with this VA sitting in a genuine floating-point constant pool.

## 3. DAT_00db5748 — used by row 00a59a70

- **VA:** `0x00db5748`
- **Source A (`units.json`):** `"__real@3f1a36e2e0000000": "0x00db5748"` — 12 hits, all mapping to `0x00db5748`,
  including **twice in the target unit itself** (`src/f3staging/f3blk_00a40000_o2_3.cpp`), plus
  `f3blk_00400000_o2.cpp`, `f3blk_005c0000_o2.cpp`, `f3blk_005e0000_o2.cpp`, `f3blk_006c0000_o2.cpp`,
  `f3blk_00a00000_od.cpp`, `f3blk_00a40000_od.cpp`, and others. The negative twin
  `__real@bf1a36e2e0000000` maps to a different VA (`0x00e7c760`), confirming the sign is not conflated.
- **Source B (binary):** RVA `0x9B5748`, file offset `0x9B4148` (10174792), section `.rdata`.
  Raw bytes: `00 00 00 E0 E2 36 1A 3F` → bits `0x3F1A36E2E0000000` → double `9.9999997473787516E-05` (PowerShell `{0:R}`).
  Local re-decode: `9.999999747378752e-05` (same value, last-digit display rounding differs by tool). **Bits match Source A exactly.**
- **Decoded value (full precision):** `9.9999997473787516e-05` — ~1e-4, again with the truncated-mantissa
  signature (`…E0000000`) of a float-origin constant.
- **Canon usage:** `f3blk_00a40000_o2_3.cpp:1102` declares `extern const double DAT_00db5748;`;
  line 1141 (row 00a59a70, hull plane-from-points helper): `if (plane.LengthSquared() > DAT_00db5748) { plane.Normalize(); plane.w = -plane.DotFinal(*a); } else output->SetSize(output->count-1);`
  Ledger-G031 trace for 00a59a70 records the same: `IF(plane.LengthSquared()>DAT_00db5748)`.
  Corroborating cross-uses of the same global elsewhere in canon are all epsilon-shaped:
  `blk_00dc0000_od_o2_gs_nood_nogs_variant.cpp:145,152` (`dist < best + DAT_00db5748`, `(float)fabs(diff) < DAT_00db5748`),
  `f3blk_008e0000_o2.cpp:19489` (`in->dt <= DAT_00db5748`).
- **Plausibility:** PASS. As a threshold on a **squared** length, 1e-4 means the cross-product plane normal
  must have length > 0.01 to be accepted and normalised; shorter (near-degenerate / near-parallel inputs)
  drops the plane — exactly the degenerate-geometry guard this helper needs, and consistent with the
  separate 1e-6 orientation-dot epsilon used two lines earlier (line 1140). Its reuse as a ~1e-4
  comparison epsilon in unrelated canon units is further supporting evidence.

---

## Conclusion

- All three holds based on "extern double value unknown" for rows **00a542a0, 00a59540, 00a59a70** in
  `f3blk_00a40000_o2_3.cpp` (ledger-G031) can be lifted on evidence:
  - `DAT_00dfc230 = 1.52587890625e-05` (bits `0x3EF0000000000000`, exactly 2^-16)
  - `DAT_00e01a58 = 1.0000000116860974e-07` (bits `0x3E7AD7F2A0000000`, ~1e-7)
  - `DAT_00db5748 = 9.9999997473787516e-05` (bits `0x3F1A36E2E0000000`, ~1e-4)
- Each value is supported by **two independent derivations that agree bit-for-bit**:
  (A) the MSVC `__real@<hex>` symbol-name → address mapping in `f3_decomp/build/units.json`, and
  (B) the raw 8 bytes at the VA in the canon `Fallout3.exe` v1.7.0.3 (`.rdata`, PE-derived file offset),
  plus (C) a plausibility check against the row's canon computation trace in both the decompiled
  source file and ledger-G031.
- No constant remains unobtained; no value in this report is guessed.
- This lane made no edits to any code, ledger, or tree. The exe was only read (header + 8-byte reads), never executed.
