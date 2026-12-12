# S2-REHOME-GH-ANALYSIS — STATUS

Lane: S2-REHOME-GH-ANALYSIS (VM-side, read-only analysis)
Started: 2026-12-05 16:32 JST
Deliverable: per-row disposition (14 rows) + impl plan + re-point statement. NO code / ledger / flip changes.

## Scope
- Rows: ledger-S001 lines 693, 695, 697, 699, 713, 738, 791 [G-H1 dword] + 704, 705, 709, 711, 715, 787, 788 [G-H2 float] — 14 cast-compare differs_from_* rows, RA PASS 14/14, flipped on w27 @171e008 basis.
- Question: can each re-home element-exact onto int6 @f28e94b ExtraDataList typed-variant model (ExtraData enum + get_by_type / payload_dword_at)? Note interaction with in-flight REHOME-GDE-GFG-IMPL on w35 (stacked on f28e94b).
- Questions Q1–Q6 per task brief (cast semantics, base compare, payload f32 exposure, per-row RE-HOME vs STAYS-W27, receiver shapes, test plan, re-point statement, seams BLOCKING/NON-BLOCKING).

## Method
1. Read prior re-home records (GA, GBGC, GDE-GFG analysis + impl statuses) for method + standing seam rulings.
2. Read RA-GEN-S001-GH + IMPL + BATCH + CK GH statuses for canon trace, w27 helpers, tests, seams S1 etc.
3. Fetch both models via PC git show (w27 @171e008 extra_data.rs; int6 @f28e94b extra_data.rs), CRLF-normalized SHA-256 hash-prove copies analysed.
4. Map canon trace steps (a)/(b)/(c) onto int6 model per kind; check variant presence, payload field types (f32 vs u32/i32), projections.
5. Per-row verdict + receiver shapes + test port plan + re-point statement + seam list.

## Stage log
- [16:32] Stage 0 START — scope+method written (this file). Reading prior records + GH statuses.
- [Stage 1 DONE] Prior records read: RA-GH (PASS 14/14, seams S1/S2), GH-IMPL (@171e008, helpers cast_to_kind/base_differs/differs_from_kind_dword/float + 14 wrappers, 9 tests), REHOME-GA / GBGC / GDE-GFG analyses (method: blob-SHA1 identity, per-variant projection census, single-dword variant pattern, exclusion = no u32 slot), GDE-GFG-IMPL status (w35 stacked on f28e94b, in flight; baseline 47 tests; NOTE: its clone landed at 39d7d22 — branch tip moved past f28e94b; this analysis stays pinned to f28e94b per brief).
- [Stage 2 DONE] Both models hash-proven (see §Sources). Variant/projection census computed over the int6 file (scratch/census_gh.py): all 14 kinds have int6 variants; payload_dword_at arms exist for 6/7 G-H1 kinds (missing: type 35) and 0/7 G-H2 kinds (all f32 fields — new float projection specified); type_id injective over the 14 types.
- [Stage 3 DONE] Q1–Q6 answered; per-row table, impl plan, test plan, re-point statement, seams written below. VERDICT: RE-HOME 14/14, 0 STAYS-W27.

---

# DELIVERABLE

## VERDICT: RE-HOME 14 of 14 rows; 0 STAYS-W27
G-H1: 7/7 re-home (6 on existing `payload_dword_at` arms; type 35 needs one new arm).
G-H2: 7/7 re-home (all 7 kinds store the +0xC payload as a typed `f32` field on int6 — one new
`payload_float_at` projection with 7 arms; NO `from_bits` reinterpretation is needed or wanted).
No new variants. No changes to any existing int6 body. The only edits to existing surfaces are
additive: 1 arm in `payload_dword_at`, 1 new projection fn, 4 private helpers + 14 wrappers on
`ExtraData`, 1 test module (9 ported tests + 4 new pins = 13).

