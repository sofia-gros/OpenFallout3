# S2-RA-REHOME-STRICT — Independent re-audit STATUS

Lane: S2-RA-REHOME-STRICT (VM, read-only)
Started: 2026-12-05 17:29 JST — Completed: 2026-12-05 (same session)
Scope: 26 re-homed rows @ b8c1e9fb35703d0dd70b96fc0571c974a0b74240 on port/s2-w37 (base int6 23d1ba9abe8be21a817aeba10851441fa323796c), one file crates/fo3_gamebryo_core/src/extra_data.rs, claimed +540/−0 purely additive. STAY row line 248 type 90 must NOT be claimed.
Method: (1) `git show`/`git diff` from A:\Project\openfo3-s2-w37 via ssh-pc.sh; blob identity recomputed locally. (2) Per-row element comparison of each new ctor (following each variant's `::new` and field layout in the same file) against the RA record (S2-RA-GEN-S001-STRICT-CTOR-STATUS.md) + analysis classes/seams (S2-REHOME-STRICT-ANALYSIS-STATUS.md). Keyed by TYPE BYTE throughout. (3) A* no-reader re-confirmation by exhaustive mention-census of the A* variants in the full int6 file. (4) Class-B variant surface check. (5) Test discrimination judgement. (6) Naming grep on the diff.
Evidence: scratch ~/workspace/openfallout3/ra-rehome-strict/ (diff_raw.txt, new_extra_data.rs).
Stage: [17:29] scope+method → code fetched, blob verified → per-row audit → A* census → tests/naming → verdict below.

## Identity / additivity — VERIFIED
- PC `git rev-parse HEAD` = b8c1e9fb35703d0dd70b96fc0571c974a0b74240 ✓; `git diff --stat 23d1ba9..b8c1e9f` = 1 file, **540 insertions, 0 deletions** ✓ (purely additive; no landed int6 body modified — every hunk is an insertion: new variant block, 4 one-line arms for it, the ctor block, 2 getter lines, the test module).
- Blob identity: PC rev-parse of the file @b8c1e9f = `b1184ebb43547c7f12733bd75b0c3800e37cf725`; locally fetched bytes recompute to exactly that git blob SHA-1 ✓. Base blob = `3bfde4f2…` matches the analysis's audited int6 file ✓.

## Per-row verdicts (26/26 PASS)

Canon notation D0=+0xC, D1=+0x10, D2=+0x14, D3=+0x18, D4=+0x1C. Every variant's `type_id()` arm was re-read from the code and matches the row's type byte (programmatic check, 25/25 variants incl. the new 0x43).

| line | type | canon (RA) | impl construction (verified in code) | verdict |
|---|---|---|---|---|
| 231 | 67/0x43 | D0=0.0f (fldz/fstp) | NEW `ExtraFloatValue43{value:f32}`, `new_for_type_67()=new(0.0)` — §Class B | PASS |
| 684 | 46 | D0=0,D1=0 | `ExtraPair2E::new(0,0)` {first,second:i32} | PASS |
| 689 | 14 | byte D0=1; D1=0 | `ExtraIntValue0E::new(1)`; its ::new sets `field_10:0` structurally — D1=0 reproduced | PASS |
| 700 | 36 | word D0=arg u16 | `ExtraCount::new(value as i16)`; projection/save read back `count as u16 as u32` (zero-extending) — bit-exact u16 round-trip | PASS |
| 703 | 37 | D0=arg f32 | `ExtraHealthPercentage::new(value)` — type_id 0x25 ✓ **byte-keyed, name trap avoided** (canon kind name differs; variant is the 0x25 one, NOT ExtraHealth) | PASS |
| 706 | 38 | byte D0=arg u8 | `ExtraByteValue26::new(value)` (0x26) | PASS |
| 708 | 39 | D0=arg f32 | `ExtraFloatValue27::new(value)` (0x27) | PASS |
| 710 | 40 | D0=arg f32 | `ExtraCharge::new(value)` {charge:f32} (0x28) | PASS |
| 712 | 13 | D0=arg u32; D1=0 | `ExtraScript::new(payload, 0)` {script, script_data} | PASS |
| 714 | 48 | D0=arg f32 | `ExtraHealth::new(value)` — type_id 0x30 ✓ **byte-keyed, name trap avoided** | PASS |
| 720 | 74 | byte D0=arg u8 | `ExtraByteValue4A::new(value)` (0x4A) | PASS |
| 724 | 49 | byte D0=arg u8 | `ExtraByteValue31::new(value)` (0x31) | PASS |
| 726 | 24 | D0=cell!=0?cell:world; D1..D3=pos[0..2]; D4=angle | `new_package_start_location`: `if cell != 0 { cell } else { world_space }` + `ExtraPackageStartLocation::new(location, position, angle)` {location, position:[f32;3], z_angle} — select condition/operand order and element order exact; matches int6's own set_package_start_location select | PASS |
| 729 | 25 | D0=0; D1=0xFFFFFFFF; D2=0; bytes D3=0,0,0 | `ExtraPackage::new(0, 0, -1, 0, false,false,false)` — 2nd arg is the serialized_len aux (not a canon field, seam S4), field_10=-1 = D1 bits, field_14=0, flags false | PASS |
| 730 | 25 | D0..D2=args; bytes +0x18/19/1A=bool args | `ExtraPackage::new(package, 0, first as i32, second as i32, flag_a, flag_b, flag_c)` — order exact | PASS |
| 733 | 47 | D0=arg u32; byte D1=1 | `ExtraIntValue2F::new(payload as i32, 1)` {value:i32, flag:u8} | PASS |
| 752 | 30 | D0=4 | `ExtraDataValue1E::new(4)` | PASS |
| 743 | 19 | D0=0.0f; D1=0.0f; D2=bits 0x3F7851EC (exe float constant) | `ExtraDataValue13::new([0.0, 0.0, f32::from_bits(0x3F78_51EC)])` — constant exact | PASS |
| 775 | 72 | D0=arg f32 | `ExtraFloatValue48::new(value)` (0x48) | PASS |
| 777 | 78 | byte D0=arg u8 | `ExtraByteData::new(value)` (0x4E) | PASS |
| 794 | 117 | D0=0; D1=0; byte D2=0 | `ExtraDataValue75::new(0)` [A* — §A*] | PASS |
| 795 | 117 | D0=arg u32; D1=0; byte D2=0 | `ExtraDataValue75::new(payload as i32)` [A*] | PASS |
| 797 | 136 | D0=source!=null?[src+0xC]:0 (binary stores 0 explicitly) | `ExtraDataValue88::new(source_payload.unwrap_or(0))`; doc comment states the explicit-zero behaviour accurately (S6 fixed, not copied from w27) | PASS |
| 814 | 84 | D0=0; D1=0; D2=0.0f | `ExtraFloatValue54::new(0.0)` [A* — §A*] | PASS |
| 815 | 83 | D0=0; D1=0; byte D2=0 | `ExtraData::ExtraObject53(ExtraObject53)` unit variant [A*] | PASS |
| 818 | 87 | D0=0; D1=0 | `ExtraPair57::new(0, 0)` {data, extra:u32} | PASS |

Partial-width convention (byte/word stores modelled as full fields, unwritten upper bytes = 0) is the file-level convention already RA-passed for this slice on w27; no stored byte differs. No ctor performs any extra store: each `::new` body was read — all are plain field installs of exactly the listed arguments.

## Class A* no-reader re-confirmation (lines 794/795, 814, 815) — HOLDS, per row

Method: exhaustive census of **every mention** of the three variants in the full 7,294-line int6 file (grep, all lines listed and classified), covering all reader surfaces int6 exposes: `payload_dword_at`, `payload_float_at`, typed getters, `is_not_equal`, save reconstruction, save serialization, and the w27-model audited readers carried in the RA record (which read only the modelled D0 value for these types).

- **Type 117 (794/795)** — unmodelled slots: D1 (+0x10), byte D2 (+0x14), both canon-zero. Readers of `ExtraDataValue75` in int6: type_id only; `is_not_equal` compares `value` (D0) only; typed getter returns the entry (its sole field is `value`); save reconstruction `117 => new(dword as i32)` reads ONE dword (D0); save serialization emits `v.value as u32` only (two sites). **No `payload_dword_at`/`payload_float_at` arm exists for 0x75 at any offset.** No reader can observe +0x10/+0x14. **PASS.**
- **Type 84 (814)** — unmodelled slots: D0/D1 zero dwords; canon's only float store D2=0.0f. `ExtraFloatValue54` mentions: type_id, `is_not_equal` on `value` only, typed getter, the new ctor. **No payload arm for 0x54, no save reconstruction/serialization arm for 84 at all.** The modelled field holds 0.0, which equals every canon store of this type (0 / 0 / 0.0f), so the construction is value-exact under either field-offset reading (analysis seam S3). No reader can observe a non-zero difference. **PASS.**
- **Type 83 (815)** — all canon stores zero; variant is a unit struct. Mentions: type_id, `is_not_equal` arm is constant `false`, typed getter returns the unit. **No payload arm, no save arm, no field exists to read.** Nothing observable is unmodelled. **PASS** (and distinct from the G-D type-83 field-address exclusion: that row lends a &mut and needs storage; this ctor only stores zeros).

## Class B (line 231, type 67/0x43) — PASS
New variant matches the analysis spec exactly: struct `ExtraFloatValue43 { pub value: f32 }` with the file-standard derives (Clone, Debug, Default, PartialEq) and `new(value: f32)`; enum arm present; `type_id() => 0x43`; `payload_float_at` arm at 0xC => `Some(v.value)` and **no** `payload_dword_at` arm (float-kind convention preserved); `is_not_equal` arm `(a, b) => a != b` — the float-variant form (derived PartialEq over the f32 field, same shape as ExtraFloatValue54's arm); typed getters `get_extra_float_value43`/`_mut` keyed by `get_by_type(0x43)`. The ctor `new_for_type_67()` stores 0.0, reproducing fldz/fstp bit-exactly (+0.0 bits = 0). This is the float form the ledger-line-447 setter family expects (`extra->value = value` as float through this ctor, per the analysis's cross-reference): a float-typed field with a float projection is exactly what that family reads/writes; a u32 variant would have failed it. No list wrapper or save/load arm was added (correctly out of this re-home's scope).

## STAY row (line 248, type 90) — correctly NOT claimed
`grep new_for_type_90` over the new file: **absent** ✓. `ExtraNavMeshPortal { portal: u32 }` is unchanged (single field, pre-existing code, not in the diff). The impl's pin test `nav_mesh_portal_ctor_row_is_not_claimed` asserts the typed portal field and `payload_dword_at(0x10) == None`, documenting the missing slot. (Note, non-blocking: a Rust test cannot by itself prove a constructor's absence — that proof is this audit's grep; the test pins the *reason* for the stay, which is the part that can regress silently.)

## Tests — judgement on the 10 new tests
All 10 tests from the analysis plan are present in `strict_ctor_rehome_tests`, and the scoped run reported by the impl lane (94 passed / 0 failed = baseline 84 + 10) is consistent with the code read here. Discrimination, per test:
1. `strict_float_arg_ctors_store_argument_bits` — types 37/39/40/48/72 with 1.5, **−0.0 vs +0.0 bit discrimination**, and 0.0. Discriminating.
2. `strict_byte_arg_ctors_store_only_the_byte` — 0xAB and 0 for 38/74/49/78. Discriminating.
3. `strict_word_and_mixed_arg_ctors_route_arguments` — type 36 with 0xBEEF **and 0x8000** (pins the u16→i16→u16 top-bit path); type 13 via payload_dword_at at both offsets; type 47 via typed fields (see adaptations). Discriminating.
4. `strict_noarg_ctors_store_their_immediates` — every no-arg row's modelled elements, incl. type 19's third element bits == 0x3F7851EC and type 67 via payload_float_at. Discriminating for all modelled stores.
5. `strict_package_ctors_store_their_elements` — default via projections + typed fields; 6-arg with two flag patterns (T,F,T) / (F,T,F) — together they vary every flag individually. Discriminating (the w27 packed-dword patterns are not applicable to int6's bool-field model; typed flags are the equivalent-and-only path).
6. `strict_package_start_location_selects_and_stores` — both select branches, all 3 position elements + angle by bits. Discriminating.
7. `strict_value_or_zero_ctors_follow_their_source` — 117-with-payload (0xFEEDFACE) and 136 Some/None. Discriminating.
8. `new_variant_type_43_round_trips_through_list` — add → get_by_type(0x43) + payload_float_at + typed getter → remove → absent + has_type cleared. Discriminating for the new variant's full surface.
9. `nav_mesh_portal_ctor_row_is_not_claimed` — see STAY note above; adequate as a reason-pin, absence itself proven by grep.
10. `constructed_entries_are_found_by_lookup` — all 26 ctors (24 distinct-type entries in one list incl. prepend-set types 13/14, plus the 2 same-type ctors in a fresh list), whole-entry equality on lookup. Discriminating.

**Assertion-path adaptations (impl-disclosed) — verified equivalent, NOT weaker:**
- Types 72 / 47 / 136 asserted via typed fields because int6 has no projection arm for them (confirmed by census: no payload_float_at arm for ExtraFloatValue48, no payload_dword_at arm for ExtraIntValue2F/ExtraDataValue88). The typed-field assertions read the *same field the projection would have returned* (the projection arms elsewhere are one-line field returns), with the same expected values and bit-level checks (72: `to_bits()` incl. −0.0; 47: `value as u32` + `flag == 1`; 136: exact u32). Equal strength.
- `ExtraNavMeshPortal` in test 9 asserted via typed `portal` field for the same reason; the load-bearing assertion (`payload_dword_at(0x10) == None`) is unchanged.
**Weak tests: none.** Minor notes (non-blocking): test 4 checks type 87's D1 via the typed `extra` field rather than a second projection call (equivalent — same field); tests 4/7 inherently cannot assert the A* unmodelled slots, which is the A* judgement itself, not a test defect. The w27 tests' `next.is_none()` assertions have no int6 counterpart because int6 entries carry no next field — list membership is covered by tests 8/10 instead.

## Naming grep — CLEAN
Diff grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon VA/vtable addresses in added code, comments, or tests. Hex literals in the addition are only payload offsets (0xC/0x10/0x14), test fixture values, type bytes in doc comments, and the float constant bits 0x3F78_51EC (a value, not an address).

## Seams
- NON-BLOCKING — A* PASS rests on the closed-surface census above: it proves no reader *in int6's extra_data.rs* (projections, getters, equality, save/load) can observe the unmodelled zero slots. A future reader added for types 117/84/83 at those offsets would need its own audit; that is true of every A* row since GBGC S4 and does not weaken these four verdicts.
- NON-BLOCKING — test 9's absence-pin limitation (see STAY section); the absence is grep-proven by this audit.
- No BLOCKING seams. No divergent element found in any row.

## Overall verdict: **PASS — 26/26 rows element-identical to the canon traces on the int6 model; line 248 (type 90) correctly not claimed.**

No code changes, no ledger edits, no flips made by this lane (read-only audit).
