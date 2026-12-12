# S2-GEN-S001-SL4-IMPL — STATUS

Lane: S2-GEN-S001-SL4-IMPL (SL-4 cast-compare, 17 plan rows). Worktree: PC A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD b90c0b173f8b5e0e8417b8589761aa87ab568b6e (SL-3, clean tree verified via git log/status).
Exe verified: playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓ (matches required).
Baseline (given, to re-verify): cargo test -p fo3_gamebryo_core = 108 passed / 0 failed.
Ledger: ledger-S001 currently 312 合格 (recount from file: 312 lines with 合格 verdict).

## Candidate discipline (Improvements #10 + #23) — recorded BEFORE coding

All 17 SL-4 plan rows (R1×5, R10×4, R27×3, R26×3, R56×2). Ledger verdict for every row = 関数がない未実装 (checked per-row in ledger-S001.tsv). Tree grep at b90c0b1 in crates/fo3_gamebryo_core/src/extra_data.rs: no differs_from_* exists for any SL-4 kind (absent) — the only landed compares are the G-H table (types 32,33,34,35,13,116,105 dword + 37,122,39,40,48,92,93 float = 14 rows) and the G-L direct table (types 59,81,60,30,63,107 = 6 rows). SL-4 kind types {7,129,8,89,3,14,38,74,49,68,103,99,15,24,104,43,44} are disjoint from both landed tables ✓ — no overlap, no re-implementation.