## Sources read (exact) + identity proofs
Records: S2-RA-GEN-S001-GH-STATUS.md (PASS 14/14; canon trace; seams S1/S2);
S2-GEN-S001-GH-IMPL-STATUS.md (@171e008, +283 lines, 46 tests = 37 prior + 9 new);
S2-REHOME-GA-ANALYSIS-STATUS.md; S2-REHOME-GBGC-ANALYSIS-STATUS.md;
S2-REHOME-GDE-GFG-ANALYSIS-STATUS.md (method template; deferred-5 logic);
S2-REHOME-GDE-GFG-IMPL-STATUS.md (w35 in flight — interaction note §Q6-S4).
Code (identity proven by git blob SHA-1, recomputed locally AND cross-checked on PC):
- w27 extra_data.rs @ 171e008bc59f755d65382f1ac9ce9baee28dbc40 — blob
  89bc0e9e29d354b88c32de7e0e37885b126c4f02 (PC `git rev-parse 171e008:...extra_data.rs`
  returned exactly this; file SHA-256 112bb62571c422dc3ccfff00e63e318c19f133e1e515e6e4e7f31b82c6b5c289
  == the RA-GH-proven hash). Local copy: step2-scratch-rehome-gh-analysis/w27-171e008-extra_data.rs (2,243 lines).
- int6 extra_data.rs @ f28e94b43ee82ab03097cf9ede2d190a2ce5020e — blob
  c5bd7458c3345f83e058dd29fd4cdb1c26dee593 (PC `git rev-parse f28e94b:...extra_data.rs`
  returned exactly this; == the blob the GDE-GFG analysis audited). Local copy:
  step2-scratch-rehome-gh-analysis/int6-f28e94b-extra_data.rs (5,462 lines, LF, no CRLF).
Census computed programmatically over the int6 file (scratch/census_gh.py + direct reads):
119 `type_id()` arms; each of the 14 target type bytes is produced by exactly ONE variant
(the only duplicated byte is 0, on 3 unrelated arms); `payload_dword_at` body read arm by arm.

## Canon trace (RA-GH, exe-derived — the thing being re-homed)
Every body: (a) runtime cast of `other` to the row's kind — null → differs(true);
(b) base compare 0x40a130 called with the ORIGINAL `other` — null → true, else
`this.type_byte != other.type_byte` (setne); true → differs;
(c) payload dword 0 (+0xC): G-H1 full 32-bit `cmp/setne`; G-H2 x87 `fucompp` unordered
compare — differs unless ordered-equal ≡ Rust `f32 !=` (identical-bits NaN → differs;
+0.0 vs −0.0 → equal). Order is cast FIRST, base SECOND, payload LAST, literally.

---

## Q1 — The trace on int6's typed-variant model

**(a) The runtime cast.** On int6, `ExtraData` is a closed enum and `type_id()` is a pure
function of the variant. "Cast of `other` to kind K succeeds" becomes exactly
`other.is_some() && other.type_id() == K`, and the cast RESULT is `other` itself (there is
no sub-object to adjust to — the variant IS the whole entry). This is the same modelling
w27 used (`cast_to_kind`: `data_type == kind_type`), and RA-GH seam S1 carries over
unchanged, for the same reason, strengthened: in canon the cast is an RTTI dynamic_cast
that would also succeed for a DERIVED class of K; RA-GH established all 14 kinds are leaf
extra-data kinds with no derived class among the canon extra-data classes, and on int6's
model a derived class is not merely absent but INEXPRESSIBLE — the enum is closed and the
census proves each of the 14 type bytes is produced by exactly one variant, so no
representable value distinguishes "exact type-byte equality" from "dynamic_cast to a leaf
class". Same modelling holds; NON-BLOCKING (seam S1).

**(b) The base compare.** Canon compares the two stored type bytes. int6 stores no byte;
the discriminant equivalent is `type_id()`: `base_differs(other) = match other { None =>
true, Some(e) => self.type_id() != e.type_id() }` — element-equal to 0x40a130 (RA-GH's own
disassembly: null → 1; else byte setne; nothing else). It MUST be called with the original
argument, not the cast result — see Q3 for why this is observable, not pedantry.

