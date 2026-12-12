# S2-REHOME-SL6-ANALYSIS — STATUS / DELIVERABLE

Lane: S2-REHOME-SL6-ANALYSIS (VM-side, READ-ONLY analysis; no code changes, no ledger edits, no flips, no builds)
Completed: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-rehome-sl6-analysis/

## VERDICT: RE-HOME 4 of 8 rows; 4 STAY-W27 (all of R9)
- R47 triple get ×2 + R48 triple set+get ×2 (type 15) — class A*: int6's `ExtraStartingPosition { rotation: [f32; 3], position: [f32; 3] }` holds EXACTLY the 6 payload dwords (windows 0/1/2 = rotation bits, 3/4/5 = position bits). New surface = 2 private entry helpers (`triple_window` / `set_triple_window`) + 1 private list helper (`get_or_create_entry_for_type_15`) + 4 wrappers, all composed from landed int6 primitives (`get_by_type`, `add`, `get_extra_starting_position_mut`). No new variant, no new projection arm, no existing body modified.
- R9 keyed flag list ×4 (types 102/101) — **STAY-W27**: the keyed list is a variable-length (key, flags) pair SEQUENCE (D-SL6-1). int6's variants for these types are single-dword structs (`ExtraDataValue66 { value: u32 }` / `ExtraDataValue65 { value: u32 }`) whose one dword is already flipped surface (`payload_dword_at` / `payload_dword_mut` @0xC arms; `field_ref_for_type_102/101_at_dword_0`, ledger lines 416/415). A second pair is a caller-supplied argument store with NO slot — the exact class that kept SL-3's R24/R25 child-key rows on w27. Re-homing requires reshaping both variants = a model change outside a re-home's additive-only mandate (§STAY).
- Disclosures: D-SL6-3 (type-15 create-path birth values) — PRESERVED IDENTICALLY on the 4 re-homed rows (§Disclosures). D-SL6-1 / D-SL6-2 — NOT carried over; they remain attached to the w27 basis of the 4 STAY rows only, neither preserved nor re-opened on int6 (the SL-3 model-2 pattern).

## Sources read (exact) + identity proofs
Records: S2-GEN-S001-SL6-STATUS.md (impl @ a865b3e, 8 rows, +459, 140/0 on w27); S2-RA-GEN-S001-SL6-STATUS.md (PASS 8/8; D-SL6-1/2/3 all NON-BLOCKING; weaknesses W-1/W-2/W-3); precedents S2-REHOME-SL3-ANALYSIS-STATUS.md (the child-key STAY discipline this lane applies to R9) and S2-REHOME-SL4-ANALYSIS-STATUS.md (format; the `payload_byte_range` projection over type 15); S2-INT-21-STATUS.md (int6 composition at the new HEAD).
Base measured at dispatch (PC `git log` / `git rev-parse`, this lane): **int6 HEAD = ba5800b6788139501347c110f84dfc5fdc4688bd** — INT-21 HAS LANDED (merge of w39 caps 6a98882 SL3 + 884193f SL4 atop b791dd7). The analysis therefore stands on the post-INT-21 surface directly, not on b791dd7 + a projected w39 lineage; every w39-lineage fact relied on below was re-read in the ba5800b file itself.
Code (identity proven by SHA-256 of the `git archive` tar, computed on PC by Get-FileHash AND locally after scp — equal on both sides):
- int6 extra_data.rs @ ba5800b — tar SHA-256 0aa7a2eb5685ca4c176700d2f130eaff0dab10a8699b442842e1d85f256efa8c. Local copy: scratch/int6-ba5800b-extra_data.rs (10,441 lines, 139 in-file tests = 109 base + 8 sl3_rehome + 22 sl4_rehome ✓ INT-21 multiset).
- w27 extra_data.rs @ a865b3e — tar SHA-256 31a85472801e3cc1064749915941873d750510cafed381b1ee7718664590ab07 == the RA-SL6 lane's recorded fetch hash ✓. Local copy: scratch/w27-a865b3e-extra_data.rs (5,959 lines). All SL-6 helper bodies, wrappers and 9 tests re-read from this file.