Kind type per row was pinned from the binary, not from decompiler names: RTTI type-descriptor name read from the exe (descriptor VA -> .?AV<Name>@@), then the class ctor's type-byte store (vtable -> ctor):
- R1: ExtraCellMusicType t7 (ctor new_for_type_7) / ExtraCellAcousticSpace t129 / ExtraCellClimate t8 / ExtraCellImageSpace t89 / ExtraCellWaterType t3 (descriptor 0xf46f58 = .?AVExtraCellWaterType@@; ledger name "Extra1173" is a decompiler placeholder).
- R10: ExtraAction t14 (ctor 0x41d030 stores byte 0x0e, vt 0xdb6f84 = descriptor 0xf47e50's vtable) / ExtraUses t38 (ctor vt 0xdb5898 stores 0x26) / ExtraHotKey t74 (ctor vt 0xdb58d4 stores 0x4a) / ExtraSeed t49 (descriptor 0xf47f28 = .?AVExtraSeed@@; ctor vt 0xdb6fe4 stores 0x31).
- R27: ExtraXTarget t68 / ExtraEmittanceSource t103 (ctor 0x41e180 stores 0x67, vt 0xdb70b0) / ExtraMultiBoundRef t99 (descriptor 0xf48104 = .?AVExtraMultiBoundRef@@).
- R26: ExtraStartingPosition t15 (descriptor 0xf47da4 = .?AVExtraStartingPosition@@; ctor at 0x41ec7b stores byte 0x0f, vt 0xdb71c8; ledger name "ExtraValue" is the decompiler's) N=0x18 / ExtraPackageStartLocation t24 N=0x14 / ExtraRadioData t104 (descriptor 0xf47618 = .?AVExtraRadioData@@; inline ctor at 0x40aa6e stores byte 0x68, vt 0xdb597c) N=0x10.
- R56: ExtraTeleport t43 / ExtraMapMarker t44 (descriptor 0xf47e30 = .?AVExtraMapMarker@@).

## Per-row shape (verified against the binary / groups.txt full listings)

- R1 (5): G-H 3-step, payload DWORD 0 full-dword setne compare. Cast -> null=differs; base compare with ORIGINAL argument -> differs; else dword0 != dword0.
- R10 (4): G-H 3-step, payload BYTE 0 compare (mov al,[this+0xc]; cmp al,[cast+0xc]; setne). Distinct helper from the dword form — NOT interchangeable.
- R27 (3): G-L direct, payload DWORD 0 compare, NO base compare.
- R26 (3): G-H 3-step, then memcmp-style lexicographic compare of N payload bytes (dword loop + byte tail, fully unrolled in canon); differs = memcmp != 0. NEW seam differs_from_kind_bytes.
- R56 (2): G-H 3-step, then a per-row helper on the two payload POINTERS: helper dereferences the pointed structs (see Exclusions).

## Exclusions (evidence-based, recorded before coding)

- L686 0x0041cf50 ExtraTeleport compare — EXCLUDED. Final step calls helper 0x00423ec0 with ecx = this payload dword (a pointer) and stack arg = cast payload dword (a pointer). Binary of 0x00423ec0 (disassembled from the exe): compares dword[ptr+0], then sub-object compares (call 0x00914770) on (ptr+4) and (ptr+0x10), then byte[ptr+0x1c]. The verdict depends on the pointed-to struct's contents, which the BsExtraData payload-dword model does not represent (payload dword 0 holds only the pointer value). Substituting payload-dword equality would contradict canon (distinct pointers to equal contents -> canon says no-differs). Helper itself is an unimplemented S002 row. Not guessed, not modelled.
- L688 0x0041cfd0 ExtraMapMarker compare — EXCLUDED. Same reason: helper 0x004227d0 dereferences both payload pointers: virtual call through [ptr]->vtable+0xc on dword[ptr+0], then byte[ptr+0xc], then word[ptr+0xe]. Contents are outside the payload-dword model; helper is an unimplemented S002 row.

Final candidate list: 15 rows implemented (R1×5, R10×4, R27×3, R26×3), 2 rows excluded (R56×2) with the evidence above.

## COMMIT (recorded immediately after committing, Improvement #19)

Commit: **93d81b4520641c250ee3bb93d22d1270db415df1** on port/s2-w27 (parent b90c0b1), local only, no push. 1 file changed, 391 insertions: crates/fo3_gamebryo_core/src/extra_data.rs.
Pre-commit hardening: PC process list checked — no cargo/rustc running against w27; tree contained only the extra_data.rs change.

### Implemented rows (15) — ledger line + VA + port function

| ledger line | VA | kind | shape | port function |
|---|---|---|---|---|
| 217 | 0x004091f0 | 7 cell music type | G-H dword | differs_from_cell_music_type |
| 219 | 0x00409260 | 129 cell acoustic space | G-H dword | differs_from_cell_acoustic_space |
| 221 | 0x004092d0 | 8 cell climate | G-H dword | differs_from_cell_climate |
| 223 | 0x00409340 | 89 cell image space | G-H dword | differs_from_cell_image_space |
| 227 | 0x00409440 | 3 cell water type | G-H dword | differs_from_cell_water_type |
| 690 | 0x0041d050 | 14 action | G-H byte | differs_from_action |
| 707 | 0x0041d430 | 38 uses | G-H byte | differs_from_uses |
| 723 | 0x0041d7b0 | 74 hot key | G-H byte | differs_from_hot_key |
| 725 | 0x0041d820 | 49 seed | G-H byte | differs_from_seed |
| 762 | 0x0041e140 | 68 x target | G-L direct dword | differs_from_x_target |
| 764 | 0x0041e1a0 | 103 emittance source | G-L direct dword | differs_from_emittance_source |
| 766 | 0x0041e200 | 99 multi bound ref | G-L direct dword | differs_from_multi_bound_ref |
| 674 | 0x0041cbb0 | 15 starting position | G-H bytes N=24 | differs_from_starting_position |
| 727 | 0x0041d8c0 | 24 package start location | G-H bytes N=20 | differs_from_package_start_location |
| 790 | 0x0041e8d0 | 104 radio data | G-H bytes N=16 | differs_from_radio_data |

New seams added (2, both disclosed): differs_from_kind_byte (payload byte-0 compare after cast+base) and differs_from_kind_bytes (lexicographic payload byte-range compare after cast+base; the canon memcmp expansion's observable result — first differing byte decides, range-exterior bytes never read). R1 rows reuse the landed differs_from_kind_dword; R27 rows reuse the landed differs_from_kind_dword_direct. No modelled/invented elements in the 15 implemented rows.

### Excluded rows (2) — stay unimplemented

| ledger line | VA | disposition |
|---|---|---|
| 686 | 0x0041cf50 | EXCLUDED — helper 0x00423ec0 dereferences both payload pointers and compares pointed-struct contents (dword[+0], sub-object compares at +4/+0x10 via 0x00914770, byte[+0x1c]); contents are outside the BsExtraData payload-dword model and the helper is an unimplemented S002 row. Evidence in the Exclusions section above. |
| 688 | 0x0041cfd0 | EXCLUDED — helper 0x004227d0 dereferences both payload pointers (virtual call via [ptr]->vtable+0xc on dword[+0], byte[+0xc], word[+0xe]); same reason as L686. |

## Verification (PC, worktree A:\Project\openfo3-s2-w27)

Telemetry before the run: RAM free 19.05 GB / total 31.92 GB; A: free 93.94 GB; C: free 33.26 GB (both above the 30 GB floor; nothing written to C:); GPU temp query line returned 36.98 as printed by the staging script.
- cargo check -p fo3_gamebryo_core: exit 0 (only pre-existing unused-dependency warnings in the crate manifest).
- cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-w27): **128 passed / 0 failed** (baseline at b90c0b1: 108 passed / 0 failed; +20 new discriminating tests: cell-dword 5, byte 5, bytes 5, direct-SL4 5 — covering equal payload, differing payload incl. first/last in-range byte and sign-bit-only, cast failure via absent and wrong-kind argument, receiver-type diffs for the G-H shapes, receiver-type ignored for the G-L shape, byte rows ignoring all but the first payload byte, bytes rows ignoring range-exterior bytes).

No ledger edits, no flips — RA + CK + batch follow.

## Stage log
- Stage 0: status created; plan, ledger, groups.txt loaded; exe MD5 verified; PC tree at b90c0b1 clean.
- Stage 1: candidate list + kind types + shapes pinned from the binary (above).
- Stage 2: implementation + tests written (2 new helpers, 15 public compares, 20 tests); SHA-256 of the transferred file verified equal on both sides (4e561408…).
- Stage 3: cargo check + full crate test green on PC (128/0); process-list check; committed 93d81b4520641c250ee3bb93d22d1270db415df1. DELIVERABLE COMPLETE.