**(c) The payload compare.**
- G-H1: `payload_dword_at(0xC)` — arms ALREADY EXIST for 6 of 7 kinds (32
  ExtraDataValue20 `value as u32` from its i32 field; 33 Ownership `owner`; 34 Global
  `global`; 13 ExtraScript `script`; 116 ExtraDataValue74 `data`; 105 ExtraDataValue69
  `data`). ONE arm is missing: type 35 ExtraIntValue23 { value: i32 } — add
  `ExtraData::ExtraIntValue23(v) if byte_offset == 0xC => Some(v.value as u32)`, the exact
  pattern of the ExtraDataValue20 / ExtraIntValue15 arms (i32→u32 bit reinterpretation is
  the inverse of the GBGC ctor stores on the same field class; canon's tail is a full
  32-bit equality compare, signedness immaterial).
- G-H2: int6 exposes NO f32 projection today, and `payload_dword_at` has no arm for any of
  the 7 kinds. The per-kind storage question answers CLEANLY: **all 7 kinds store the +0xC
  payload as a typed `f32` field** (census: ExtraHealthPercentage.health,
  ExtraHealthPerc.health_perc, ExtraFloatValue27.value, ExtraCharge.charge,
  ExtraHealth.health, ExtraRadius.radius, ExtraRadiation.radiation — every one `f32`,
  each with `::new(f32)`). So NO `from_bits`/`to_bits` reinterpretation is needed at all:
  add a sibling projection
  ```rust
  pub fn payload_float_at(&self, byte_offset: usize) -> Option<f32>
  ```
  with 7 arms at 0xC returning the field directly, and the float helper compares the two
  `f32`s with `!=` — which IS the x87 unordered semantics (RA-GH case analysis: NaN on
  either side → differs, incl. identical NaN bits; ±0.0 → equal). Deliberately do NOT
  route G-H2 through `payload_dword_at` via new `to_bits` arms: that would change the
  GA-audited dword projection's results for 7 types from None to Some for zero canon
  benefit, while the float projection leaves `payload_dword_at` untouched for all 7.
  (Verified no existing int6 `field_for_type_<T>` wrapper exists for any of
  37/122/39/40/48/92/93, so no flipped row reads these types through any projection
  today; the fresh RA re-confirms the no-reader position for the one type-35 dword arm.)

**Reachability invariant (why the payload step can never see None):** the payload compare
runs only after (a) passed (`other.type_id() == K`) and (b) passed
(`self.type_id() == other.type_id()`), hence `self.type_id() == K` — the receiver IS
variant K, whose 0xC projection is Some by construction (all 14 arms enumerated above).
The w27 seam S2 (payload_dword panicking on a short payload vec) has NO int6 analogue:
typed variants always carry the field. Seam closed by the model change, recorded as S2.

## Q2 — Per-row disposition table (14)

Class: A = wrapper + existing projection arm; B = wrapper + new projection arm (no variant).
ALL rows RE-HOME. No new variants needed — every kind already has an int6 variant.

| line | VA | type | canon kind (RTTI) | tail | class | int6 basis (variant { +0xC field }) |
|---|---|---|---|---|---|---|
| 693 | 0x0041d0e0 | 32 | ExtraOriginalReference | dword | A | ExtraDataValue20 { value: i32 } — arm exists (`as u32`) |
| 695 | 0x0041d150 | 33 | ExtraOwnership | dword | A | ExtraOwnership { owner: FormRef } — arm exists |
| 697 | 0x0041d1c0 | 34 | ExtraGlobal | dword | A | ExtraGlobal { global: FormRef } — arm exists |
| 699 | 0x0041d230 | 35 | ExtraRank | dword | **B** | ExtraIntValue23 { value: i32 } — NEW `payload_dword_at` arm `value as u32` |
| 713 | 0x0041d5a0 | 13 | ExtraScript | dword | A | ExtraScript { script: FormRef, script_data } — arm exists (0xC → script) |
| 738 | 0x0041dbd0 | 116 | ExtraEncounterZone | dword | A | ExtraDataValue74 { data: u32 } — arm exists |
| 791 | 0x0041e9a0 | 105 | ExtraCombatStyle | dword | A | ExtraDataValue69 { data: u32 } — arm exists |
| 704 | 0x0041d350 | 37 | ExtraHealth | float | **B** | variant ExtraHealthPercentage { health: f32 } — NEW `payload_float_at` arm (name seam S3) |
| 705 | 0x0041d3b0 | 122 | ExtraHealthPerc | float | **B** | ExtraHealthPerc { health_perc: f32 } — NEW float arm |
| 709 | 0x0041d4a0 | 39 | ExtraTimeLeft | float | **B** | ExtraFloatValue27 { value: f32 } — NEW float arm |
| 711 | 0x0041d520 | 40 | ExtraCharge | float | **B** | ExtraCharge { charge: f32 } — NEW float arm |
| 715 | 0x0041d610 | 48 | ExtraScale | float | **B** | variant ExtraHealth { health: f32 } — NEW float arm (name seam S3) |
| 787 | 0x0041e7e0 | 92 | ExtraRadius | float | **B** | ExtraRadius { radius: f32 } — NEW float arm |
| 788 | 0x0041e840 | 93 | ExtraRadiation | float | **B** | ExtraRadiation { radiation: f32 } — NEW float arm |

