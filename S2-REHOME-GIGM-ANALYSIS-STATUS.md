# S2-REHOME-GIGM-ANALYSIS — Status

Lane: S2-REHOME-GIGM-ANALYSIS (VM read-only analysis, no code / no flips / no ledger edits)
Started: 2026-12-05 17:20 JST

## Scope
Determine, for the 30 ledger-S001 rows of the G-I…G-M slice (implemented on the w27
BsExtraData model @ 5395d44, flipped on that basis), which rows can be RE-HOMED onto the
integration tree's (int6) BsExtraData model @ 23d1ba9, and exactly what the re-home
implementation must do per row.

Rows (30):
- G-I triple copy-out — ledger-S001 lines 297–302 (6 rows)
- G-J set-or-create triple — lines 534–539 (6 rows)
- G-K1 type-only ctors — lines 716–719, 796, 810 (6 rows)
- G-L direct cast-compares — lines 746, 748, 751, 753, 757, 792 (6 rows)
- G-M 3-arg ctors — lines 778–783 (6 rows)

## Method
1. Fetch int6 extra_data.rs @ 23d1ba9 (A:\Project\openfo3-int6 via ssh-pc.sh) and w27
   extra_data.rs @ 5395d44 (A:\Project\openfo3-s2-w27); verify blob identity via git blob
   SHA-1 / LF-normalized hash.
2. Read precedents (GA / GBGC / GDE-GFG / GH re-home analyses) for method + known int6-model
   facts; read GI-GM implementation record + RA record (canon element tables).
3. Per row: RE-HOME (int6 model already expresses the canon trace, or via a named additive
   seam — name, signature, semantics, composition from existing int6 projections) or
   STAY-W27 with the concrete model-shape-divergence reason.
4. Spot-verify seam-critical canon bodies in the real exe
   (playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5) where the RA record
   is ambiguous.
5. Watch items: G-J found + id==-1 -> remove-found seam + byte write at +0x10 preserving
   DWORD 1's upper bytes; G-L NO-base-compare shape vs G-H's 3-step form; G-I absent
   defaults (-1, 0, 0); G-M double-store (-1 then arg).

## Stages
- [x] Stage 0: status file + precedent/impl/RA records read
- [x] Stage 1: both extra_data.rs models fetched + blob-verified
- [x] Stage 2: per-row disposition drafted (30 rows)
- [x] Stage 3: seam-critical canon spot-verification — NOT NEEDED: the RA record
      (S2-RA-GEN-S001-GI-GM, PASS 30/30, element-level capstone vs the real exe) leaves no
      seam-critical ambiguity; every seam below stands on RA-verified canon elements plus
      the audited int6 file itself. No new exe work was required.
- [x] Stage 4: final disposition table + seams-to-add list + adjudication questions written

## Log
- 17:20 lane started; status file created.
- Both models fetched and blob-verified (see §Sources). Census of int6 @ 23d1ba9 computed
  over the audited file (type_id arms, struct shapes, projection arms, ctor census).

---

# DELIVERABLE

## VERDICT: RE-HOME 27 of 30 rows; 3 STAY-W27 — all three are the type-131 rows
- G-I: 5/6 re-home (line 300, type 131, STAYS). G-J: 5/6 (line 536, type 131, STAYS).
- G-K1: 6/6 re-home. G-L: 6/6 re-home. G-M: 5/6 (line 781, type 131, STAYS).
- The type-131 block is a single model-shape divergence: int6's `ExtraWeaponIdleSound`
  variant stores ONLY the +0xC dword (`sound_handle: u32`); canon's payload for this class
  is the full triple (+0xC dword, +0x10 byte, +0x14 dword, 24-byte entry). The byte and the
  second dword have no storage on int6, and extending the variant is NOT additive (it
  changes `ExtraWeaponIdleSound::new`'s arity and the derived `is_not_equal` compare that
  existing flipped rows of this type stand on). Same exclusion class as GA's pointer rows
  and G-D's 84/132: the state the trace reads/writes has no counterpart slot in this
  representation. See seam S-131 and adjudication question Q-A.
- Everything else is additive: 2 new triple variants (types 125, 138 — mirror images of the
  triple variants int6 ALREADY carries for types 79/134/135), 1 new `payload_dword_at` arm
  (type 30), one triple read/write projection pair, the G-L direct helper (the G-H helpers
  already on int6 are NOT reused — different trace), 11 ctor wrappers, 5+5 list wrappers.
  No existing int6 body is modified.

