# S2-F4-N6A-FIX Status

- Started: 2026-12-06 07:18 JST
- Task: destroy_start_menu allocate-if-null branch — swap zero stores to [block+4]=0 then [block]=0 (canon VA 0067f3f0, stores at 0x67f4bc / 0x67f4bf)
- Worktree: PC A:\Project\openfo3-s2-w108, branch port/s2-w108, base HEAD verified 5ac1638fa16c54bb1c850bd57f5f6e0e14aa514c (tracked tree clean apart from untracked target-w108/)
- File: crates/fo3_gamebryo_core/src/menu_dtors_extra.rs

## Binary verification (own, this lane)
- Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — VERIFIED ✓ (also p12-3-scratch copy same MD5)
- Own objdump of VA 0067f3f0 (destroy_start_menu):
  - 0x67f4a3: mov 0x10770b0,%eax (global slot); cmp null; jne skip-alloc
  - allocate-if-null: push 8, call 0x86b930; cmp null
  - **0x67f4bc: mov %ebx,0x4(%eax) — [block+4]=0 (ebx=0) FIRST**
  - **0x67f4bf: mov %ebx,(%eax) — [block]=0 SECOND**
- Canon order CONFIRMED: +4 before +0. Brief claim correct.

## Fix
- Port before: write_unaligned(slot as *mut u32, 0) then write_unaligned(slot.add(4) as *mut u32, 0)
- Port after: write_unaligned(slot.add(4) as *mut u32, 0) then write_unaligned(slot as *mut u32, 0)
- Edited via local copy + scp (inline quoted options); SHA-256 both sides d36bcd2b68330a6f1e297c672bfd79a0e4f97090d19bf648b8490c8eeb6d0b27 ✓
- No tests added/modified. lib.rs untouched.

## Tests (PC, scoped)
- cargo test -p fo3_gamebryo_core, CARGO_TARGET_DIR=A:\Project\openfo3-s2-w108\target-w108
- Result: **887 passed / 0 failed** (plus 0-test suite ok) — unchanged count as expected ✓

## Commit
- **New commit: b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc** on port/s2-w108, on top of 5ac1638
- Message: "Fix StartMenu dtor zero-store order to match canon"
- git show HEAD diff proof — entire production diff is the two-line order swap:
```
@@ -1687,8 +1687,8 @@ pub fn destroy_start_menu(
         slot = (hooks.memory_alloc)(8);
         if !slot.is_null() {
             unsafe {
-                ptr::write_unaligned(slot as *mut u32, 0);
                 ptr::write_unaligned(slot.add(4) as *mut u32, 0);
+                ptr::write_unaligned(slot as *mut u32, 0);
             }
         }
         globals.start_list_slot = slot;
```
- 1 file changed, 1 insertion(+), 1 deletion(-). Post-commit status: clean apart from untracked target-w108/.
- Ledgers NOT flipped. STEP2-STATUS.md NOT edited.

## State: DONE