STAYS-W27 rows: **none.** The GA-class obstacle (a canon dword with no u32 slot in int6's
representation — pointer/structured payloads) does not occur in this slice: every G-H1
+0xC word is a u32/FormRef/i32 field, and every G-H2 +0xC word is an f32 field; both are
exactly the storage the compare tails read.

## Q3 — Receiver-side semantics (exact shapes)

Canon bodies are methods on the typed object; on int6 the home is `impl ExtraData`
(the ENTRY, not `ExtraDataList` — these rows never touch the list). Exact shapes,
mirroring w27 with `BsExtraData` → `ExtraData`:

```rust
fn cast_to_kind<'a>(other: Option<&'a ExtraData>, kind_type: u8) -> Option<&'a ExtraData> {
    match other { Some(e) if e.type_id() == kind_type => Some(e), _ => None }
}
fn base_differs(&self, other: Option<&ExtraData>) -> bool {
    match other { None => true, Some(e) => self.type_id() != e.type_id() }
}
fn differs_from_kind_dword(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
    let cast = match Self::cast_to_kind(other, kind_type) { Some(e) => e, None => return true };
    if self.base_differs(other) { return true; }   // ORIGINAL argument, not cast
    self.payload_dword_at(0xC) != cast.payload_dword_at(0xC)
}
fn differs_from_kind_float(&self, other: Option<&ExtraData>, kind_type: u8) -> bool {
    let cast = match Self::cast_to_kind(other, kind_type) { Some(e) => e, None => return true };
    if self.base_differs(other) { return true; }   // ORIGINAL argument, not cast
    self.payload_float_at(0xC) != cast.payload_float_at(0xC)
}
pub fn differs_from_<kind>(&self, other: Option<&ExtraData>) -> bool  // ×14, w27 names, no collisions on int6 (verified: no cast_to_kind / base_differs / differs_from_* exists in the int6 file; the list-level `differs_from(&self, other: &ExtraDataList, …)` at :374 is a different type + signature)
```
Notes:
- Comparing `Option<u32>`/`Option<f32>` directly is exact on every REACHABLE state: by
  the Q1 invariant both sides are Some at the payload step. (For f32, `Option<f32>`
  equality delegates to f32 `!=`, so NaN semantics survive intact.) The None==None corner
  is unreachable, not a modelling choice.
- **The wrappers must NOT delegate to int6's existing `ExtraData::is_not_equal`**
  (:2103: None → true; type_id differ → true; else per-variant comparator). It
  coincides with the GH trace when the receiver is kind K, but diverges when receiver
  and argument share a NON-K type: canon's cast fails → differs(true), while
  `is_not_equal` proceeds to the payload comparator and can return false. The cast step
  is load-bearing; the 3-step literal form above is the re-home. (New pin test 11 in Q4
  guards exactly this.)
- Receiver-type-differs case: receiver type X ≠ K, argument = kind K with equal payload
  → cast passes (it inspects only the argument), base compare X ≠ K → differs(true).
  Preserved verbatim by the shape above; ported test 5 in Q4 pins it.

## Q4 — Test plan

