# S2-RA-N6A-2 STATUS — narrow re-audit of N6A-FIX commit b9f163d

Checker lane, 2026-12-06. Scope ONLY: (a) the fixed StartMenu element now matches the
binary, (b) the fix commit changed nothing else. The other 9 rows and all other
StartMenu elements were PASS in RA-N6A (S2-RA-N6A-STATUS.md) and were NOT redone.

## VERDICT: PASS
StartMenu row now fully element-matched. Slice N6-A = **10/10 PASS** across
RA-N6A (9) + this re-audit (StartMenu fixed element).

## 2. Provenance — commit changed nothing else (VERIFIED on PC worktree)
- HEAD on port/s2-w108 = b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc, parent
  5ac1638fa16c54bb1c850bd57f5f6e0e14aa514c; tracked tree clean (only untracked target-w108/).
- `git diff 5ac1638..b9f163d`: exactly ONE file —
  crates/fo3_gamebryo_core/src/menu_dtors_extra.rs — **1 insertion / 1 deletion**,
  single hunk @@ -1687,8 +1687,8 @@ in `pub fn destroy_start_menu`:
```
-                ptr::write_unaligned(slot as *mut u32, 0);
                 ptr::write_unaligned(slot.add(4) as *mut u32, 0);
+                ptr::write_unaligned(slot as *mut u32, 0);
```
  i.e. exactly the claimed two-line swap of the zero stores, nothing else.
- Blob hashes (git ls-tree): menu_dtors_extra.rs 195fb02580c3f9283a026ddbdbd850106c0a249b
  → 57be687cc554788bd35a35f22ee527e0eaf7837e; lib.rs **a739f244bd96629fbfc84f4f980ee9455132518a
  in BOTH commits** (byte-identical).
- Full-tree `git ls-tree -r` comparison of the two commits: the ONLY differing entry
  is menu_dtors_extra.rs. All other files byte-identical.
- No test code changed: the sole touched file's sole hunk is inside the production
  function destroy_start_menu (not a test module). The fix lane's PC test record
  (core 887/0) is therefore unaffected by construction; tests were not re-run in
  this narrow lane (out of stated scope).

## 3. Element — fixed order matches the binary (own disassembly)
- Canon exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe,
  md5 cca1519163124089e768cfe336c416a5 — VERIFIED by me.
- My own objdump of VA 0067f3f0 (destroy_start_menu), allocate-if-null branch for
  global slot [0x10770b0]:
  - 67f4a3: `mov 0x10770b0,%eax`; 67f4a8: cmp %ebx,%eax (ebx=0, xor at 67f45b);
    67f4aa: jne 0x67f4ce (non-null → free path, branch skipped)
  - 67f4ac: push $0x8; 67f4b3: call 0x86b930 (alloc); 67f4b8: cmp %ebx,%eax;
    67f4ba: je 0x67f4c3 (alloc-failure skip)
  - **67f4bc: `89 58 04  mov %ebx,0x4(%eax)` — [block+4]=0 FIRST**
  - **67f4bf: `89 18     mov %ebx,(%eax)`    — [block]=0 SECOND**
  - then 67f4c7: mov %eax,0x10770b0 (slot store)
- Port at b9f163d (git show, lines 1690–1691 of menu_dtors_extra.rs):
  `ptr::write_unaligned(slot.add(4) as *mut u32, 0);` FIRST, then
  `ptr::write_unaligned(slot as *mut u32, 0);` SECOND.
- **Order matches the binary instruction order exactly (+4 before +0).** The single
  divergent element from RA-N6A is resolved; no other element was re-examined.

## 4. Ledger — not flipped (VERIFIED)
All 10 N6-A rows still read field 5 == 関数がない未実装:
- ledger-G015.tsv: 006421e0, 00649c10, 0065a270
- ledger-G016.tsv: 00666ca0, 0066cc10, 0067f3f0
- ledger-S014.tsv: 0062e040, 006313b0, 00633eb0, 00639770
No ledger, port code, or STEP2-STATUS.md edited by this lane.

## Evidence files (scratch: ~/workspace/openfallout3/step2-scratch-ra-n6a2/)
- git-diff.txt (stat/name-status/numstat/full diff), ls-tree-spot.txt,
  ls-tree-diff.txt (full-tree compare), disasm-startmenu-alloc-branch.txt,
  ledger-rows.txt

## State: DONE — PASS
