# OpenFallout3 Step 5 — Part A2: Original-Data Census (ESM / BSA / NIF)

Derived entirely from the original Steam GOTY files in `A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\` (read-only). Parsers: stdlib-only Python 3.13 on the owner's PC (`py -3.13`, session-0 SSH, windowless). Raw outputs: `A:\Project\openfo3-re\notes\` on the PC, copies in `~/workspace/openfallout3/exports/` (`esm_census.json`, `bsa_census.json`, `nif_census.json`, `nif_census_full.json`, plus CSVs). Scripts in `A:\Project\openfo3-re\staging\census_*.py`.

## Headline numbers

- **ESM records (6 masters): 932,174** in **108,610 GRUPs**; **50,255** records carry the compressed flag (0x00040000). **91 distinct record signatures** in total — all 91 occur in Fallout3.esm; the DLCs introduce **no new signatures**.
- **BSA files (16 archives): 159,155 files** in **2,923 folders**.
- **NIF versions: effectively a single version — 20.2.0.7** (u32 0x14020007). Of all 17,172 .nif + 3,572 .kf in the Meshes/Main BSAs, only 6 files are older 20.0.0.4 (listed below).

## 1. ESM record census

### Per file

| File | Size (bytes) | Records | GRUPs | Compressed records | Distinct signatures |
|---|---:|---:|---:|---:|---:|
| Fallout3.esm | 288,771,262 | 718,952 | 89,748 | 41,903 | 91 |
| Anchorage.esm | 13,880,961 | 40,570 | 6,318 | 3,018 | 68 |
| BrokenSteel.esm | 11,015,915 | 41,305 | 2,201 | 767 | 69 |
| PointLookout.esm | 16,729,184 | 61,983 | 6,583 | 3,085 | 74 |
| ThePitt.esm | 8,728,496 | 32,840 | 3,174 | 1,454 | 68 |
| Zeta.esm | 4,950,331 | 36,524 | 586 | 28 | 68 |
| **Total** | **344,076,149** | **932,174** | **108,610** | **50,255** | **91 (union)** |

### Signature × count (Fallout3.esm and DLC-combined)

| Sig | Fallout3.esm | DLC combined | Total | Sig | Fallout3.esm | DLC combined | Total |
|---|---:|---:|---:|---|---:|---:|---:|
| REFR | 568,107 | 171,891 | 739,998 | LSCR | 150 | 21 | 171 |
| CELL | 42,410 | 8,696 | 51,106 | REGN | 139 | 31 | 170 |
| LAND | 40,256 | 7,263 | 47,519 | ECZN | 129 | 21 | 150 |
| INFO | 22,327 | 6,280 | 28,607 | ENCH | 89 | 50 | 139 |
| STAT | 5,803 | 3,752 | 9,555 | VTYP | 75 | 56 | 131 |
| NAVM | 7,198 | 1,552 | 8,750 | LVLC | 60 | 59 | 119 |
| DIAL | 6,381 | 2,161 | 8,542 | ARMA | 92 | 26 | 118 |
| PACK | 3,266 | 1,301 | 4,567 | PERK | 87 | 28 | 115 |
| ACRE | 3,349 | 1,120 | 4,469 | IPCT | 102 | 8 | 110 |
| ACHR | 2,154 | 1,170 | 3,324 | PROJ | 52 | 45 | 97 |
| NPC_ | 1,647 | 1,089 | 2,736 | TACT | 49 | 36 | 85 |
| SCPT | 1,257 | 1,063 | 2,320 | ALCH | 71 | 12 | 83 |
| SOUN | 1,583 | 453 | 2,036 | LTEX | 51 | 25 | 76 |
| IDLE | 1,247 | 550 | 1,797 | IMGS | 48 | 26 | 74 |
| ACTI | 774 | 822 | 1,596 | ASPC | 59 | 14 | 73 |
| LVLI | 972 | 247 | 1,219 | WRLD | 32 | 36 | 68 |
| NOTE | 840 | 223 | 1,063 | EFSH | 28 | 40 | 68 |
| CREA | 533 | 373 | 906 | HAIR | 67 | 0 | 67 |
| CONT | 535 | 201 | 736 | PWAT | 56 | 9 | 65 |
| MESG | 518 | 154 | 672 | WATR | 53 | 9 | 62 |
| GMST | 530 | 31 | 561 | HDPT | 61 | 0 | 61 |
| TERM | 378 | 107 | 485 | AVIF | 60 | 0 | 60 |
| MSTT | 238 | 234 | 472 | CSTY | 48 | 9 | 57 |
| LIGH | 368 | 99 | 467 | CLAS | 53 | 2 | 55 |
| FACT | 326 | 125 | 451 | IPDS | 41 | 5 | 46 |
| DOOR | 319 | 112 | 431 | BPTD | 32 | 14 | 46 |
| PGRE | 350 | 60 | 410 | WTHR | 27 | 18 | 45 |
| TXST | 244 | 96 | 340 | ADDN | 37 | 4 | 41 |
| ARMO | 237 | 79 | 316 | RGDL | 23 | 10 | 33 |
| CPTH | 307 | 1 | 308 | AMMO | 30 | 3 | 33 |
| FLST | 243 | 63 | 306 | MUSC | 31 | 0 | 31 |
| WEAP | 160 | 141 | 301 | RACE | 22 | 8 | 30 |
| QUST | 192 | 106 | 298 | CLMT | 18 | 11 | 29 |
| MISC | 237 | 54 | 291 | BOOK | 26 | 2 | 28 |
| FURN | 183 | 89 | 272 | LGTM | 19 | 5 | 24 |
| SCOL | 54 | 201 | 255 | DEBR | 6 | 11 | 17 |
| CAMS | 229 | 1 | 230 | GRAS | 9 | 7 | 16 |
| GLOB | 155 | 70 | 225 | EYES | 8 | 4 | 12 |
| SPEL | 160 | 47 | 207 | TREE | 9 | 0 | 9 |
| MGEF | 163 | 39 | 202 | NAVI | 1 | 5 | 6 |
| LVLN | 89 | 97 | 186 | TES4 | 1 | 5 | 6 |
| IMAD | 112 | 71 | 183 | RADS | 5 | 0 | 5 |
| EXPL | 78 | 104 | 182 | MICN | 2 | 0 | 2 |
| ANIO | 101 | 81 | 182 | DOBJ | 1 | 0 | 1 |
| KEYM | 160 | 22 | 182 | INGR | 1 | 0 | 1 |
| IDLM | 122 | 56 | 178 | | | | |

**Signatures only in DLCs: none.** Every DLC signature (82 distinct across the 5 DLCs) already occurs in Fallout3.esm.

**Signatures in Fallout3.esm but in no DLC (9):** AVIF (60), DOBJ (1), HAIR (67), HDPT (61), INGR (1), MICN (2), MUSC (31), RADS (5), TREE (9).

### Fallout3.esm records by top-level group

| Top-level GRUP label | Records under it | Top-level GRUP label | Records under it |
|---|---:|---|---:|
| WRLD | 432,988 | ENCH | 89 |
| CELL | 230,868 | LVLN | 89 |
| DIAL | 28,708 | PERK | 87 |
| STAT | 5,803 | EXPL | 78 |
| PACK | 3,266 | VTYP | 75 |
| NPC_ | 1,647 | ALCH | 71 |
| SOUN | 1,583 | HAIR | 67 |
| SCPT | 1,257 | HDPT | 61 |
| IDLE | 1,247 | LVLC | 60 |
| LVLI | 972 | AVIF | 60 |
| NOTE | 840 | ASPC | 59 |
| ACTI | 774 | PWAT | 56 |
| CONT | 535 | SCOL | 54 |
| CREA | 533 | CLAS | 53 |
| GMST | 530 | WATR | 53 |
| MESG | 518 | PROJ | 52 |
| TERM | 378 | LTEX | 51 |
| LIGH | 368 | TACT | 49 |
| FACT | 326 | CSTY | 48 |
| DOOR | 319 | IMGS | 48 |
| CPTH | 307 | IPDS | 41 |
| TXST | 244 | ADDN | 37 |
| FLST | 243 | BPTD | 32 |
| MSTT | 238 | MUSC | 31 |
| ARMO | 237 | AMMO | 30 |
| MISC | 237 | EFSH | 28 |
| CAMS | 229 | WTHR | 27 |
| QUST | 192 | BOOK | 26 |
| FURN | 183 | RGDL | 23 |
| MGEF | 163 | RACE | 22 |
| SPEL | 160 | LGTM | 19 |
| WEAP | 160 | CLMT | 18 |
| KEYM | 160 | GRAS | 9 |
| GLOB | 155 | TREE | 9 |
| LSCR | 150 | EYES | 8 |
| REGN | 139 | DEBR | 6 |
| ECZN | 129 | RADS | 5 |
| IDLM | 122 | MICN | 2 |
| IMAD | 112 | INGR | 1 |
| IPCT | 102 | NAVI | 1 |
| ANIO | 101 | DOBJ | 1 |
| ARMA | 92 | COBJ | 0 |

(Records not under any top-level GRUP = the TES4 header record itself, 1 per file. Full per-group × signature breakdown is in `esm_census.json` → `top_groups`.)

## 2. BSA census (all 16 archives, BSA v104)

| Archive | Size (bytes) | Flags | Folders | Files |
|---|---:|---:|---:|---:|
| Anchorage - Main.bsa | 545,219,034 | 0x83 | 226 | 7,199 |
| Anchorage - Sounds.bsa | 35,012,678 | 0x13 | 38 | 120 |
| BrokenSteel - Main.bsa | 528,150,080 | 0x83 | 181 | 7,785 |
| BrokenSteel - Sounds.bsa | 35,527,337 | 0x13 | 19 | 79 |
| Fallout - MenuVoices.bsa | 1,072,132,103 | 0x3 | 61 | 38,525 |
| Fallout - Meshes.bsa | 748,571,387 | 0x87 | 590 | 14,167 |
| Fallout - Misc.bsa | 1,793,843 | 0x7 | 10 | 127 |
| Fallout - Sound.bsa | 855,989,612 | 0x13 | 744 | 2,709 |
| Fallout - Textures.bsa | 1,120,257,480 | 0x107 | 411 | 12,280 |
| Fallout - Voices.bsa | 775,540,894 | 0x3 | 69 | 51,553 |
| PointLookout - Main.bsa | 578,858,213 | 0x83 | 152 | 8,177 |
| PointLookout - Sounds.bsa | 33,250,919 | 0x13 | 40 | 122 |
| ThePitt - Main.bsa | 647,948,003 | 0x83 | 148 | 11,674 |
| ThePitt - Sounds.bsa | 24,915,213 | 0x13 | 33 | 112 |
| Zeta - Main.bsa | 495,761,599 | 0x83 | 152 | 4,326 |
| Zeta - Sounds.bsa | 52,368,718 | 0x13 | 49 | 200 |
| **Total** | **7,551,297,113** | — | **2,923** | **159,155** |

Flag key: 0x1 = folder names present, 0x2 = file names present, 0x4 = files compressed by default, 0x80 = (FO3) retain-directory behaviour bit seen on Meshes/Main archives, 0x100 on Textures = file-name prefixes embedded in file data. All 16 headers report version **104**.

### Aggregate extension histogram (all 16 archives)

| Extension | Count | Extension | Count | Extension | Count |
|---|---:|---|---:|---|---:|
| .ogg | 59,226 | .lip | 58,750 | .nif | 17,172 |
| .dds | 16,336 | .kf | 3,572 | .wav | 3,276 |
| .egm | 250 | .dtl | 108 | .txt | 107 |
| .xml | 99 | .mp3 | 66 | .tri | 49 |
| .egt | 36 | .dlodsettings | 28 | .psa | 26 |
| .lst | 11 | .spt | 10 | .fnt | 8 |
| .tex | 8 | .dat | 6 | .rdt | 2 |
| .obj | 2 | .bat | 2 | .scc | 1 |
| .ctl | 1 | .tai | 1 | .psd | 1 |
| .db | 1 | | |

Voice data dominates: .ogg (59,226) + .lip (58,750) are almost entirely the two Voices archives. Meshes/textures content: .nif 17,172, .dds 16,336, .kf 3,572, plus facegen .egm/.tri/.egt.

### Files by top-level folder category (all 16 archives)

| Category (first folder component) | Files |
|---|---:|
| sound | 121,318 |
| meshes | 21,289 |
| textures | 16,398 |
| menus | 105 |
| lodsettings | 28 |
| trees | 10 |
| lsdata | 6 |
| facegen | 1 |

## 3. NIF / KF version census

Method upgraded from sampling to a **full scan**: every .nif and .kf entry in `Fallout - Meshes.bsa` and the five DLC `* - Main.bsa` archives had its header read (per-file zlib decompression where applicable; only the first ≤1 KB decompressed per file). Zero read/parse errors. A prior evenly-spread 300+300 sample gave the same picture and is kept in `nif_census.json`.

| Kind | Total files | Version 20.2.0.7 (0x14020007) | Version 20.0.0.4 (0x14000004) | Other / errors |
|---|---:|---:|---:|---:|
| .nif | 17,172 | 17,171 | 1 | 0 |
| .kf | 3,572 | 3,567 | 5 | 0 |

The six 20.0.0.4 exceptions (all in `Fallout - Meshes.bsa`):

- `meshes\triggers\collisionboxstatic.nif`
- `meshes\characters\_male\idleanims\talk_handsatside_moving2.kf`
- `meshes\characters\_male\idleanims\talk_handsatside_moving.kf`
- `meshes\characters\_male\idleanims\talk_handsatside_still2.kf`
- `meshes\characters\_male\idleanims\pistolvariant01.kf`
- `meshes\characters\_male\idleanims\eatidle.kf`

Implication for the port: a NIF parser targeting **20.2.0.7 only** covers 20,738 of 20,744 mesh/animation files (99.97%); the 6 legacy 20.0.0.4 files are the sole exceptions.

## Method & validation notes

- **ESM walker correctness = exact EOF.** The TES4 plugin walker (record header **24 bytes**, verified empirically — it is the only header size of the variants tried for which the walk lands exactly on EOF) recursively parses GRUPs (24-byte header, size includes header) and records (header + dataSize). For **all 6 ESMs the walk consumed the file exactly to EOF** with every range closing exactly and every record signature printable ASCII; any desync raises and aborts the file rather than being fudged. Compressed-flagged records are walked by header alone (their dataSize includes the 4-byte decompressed-size prefix), so compression does not affect the census.
- **BSA validation = name count.** Folder records were located via each folder's offset field (`offset − totalFileNameLength` points at the folder's name+file-records block — folder blocks are not guaranteed to be in record order). For **every one of the 16 archives, exactly fileCount null-terminated names were parsed** and the file-record count equals the header fileCount. One genuine quirk found: in `Fallout - Voices.bsa` and `Fallout - MenuVoices.bsa` the file-names region is **zero-padded** — the real names end at 1,498,254 bytes (MenuVoices) and 1,926,738 bytes (Voices) into regions whose header-declared lengths are 4,038,690 / 4,488,462 bytes respectively (padding 2,540,436 and 2,561,724 bytes). A naive whole-block split therefore over-counts names in those two archives; the census reads exactly fileCount names and records the padding. All other 14 archives have zero padding.
- **NIF compression handling:** per archive, `archiveFlags & 0x4` sets the default compression; a file's size bit 0x40000000 toggles it for that file; compressed payloads start with a u32 decompressed size followed by a zlib stream. Header line and the following little-endian u32 version agree in every file scanned (20.2.0.7 ↔ 0x14020007, 20.0.0.4 ↔ 0x14000004).
- Tooling note: on the PC, plain `python` resolves to a mise shim that fails in session-0 SSH (error 448, pre-existing quirk); all scripts ran under `py -3.13` (Python 3.13.2), stdlib only. The game directory was only read, never written.