New module `gh_rehome_tests` in int6's extra_data.rs (in-file child module, GA/GBGC
precedent). Entries are planted as variant literals via each struct's `::new`
(f32 rows: `::new(f32::from_bits(bits))` to control NaN/−0.0 bit patterns exactly);
NO list/`add` involvement — the wrappers are entry methods, so tests are pure
entry-vs-entry, simpler than the GA/GBGC ports. Function-pointer tables keep w27's form:
`COMPARE_DWORD_TABLE: &[(u8, fn(&ExtraData, Option<&ExtraData>) -> bool)]` (7) and
`COMPARE_FLOAT_TABLE` (7), with per-type constructor closures alongside (each type's
variant differs, so the tables pair the type byte with a `fn(u32) -> ExtraData` builder
that stores the given dword / float-bits into the +0xC field — for i32 fields via
`bits as i32`, for FormRef/u32 fields directly).

Ported from w27 @171e008 (9 tests, all port — none depends on the list model):
1. `compare_tables_cover_every_row` — 7+7, 14 distinct types.
2. `every_dword_compare_matches_on_equal_payload` — 0x89AB_CDEF vs itself → false.
3. `every_dword_compare_differs_on_unequal_payload` — low-bit and MSB-only differences → true (pins full-32-bit setne; MSB case also pins the i32-field arms' `as u32` round-trip for types 32/35).
4. `every_compare_differs_when_other_absent_or_wrong_kind` — None → true; wrong-kind with EQUAL payload → true (cast-failure case). Planting adaptation: w27 used a synthetic type-0x7E entry, but int6 has NO variant for type 126 (census) — plant the wrong-kind entry as an existing non-target variant instead (e.g. ExtraCount, type 36, whose +0xC word the builder sets to the same bits; the cast keys on type byte only, so any non-target type serves).
5. `every_compare_differs_when_receiver_type_differs` — receiver = the same non-target variant (type 36), argument = row kind, equal payloads → true for all 14 (the step-(b) discriminator).
6. `every_float_compare_matches_on_equal_value` — 1.5 vs 1.5 → false.
7. `every_float_compare_differs_on_unequal_value` — 1.5 vs 1.25 → true.
8. `every_float_compare_treats_signed_zeroes_as_equal` — +0.0 bits vs −0.0 bits → false. DISCRIMINATING vs any bit-compare.
9. `every_float_compare_differs_on_nan` — NaN vs identical NaN bits → true; NaN vs 1.5 both directions → true. DISCRIMINATING vs any bit-compare.

New pins the re-home itself needs (4):
10. `float_projection_exposes_typed_field_for_every_float_kind` — for all 7 float kinds:
    construct with a distinctive value (e.g. from_bits(0x3FC0_0000) = 1.5, plus a NaN-bits
    case) and assert `payload_float_at(0xC) == Some(value)` with f32 equality for the
    ordered case and `to_bits()` equality for the NaN case — proves the projection reads
    the typed field (not a bit-reinterpreted neighbour) on the NEW path the float
    compares stand on. Also assert `payload_float_at(0xC) == None` for a dword kind
    (e.g. type 32) and for ExtraLock — the float projection must not leak onto
    non-float variants.
11. `compare_differs_when_both_entries_share_a_non_kind_type` (**distinguishing, new**) —
    receiver AND argument both the same non-target type (planted as type 36, per test 4's adaptation) with equal payloads → every one of the 14
    wrappers returns true (cast fails). An implementation delegating to `is_not_equal`
    returns false here and fails. This is the int6-specific hazard pin (w27 had no
    generic comparator to be tempted by).
12. `rank_payload_dword_projects_through_new_arm` — ExtraIntValue23::new(-1)
    `payload_dword_at(0xC) == Some(0xFFFF_FFFF)` and ::new(0x09AB_CDEF as i32) →
    Some(0x89AB_CDEF) after a sign round-trip — pins the ONE new dword arm incl. MSB.
13. `dword_projection_unchanged_for_float_kinds` — for all 7 float kinds,
    `payload_dword_at(0xC) == None` still (the re-home must NOT arm the dword
    projection for them; guards the Q1 design decision against a future to_bits shortcut).

Expected totals: fo3_gamebryo_core scoped run = baseline at the impl base + 13 new tests,
0 failed. Baseline is 47 @ f28e94b (per the GDE-GFG impl brief); if the GH impl stacks on
the GDE-GFG re-home commit instead, baseline is that lane's final (47 + 22 = 69) and the
expected final is baseline + 13. The impl lane records the actual baseline before editing.

### Fresh RA scope (required before flips re-point)
Re-derive the 14 rows' (kind, type byte, tail) from the exe (RA-GH's table is the expected
values, not inherited proof — incl. the 3 binary-over-trace rulings: radiation 93,
combat style 105, time-left float tail); element-audit: the type-35 `payload_dword_at`
arm against ExtraIntValue23's GBGC-verified +0xC field; the 7 `payload_float_at` arms
against each variant's typed field (mandatory: the two name-swapped variants, types
37/48 — S3); the cast/base/payload order in the two helpers, with the original-argument
base call; the no-existing-reader re-confirmation for the newly-armed type 35; and the
Q3 non-delegation argument (helpers do not call `is_not_equal`).