## Sources read (exact) + identity proofs
Records: S2-GEN-S001-GI-GM-STATUS.md (impl @ 5395d44, 30 rows, 19 tests, 65/65 scoped);
S2-RA-GEN-S001-GI-GM-STATUS.md (independent re-audit, PASS 30/30, all elements exe-verified);
S2-REHOME-GH-ANALYSIS-STATUS.md; S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md (method + int6
primitive contracts); GA/GBGC facts as carried in the brief.
Code (identity proven by git blob SHA-1, recomputed locally after LF normalisation AND
cross-checked on PC via `git rev-parse <commit>:...extra_data.rs`):
- int6 extra_data.rs @ 23d1ba9abe8be21a817aeba10851441fa323796c — blob
  3bfde4f2c5c4f7240d395347d5e67cad55b6a3a3 (MATCH). Local copy:
  step2-scratch-rehome-gigm-analysis/int6-23d1ba9-extra_data.rs (6,754 lines).
  NOTE: this base is NEWER than the f28e94b the earlier analyses audited — it already
  contains the GDE-GFG re-home (`payload_dword_mut`, `set_payload_dword_at`,
  `remove_found_entry` at :5062) and the G-H re-home (`payload_float_at`, `cast_to_kind`,
  `base_differs`, `differs_from_kind_dword/float` + 14 wrappers). File carries 56 tests.
- w27 extra_data.rs @ 5395d449ece9a8423b63f1de646b1526e0acbbff — blob
  1a7116a015d8432e4fa9c512d5f744239b391513 (MATCH). Local copy:
  step2-scratch-rehome-gigm-analysis/w27-5395d44-extra_data.rs (2,881 lines).

### The int6 primitives this re-home stands on (all re-read in the audited @23d1ba9 file)
- `get_by_type` (:262) / `get_by_type_mut` (:276) — GA-proven 0x40a4c0 contract
  (has_type gate → dead cache → first-match scan).
- `add` (:239) — whole 0x40a320: prepend set {0x0C,0x0D,0x0E,0x15,0x2B} via insert(0),
  all other types push (tail), presence set post-link. NONE of the six triple types
  (79/125/131/134/135/138) is in the prepend set — RA-GI-GM independently decoded canon's
  add for exactly these types as TAIL. So int6 `add` IS w27's `add_entry_at_tail` for
  every G-J create path; no tail seam is needed.
- `remove_found_entry` (:5062, landed with the GDE-GFG re-home) — gated lookup →
  first-match `remove_entry` → presence clear read from the removed entry. This is
  exactly RA-GI-GM's verified composition for canon's remove-by-entry callee 0x40ecb0
  (the G-J found + id==-1 path, flag 1). The G-J remove seam ALREADY EXISTS on int6.
- `cast_to_kind` (:2393) — GH-landed, identical to w27's. `base_differs` (:2404) exists
  but must NOT be called by the G-L helper (see §G-L).
- Presence: `presence: [u8; 0x12]` (18 bytes) with the <0x12 guard in `has_type`/
  `mark_type`. Widest type in this slice is 138 → flag byte 17, the LAST byte int6
  stores — it fits exactly; all G-J/G-I flag traffic for the six triple types goes
  through these proven paths. The 18-vs-21 width remains latent debt for save/load
  rows only (carried seam, NON-BLOCKING here).

### Per-type int6 basis for the triple kinds (census over the audited file)
| type | canon kind | int6 variant | shape |
|---|---|---|---|
| 79 (0x4F) | ExtraSound | `ExtraTriple4F` (:981) | { value: i32, flag: u8, extra: i32 } + `::new(value, flag, extra)` — FULL triple ✓ |
| 125 (0x7D) | ExtraCreatureAwakeSound | **NONE** (no 0x7D anywhere in the file) | new variant required (N1) |
| 138 (0x8A) | ExtraCreatureMovementSound | **NONE** (no 0x8A anywhere in the file) | new variant required (N1) |
| 131 (0x83) | ExtraWeaponIdleSound | `ExtraWeaponIdleSound` (:1258) | { sound_handle: u32 } ONLY — +0x10 byte and +0x14 dword have NO storage ✗ |
| 134 (0x86) | ExtraWeaponAttackSound | `ExtraTriple86` (:1278) | full triple ✓ |
| 135 (0x87) | ExtraActivateLoopSound | `ExtraTriple87` (:1290) | full triple ✓ |

The three existing triple structs are field-for-field identical, derive
(Clone, Debug, Default, PartialEq), carry `is_not_equal` arms (`a != b`), typed getters
(`get_extra_triple4_f` etc.) — the pattern N1 copies for 125/138. Their doc comments
already describe this slice's canon behaviour ("ctor installs (value, flag, extra); the
out-param getter defaults to (-1, 0, 0)") from sibling rows flipped earlier.

---

## Per-row disposition table (30)

Classes: A = wrapper(s) over existing int6 basis, no model change; B = needs a seam from
the seams-to-add list (§Seams-to-add, cited per row); X = STAYS-W27.

