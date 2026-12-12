# S2-RA-BSEXTRADATA-R STATUS

Lane: S2-RA-BSEXTRADATA-R (VM re-audit, NEW PROTOCOL: no builds).
State: **DONE 2026-12-05 — PASS on all scoped (FIX2-changed) elements.**
Worktree A:\Project\openfo3-s2-w15 @ 3bd286e (FIX2) on 1f3aced on
525ac36 on e941952, confirmed by git log via read-only PC SSH; PC
extra_data.rs SHA-256 = 658ab1fd… = the FIX2 lane's scratch copy
audited here; git status clean; stack diff for 3bd286e = exactly
1 file, +23 / −10.

## Brief discrepancy (flagged, not a code finding)
The brief's parenthetical list of "the 6 mismatches" (type-0x28
dispatch falling through to no-op, NiRefObject identity via
data_ptr, per-TESForm ExtraDataList pointer identity, the three
typed accessors' value-extraction semantics) does **not** occur in
commit 3bd286e or in S2-V-BSEXTRADATA-STATUS.md. The verifier's
actual 6 mismatches and the FIX2 lane's 6 fixes agree with each
other and with the git diff, so this lane audited those. If the
parenthetical items belong to another lane's stack, they need a
separate re-audit assignment; nothing in w15's FIX2 touches them.

## Scoped re-audit (canon: f3_decomp f3blk_00400000_o2.cpp primary)

1. **Save-size walk 0x2A arm — PASS.** Canon 004125c0: `case 0x2a:
   if (flags & 0x1000) size += 6;` and `case 0x2f` sits in the
   size+=0 group. Port: the +6/0x1000 arm now matches
   `ExtraData::ExtraLock` (type_id() = 0x2A, line 1689);
   ExtraIntValue2F (0x2F) falls into the `_ => {}` zero arm, and
   with prev_size == size and type != 0x1F it gains no type byte —
   canon-exact.
2. **ExtraLock enum comparator — PASS.** Canon 0041ce80 compares,
   in order: Data unk08, unk04, FUN_0041cda0 category of the key
   word, unk0C, unk10. Port enum arm now calls
   `LockData::is_not_equal_categorized`, whose field order is
   field_08, field_04, lock_level_category(key), field_0c,
   field_10 — identical; and `differs_from` / `compare_list` both
   dispatch through `ExtraData::is_not_equal`, so both routes reach
   the categorized body (previously unreachable from them).
3. **ExtraScript enum comparator — PASS.** Canon 0041d5a0 returns
   `script != extra->script` only. Port arm is now
   `a.script != b.script`; the struct's script_data field is no
   longer compared.
4. **remove_all_copyable presence bits — PASS.** Canon 0040a6b0
   unlinks/deletes copyable entries with no MarkType/presence-bit
   call anywhere in the body. Port: the per-removal
   `mark_type(type, false)` is gone; non-copyable entries are kept
   in order, presence bits stay set — matches.
5. **TESFile XHLT — PASS.** Canon 0041b640 case 0x544c4858 reads
   `int iValue` and calls the 0x25 setter FUN_0040b160 with
   `(float)iValue`. Port now reads `word(..) as i32 as f32` into
   `set_health_percentage` (sign-preserving int→float conversion),
   replacing the float-bits read.
6. **TESFile XESP swap — PASS.** Canon EnableParentData::Swap()
   (decomp struct, f3blk line ~34445) endian-swaps only m_iRef;
   the load case then passes m_iRef / m_iFlags to the setters.
   Port now reads the reference word with the file's swap flag and
   the flags word with `false` (as stored).
7. **E0277 Default fix — PASS (by construction; no build run in
   this VM lane).** `ExtraDataList` no longer derives Default; the
   manual `impl Default` builds entries = Vec::new(),
   presence = [0; 0x12], cache = `std::array::from_fn(|_| None)`
   over the 141-entry (0x8D) table — exactly the values the derived
   impl would have produced, with no remaining
   `[Option<usize>; 141]: Default` requirement. Clone/Debug derives
   retained; `new()` still routes through `default()`.

**Nothing else changed semantically:** the full 3bd286e diff was
read line by line — it contains only the 7 hunks above (plus their
comments). Naming check on added lines: zero decompiler
identifiers (FUN_/DAT_/Cls_/param_/local_ grep clean).

## Integration notes (standing facts, NOT fidelity issues)
- w15's extra_data.rs depends on w14's `fo3_esm::form_runtime`
  (the E0433 block from the first verification); integration-time
  only, untouched by FIX2 and by this audit.
- w15 and w17 both created `crates/fo3_gamebryo_core/src/
  extra_data.rs` with different content; the two modules must be
  merged/renamed at integration.
- Out of scope and unchanged, per the first verification: the
  lower-confidence remove_non_persistent_cell_data presence-bit
  note was not part of FIX2 and was not re-audited here.

## Verdict
**PASS** — all 6 verifier mismatches + the E0277 fix now match
canon element-for-element; no other semantic change in the stack.
Compile confirmation of the E0277 fix belongs to the coordinator's
PC scoped build/test on 3bd286e (this lane runs no builds under
the new protocol).
