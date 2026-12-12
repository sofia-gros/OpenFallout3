# S2-REHOME-SL4-IMPL — STATUS / DELIVERABLE

Lane: S2-REHOME-SL4-IMPL (implementation, re-home all 15 GEN-S001-SL4 cast-compare rows onto int6's real BsExtraData model, stacked on REHOME-SL3 cap in w39)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl4-impl/

## COMMIT (recorded immediately after committing, Improvement #19)
**884193f60d1818e30f46f3c43f220830fe2e00bb** on branch port/s2-w39, stacked on the REHOME-SL3 cap 6a988820243c25fa34b0bcf3c3ec23203668e871 (int6 @ b791dd7). Local commit only, NO push. Tree clean after commit. One file changed: crates/fo3_gamebryo_core/src/extra_data.rs, +634 insertions / 0 deletions (purely additive; no existing body, arm, struct, or test modified; no new variant).

### The 15 re-homed rows (ledger-S001 line + VA + type)
| line | VA | group | type | port function |
|---|---|---|---|---|
| 217 | 0x004091f0 | R1 G-H dword | 7 | differs_from_cell_music_type |
| 219 | 0x00409260 | R1 G-H dword | 129 | differs_from_cell_acoustic_space |
| 221 | 0x004092d0 | R1 G-H dword | 8 | differs_from_cell_climate |
| 223 | 0x00409340 | R1 G-H dword | 89 | differs_from_cell_image_space |
| 227 | 0x00409440 | R1 G-H dword | 3 | differs_from_cell_water_type |
| 690 | 0x0041d050 | R10 G-H byte | 14 | differs_from_action |
| 707 | 0x0041d430 | R10 G-H byte | 38 | differs_from_uses |
| 723 | 0x0041d7b0 | R10 G-H byte | 74 | differs_from_hot_key |
| 725 | 0x0041d820 | R10 G-H byte | 49 | differs_from_seed |
| 762 | 0x0041e140 | R27 G-L direct | 68 | differs_from_x_target |
| 764 | 0x0041e1a0 | R27 G-L direct | 103 | differs_from_emittance_source |
| 766 | 0x0041e200 | R27 G-L direct | 99 | differs_from_multi_bound_ref |
| 674 | 0x0041cbb0 | R26 G-H byte-range N=24 | 15 | differs_from_starting_position |
| 727 | 0x0041d8c0 | R26 G-H byte-range N=20 | 24 | differs_from_package_start_location |
| 790 | 0x0041e8d0 | R26 G-H byte-range N=16 | 104 | differs_from_radio_data |

Lines 686/688 (R56) are NOT in scope and were not touched.

## Gate
- S2-RA-REHOME-SL3-STATUS.md exists; at gate time its verdict was PENDING / in progress with NO FAIL recorded -> proceeded per brief (stack base valid unless a FAIL is recorded).
- w39 verified on PC before editing: HEAD == 6a988820243c25fa34b0bcf3c3ec23203668e871, clean tree.
- Exe MD5 verified locally: cca1519163124089e768cfe336c416a5 ✓

## Measured baseline
- cargo test -p fo3_gamebryo_core at 6a98882 in w39, measured by this lane BEFORE editing (staging script run-w39-baseline.ps1): **147 passed / 0 failed** — exactly the brief's expectation. Telemetry: RAM free 18.4 GB, A: free 93 GB, C: free 33.2 GB.

## Implementation (exactly per the analysis's seam specifications)
- R1 x5: wrappers only over the landed `differs_from_kind_dword`; all five `payload_dword_at` @0xC arms already existed. Zero new seams.
- R27 x3: wrappers only over the landed `differs_from_kind_dword_direct`; all three arms already existed. Zero new seams. (F3 respected: no base step.)
- R10 x4: ONE new private helper `differs_from_kind_byte` (analysis body verbatim in shape, over int6's `payload_byte_at(0xC)`) + TWO new `payload_byte_at` arms: ExtraIntValue0E (14) @0xC -> `v.value as u8`; ExtraByteValue4A (74) @0xC -> `v.value`. Arms for 38/49 already existed. (F1 respected: byte rows never route through the dword helper; the ported test `every_byte_compare_ignores_all_but_the_first_byte` discriminates it — for type 14 the differing bytes are planted in the upper bytes of the +0xC dword and in field_10.)
- R26 x3: ONE new private helper `differs_from_kind_bytes` + ONE new public projection `payload_byte_range(byte_offset, byte_count) -> Option<Vec<u8>>` with exactly 3 arms, each guarded `byte_offset == 0xC && byte_count <= CAP`, bytes truncated to byte_count: ExtraStartingPosition (15, CAP 24: rotation bits LE then position bits LE), ExtraPackageStartLocation (24, CAP 20: location LE, position bits LE, z_angle bits LE), ExtraTimedValue (104, CAP 16: timed.words[0..4] LE in index order). No other variant armed; no `payload_byte_at` arms for 15/24/104. (F2 respected: compare is over the LE bit bytes only — no float compare, no derived PartialEq / is_not_equal anywhere in these rows.)
- Keyed by TYPE BYTE throughout: type 104's variant is ExtraTimedValue while the wrapper keeps the name `differs_from_radio_data`; type 14 = ExtraIntValue0E.
- Naming: no decompiler identifiers and no canon addresses in the added code, tests, or doc comments (grep-verified over the +634-line diff). Line endings preserved (CRLF file kept CRLF; diff is +634/-0, not a whole-file rewrite).

## Tests
- New in-file module `sl4_rehome_tests`, +22 tests, all passing: 20 ported from the w27 SL-4 tests, adapted to int6's typed surface (builders dword_entry / byte_entry / direct_entry / range_entry planting through variant construction; the wrong-kind / receiver cases plant ExtraCount, type 36, per the landed GH idiom; the direct receiver case plants ExtraDataValue20, type 32, which carries a payload dword, per the landed GIGM idiom) + 2 new pins:
  - `range_compare_is_bit_exact_not_float` (F2 discriminator): per R26 row, +0.0 vs -0.0 bit patterns -> differs == true; identical NaN bit pattern 0x7FC0_0000 -> differs == false (for type 104 planted as a payload word).
  - `byte_range_projection_covers_exactly_the_three_range_variants`: Some of length 24/20/16 with planted patterns in entry order for the three variants; None for a non-range variant, for byte_count > CAP, and for a wrong offset; `payload_byte_at(0xC)` stays None for types 15/24/104.
  - Ported adaptation note (per analysis): `every_bytes_compare_matches_on_equal_range` reduces to full-payload equality -> false, because each range variant's modelled storage is exactly its N bytes (no range-exterior bytes exist on int6); the exterior substance is carried by the two new pins and the first/last-byte test.
- Scoped PC run in w39 (staging script run-w39.ps1; CARGO_TARGET_DIR=A:\tmp\s2t-w39, CARGO_BUILD_JOBS=3): cargo check -p fo3_gamebryo_core exit 0 (only the pre-existing unused-dependency warning); cargo test -p fo3_gamebryo_core = **169 passed / 0 failed** = measured baseline 147 + 22 new, exactly as expected.
- File transfer: SHA-256 of the edited file verified identical on PC before building (442907f77a82e8ca534a1becfb3a9509cbf3cb9b2489b464b3393c843331df88); scp options inline + quoted on every call; explicit project file paths only.
- PC process check immediately before committing: a first check caught transient cargo/rustc processes (another lane's, command lines already gone on re-check); the commit script re-checked inside the same run — NO_CARGO_RUNNING — then committed. Pre-commit git status showed exactly one modified file, +634/0.
- Telemetry at the final run: RAM free 16.8 / 31.9 GB, A: free 92.7 GB, C: free 33.2 GB (30 GB floors respected), GPU ~45.9 C.

## Disclosures
- No deviations from the analysis were found; every seam, arm, variant shape, and S-pin matched the w39 file as fetched (ExtraIntValue0E.value is the +0xC dword with field_10 at +0x10; ExtraByteValue4A.value is the +0xC byte; StartingPosition rotation-then-position; PackageStartLocation location->position->z_angle; TimedValue words in index order with words[0] pinned by the existing payload_dword_mut @0xC arm). The binary did not need to be re-consulted for any element.
- RA-SL4 weaknesses W1/W2: preserved identically, per the analysis — W1's basis is binary evidence, not the ported test values; W2 in typed form (each range variant's storage is exactly its N, so a shorter payload is inexpressible). Neither re-opened.
- No ledger edits, no flips (fresh RA -> CK -> re-point batch follow, per the analysis).

## Stage log
- [x] Stage 0: early status written; inputs read (analysis = specification; w27 impl + RA-SL3 gate).
- [x] Stage 1: gate PASS-to-proceed (RA-SL3 in flight, no FAIL); w39 HEAD/clean verified; baseline measured 147/0; w39 file fetched + SHA-256 verified.
- [x] Stage 2: implementation complete (+634/0, one file); naming grep clean; SHA-256 verified on PC.
- [x] Stage 3: PC check exit 0; test 169/0; process check clear; COMMITTED 884193f60d1818e30f46f3c43f220830fe2e00bb (recorded above immediately after committing). DELIVERABLE COMPLETE.