### G-I — triple copy-out (lookup → (+0xC dword, +0x10 BYTE, +0x14 dword); absent → (-1, 0, 0))
Canon (RA-verified): found path copies in the order dword, byte, dword; the byte is the
LOW byte of DWORD 1 only. Vehicle: list wrapper `triple_for_type_<T>` over a private
`triple_or_default` (get_by_type → entry.triple(), None → { id: -1, flag: 0, value: 0 }),
with the new entry projection `ExtraData::triple()` (N3).

| line | VA | type | disp. | int6 basis / seam |
|---|---|---|---|---|
| 297 | 0x0040ad40 | 79 | RE-HOME (B) | ExtraTriple4F ✓; seams N2, N3, N5 |
| 298 | 0x0040ad80 | 125 | RE-HOME (B) | NEW variant (N1) + N2, N3, N5 |
| 299 | 0x0040adc0 | 138 | RE-HOME (B) | NEW variant (N1) + N2, N3, N5 |
| 300 | 0x0040ae00 | 131 | **STAY-W27** | ExtraWeaponIdleSound holds only +0xC; byte@+0x10 and dword@+0x14 unrepresentable (S-131) |
| 301 | 0x0040ae40 | 134 | RE-HOME (B) | ExtraTriple86 ✓; seams N2, N3, N5 |
| 302 | 0x0040ae80 | 135 | RE-HOME (B) | ExtraTriple87 ✓; seams N2, N3, N5 |

### G-J — set-or-create triple (lookup; found + id==-1 → remove-found; found else → write
triple in place; absent + id!=-1 → G-M ctor + tail-add; absent + id==-1 → nothing)
Vehicle: list wrapper `set_or_remove_triple_for_type_<T>` over a private
`set_or_remove_triple` (N6) composed ENTIRELY from existing int6 primitives plus N4:
found → `remove_found_entry` (existing, :5062) on the sentinel, else
`get_by_type_mut` → `set_triple` (N4); absent-valid → the row's own G-M ctor (N7) →
`add` (tail for these types, proven above). The byte write at +0x10: on int6 the flag is
a standalone `u8` field, so canon's "write 1 byte, preserve DWORD 1's upper 3 bytes" is
satisfied VACUOUSLY — the upper bytes are not stored at all, and no audited reader of
these types reads them (G-I reads only the low byte; RA-GI-GM seam judgement carried).
The w27 in-place test's dword-level assertion (0x12345600 + 0xAB → 0x123456AB) is
adapted, not ported literally (see §Test plan).

| line | VA | type | disp. | int6 basis / seam |
|---|---|---|---|---|
| 534 | 0x004103e0 | 125 | RE-HOME (B) | NEW variant (N1) + N4, N6, N7 (ctor 125) |
| 535 | 0x004104d0 | 138 | RE-HOME (B) | NEW variant (N1) + N4, N6, N7 (ctor 138) |
| 536 | 0x004105c0 | 131 | **STAY-W27** | S-131: found-path write of byte@+0x10 / dword@+0x14 and create-path ctor both need the missing storage |
| 537 | 0x004106b0 | 134 | RE-HOME (B) | ExtraTriple86 ✓; N4, N6, N7 (ctor 134) |
| 538 | 0x004107a0 | 135 | RE-HOME (B) | ExtraTriple87 ✓; N4, N6, N7 (ctor 135) |
| 539 | 0x00410890 | 79 | RE-HOME (B) | ExtraTriple4F ✓; N4, N6, N7 (ctor 79) |

### G-K1 — type-only ctors (3 stores ONLY: vtable, type byte @+0x4, next=0 @+0x8; NO call,
NO payload store — payload represented as zero, the established unwritten-payload convention)
Vehicle: `ExtraData::new_for_type_<T>()` wrappers (GBGC ctor pattern). All six variants
already exist on int6; none of the six `new_for_type_<T>` names exists yet (ctor census:
no-arg ctors present for 3,5,9,11,18,20,59,61,66,68,73,81,85,98,99,103,116,130,137,140 —
none of 22/23/24/31/62/128). No new variants, no projection changes.

