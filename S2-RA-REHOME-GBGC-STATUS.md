# S2-RA-REHOME-GBGC — STATUS / VERDICT (independent re-audit, READ-ONLY, VM-side)

Subject: commit 788657548576c70451d1758ffe02f5c80d503638, branch port/s2-w34,
file crates/fo3_gamebryo_core/src/extra_data.rs. File fetched via git show from the
PC worktree; base = int6 2a18c2c file. Scratch: step2-scratch-ra-rehome-gbgc/
(new.rs, base.rs, full.diff).
NOTE: one ssh-pc exec result carrying this project's own git output was flagged by
an execution-risk check (the `head` failure); per owner pre-authorization, noted
and CONTINUED.

## VERDICT: PASS — 77/77 rows. Exclusion (line 685): JUSTIFIED.

## 1. Per-row audit (all 77, no sampling)
- Diff is pure insertion (+926/-0, 9 hunks), so every pre-existing body is
  byte-unchanged; primitives re-read in the audited file anyway:
  remove_by_type (:248-254) = invalidate_cache; unconditional first-match
  position() scan (NO presence gate); entries.remove(pos); unconditional
  mark_type(type,false) AFTER removal — element-equal to RA-GB's disassembly of
  canon 0x40a3f0 incl. the duplicate-clears-bit quirk (survivor lookup-invisible,
  exercised by the ported duplicate test). mark_type (:204-216) guards
  index<0x12 with bit 1<<(type%8), byte type>>3 — canon-identical. get_by_type =
  GA-proven 0x40a4c0 contract (has_type gate, dead cache, first-match find).
  add (:236-246): prepend set {0x0C,0x0D,0x0E,0x15,0x2B} insert(0), else push —
  Vec order ≡ canon chain order; type 45 appends.
- G-B (36): 12 entry_for_type_<T> delegating to get_by_type(T), types
  {45,47,29,72,85,90,94,95,96,110,117,115}; 24 remove_entry_for_type_<T>
  delegating to remove_by_type(T), types {16,45,41,64,42,43,21,33,37,36,63,13,
  48,62,86,78,69,65,66,61,74,77,85,91}. Sets match the analysis tables and
  RA-GB's independently reproduced 12-lookup/24-remove line split exactly.
- G-C (41): 22 no-arg new_for_type_<T> building the analysis-named variant with
  0; 19 one-arg with payload carriage verified against each target struct's
  first (+0xC) field IN THE AUDITED FILE: direct for u32/FormRef fields
  (FormRef=u32 alias :14) — types 4,129,8,89,16,41,44,33,34,63,70; `as i32`
  for i32 first fields — types 7 (ExtraCellMusicType.value:i32), 21
  (ExtraIntValue15), 32 (ExtraDataValue20), 35 (ExtraIntValue23), 77
  (ExtraInfoGeneralTopic.value:i32, aux len passed 0), 26 (ExtraValue), 12
  (ExtraIntValue0C). `as i32` is a bit-exact reinterpretation of the raw dword
  canon stores at +0xC; the GA projection arms read the same fields back
  `as u32`, so the round trip is the identity on all 2^32 values. PASS.

## 2. Seven new variants (0x09,0x12,0x2D,0x3E,0x5E,0x60,0x82): PASS
Each: struct ExtraDataValue<HEX>{value:u32}+::new, enum arm, type_id arm =
its hex byte, is_not_equal arm `a != b`, payload_dword_at arm at 0xC only
returning v.value verbatim, get/get_mut typed getters via get_by_type,
documented-partial doc comment (GA pattern). No G-C2 ctor row targets a new
variant (their ctor rows are the G-C1 zero ctors 9/18/130); where a caller
dword is planted (lookup/remove rows), payload_dword_at(0xC) returns it raw.

## 3. Exclusion line 685 (type 43): JUSTIFIED
grep: no new_for_type_43 anywhere. ExtraTeleport{data: TeleportData} holds the
record inline (TeleportData{door, position[3], rotation[3], serialized_len});
payload_dword_at has NO ExtraTeleport arm (returns None) — there is no dword
slot for canon's TeleportData* +0xC store. Same class as GA line-279. The
type-43 REMOVE row (line 328) is correctly still re-homed (unlink+drop only).

## 4. Seam S4 (line 785, new_for_type_85 -> unit ExtraObject55): NON-BLOCKING, re-confirmed
Exhaustive grep of the audited file for ExtraObject55: unit struct (:1013, doc
"ctor zeroes an actor field; plain getter returns the entry"), enum arm,
type_id 0x55, is_not_equal => false, the ctor, typed getter returning
&ExtraObject55 (the entry itself). payload_dword_at has NO 0x55 arm -> None.
The only other occurrences are inside the new test module's own helpers.
No production/int6 reader of a 0x55 payload dword exists or is reachable;
the ctor's observable return (entry with type identity 0x55) is exact.

## 5. Seams S1-S3, S5-S7: all NON-BLOCKING, re-confirmed on implemented code
- S1: mark_type <0x12 guard verified in-file; widest in-scope type 140 ->
  byte 17, inside the stored array. No row reaches byte 18+.
- S2: type 0x7B/123 appears in no G-B/G-C table or wrapper; no portals path.
- S3: NOT renamed — ExtraMultiBoundData (0x39 struct) and ExtraDataValue62
  (0x62) keep base names/lines (828/1085 in both files); new_for_type_57 ->
  ExtraMultiBoundData::new(0), new_for_type_98 -> ExtraDataValue62::new(0);
  both single-dword `data: u32`, traces identical.
- S5: remove = Vec remove + Rust drop of the typed variant = in-model
  destructor; unchanged from GA/GB-proven position.
- S6: new_for_type_77 passes data_serialized_len 0; field is int6's save-size
  auxiliary, canon ctor stores only +0xC (RA-GC: 7 instructions).
- S7: remove_by_type calls invalidate_cache(); cache never populated
  (get_by_type only reads it), so no stale-hit divergence is constructible.

## 6. Tests (14 in gb_gc_rehome_tests): PASS
Tables verified literally: ENTRY_TABLE 12, REMOVE_TABLE 24, NOARG 22, ARG 19,
cross-distinct, 43 in neither ctor table. Adaptations are exactly the
sanctioned ones: planting via public add; flag surgery via in-file access
(entries.clear(), mark_type(16,false)); unit types 85/95 compared by type_id.
Duplicate-survivor expectation INDEPENDENTLY verified: type 45 (0x2D) is NOT
in add's prepend set, so first-added is Vec[0] = canon chain head; canon
0x40a3f0 removes the first match and clears the bit unconditionally -> the
0xBBBB survivor remains and is lookup-invisible; the test asserts exactly
this. New tests: new_variant_types_round_trip_through_list exercises all 7
new types (construct/add/lookup-with-dword/remove/absent+flag-cleared);
teleport_ctor_row_is_not_claimed asserts ExtraTeleport payload_dword_at(0xC)
== None (premise verified in §3). Impl-recorded run: baseline 7 + 14 = 21
passed, 0 failed (PC scoped run; not re-run by this read-only lane).

## 7. Diff confinement: PASS
git diff-tree: exactly one file M crates/fo3_gamebryo_core/src/extra_data.rs.
Local diff base->commit: +926 added lines, 0 deleted/changed — matches the
claimed +926; get_by_type/remove_by_type/add bodies byte-unchanged.

## 8. Naming grep: PASS
Added lines and whole file: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon
addresses (0x004xxxxx / 0x40xxxx patterns) in code or comments incl. tests.
