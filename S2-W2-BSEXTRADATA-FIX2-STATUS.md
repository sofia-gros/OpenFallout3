# S2-W2-BSEXTRADATA-FIX2 STATUS

Lane: S2-W2-BSEXTRADATA-FIX2 (fix lane for the 6 element mismatches +
E0277 from S2-V-BSEXTRADATA). State: **DONE 2026-12-05.** Worktree
A:\Project\openfo3-s2-w15 (branch port/s2-w15), stacked on 1f3aced.
Commit: **3bd286e** (local only, no push). NO builds/tests run (per
brief; the form_runtime E0433 integration-dependency block is not this
lane's). File changed: crates/fo3_gamebryo_core/src/extra_data.rs only
(+23 / −10). PC copy SHA-256 verified identical to the edited scratch
copy (658ab1fd…). Added-lines grep: zero decompiler identifiers.

## Canon verification (each item checked against its canon body in
## f3_decomp src/f3staging/f3blk_00400000_o2.cpp BEFORE editing)

1. **Save-size walk** — FIXED. Canon save-size body: case 0x2A adds 6
   when flags&0x1000; case 0x2F sits in the size+=0 group. Port arm
   changed from `ExtraIntValue2F` to `ExtraLock`; 0x2F now falls in the
   default zero-size arm (and gains no type byte, matching canon).
2. **ExtraLock comparator** — FIXED. Canon lock comparator compares
   field_08, field_04, the key's level category, field_0c, field_10.
   The enum comparator arm now calls
   `LockData::is_not_equal_categorized`; `differs_from` and
   `compare_list` both dispatch through that enum comparator, so both
   are routed through the categorized body.
3. **ExtraScript comparator** — FIXED. Canon script comparator returns
   `script != other->script` only. Enum arm now compares `a.script !=
   b.script`; `script_data` no longer compared.
4. **remove_all_copyable** — FIXED. Canon body (RemoveAllCopyableExtra)
   unlinks/deletes copyable entries with no presence-bit (MarkType)
   call. The port's per-removal `mark_type(type, false)` removed;
   presence bits stay set after the call.
5. **TESFile XHLT** — FIXED. Canon case reads an int and calls the
   type-0x25 setter with `(float)iValue`. Port now reads the word as
   `i32` and passes `as f32` to `set_health_percentage` (was: float
   bits via the real reader).
6. **TESFile XESP** — FIXED. Canon enable-parent swap swaps only the
   reference word. Port now reads the flags word unswapped
   (`word(.., 1, false)`); only the reference word honours the file's
   byte-swap flag.
7. **E0277 (extra_data.rs:165)** — FIXED. `ExtraDataList` no longer
   derives `Default`; a manual `impl Default` builds the cache with
   `std::array::from_fn(|_| None)`. All default values unchanged
   (empty entries, zeroed presence, all-None cache).

## Not touched
- Everything else in extra_data.rs; the known form_runtime E0433
  integration-dependency errors (w14 surface, integration-time).
- The lower-confidence remove_non_persistent_cell_data presence-bit
  note in the verification report was NOT in this lane's assignment
  and was left unchanged.

Scratch: ~/workspace/openfallout3/step2-scratch-bsextradata-fix2/
(extra_data.rs as committed, extra_data.rs.orig).
Next: S2-V-BSEXTRADATA re-runs check+test and the comparator/save-size
elements on 3bd286e.