| line | VA | type | canon kind | disp. | int6 basis (N8) |
|---|---|---|---|---|---|
| 716 | 0x0041d670 | 31 | ExtraGhost | RE-HOME (B) | variant `ExtraEnableParent` — UNIT struct (:694); NAME SEAM S-K1: int6 names type 0x1F "ExtraEnableParent" while canon RTTI is ExtraGhost (canon's ExtraEnableParent is type 55/0x37, where int6 has `ExtraEnableParentRef`). Key by TYPE BYTE; do NOT rename (existing getters `get_extra_enable_parent` and flipped rows cite the name) |
| 717 | 0x0041d690 | 22 | ExtraWorn | RE-HOME (B) | variant `ExtraWorn` — UNIT struct (:606) |
| 718 | 0x0041d6b0 | 23 | ExtraWornLeft | RE-HOME (B) | variant `ExtraWornLeft` — UNIT struct (:611) |
| 719 | 0x0041d6d0 | 62 | ExtraCannotWear | RE-HOME (B) | variant `ExtraDataValue3E` { value: u32 } — ctor = `ExtraDataValue3E::new(0)` (zero-payload convention; name differs from RTTI, key by byte) |
| 796 | 0x0041eaf0 | 128 | ExtraIgnoredBySandbox | RE-HOME (B) | variant `ExtraIgnoredBySandbox` — UNIT struct (:1243) |
| 810 | 0x0041f010 | 24 | ExtraPackageStartLocation | RE-HOME (B) | variant `ExtraPackageStartLocation` { location: FormRef, position: [f32;3], z_angle: f32 } — ctor = `::new(0, [0.0; 3], 0.0)` (every field zero = the unwritten-payload convention; float zeros are dword-0 bit patterns) |

### G-L — direct cast-compare (cast of `other` to kind; null → true; else
cast.+0xC dword != this.+0xC dword, full 32-bit setne; **NO base-compare call**)
This is a GENUINELY DIFFERENT seam from G-H's: int6's landed `differs_from_kind_dword`
runs cast → base → payload, and reusing it would change the trace observably — a receiver
whose own type byte differs from the kind returns DIFFERS under G-H's shape but can
return EQUAL under canon G-L (payloads equal). The re-home therefore adds a NEW private
helper `differs_from_kind_dword_direct` (N9) = w27's helper verbatim in shape: existing
`cast_to_kind` → `payload_dword_at(0xC)` comparison of self vs cast result, NOTHING else.
It must NOT call `base_differs` and must NOT delegate to `is_not_equal` (same
non-delegation argument as GH Q3, strengthened: here even the receiver-type-differs case
with equal payloads must return false). All six kinds are leaf classes (RA-verified ctor
stores), so the GH S1 cast modelling carries unchanged. Wrappers are entry methods on
`ExtraData` with w27's names — verified no collisions with int6's 14 existing
`differs_from_*` wrappers.

| line | VA | type | canon kind | disp. | int6 basis |
|---|---|---|---|---|---|
| 746 | 0x0041dd80 | 59 | ExtraRandomTeleportMarker | RE-HOME (B) | `ExtraDataValue3B` { value: u32 } — `payload_dword_at` 0xC arm EXISTS |
| 748 | 0x0041dde0 | 81 | ExtraLinkedRef | RE-HOME (B) | `ExtraDataValue51` { data: u32 } — arm EXISTS |
| 751 | 0x0041de60 | 60 | ExtraMerchantContainer | RE-HOME (B) | `ExtraDataValue3C` { value: i32 } — arm EXISTS (`as u32`) |
| 753 | 0x0041dec0 | 30 | ExtraLevCreaModifier | RE-HOME (B) | `ExtraDataValue1E` { data: i32 } — **NO arm today** → ONE new arm (N9b): `ExtraData::ExtraDataValue1E(v) if byte_offset == 0xC => Some(v.data as u32)` |
| 757 | 0x0041df80 | 63 | ExtraPoison | RE-HOME (B) | `ExtraPoison` { poison: FormRef } — arm EXISTS |
| 792 | 0x0041e9f0 | 107 | ExtraPrimitive | RE-HOME (B) | `ExtraPrimitive` { primitive: u32 } — arm EXISTS |

### G-M — 3-arg ctors ((dword, byte, dword) → +0xC, +0x10 byte, +0x14; +0xC stored TWICE:
constant -1, then arg1 — net = arg1, intermediate unobservable, RA-confirmed; ret 0xC)
Vehicle: `ExtraData::new_for_type_<T>(id: i32, flag: u8, value: u32)` with w27's exact
signature, body = the variant struct's existing `::new(id, flag, value as i32)`. The
double-store is modelled as the single net store, exactly as w27 did (no read intervenes;
NOT a divergence). Canon's byte store leaves +0x11..+0x13 as allocator memory; int6's
standalone `flag: u8` stores nothing there — unobservable through every audited reader
(RA-GI-GM seam note carried).

| line | VA | type | disp. | int6 basis (N7) |
|---|---|---|---|---|
| 778 | 0x0041e420 | 79 | RE-HOME (B) | `ExtraTriple4F::new` exists |
| 779 | 0x0041e450 | 125 | RE-HOME (B) | NEW variant (N1) provides `ExtraTriple7D::new` |
| 780 | 0x0041e480 | 138 | RE-HOME (B) | NEW variant (N1) provides `ExtraTriple8A::new` |
| 781 | 0x0041e4b0 | 131 | **STAY-W27** | S-131: ctor must install flag + extra; variant has no fields for them |
| 782 | 0x0041e4e0 | 134 | RE-HOME (B) | `ExtraTriple86::new` exists |
| 783 | 0x0041e510 | 135 | RE-HOME (B) | `ExtraTriple87::new` exists |

STAYS-W27 rows: **lines 300, 536, 781 (all type 131)** — flips remain on the w27 basis
5395d449ece9a8423b63f1de646b1526e0acbbff.