## Q5 — Flip re-point statement (verbatim, for the future re-point batch)

"The 14 rows listed in S2-REHOME-GH-ANALYSIS-STATUS.md (ledger-S001 G-H1 lines 693, 695,
697, 699, 713, 738, 791 and G-H2 lines 704, 705, 709, 711, 715, 787, 788) now stand on
commit <REHOME-GH commit> (branch <impl branch>, based on int6
f28e94b43ee82ab03097cf9ede2d190a2ce5020e), with evidence chain
S2-REHOME-GH-ANALYSIS-STATUS.md + <impl status> + <RA status> (independent re-audit) +
<CK status> + <batch status> (PC snapshot build/test PASS), superseding commit
171e008bc59f755d65382f1ac9ce9baee28dbc40 on port/s2-w27 as the evidence basis for those
14 rows. No row of this slice stays on the w27 basis. No ledger edits were made by the
analysis lane."
(If the impl lane stacks on the GDE-GFG re-home commit rather than directly on f28e94b,
the batch lane substitutes that commit as the stated base and names the GDE-GFG commit in
the chain — the 14 rows' evidence is unaffected, per seam S4.)

## Q6 — Seams

- **S1 Cast = exact type-byte equality vs canon RTTI dynamic_cast (carried from RA-GH).**
  A canon argument of a class DERIVED from kind K would pass the exe cast; neither model
  can represent it (w27: single struct + type byte; int6: closed enum, census-proven
  one-variant-per-type-byte for all 14 types), and RA-GH established the 14 kinds are
  leaf classes. No representable value distinguishes the models. NON-BLOCKING.
- **S2 w27 payload panic seam — CLOSED by the re-home.** w27's `payload_dword` indexes a
  Vec and would panic on a payload-less entry (RA-GH S2); int6's typed variants always
  carry the +0xC field, and Q1's invariant shows the payload step is only reached with
  receiver variant == K. No int6 analogue exists. NON-BLOCKING (recorded as a re-home
  improvement, not a divergence).
- **S3 Variant-name ≠ canon-kind-name for types 37 and 48 (naming debt).** Canon RTTI:
  type 37 = ExtraHealth, type 48 = ExtraScale, type 122 = ExtraHealthPerc. int6 names:
  type 37 → `ExtraHealthPercentage` { health: f32 }, type 48 → `ExtraHealth`
  { health: f32 }, type 122 → `ExtraHealthPerc` { health_perc: f32 }. Every observable
  (type byte via `type_id()`, f32 payload at +0xC, ctor `::new(f32)`) is identical; only
  the Rust identifiers differ from the RTTI names — the GBGC S3 class (0x39/0x62). The
  impl lane must NOT rename either struct (existing getters/flipped rows cite the
  current names) and must key its float arms by TYPE BYTE, never by name similarity —
  the obvious trap is arming `ExtraHealth` for the health row (704) when it is in fact
  the scale row's variant (715). Test tables likewise key on type bytes. NON-BLOCKING;
  RA re-verifies the two arms by type byte (Q4 RA scope).
- **S4 Interaction with in-flight REHOME-GDE-GFG-IMPL (w35, stacked on f28e94b).**
  Surface overlap is minimal and additive-only: GDE-GFG adds `payload_dword_at` arms for
  types 4/7/8/89/129/140/14 (+0x38/0x52 read-back arms), new variants 6/56/82,
  `payload_dword_mut`, `set_payload_dword_at` — NONE of the GH types, helpers, or
  wrappers collide (disjoint type sets; GH's only shared surface is the
  `payload_dword_at` match, where the type-35 arm is a textual neighbour, not a semantic
  interaction). Sequencing note for the coordinator: the GDE-GFG impl status records its
  clone landing at 39d7d22 (branch tip had moved past f28e94b) — this analysis is pinned
  to f28e94b as briefed; whichever commit the GH impl lane bases on, it must contain the
  f28e94b file blob c5bd7458… plus (if stacked) only the GDE-GFG additive changes, and
  the baseline test count is taken at that base (Q4). NON-BLOCKING.
- **S5 Presence width 18 vs 21 (latent debt, carried from REHOME-GA Q4).** These rows
  never touch the list or its flags — the compares are entry methods taking
  `Option<&ExtraData>` directly; no `has_type`/`mark_type` path is exercised. Widest
  type in slice: 122 (flag byte 15) — not even list-adjacent here. NON-BLOCKING.
- **S6 `is_not_equal` coexistence.** After the re-home, int6 will carry TWO compare
  surfaces: the pre-existing per-variant `is_not_equal` (whose own flipped rows stand on
  their own evidence) and the GH cast-compare wrappers. They agree whenever the receiver
  is the row's kind and differ in the both-non-kind case (Q3) — that difference is
  CANON's (the GH bodies really do cast first; the is_not_equal bodies are different
  canon bodies), not a modelling inconsistency. No body is modified. NON-BLOCKING;
  pinned by test 11 so the surfaces are never "unified" by a future cleanup.