### The post-INT-21 int6 surface this re-home stands on (all re-read in the audited file)
- Type 15 (0x0F) variant — VERIFIED by type_id arm (:2039 `ExtraStartingPosition(_) => 0x0F`), not assumed: `ExtraStartingPosition { rotation: [f32; 3], position: [f32; 3] }` (:585). Its own doc: "ctor copies the reference's rotation (at +0xC) and position (at +0x18)" — i.e. rotation occupies payload dwords 0/1/2, position dwords 3/4/5, exactly the R47/R48 window split.
- `payload_byte_range` (:2413, landed with the SL-4 cap, INT-21) — ExtraStartingPosition arm: rotation bits then position bits, LE, CAP 24. **Consistency check requested by the brief: PASS** — the SL-4 projection and the SL-6 windows read the same 6 dwords in the same order; a window read composed from the projection would agree byte-for-byte with the field-direct helpers spec'd in §Seams.
- `get_extra_starting_position` / `get_extra_starting_position_mut` (:3421/:3424) — landed typed accessors over `get_by_type(0x0F)` / `get_by_type_mut(0x0F)`.
- `add` (:239) — whole 0x40a320: prepend set {0x0C, 0x0D, 0x0E, 0x15, 0x2B}, else push. Type 15 = 0x0F is NOT in the set (the 0x15 entry is type byte 21 — see seam S2), so a created type-15 entry lands at the TAIL, matching w27's `add_entry_at_tail` and canon's ADD in helper 0x40af40.
- NO `payload_dword_at` / `set_payload_dword_at` / `payload_float_at` arm for ExtraStartingPosition; NO `new_for_type_15`; NO existing create path for type 15 anywhere (the only `ExtraStartingPosition::new` call outside the struct's own impl is an SL-4 test plant). The create seam is genuinely new (§Seams) and genuinely needed.
- Types 101/102 (0x65/0x66) variants: `ExtraDataValue65 { value: u32 }` (:1181) / `ExtraDataValue66 { value: u32 }` (:1191), type_id arms :2097/:2098. Flipped surface standing on the single dword: `payload_dword_at` @0xC arms (:2257/:2258), `payload_dword_mut` @0xC arms (:2307/:2308), `is_not_equal` arms (:2554/:2555), typed accessors `get_extra_data_value65/66(_mut)` (:3813–:3824), and the flipped field-ref wrappers `field_ref_for_type_101_at_dword_0` / `field_ref_for_type_102_at_dword_0` (:5607/:5612; ledger lines 415/416). NO pair/sequence storage for these types anywhere in the file (`payload_dwords` occurs 0 times; the file's only pair-list field is `ExtraSayTopicInfoOnceADay::pairs: Vec<(FormRef, u32)>` — type 0x73, a different type; see §STAY unblock note).
- Name census: `keyed_flag`, `triple_window`, `keyed_item` occur 0 times on int6 — none of the w27 SL-6 helper/wrapper names collides; module name `sl6_rehome_tests` is free.

---

## Per-row classification table (8)
Class: A* = RE-HOME additive with the new helpers of §Seams (no new variant, no existing body modified). STAY = w27 basis a865b3e remains the rows' evidence basis. D-column: RA-SL6 disclosure attached to the row and the re-home's effect on that judgement.

| line | VA | grp | type (dec/hex) | class | int6 basis / STAY reason | D |
|---|---|---|---|---|---|---|
| 623 | 0x00414150 | R9 | 102 / 0x66 | **STAY** | Keyed pair sequence has no slot in `ExtraDataValue66 { value: u32 }` — §STAY | D-SL6-1, D-SL6-2 — stay on w27 (not formed on int6) |
| 624 | 0x00414220 | R9 | 102 / 0x66 | **STAY** | Same as L623 | D-SL6-1, D-SL6-2 — stay on w27 |
| 625 | 0x004142f0 | R9 | 101 / 0x65 | **STAY** | Same, in `ExtraDataValue65 { value: u32 }` — §STAY | D-SL6-1, D-SL6-2 — stay on w27 |
| 626 | 0x004143c0 | R9 | 101 / 0x65 | **STAY** | Same as L625 (void-return row; the blocker is storage, not the return shape) | D-SL6-1 — stays on w27 |
| 339 | 0x0040b9b0 | R47 | 15 / 0x0F | A* | Variant holds 6 dwords; get window 3/4/5 = `position` bits via NEW `triple_window` + NEW `get_or_create_entry_for_type_15`; create via `add` (tail) of a zeroed variant | D-SL6-3 — preserved identically |
| 340 | 0x0040b9f0 | R47 | 15 / 0x0F | A* | Same; window 0/1/2 = `rotation` bits | D-SL6-3 — preserved identically |
| 341 | 0x0040ba30 | R48 | 15 / 0x0F | A* | Same create seam + NEW `set_triple_window` storing `f32::from_bits` into `position` only; returns the stored value | D-SL6-3 — preserved identically |
| 342 | 0x0040ba70 | R48 | 15 / 0x0F | A* | Same; stores into `rotation` only | D-SL6-3 — preserved identically |

Count check: RE-HOME = 4 (all A*); STAY = 4; total 8 ✓.

## §STAY — the keyed flag list (R9 ×4; lines 623, 624, 625, 626)
Canon (RA-SL6 re-derived): the type-101/102 entry's payload IS a heap node chain — head node inline at entry+0xC, each item a separate 8-byte heap object {key, flags}; the rows walk by key, OR/AND the found item's flags, prepend new keys (0x49fac0), remove a key's pair when its flags reach 0 (0x421d90), and remove the entry when the pair sequence is empty. Multi-pair states are canon-reachable through R9 itself (set two distinct keys). On w27 the sequence lives in the entry's generic `Vec<u32>` payload as (key, flags) pairs — disclosure D-SL6-1, judged NON-BLOCKING there because the vehicle holds every reachable state.
On int6 the vehicle cannot: types 101/102 are single-dword structs (census above) and that dword is already committed — it is the +0xC payload dword read/written by flipped field-ref rows (ledger 415/416) and the landed `payload_dword_at` / `payload_dword_mut` arms. Concretely:
- Appending a second (key, flags) pair is a caller-supplied argument store with no slot — the STRICT line-248 exclusion class, the same ground on which REHOME-SL3-ANALYSIS kept R24/R25 (types 56/58/82, likewise single-dword) on w27.
- A 1-pair-only approximation would silently diverge on canon-reachable 2-key states (R9 builds them; prepend order and the empty-sequence entry-removal predicate are observable through the rows' own returns). Partial-row re-homing is not a precedent-sanctioned disposition.
- The create path does not rescue it: canon creates the entry with an EMPTY head node (two zero dwords at +0xC/+0x10) — int6's variant has no +0x10 dword either, so even the empty-list state's storage differs in width from what the flipped +0xC surfaces presume.
Unblock path (coordinator decision, Q-ADJ-1): give types 101/102 sequence storage — e.g. reshape `ExtraDataValue65` / `ExtraDataValue66` to a pair-list representation (the in-model precedent shape exists: `ExtraSayTopicInfoOnceADay { pairs: Vec<(FormRef, u32)> }`, type 0x73) — a model change touching flipped surface (field-ref lines 415/416, the `payload_dword_at` / `payload_dword_mut` @0xC arms, `is_not_equal`, save/load word surfaces for both types), plus a ruling on what the +0xC dword projections then mean (canonically the head item POINTER — the same pointer-slot question D-SL6-1/D-SL6-2 already circle on w27). That is a separate audited change, not this re-home. All 4 rows keep their flips on the w27 basis a865b3e; no `keyed_flag_*` wrapper is created on int6.

## §Disclosures — preservation statements (for the re-home RA)
- **D-SL6-1 (R9 pair representation in payload_dwords) — NOT CARRIED OVER.** The R9 rows are STAY (§STAY); the representation and its NON-BLOCKING judgement remain attached to the w27 basis only. Nothing on int6 claims the pair model for types 101/102, so there is nothing for the re-home RA to re-judge — and the re-home RA must confirm no int6 surface claims these 4 rows.
- **D-SL6-2 (R9 return modelled as flags; two pointer quirks unobservable — RA verified all 10 call sites reload eax) — NOT CARRIED OVER**, for the same reason: it attaches only to the R9 rows, which stay on w27. The judgement is untouched, neither preserved on int6 nor re-opened.
- **D-SL6-3 (R47/R48 create path: canon ctor 0x41ec50 copies all 6 birth dwords from the reference object — window B via a virtual call on it, window A from its +0x20 fields; the model creates zeroed entries because the reference lives outside the extra-data model) — PRESERVED IDENTICALLY.** The int6 situation is the same in every element: (i) int6's own `ExtraStartingPosition` doc records the same canon fact ("ctor copies the reference's rotation (at +0x0C) and position (at +0x18)") — the external copy is a property of the canon ctor, not of either model; (ii) int6 has NO seam that reads a reference object for type 15 (no `new_for_type_15`, no reference-taking creator — census above), so the re-home's wrappers take the same opaque `_reference: u32` as w27's and the created entry is born zeroed; (iii) the zeroed int6 entry `ExtraStartingPosition::new([0.0; 3], [0.0; 3])` has bit patterns 0x00000000 ×6 — EXACTLY w27's `vec![0; 6]` birth state, dword for dword; (iv) get/set on an EXISTING entry is exact on both models (on int6: field bits via `to_bits` / `from_bits`, a bit-exact round-trip). The modelled item is the same item, with the same scope (birth values only) and the same basis (SL-5 D-SL5-1 external-member precedent). Does NOT re-open.
- **Alloc-failure UB class (carried):** preserved as a class — the R47/R48 rows' canon failure path (0x40af40 returns null, callers deref it) is the same genuine-UB class RA-SL6 confirmed; the model allocator never fails on either basis. The R9 failure paths stay with the STAY rows. Does NOT re-open.
- **RA-SL6 weaknesses:** W-1 (0x420c00 found-branch overwrite untestable from the rows) and W-2 (non-head removal untested) attach to R9 and stay on w27 with their rows — not carried, not re-opened. **W-3 (get-on-create asserted only for window 0) attaches to the re-homed rows and is IMPROVED by the re-home**: the test plan (§Seams) adds a pin asserting BOTH windows of a created entry, closing the asymmetry on the int6 basis. The underlying D-SL6-3 judgement is unchanged (the pin asserts the modelled zeros, as on w27 — by construction it cannot test canon's external copies).

---

## §Seams — complete specification for the implementation lane (RE-HOME rows only)
Base: int6 @ ba5800b (post-INT-21 HEAD, measured at dispatch by this lane; the impl lane re-measures — §Slice plan). ONE file changes: crates/fo3_gamebryo_core/src/extra_data.rs. All additions additive; NO existing body, arm, struct, or test is modified.

### New private helpers on `ExtraData` (field-direct over the variant; `first_dword` ∈ {0, 3} only, as on w27)
```rust
fn triple_window(&self, first_dword: usize) -> [u32; 3] {
    match self {
        ExtraData::ExtraStartingPosition(v) => {
            let fields = if first_dword == 0 { &v.rotation } else { &v.position };
            [fields[0].to_bits(), fields[1].to_bits(), fields[2].to_bits()]
        }
        _ => [0, 0, 0],
    }
}
fn set_triple_window(&mut self, first_dword: usize, value: [u32; 3]) {
    if let ExtraData::ExtraStartingPosition(v) = self {
        let fields = if first_dword == 0 { &mut v.rotation } else { &mut v.position };
        fields[0] = f32::from_bits(value[0]);
        fields[1] = f32::from_bits(value[1]);
        fields[2] = f32::from_bits(value[2]);
    }
}
```
The non-variant fallback arms are unreachable in the rows' composition (the list helper below guarantees a type-15 entry before either is called) and mirror w27's contract shape, where the helpers index a payload the caller has already ensured is a 6-dword type-15 entry; w27's `[0, 0, 0]` on a failed get-or-create is the same fallback the list wrappers keep. Do NOT implement the get half by composing `payload_byte_range` (Q-ADJ-2): one field-direct vehicle for both halves keeps the RA's element audit to a single mapping pin (S-pin 1) and leaves the SL-4 projection's caller set unchanged.

### New private helper on `ExtraDataList` (the 0x40af40 seam, in the form R47/R48 need — by-product, NOT ledger line 308, exactly as on w27)
```rust
fn get_or_create_entry_for_type_15(&mut self, _reference: u32) -> Option<&mut ExtraData> {
    if self.get_by_type(0x0F).is_none() {
        self.add(ExtraData::ExtraStartingPosition(ExtraStartingPosition::new([0.0; 3], [0.0; 3])));
    }
    self.get_by_type_mut(0x0F)
}
```
Plus the two private compositions, w27-shaped: `triple_window_for_type_15(reference, first_dword) -> [u32; 3]` (helper → `entry.triple_window(first_dword)`, None → `[0, 0, 0]`) and `set_triple_window_for_type_15(reference, first_dword, value) -> [u32; 3]` (helper → `entry.set_triple_window(...)`, returns `value` itself — canon's out param is a copy of the stored arg, not a re-read; RA-SL6 §R47/R48).

### Wrappers (4, w27 names verbatim, on `ExtraDataList`)
- `triple_window_for_type_15_at_dword_3(&mut self, reference: u32) -> [u32; 3]` (L339)
- `triple_window_for_type_15_at_dword_0(&mut self, reference: u32) -> [u32; 3]` (L340)
- `set_triple_window_for_type_15_at_dword_3(&mut self, reference: u32, value: [u32; 3]) -> [u32; 3]` (L341)
- `set_triple_window_for_type_15_at_dword_0(&mut self, reference: u32, value: [u32; 3]) -> [u32; 3]` (L342)
Do NOT create: any `keyed_flag_*` / `keyed_item_*` surface (§STAY), any `payload_dword_at` / `set_payload_dword_at` arm for ExtraStartingPosition, any `new_for_type_15`, any change to `payload_byte_range`. Do NOT modify `add`, `get_by_type(_mut)`, `get_extra_starting_position(_mut)`, or any existing body/arm/test.
**S-pins (mandatory RA checks):** (1) Window↔field mapping: window 0 ≡ `rotation` (payload dwords 0/1/2, entry +0xC/+0x10/+0x14), window 3 ≡ `position` (dwords 3/4/5, +0x18/+0x1C/+0x20) — provenance: the variant's own doc (rotation @+0xC, position @+0x18) corroborated by the landed `payload_byte_range` arm's rotation-then-position order; the ported planted-window test discriminates a swap. (2) Created entry lands at the list TAIL and is the `ExtraStartingPosition` variant with all-zero bits (pins the `add` prepend-set exclusion of 0x0F). (3) `f32::from_bits`/`to_bits` round-trip is bit-exact for every planted pattern including NaN payloads and −0.0 (the windows are dword copies in canon, never float arithmetic — a float-typed store/load pair that canonicalised NaNs would fail this pin; plain field storage does not).

### Test plan (new module `sl6_rehome_tests`, in-file child module; planting through variant construction + `add`)
Ported from w27 @ a865b3e's SL-6 triple tests (3), adapted to typed construction (plant `ExtraStartingPosition::new(rotation, position)` built with `f32::from_bits` of the w27 tests' dword patterns; expected values unchanged):
1. `triple_window_reads_the_planted_window_of_each_row` — six distinct dword patterns; both windows read back exactly (THE S-pin 1 discriminator).
2. `triple_window_set_stores_only_its_window_and_returns_the_value` — set each window; the other window is untouched; the return equals the stored value.
3. `triple_window_get_or_create_makes_a_zeroed_type_15_entry` — get on absent creates the entry (type byte 0x0F present afterwards, window 0 all-zero), post-create set/get exact.
New pin the re-home itself needs (1):
4. `triple_window_create_births_both_windows_zero_and_lands_at_tail` (NEW; closes RA-SL6 W-3 on this basis + S-pin 2) — with a pre-existing entry of another type in the list, a window-3 GET on absent type 15 creates the entry at the tail, and BOTH windows of the created entry read all-zero.
The 6 w27 keyed tests are NOT ported (their rows are STAY; porting them would claim int6 surface that does not exist).
Expected totals: fo3_gamebryo_core scoped run = baseline at the impl base (169 @ ba5800b per INT-21: 139 in-file + 30 elsewhere; the impl lane re-measures) + 4 new tests, 0 failed → expected 173.

### Fresh RA scope (required before flips re-point)
Re-derive the 4 rows' traces from the exe (RA-SL6's table is expected values, not inherited proof — incl. the window split 0/1/2 vs 3/4/5, the set-returns-the-arg ruling, and the 0x40af40 get-or-create contract); element-audit: the 2 entry helpers against S-pin 1/3 (field identity per window, bit-exactness), the create helper against S-pin 2 (tail landing, variant, zero bits); confirmation that D-SL6-3 stands unchanged (§Disclosures) and that NO `keyed_flag_*` surface or type-101/102 claim was introduced (the STAY rows' absence is part of the audited result); naming grep as per RA-SL6 §3.

### Flip re-point statement (the batch lane records this verbatim, on PASS)
"The 4 rows listed in S2-REHOME-SL6-ANALYSIS-STATUS.md (ledger-S001 lines 339, 340, 341, 342) now stand on commit <REHOME-SL6 commit> (branch <impl branch>, based on int6 post-INT-21 HEAD ba5800b6788139501347c110f84dfc5fdc4688bd), with evidence chain S2-REHOME-SL6-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) + <CK status> + <batch status> (PC snapshot build/test PASS), superseding commit a865b3e559a3c765a0312000a43b6a377ac6c05c on port/s2-w27 as the evidence basis for those rows. Lines 623, 624, 625, 626 (R9, types 102/101) are NOT re-pointed: they remain on the w27 basis a865b3e (STAY — keyed pair sequence has no slot in int6's single-dword variants for types 101/102; see §STAY of the analysis). No ledger edits were made by the analysis lane."
(Count check: re-pointed lines = 339, 340, 341, 342 = 4 ✓; STAY lines = 623, 624, 625, 626 = 4 ✓.)

---

## Seams (all NON-BLOCKING unless stated)
- **S1 Name traps — key everything by TYPE BYTE.** Type 15's int6 variant IS `ExtraStartingPosition` (verified by its type_id arm, :2039 — the brief's expectation confirmed, not assumed). Types 101/102 are `ExtraDataValue65` / `ExtraDataValue66` (hex-suffixed: 0x65 = 101, 0x66 = 102 — correct as-is; do NOT swap them: the keyed rows' type bytes come from the GBT push immediates 0x66 for L623/L624 and 0x65 for L625/L626). Standing trap carried: int6's names for types 37/48 are swapped vs canon RTTI (not in this slice; noted because the census keys on bytes throughout). NON-BLOCKING; RA re-verifies arms by type byte.
- **S2 The `add` prepend set contains 0x15 — which is type byte 21, NOT type 15.** Type 15 is 0x0F and takes the push (tail) path. An impl author reading the set as decimal would plant created entries at the head and fail S-pin 2. NON-BLOCKING (pinned in §Seams), flagged because it is exactly this slice's create path.
- **S3 Presence width (latent debt, carried).** Widest type byte in the re-homed slice is 15 — far inside any stored presence width; the STAY types 101/102 (flag bytes 12) are likewise inside the stored 18 on the w27 basis where their flips remain. The compares/accessors never touch presence directly. NON-BLOCKING.
- **S4 By-product seam scope.** `get_or_create_entry_for_type_15` models helper 0x40af40 (ledger line 308) only in the form R47/R48 need — identical scope to the w27 by-product RA-SL6 §5 audited. It does not implement line 308 and must not be recorded as doing so. NON-BLOCKING.

## Questions for coordinator adjudication (named as such)
- **Q-ADJ-1 (R9 unblock — model change, coordinator's call).** The 4 STAY rows unblock only by reshaping `ExtraDataValue65` / `ExtraDataValue66` to pair-sequence storage (§STAY unblock path), which re-opens the meaning of the flipped +0xC dword surfaces for types 101/102 (field-ref lines 415/416 and the landed projection arms). Analysis recommendation: leave the rows on w27 until a dedicated model-change lane is commissioned for these two types (possibly batched with any future sequence-storage need); do NOT fold the reshape into the REHOME-SL6 impl slice — it would convert a purely additive re-home into a change against flipped surface.
- **Q-ADJ-2 (triple-get vehicle — one-line confirmation).** The spec (§Seams) uses field-direct helpers for both get and set. The recorded alternative — get composed from the landed `payload_byte_range(0xC, 24)` (chunk the 24 bytes into 6 LE dwords, take the window) with only the set half field-direct — is observably identical (the SL-4 arm's byte order is the same rotation-then-position order, consistency-checked above), but it makes a compare-only projection into a value-read vehicle and splits the RA's mapping pin across two surfaces. Analysis recommendation: keep the spec'd field-direct pair; the alternative is named only so the coordinator can overrule in one line.

## Slice plan (for the re-home implementation lane — no further design decisions needed, modulo Q-ADJ-1/Q-ADJ-2)
- **Worktree base:** post-INT-21 int6 HEAD ba5800b6788139501347c110f84dfc5fdc4688bd (measured by this lane at dispatch; the impl lane re-measures HEAD/blob at its own dispatch — if int6 has advanced, verify the §surface census facts still hold: `ExtraStartingPosition` shape, the `payload_byte_range` arm, absence of `triple_window`/`keyed_flag` names). New worktree as a LOCAL clone of A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator assigns), git identity set immediately.
- **Measured-at-dispatch crate baseline:** fo3_gamebryo_core = **169 passed / 0 failed** expected at ba5800b (INT-21 composition: 139 in-file tests in extra_data.rs + 30 elsewhere in the crate; INT-21's smoke is the recorded basis) — the impl lane re-measures at its actual base before editing and records the number.
- **Changes:** ONE file, crates/fo3_gamebryo_core/src/extra_data.rs: 2 new private `ExtraData` helpers + 1 private create helper + 2 private list compositions + 4 wrappers (§Seams) + the `sl6_rehome_tests` module (4 tests). Pure insertions; no existing body/arm/struct/test modified.
- **Expected test delta:** +4 (crate total = measured baseline → expected 173 off ba5800b; 0 failed).
- **New-test naming:** module `sl6_rehome_tests`; ported tests keep the w27 SL-6 triple names (`triple_window_reads_the_planted_window_of_each_row`, `triple_window_set_stores_only_its_window_and_returns_the_value`, `triple_window_get_or_create_makes_a_zeroed_type_15_entry`) + the one new pin (`triple_window_create_births_both_windows_zero_and_lands_at_tail`).
- **Build/test:** scoped PC only — `cargo check -p fo3_gamebryo_core` + `cargo test -p fo3_gamebryo_core` (private CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless). Record the baseline crate total at the base before editing.
- **Commit:** local only, no push, no ledger edits, no flips. Then: fresh RA (scope in §Seams) → CK → batch lane re-points per the statement above (4 rows; the 4 R9 rows explicitly NOT re-pointed).

## Stage log
- [x] Stage 0: early status written (Improvement #22); inputs read (SL-6 impl + RA records; SL3/SL4 precedents).
- [x] Stage 1: int6 HEAD measured at dispatch = ba5800b (INT-21 landed — SL3+SL4 caps already merged, superseding the brief's b791dd7 + in-flight assumption); int6 @ ba5800b + w27 @ a865b3e fetched via PC `git archive -o` → scp (inline quoted options, explicit file paths); SHA-256 verified equal on both sides (w27 hash == RA lane's recorded fetch hash).
- [x] Stage 2: census over the ba5800b file — type 15 variant shape + windows + `payload_byte_range` consistency (PASS), create-path absence, `add` tail ruling for 0x0F; types 101/102 variant shapes + their flipped +0xC surface; name-collision census (none).
- [x] Stage 3: per-row classification complete: 4 RE-HOME (all A*, type 15) / 4 STAY (all R9); §STAY grounded in the SL-3 child-key precedent class; D-SL6-1/2/3 statements per row group (D-SL6-3 preserved identically; D-SL6-1/2 stay on w27; W-3 improved by a new pin).
- [x] Stage 4: seam specs (2 entry helpers, 1 create helper, 2 compositions, 4 wrappers, 3 S-pins), test plan (3 ported + 1 new pin = +4), RA scope, re-point statement, 4 seams, 2 adjudication questions, slice plan — deliverable complete.