---

## Seams-to-add (complete list — the impl lane needs no further analysis)
Base: int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c (file blob 3bfde4f2…). ONE file
changes: crates/fo3_gamebryo_core/src/extra_data.rs. All items additive; no existing body
is modified except the single match-arm insertion in N9b (same class as GH's type-35 arm).

- **N1 — Two new triple variants, types 0x7D (125) and 0x8A (138).** Exact mirrors of
  `ExtraTriple4F` (:981–989): `pub struct ExtraTriple7D { pub value: i32, pub flag: u8,
  pub extra: i32 }` with `#[derive(Clone, Debug, Default, PartialEq)]` and
  `pub fn new(value: i32, flag: u8, extra: i32) -> Self`; same for `ExtraTriple8A`.
  Plus, per variant: enum arm in `ExtraData`, `type_id()` arm (0x7D / 0x8A),
  `is_not_equal` arm `(ExtraData::ExtraTriple7D(a), ExtraData::ExtraTriple7D(b)) => a != b`,
  typed getters on ExtraDataList in the `get_extra_triple4_f` pattern:
  `get_extra_triple7_d` / `get_extra_triple7_d_mut` (match on `get_by_type(0x7D)`),
  `get_extra_triple8_a` / `get_extra_triple8_a_mut` (0x8A). Doc comments in the sibling
  style, keyed by type byte (canon names: ExtraCreatureAwakeSound /
  ExtraCreatureMovementSound — record them in the doc comment as the 4F/86/87 comments do,
  but the Rust identifiers follow the established ExtraTriple<HEX> scheme).
- **N2 — `ExtraDataTriple` value struct** (module level, copy of w27's definition):
  `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct ExtraDataTriple {
  pub id: i32, pub flag: u8, pub value: u32 }` — id is the +0xC dword (signed vehicle,
  sentinel -1), flag the +0x10 byte, value the +0x14 dword.
- **N3 — Entry read projection** on `ExtraData`:
  `pub fn triple(&self) -> Option<ExtraDataTriple>` — arms for ExtraTriple4F /
  ExtraTriple7D / ExtraTriple86 / ExtraTriple87 / ExtraTriple8A, each
  `Some(ExtraDataTriple { id: v.value, flag: v.flag, value: v.extra as u32 })`;
  `_ => None`. (Option is the typed-model adaptation of w27's total `triple()`; on every
  reachable G-I/G-J state the entry was found BY the row's type, so the arm is Some by
  construction — the same reachability invariant as GH Q1.)
  Do NOT arm `payload_dword_at` at 0x10 for the triple variants: the word at +0x10 is not
  a dword field in this representation (only its low byte is stored), and the projection's
  own contract returns None for such words. (Arming 0xC/0x14 there is also unnecessary —
  no row in this slice reads the triple through the dword projection; leave it unarmed so
  no existing reader position changes.)
- **N4 — Entry write projection** on `ExtraData`:
  `pub fn set_triple(&mut self, triple: ExtraDataTriple) -> bool` — arms for the same 5
  variants: `v.value = triple.id; v.flag = triple.flag; v.extra = triple.value as i32;
  true`; `_ => false`. The flag assignment IS the canon byte store at +0x10 (see §G-J on
  the vacuous upper-byte preservation). Reachable callers always hold a triple variant,
  so the bool is unbranched-on, mirroring `set_payload_dword_at`'s contract.
- **N5 — G-I list wrappers** on `ExtraDataList`: private
  `fn triple_or_default(&self, data_type: u8) -> ExtraDataTriple`
  { `match self.get_by_type(data_type) { Some(e) => e.triple().unwrap_or(default), None =>
  ExtraDataTriple { id: -1, flag: 0, value: 0 } }` } — the unwrap_or is unreachable on a
  found entry of a triple type (N3 invariant) and exists only to keep the helper total;
  plus FIVE wrappers `pub fn triple_for_type_<T>(&self) -> ExtraDataTriple` for
  T ∈ {79, 125, 138, 134, 135}. NO wrapper for 131.
- **N6 — G-J list helper + wrappers** on `ExtraDataList`: private
  `fn set_or_remove_triple(&mut self, data_type: u8, triple: ExtraDataTriple,
  construct: fn(i32, u8, u32) -> ExtraData)` with w27's exact control flow, int6
  primitives substituted 1:1:
  ```
  if self.get_by_type(data_type).is_some() {
      if triple.id == -1 { self.remove_found_entry(data_type); return; }
      let entry = self.get_by_type_mut(data_type).unwrap();
      entry.set_triple(triple);
      return;
  }
  if triple.id != -1 {
      self.add(construct(triple.id, triple.flag, triple.value));
  }
  ```
  (`remove_found_entry` and `add` are the existing int6 bodies cited above; `add` is
  canon's tail branch for all five types.) Plus FIVE wrappers
  `pub fn set_or_remove_triple_for_type_<T>(&mut self, triple: ExtraDataTriple)` for
  T ∈ {79, 125, 138, 134, 135}, each passing `ExtraData::new_for_type_<T>` as construct.
  NO wrapper for 131.
- **N7 — G-M ctor wrappers** on `ExtraData`:
  `pub fn new_for_type_<T>(id: i32, flag: u8, value: u32) -> Self` for
  T ∈ {79, 125, 138, 134, 135}, body
  `ExtraData::ExtraTriple<HEX>(ExtraTriple<HEX>::new(id, flag, value as i32))`.
  NO `new_for_type_131`.
- **N8 — G-K1 ctor wrappers** on `ExtraData` (all `pub fn new_for_type_<T>() -> Self`):
  22 → `ExtraData::ExtraWorn(ExtraWorn)`; 23 → `ExtraData::ExtraWornLeft(ExtraWornLeft)`;
  31 → `ExtraData::ExtraEnableParent(ExtraEnableParent)` (S-K1 name seam — key by byte);
  62 → `ExtraData::ExtraDataValue3E(ExtraDataValue3E::new(0))`;
  128 → `ExtraData::ExtraIgnoredBySandbox(ExtraIgnoredBySandbox)`;
  24 → `ExtraData::ExtraPackageStartLocation(ExtraPackageStartLocation::new(0, [0.0; 3], 0.0))`.
- **N9 — G-L direct compare** on `ExtraData`: private helper
  `fn differs_from_kind_dword_direct(&self, other: Option<&ExtraData>, kind_type: u8) -> bool`
  { `let cast = match Self::cast_to_kind(other, kind_type) { Some(e) => e, None => return
  true }; self.payload_dword_at(0xC) != cast.payload_dword_at(0xC)` } — NO base_differs
  call, NO is_not_equal delegation. Plus SIX wrappers with w27's names:
  `differs_from_random_teleport_marker` (59), `differs_from_linked_ref` (81),
  `differs_from_merchant_container` (60), `differs_from_levelled_creature_modifier` (30),
  `differs_from_poison` (63), `differs_from_primitive` (107).
- **N9b — ONE new `payload_dword_at` arm**: `ExtraData::ExtraDataValue1E(v) if
  byte_offset == 0xC => Some(v.data as u32)` (type 30; the pattern of the existing
  ExtraDataValue3C / ExtraDataValue70 i32 arms). No other projection changes. Adding this
  arm changes `payload_dword_at` results for type 30 from None to Some — no flipped row
  reads type 30 through the projection today (type 30's existing int6 surface is the typed
  getter pair only); the fresh RA re-confirms the no-reader position, as in GH/GDE-GFG.

## Test plan
New module `gi_gj_gk1_gl_gm_rehome_tests` in int6's extra_data.rs. Port w27 @5395d44's 19
slice tests with the triple tables cut from 6 types to 5 (131 removed) and these
adaptations:
- Ported as-is in shape (19 → 19, tables resized): type_only_ctor_table_covers_every_row;
  every_type_only_ctor_sets_only_type_and_empty_link (adapted: assert type_id + the
  zero-payload convention per variant — units carry nothing, type 62 value == 0, type 24
  location == 0 / position == [0.0;3] / z_angle == 0.0); triple_ctor_table_covers_every_row;
  every_triple_ctor_stores_all_three_elements; triple_ctor_preserves_negative_id_bit_pattern;
  triple_read_table_covers_every_row; every_triple_read_copies_planted_elements (planted
  DWORD-1 byte discrimination becomes: plant flag = 0xDD via the variant, read back 0xDD);
  every_triple_read_returns_default_when_absent (incl. wrong-type-present case);
  triple_set_table_covers_every_row; every_triple_set_creates_at_tail_when_absent;
  every_triple_set_with_sentinel_creates_nothing_when_absent;
  every_triple_set_updates_present_entry_in_place (**adapted**: w27's upper-byte assertion
  0x12345600+0xAB→0x123456AB has no dword-1 state on int6 — assert instead that setting
  changes id/flag/value to the new triple AND that a second set with a different flag
  leaves id/value untouched; the byte-width pin is carried by the read test's 0xDD plant);
  every_triple_set_with_sentinel_removes_present_entry; triple_set_then_read_round_trips_
  through_the_list; direct_compare_table_covers_every_row;
  every_direct_compare_matches_on_equal_payload; every_direct_compare_differs_on_
  unequal_payload; every_direct_compare_differs_when_cast_fails;
  every_direct_compare_ignores_receiver_type (**the discriminating pin** — plant the
  receiver as an existing non-kind variant, e.g. ExtraCount type 36, per the GH test-4
  adaptation since int6 has no synthetic 0x7E variant; under a G-H-shaped or
  is_not_equal-delegating implementation this test FAILS).
- New pins the re-home itself needs (4):
  20. `new_triple_variants_round_trip_through_list_paths` — types 125/138: construct via
      new_for_type_<T> → add → get_by_type present, type_id correct → triple() returns the
      planted elements → set_or_remove sentinel removes → absent + flag cleared.
  21. `lev_crea_payload_dword_projects_through_new_arm` — ExtraDataValue1E::new(-1)
      `payload_dword_at(0xC) == Some(0xFFFF_FFFF)`; ::new(0x09AB_CDEF as i32) →
      Some(0x89AB_CDEF) (pins N9b incl. MSB sign round-trip, GH test-12 pattern).
  22. `excluded_triple_type_131_is_not_claimed` — structural pin (GDE-GFG test-22
      pattern): EXCLUDED_TRIPLE_TYPES = {131} disjoint from the triple read/set/ctor
      tables, which between them contain exactly {79, 125, 134, 135, 138}.
  23. `triple_projection_is_none_for_non_triple_variants` — `triple()` == None and
      `set_triple(..)` == false for a non-triple variant (e.g. ExtraCount) and for
      ExtraWeaponIdleSound (pins that the 131 variant was NOT silently armed).
Expected totals: fo3_gamebryo_core scoped run = baseline at the impl base (the file
carries 56 tests @ 23d1ba9; the impl lane records the crate baseline before editing) +
23 new tests, 0 failed.

### Fresh RA scope (required before flips re-point)
Re-derive the 30 rows' (type, shape) from the exe (RA-GI-GM's tables are expected values,
not inherited proof — incl. the G-L no-base-compare ruling and the G-M double-store);
element-audit: the two new variants' type bytes and field order against ExtraTriple4F's
audited shape; the N3/N4 arms against the five variants' fields; the N6 composition
against 0x40ecb0 + the tail branch of 0x40a320 for the five types; the six N8
constructions against the K1 zero-payload convention (mandatory: type 31's variant is the
unit at 0x1F despite its name — S-K1; type 24's all-zero field construction); the N9
helper for the ABSENCE of the base-compare step (the slice's defining trace difference);
the N9b arm; and the no-existing-reader re-confirmation for type 30.

## Flip re-point statement (verbatim, for the future re-point batch)
"The 27 rows listed in S2-REHOME-GIGM-ANALYSIS-STATUS.md (ledger-S001 G-I lines 297, 298,
299, 301, 302; G-J lines 534, 535, 537, 538, 539; G-K1 lines 716, 717, 718, 719, 796, 810;
G-L lines 746, 748, 751, 753, 757, 792; G-M lines 778, 779, 780, 782, 783) now stand on
commit <REHOME-GIGM commit> (branch <impl branch>, based on int6
23d1ba9abe8be21a817aeba10851441fa323796c), with evidence chain
S2-REHOME-GIGM-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) +
<CK status> + <batch status> (PC snapshot build/test PASS), superseding commit
5395d449ece9a8423b63f1de646b1526e0acbbff on port/s2-w27 as the evidence basis for those
27 rows. Ledger-S001 lines 300, 536 and 781 (type 131) are NOT re-pointed — their flips
remain on the w27 basis (5395d44), the exclusion justified in this analysis (S-131).
No ledger edits were made by the analysis lane."

## Seams
- **S-131 Type 131 (ExtraWeaponIdleSound) storage divergence — the slice's only
  exclusion.** Canon payload = (dword @+0xC, byte @+0x10, dword @+0x14); int6's variant
  stores only `sound_handle: u32` (the +0xC word). G-I 300 reads all three elements, G-J
  536 writes all three (found path) and constructs with all three (create path), G-M 781
  constructs with all three — none is expressible. Extending the variant with flag/extra
  fields is a model change, not an additive seam: it changes `ExtraWeaponIdleSound::new`'s
  arity and widens the derived `PartialEq` behind its `is_not_equal` arm, disturbing the
  evidence of whichever int6 rows already flipped this type on the single-dword shape.
  A re-home lane may not do that unilaterally → STAY-W27 + Q-A below. NON-BLOCKING for
  the other 27 rows.
- **S-K1 Variant-name ≠ canon-kind-name for type 31 (naming debt, GH S3 class).** Canon
  RTTI type 31 = ExtraGhost; int6's 0x1F variant is the unit struct `ExtraEnableParent`
  (canon's ExtraEnableParent is type 55, modelled on int6 as `ExtraEnableParentRef` at
  0x37). Every observable (type byte 0x1F, unit payload, is_not_equal constant false)
  matches; only the identifier differs. Do NOT rename; key everything by type byte.
  Same class: type 62's variant is `ExtraDataValue3E`, not "ExtraCannotWear".
  NON-BLOCKING; RA re-verifies by type byte.
- **S-TRIPLE-BYTE DWORD-1 upper bytes unmodelled (carried from RA-GI-GM).** Canon stores
  a full DWORD 1 whose upper 3 bytes the G-J byte write preserves and the G-M byte store
  leaves as allocator memory; int6 stores only the byte (`flag: u8`). Every audited
  reader of these types (G-I, and the triple projection itself) reads only the low byte,
  so no trace in this slice distinguishes the models. If a future save/load row reads
  DWORD 1 in full for a sound type, it will face this gap then — recorded, not solved
  here. NON-BLOCKING.
- **S-GM-DOUBLE G-M's +0xC double-store (-1 then arg1).** Intermediate store unobservable
  (no intervening read; RA-confirmed); modelled as the single net store via ::new,
  exactly as w27 modelled it. NON-BLOCKING (not a divergence).
- **S-CAST Cast = exact type-byte equality (carried, GH S1).** All 14 cast/ctor kinds in
  G-L are leaf classes; int6's closed enum makes a derived-class argument inexpressible;
  census proves one variant per type byte for all six G-L types. NON-BLOCKING.
- **S-PRESENCE Presence width 18 vs canon 21 (carried, GA Q4).** Widest slice type 138 →
  flag byte 17, the last stored byte — fits exactly, and all flag traffic goes through
  has_type/mark_type whose <0x12 guard matches canon's for every type in this slice.
  The debt remains recorded against future save/load rows only. NON-BLOCKING.
- **S-ALLOC G-J allocation-failure path (carried from RA-GI-GM).** Canon passes a null
  allocation to list-add; Rust construction cannot fail — no modelled counterpart, same
  convention as the G-E slice. NON-BLOCKING.

## Questions for coordinator adjudication
- **Q-A (type 131 — the only open question):** lines 300/536/781 stay on the w27 basis
  under S-131. If the coordinator wants them re-homed later, the required step is a
  MODEL decision, not a re-home seam: extend `ExtraWeaponIdleSound` to the triple shape
  { sound_handle: u32, flag: u8, extra: u32 } (or replace it with an ExtraTriple83),
  which requires re-auditing the existing int6 rows that flipped this type on its
  single-dword shape (its ctor/getter/equality surfaces). This analysis takes no
  position on whether that trade is worth it; it only records that the re-home cannot
  absorb it additively.
- No other adjudication is needed: every other seam is settled by precedent (GBGC variant
  pattern, GH projection-arm pattern, GDE-GFG remove_found_entry composition).

## Implementation plan (for the impl lane — no further design decisions needed)
Base: int6 @ 23d1ba9abe8be21a817aeba10851441fa323796c. New worktree as a LOCAL clone of
A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator
assigns), git identity set immediately. ONE file changes:
crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add the N1 variants (125, 138) with their full surface (struct, ::new, enum arm,
   type_id arm, is_not_equal arm, typed getter pair).
2. Add N2 (ExtraDataTriple), N3 (triple()), N4 (set_triple()).
3. Add N5 (triple_or_default + 5 read wrappers), N6 (set_or_remove_triple + 5 wrappers),
   N7 (5 G-M ctor wrappers), N8 (6 G-K1 ctor wrappers).
4. Add N9b (one payload_dword_at arm, type 30) and N9 (direct helper + 6 wrappers).
   Do NOT modify `differs_from_kind_dword`, `base_differs`, `is_not_equal`, `add`,
   `get_by_type(_mut)`, `remove_found_entry`, or any other existing body. Do NOT create
   any `*_for_type_131` triple/ctor wrapper or arm the triple projections for
   ExtraWeaponIdleSound.
5. Add the `gi_gj_gk1_gl_gm_rehome_tests` module with the 23 tests of the test plan.
6. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private
   CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless; VM flock rule if any VM-side check
   is run). Record the baseline total at 23d1ba9 first; final = baseline + 23, 0 failed.
7. Local commit only, no push, no ledger edits. Then: fresh RA (scope above) → CK →
   batch lane re-points per the statement above (27 rows; lines 300/536/781 stay on
   5395d44).

## Progress
- [x] Early status written; scratch dir created.
- [x] Source records read (GI-GM impl + RA; GH and GDE-GFG re-home analyses for method
      and the int6 primitive contracts).
- [x] int6 @23d1ba9 + w27 @5395d44 code fetched; git blob SHA-1 identity proven for both
      files (PC rev-parse cross-check MATCH on both).
- [x] Census: triple-kind variants (3 full, 1 single-dword, 2 absent), K1 variants (all 6
      present), G-L payload arms (5 present, type 30 missing), ctor census, helper census.
- [x] Per-row disposition complete: RE-HOME 27/30, STAY-W27 3 (type 131: lines 300/536/781).
- [x] Seams-to-add N1–N9b specified; test plan (19 ported/adapted + 4 new pins = 23);
      re-point statement; seams (7, one exclusion + six non-blocking); one adjudication
      question (Q-A, type-131 model extension).
