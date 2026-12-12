# S2-RA-REHOME-GIGM — Independent re-audit STATUS

Lane: S2-RA-REHOME-GIGM (VM, read-only). No code changes, no flips, no ledger edits.
Commit audited: 4c289f33e144bd493e3d6dca9d2582d3415a5fff on port/s2-w36.
Canon: S2-RA-GEN-S001-GI-GM-STATUS.md (30/30 PASS vs real exe). Spec: S2-REHOME-GIGM-ANALYSIS-STATUS.md (seams N1–N9b, S-TRIPLE-BYTE). Impl record: S2-REHOME-GIGM-STATUS.md.

## Identity / diff verification
- PC `git log -1`: HEAD 4c289f3, parent = 23d1ba9abe8be21a817aeba10851441fa323796c ✓ (int6 lineage, exactly the analysis base).
- `git show --stat`: ONE file, crates/fo3_gamebryo_core/src/extra_data.rs, +656/−0 ✓. Diff extraction: 656 added lines, ZERO deleted lines — no landed int6 body/arm/test modified (the N9b arm is a pure line insertion into the match).
- Blob identity: PC `git rev-parse 4c289f3:...extra_data.rs` = 65bd1956dc8a220bd6a6469e63abc186a31f8553; locally fetched file recomputes to the same git blob SHA-1 ✓. Base blob 3bfde4f2… matches the analysis record ✓.
- Test count: 23 `#[test]` in the added module — consistent with impl record 84 baseline + 23 = 107 passed / 0 failed (PC run recorded by impl lane; this read-only lane did not re-run).

## Per-row verdicts — 27/27 PASS

### G-I triple copy-out (absent → (−1, 0, 0))
`triple()` armed for exactly the 5 variants {4F, 7D, 86, 87, 8A}, each arm `id: v.value, flag: v.flag, value: v.extra as u32` — the full triple {i32, u8, i32} projected in canon order (dword +0xC, byte +0x10 = the standalone u8 flag, dword +0x14). `triple_or_default`: found → projection, absent → { id: -1, flag: 0, value: 0 } exactly. New variants 7D/8A are field-for-field mirrors of ExtraTriple4F with type_id arms 0x7D/0x8A.
| line | type | verdict |
|---|---|---|
| 297 | 79 | PASS |
| 298 | 125 | PASS (new variant N1) |
| 299 | 138 | PASS (new variant N1) |
| 301 | 134 | PASS |
| 302 | 135 | PASS |

