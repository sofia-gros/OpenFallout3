# S2-CONTAINED-RECOUNT — Status — COMPLETE

Started: 2026-12-06 06:59 JST. Finished: 2026-12-06 ~07:40 JST.
Lane: read-only audit. No ledgers, code, or STEP2-STATUS.md edited.
Target: int6 @ **6a0fa42513ca18af7c2cbfd7a2ae78e8d93d177c** (PC-verified HEAD, branch port/int-20261205).
Scratch: ~/workspace/openfallout3/step2-scratch-contained-recount/ (flipped-rows-current.tsv,
int6-ancestors-6a0fa42.txt [586 ancestors], all-w-logs-current.txt [110 worktrees],
new-flips-since-gap.tsv, new-batch-tally.json, absent-list.tsv, int6-tree/ [archive of 6a0fa42, size-exact 17,459,200 B]).

## HEADLINE VERDICT

**ABSENT = 33 rows — exactly the known S001 model-wait set. The "unknown 5" do not exist.**
**PRESENT = 5,903. ABSENT 33 + PRESENT 5,903 = 5,936 = ledger census ✓ (recounted directly: 5,936).**

**Coordinator's figures are BOTH wrong by −5, same root cause:**
- INT-credited: claimed 5,682 → **true 5,687** (INT-39's own FINAL figure was right).
- Presence-verified: claimed 5,898 → **true 5,903**.
- Root cause: INT-39's brief framed its scope as "N4 (23) + N5 (30) = 53", where the N4 subtotal 23
  counted N4-C's 5 (already contained via INT-38) and omitted N4-F's 5. The batches' own
  running ledger totals prove the truth: after INT-38 the census was 5,883, and
  N4A +6 → 5,889, N4B +6 → 5,895, N4D +3 → 5,898, N4E +3 → 5,901, N4F +5 → 5,906,
  N5A +15 → 5,921, N5B +7 → 5,928, N5C +8 → 5,936 — i.e. **53 genuinely new flips**,
  all merged by INT-39 (all 10 unique slice commits verified ancestors of 6a0fa42 by me).
  INT-39's ancestry note ("48 new flips") mislabels its own breakdown, which sums to
  6+6+3+3+5+15+7+8 = **53**. The coordinator's "correction" trusted the 48 label.

## How the 5,936 was accounted, by measurement (not chain trust)

### GAP-era universe (5,779 rows at GAP-AUDIT, 2026-12-06 01:40)
- INT-credited IN 5,459 — present (INT chain through INT-32).
- 216 present-but-uncredited — PRESENCE-216/102 hand-verified PRESENT at b373511/e72a558;
  spot re-verified at 6a0fa42 in this lane (fAlignGoodMinKarma setting_collection.rs:11475,
  F004 VA 0x00c85a20 registered_float_settings.rs:2265, RTTI 0x00c8da80 rtti_objects.rs:51,
  INI pair ini_registry.rs:1124 — all at the same file:lines as at e72a558; every INT round
  since ran MISSING=0 test-name checks, INT-35's 4 exceptions proven renames whose code
  I confirmed in-tree: GlobalRng in fo3_combat+fo3_ui rng.rs, gun_spread_deg/vats_hit_chance in hit.rs).
- w72 BESPOKE-8D2 5 — INT-33 merged; commit 08d6714 verified ancestor of 6a0fa42.
- GAP-OUT mergeable 66 — all present: w06/w10/w26/w53/w09/w07/ACC-6 commits verified ancestors
  (INT-34/34B/34C staged in w75, INT-35 merged, INT-36 merged 2060ec0); SLOPE 1 present via
  INT-34B re-home commit ccd46fd (ancestor ✓; in-tree: calculate_character_movement
  rapier/character.rs:51, WORLD_GRAVITY_Z rapier/world.rs:20).
- S001 STAY 33 — ABSENT (below).
- 5,459 + 216 + 5 + 66 + 33 = 5,779 ✓

### Post-GAP flips (157 new rows, isolated by normalized diff vs GAP's flipped-rows.tsv;
### 0 rows un-flipped; 1 re-keyed: G072:66 VA 00aaa050 → 00abbc00, still flipped, present)
Every row attributed to its batch (batch flip lists + RA records for the 27 rows whose
batch files don't print VAs: N2 13 via RA-N2/RA-N2-2, N1 7, N3-F 7):
- INT-37 slices = 50: NISKIN-2 1, F4-M1 2, M2 2, M3 1, M4A 3, M4B 2, M4C 3, M5 2, M5B 2,
  R4-A/B/C/D 13, M6A 2, M6B 3, M6C 2, M7 5, N1 7 — all 19 chain commits verified ancestors.
- INT-38 slices = 54: N2 13, N3A 9, N3B 4, N3C 5, N3D 6, N3E 5, N3F 7, N4C 5 — all tips verified ancestors.
- INT-39 slices = 53: N4A 6, N4B 6, N4D 3, N4E 3, N4F 5, N5A 15, N5B 7, N5C 8 — all 10 unique
  commits verified ancestors.
- 50 + 54 + 53 = 157 ✓ — all present.
- Full worktree sweep (110 worktrees' HEAD logs vs 6a0fa42 ancestors): non-ancestor commits
  remain only in w03 (SLOPE original — superseded by re-home, present), w04 (0 flips),
  w11/w12 (comment-only naming), w21 (2 ANIMCTL fix commits whose flips were STOPPED — rows
  never flipped), w27 (the 33's bases + PARTICLE-FIX tips whose rows entered via INT-28B
  cherry-picks 4f89449/57747d1, both verified ancestors).

## THE ABSENT LIST — 33 rows, all ledger-S001, all w27 model-wait (full table: scratch/absent-list.tsv)

| group (cause) | lines | VAs | in-tree absence proof @6a0fa42 |
|---|---|---|---|
| GA pointer-flattened, types 42/43/65/123 | 276, 279, 468, 579 | 0040a9f0, 0040aac0, 0040ddc0, 00411f00 | pin test `inlined_object_payloads_have_no_dword_projection` extra_data.rs:9685; no accessor created (REHOME-GA-IMPL excluded rows) |
| STRICT type-90 ctor | 248 | 00409e60 | `new_for_type_90` = 0 hits; pin test `nav_mesh_portal_ctor_row_is_not_claimed` :11533 |
| GBGC type-43 ctor | 685 | 0041cf30 | `new_for_type_43` = 0 hits (REHOME-GBGC-ANALYSIS: EXCLUDED, stays on w27 basis 7319068) |
| GIGM type-131 | 300, 536, 781 | 0040ae00, 004105c0, 0041e4b0 | pin test `excluded_triple_type_131_is_not_claimed` :11218 (EXCLUDED_TRIPLE_TYPES=[131]) |
| SL1/2 no-storage: type 25 flag bytes (366–369), type 95 (495), type 117 2nd dword (502), type 123 replace-ptr (577) | 366, 367, 368, 369, 495, 502, 577 | 0040be30, 0040be50, 0040be70, 0040be90, 0040e500, 0040e6b0, 00411e70 | pin test `excluded_sl12_types_are_not_claimed` :9141 |
| SL3 child-key types 56/58/82 | 617, 618, 619, 646, 647, 648 | 00413c60, 00413d10, 00413dc0, 00417100, 00417150, 004171a0 | pin test `child_key_rows_are_not_claimed` :11894 (no table carries 56/58/82; payload_dword_at(0x10)=None) |
| SL6 keyed types 101/102 | 623, 624, 625, 626 | 00414150, 00414220, 004142f0, 004143c0 | `keyed_flag` = 0 hits in the whole tree (REHOME-SL6: no keyed_flag_* surface created) |
| BESPOKE-1 type-80 +0xC byte getter | 353 | 0040bc00 | payload_byte_at has NO ExtraDataValue50 @0xC arm (only @0xD, extra_data.rs:2547); byte_field_or called only as (80, 0xD). Note: field_0c storage now exists for the 0x50 *setter* rows, but L353's getter projection was never implemented or claimed |
| BESPOKE-2 type-83 +0x14 byte bit | 408 | 0040cb10 | no payload_byte_at arm for type 0x53 at any offset; no byte_bit_or_zero(83, …) anywhere |
| BESPOKE-3 type-27 (570), type-123 (578, 580) | 570, 578, 580 | 00411b50, 00411ee0, 00411f20 | ExtraRunOncePacks { packs: Vec<(FormRef, u8)> } holds handles only — no pointee storage; ExtraRoomData inline (room.payload_dword_at(0xC)=None, pinned :9141 test) |
| BESPOKE-4 type-10 (561), type-58 chain (571) | 561, 571 | 00411790, 00411b90 | ExtraDataValue10 { value } only (+0xC word, :1762); ExtraDataValue3A { value } only (:2013) — no +0x10/+0x14 or chain storage |

## INT-credited figure — independent verdict
- By ancestry/content measurement, **5,903** flipped rows have their implementation in
  int6 @ 6a0fa42. Of these, the INT rounds' contained chain credits **5,687** (corrected:
  5,459 INT-32 → +5 INT-33 → +60 INT-35 → +6 INT-36 → +50 INT-37 → +54 INT-38 → +53 INT-39);
  the remaining **216** are present but were never INT-credited (the PRESENCE-216 finding).
- Coordinator's 5,682 understates INT-credited by exactly 5 (the phantom N4-C/N4-F swap above).

## Bottom line for the coordinator
- Use **INT-credited 5,687 / presence-verified 5,903 / absent 33** (all S001 model-wait, named above).
- The Window-69 identity should read 5,634 + 53 + 216 + 33 = 5,936 ✓ with INT-39 counted at +53.