---

## Implementation plan (for the impl lane — no further design decisions needed)
Base: int6 @ f28e94b43ee82ab03097cf9ede2d190a2ce5020e (or the GDE-GFG re-home commit if
the coordinator stacks GH after it — see S4). New worktree as a LOCAL clone of
A:\Project\openfo3-int6 (never a network clone), new branch port/s2-wNN (coordinator
assigns), git identity set immediately. ONE file changes:
crates/fo3_gamebryo_core/src/extra_data.rs.
1. Add ONE `payload_dword_at` arm: ExtraIntValue23 at 0xC → `Some(v.value as u32)`
   (place beside the ExtraDataValue20 arm). Do NOT add dword arms for any float kind.
2. Add `ExtraData::payload_float_at(byte_offset) -> Option<f32>` with the 7 arms of Q2
   (0xC only; keyed by variant — double-check types 37/48 against S3), `_ => None`.
3. Add the 4 private helpers (`cast_to_kind`, `base_differs`, `differs_from_kind_dword`,
   `differs_from_kind_float`) and the 14 public `differs_from_<kind>` wrappers on
   `ExtraData` with w27's names and doc style. Do NOT modify `is_not_equal`,
   `get_by_type`, or any existing body; do NOT delegate to `is_not_equal`.
4. Add the `gh_rehome_tests` module with the 13 tests of Q4 (COMPARE_DWORD_TABLE 7,
   COMPARE_FLOAT_TABLE 7, per-type builder closures).
5. Scoped PC build/test only: `cargo test -p fo3_gamebryo_core extra_data` (private
   CARGO_TARGET_DIR, CARGO_BUILD_JOBS=2, windowless; VM flock rule if any VM-side check
   is run). Record the baseline total at the chosen base first; final = baseline + 13,
   0 failed.
6. Local commit only, no push, no ledger edits. Then: fresh RA (scope in Q4) → CK →
   batch lane re-points per the Q5 statement (14 rows; none stay on 171e008).

## Progress
- [x] Early status written; scratch dir created.
- [x] Source records read (GH impl + RA, GA / GBGC / GDE-GFG analyses, GDE-GFG impl status).
- [x] int6 + w27 code fetched; blob SHA-1 identity proven for both files (w27 hash also == RA-GH's SHA-256).
- [x] Q1 trace mapping (cast / base / payload; f32 storage census for all 7 float kinds).
- [x] Q2 per-row table complete (14/14 RE-HOME, 0 stays; 8 rows need a new projection arm, 0 new variants).
- [x] Q3 receiver shapes specified; is_not_equal non-delegation proven with a discriminating case.
- [x] Q4 test plan (9 ported + 4 new pins = 13); Q5 re-point statement; Q6 seams (6, all non-blocking).