### G-J set-or-create triple
`set_or_remove_triple` reproduces canon control flow 1:1: found + id==−1 → existing `remove_found_entry` (body re-read: gated lookup → first-match remove_entry → presence clear — RA-verified 0x40ecb0 composition); found else → `get_by_type_mut` → `set_triple` (all three elements, flag assigned as the u8 field = canon's byte store); absent + id!=−1 → row's own G-M ctor → existing `add` (tail for all five types — none in the prepend set, per analysis census of the audited base); absent + id==−1 → nothing. Wrappers pass the correct per-type ctor for all five rows.
**S-TRIPLE-BYTE re-confirmed on the closed int6 surface:** `payload_dword_at` and `set_payload_dword_at` contain ZERO triple-variant arms; the only readers of a triple entry's payload are `triple()` (flag field itself — a u8, there are no upper bytes in the model), the typed getters (return the struct), and `is_not_equal` (derived PartialEq over {i32, u8, i32}). No audited reader reads DWORD 1's upper bytes — the vacuous-satisfaction judgement stands.
| line | type | verdict |
|---|---|---|
| 534 | 125 | PASS |
| 535 | 138 | PASS |
| 537 | 134 | PASS |
| 538 | 135 | PASS |
| 539 | 79 | PASS |

### G-K1 type-only ctors
Wrappers only, zero-payload convention: 22 → `ExtraWorn` unit; 23 → `ExtraWornLeft` unit; 31 → `ExtraEnableParent` unit — keyed by type byte 0x1F, variant NOT renamed (S-K1 honoured); 62 → `ExtraDataValue3E::new(0)`; 128 → `ExtraIgnoredBySandbox` unit; 24 → `ExtraPackageStartLocation::new(0, [0.0; 3], 0.0)` (all-zero fields).
| line | type | verdict |
|---|---|---|
| 716 | 31 | PASS |
| 717 | 22 | PASS |
| 718 | 23 | PASS |
| 719 | 62 | PASS |
| 796 | 128 | PASS |
| 810 | 24 | PASS |

### G-L direct cast-compares
NEW helper `differs_from_kind_dword_direct` re-read in full: `cast_to_kind` (exact type-byte equality, pre-existing body) → None ⇒ true; else `self.payload_dword_at(0xC) != cast.payload_dword_at(0xC)`. **NO `base_differs` call, NO `is_not_equal` delegation** — the receiver-type-differs case cannot flip. Cast semantics per kind via the +0xC arms: 59 Value3B (u32), 81 Value51 (u32), 60 Value3C (i32 as u32), 63 Poison (FormRef u32), 107 Primitive (u32) — all pre-existing; 30 Value1E gains the ONE new arm `Some(v.data as u32)` (N9b).
**Type-30 no-reader re-confirmation:** pre-existing `payload_dword_at` consumers are the G-H dword helper (kinds {13, 32, 33, 34, 35, 105, 116} — 30 not among them), `field_dword_or_zero` wrappers (type list excludes 30), and tests. No flipped row reads type 30 through the projection; the new arm changes no existing reader position. Crate-wide closure (PC `git grep` at 4c289f3): `payload_dword_at` has NO callers outside extra_data.rs, and `ExtraTriple*` appears in NO other file — the closed surface audited above is the whole surface for both the type-30 arm and the S-TRIPLE-BYTE no-reader claim.
| line | type | verdict |
|---|---|---|
| 746 | 59 | PASS |
| 748 | 81 | PASS |
| 751 | 60 | PASS |
| 753 | 30 | PASS (new arm N9b) |
| 757 | 63 | PASS |
| 792 | 107 | PASS |

### G-M 3-arg ctors
Five wrappers `new_for_type_<T>(id, flag, value)` = `ExtraTriple<HEX>::new(id, flag, value as i32)`. Canon's double store at +0xC (−1 then arg1) is modelled as the single net store — trace-exact for these rows: RA confirmed no intervening read, intermediate unobservable; same modelling w27 used and RA passed. Byte store = the u8 flag field; +0x14 = `value as i32` bit-exact.
| line | type | verdict |
|---|---|---|
| 778 | 79 | PASS |
| 779 | 125 | PASS |
| 780 | 138 | PASS |
| 782 | 134 | PASS |
| 783 | 135 | PASS |

## STAY rows (type 131) — correctly NOT claimed
Grep of the full new file: NO `*_for_type_131` wrapper exists (the only "131" occurrences are inside the exclusion pin test). `triple()`/`set_triple()` have no ExtraWeaponIdleSound arm — positively pinned by test 23 (`idle.triple() == None`, `set_triple(..) == false`). Test 22 asserts 131 is disjoint from all three triple tables and the tables cover exactly {79, 125, 134, 135, 138}. Lines 300, 536, 781 remain on the w27 basis. ✓

## Disclosed test deviations — both JUDGED SOUND
(a) **Receiver plant type 32 instead of 36 — SOUND, discrimination at full strength.** Verified on the audited file: `ExtraCount` (type 36) has NO `payload_dword_at` arm (its compare reads `a.count` directly), so with an ExtraCount receiver the CORRECT direct implementation would return differs (self None ≠ cast Some) and the pin would fail for a projection reason — the analysis's suggested plant was unusable. The substitute `ExtraDataValue20` (type 32) HAS the +0xC arm (`v.value as u32`), differs in type byte from all six kinds, and plants an equal payload: direct impl → NOT differs ✓; a G-H-shaped impl (base_differs: 32 ≠ kind → differs) FAILS ✓; an is_not_equal-delegating impl (different variants → differs) FAILS ✓. The paired unequal-payload assertion in the same test controls non-vacuity. Discriminating property preserved exactly.
(b) **Test 21 bit pattern — SOUND; the analysis's literal expectation was impossible.** Storing 0x09AB_CDEF and reading it back cannot yield 0x89AB_CDEF under any bit-exact store/read (the MSB cannot flip). The test as implemented asserts the canon property — the +0xC dword is stored and read bit-exactly over all 32 bits: −1 → Some(0xFFFF_FFFF) and 0x89AB_CDEF (as i32, MSB set) → Some(0x89AB_CDEF), pinning the N9b arm incl. sign round-trip (GH test-12 pattern). Canon semantics govern over the analysis's arithmetic slip.

## Tests generally
23 tests, all behavioural tests iterate the full per-cluster tables (every row exercised). Discrimination highlights: absent-default incl. wrong-type-present; create-at-tail chain order; sentinel-absent creates nothing; sentinel removes present entry + presence flag cleared; set→read round-trip; direct-compare equal/unequal (incl. an MSB-differing pair pinning full 32-bit setne)/cast-fail (None and wrong type); the receiver-type pin (above); new-variant list round-trip + typed getters; 131 exclusion pins.
Weak tests (named, none blocking): the 5 `*_table_covers_every_row` tests are surface (count + distinct types) but are paired with behavioural tests over the same tables — same assessment as the original RA of w27. `every_triple_set_updates_present_entry_in_place`'s flag-only second set is weaker than w27's dword-level upper-byte assertion (0x12345600+0xAB → 0x123456AB) — necessarily so, since the upper bytes are unmodelled on int6 (S-TRIPLE-BYTE); byte-width discrimination is carried instead by the read test's 0xDD flag plant and the u8 field type itself. `triple_or_default`'s `unwrap_or` fallback is unreachable by construction (found-by-type ⇒ armed variant) and untested — acceptable.

## Naming grep
All 656 added lines grepped: ZERO matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2 and zero canon address literals (0x004…). Identifiers are semantic (triple_for_type_*, set_or_remove_triple_for_type_*, differs_from_*, new_for_type_*); comments describe behaviour and offsets only.

## Overall verdict
**PASS — 27/27 re-homed rows.** Every element (absent defaults, triple projections over {i32, u8, i32} incl. the two new variants, remove-found composition, tail add, vacuous byte-preservation re-confirmed, type-byte-keyed K1 wrappers with the 0x1F variant unrenamed, the base-compare-free direct helper and per-kind cast semantics, the single type-30 arm with its no-reader position re-confirmed, and the net-store modelling of the G-M double store) matches the RA-verified canon trace. The 3 type-131 STAY rows are not claimed and are structurally pinned as excluded. Both disclosed test deviations are sound. No FAILs; nothing blocks the flip re-point of these 27 rows on element grounds (CK + batch snapshot still to follow per the analysis plan).

## Stages
- [x] Stage 1: blob/diff verification
- [x] Stage 2: per-row audit G-I/G-J/G-K1/G-L/G-M
- [x] Stage 3: STAY rows + deviations + tests + naming
- [x] Stage 4: verdict table
