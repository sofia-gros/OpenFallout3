# S2-RA-F4-M1-2 — Re-audit of fix 115bafb (port/s2-w76) — COMPLETE

Lane: S2-RA-F4-M1-2 (VM re-audit, READ-ONLY; no code/ledger edits made)
Subject: commit 115bafb7d5b5dc64a565f699d2db9a960131c833 on port/s2-w76, parent 0e4f4ee
File: crates/fo3_esm/src/form_accessors.rs only (+118/−25)

## Verdicts
- **ledger-S015 line 299 (MagicHitEffect dtor, canon 0x006b1ea0): PASS** — the FAIL is cured.
- **ledger-S003 line 436 (TESForm dtor): PASS carries over** — tes_form.rs blob identical (see Q2).

## Evidence base (own verification)
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe).
- Canon 0x006b1ea0 disassembled by me (objdump).
- Diff 0e4f4ee..115bafb fetched from PC via ssh-pc.sh `git show`; full file fetched via `git archive` + tar, CRLF→LF normalised blob SHA-1 = **90f9188920b15e3704ffa90a03ff9f0760e810f1**, matching PC `git ls-tree 115bafb` for form_accessors.rs ✓. Audit performed on the verified blob.
- Diff stat: 1 file only (form_accessors.rs) ✓. Naming grep on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? ✓.

---

## Q1 — MagicHitEffect FAIL cured? YES

Canon (my disasm): 0x6b1eca `movl $0xe0b30c,(%esi)`; 0x6b1ed0 `mov 0x18(%esi),%eax` — **32-bit owner load**; `test %eax,%eax`; 0x6b1edd `movl $0,0x1c(%esi)` — **independent 4-byte +0x1c zero, unconditional, before the branch** (je at 0x6b1ee4); owner≠0 → 0x6b1ee6 `mov 0x40(%eax),%eax` (list from zero-extended owner), list≠0 → `call 0x421610`; 0x6b1eff `movl $0,0x18(%esi)` — **4-byte owner clear AFTER the remove call**; `call 0x5af3a0` base, last.

Port `MagicHitEffectState::destroy` at 115bafb, element-by-element:
1. Vtable word @+0x00: `(base as *mut u32).write(own_vtable)` ✓ (tests pass 0xe0b30c).
2. Owner load: `(base.add(0x18) as *const u32).read()` — 32-bit dword only, no span into +0x1c ✓ **(was 8-byte pointer read — FIXED)**.
3. +0x1c zero: `(base.add(0x1c) as *mut u32).write(0)` — 4-byte, unconditional, after the load and before the owner branch ✓ (canon order: load, then zero, then branch).
4. Null test on the u32 (`owner != 0`); dereference via `owner as usize as *const u8` — zero-extension of the dword ✓; list = pointer read at owner+0x40; list non-null → remove hook ✓.
5. Owner clear: `(base.add(0x18) as *mut u32).write(0)` — **4-byte store, after the remove call** ✓ **(was 8-byte — FIXED)**. A +0x1c write made by the remove hook now survives the clear, as in canon (the clear touches only +0x18..+0x1b).
6. Base hook last ✓.

### The RA's two diverging classes — both cured
- **Class A (owner≠0, field_0x1c≠0 at entry): CURED.** The composite `(field_0x1c<<32)|owner_dword` no longer exists; the port dereferences the zero-extended owner dword alone, i.e. the real owner.
- **Class B (owner==0, field_0x1c≠0): CURED.** The u32 load is 0 regardless of +0x1c, so the port takes the null-owner path (no list read, no remove hook), exactly as canon.

### Test judgement
- **Class B fixture RESTORED** in `destroy_with_null_owner_skips_removal_but_runs_base`: plants +0x1c = 0x11223344 with owner dword 0; asserts events == ["base"] only, REMOVE_LISTS empty, +0x1c zeroed, +0x18 still null ✓ — the exact state the old code crashed on.
- **Class A test ADDED** (`destroy_with_owner_and_nonzero_field_0x1c_uses_real_owner`): owner dword nonzero (low-page owner), +0x1c = 0xa5a5a5a5; asserts events ["remove","base"], hook received the list from the **real** owner's +0x40, hook observed +0x1c already zeroed (FIELD_1C_AT_REMOVE == [0]) and owner slot not yet cleared (OWNER_SLOT_NONZERO_AT_REMOVE == [true]); final +0x18/+0x1c both 0, vtable word 0xe0b30c ✓.
- **32-bit fixture planting corrected**: full-path test now plants +0x1c = 0x77 first, then the owner as `(base.add(0x18) as *mut u32).write(owner_ptr as u32)` — the 0x77 genuinely survives to entry (previously clobbered by the pointer-width plant); its remove-time observations (+0x1c zeroed, owner not yet cleared) are now measured on a canon-representable entry state ✓. Null-list test likewise plants the owner at u32 width ✓. Hook's owner-slot observation read also corrected to u32 ✓.
- **Low-page allocator (`low_page()`, test module only): NO distortion.** It lives inside `#[cfg(test)] mod magic_hit_effect_dtor_tests`; production code is untouched by it. Canon runs in a 32-bit process where every address fits the owner dword; this x64 host's heap sits above 4 GiB, so a Vec-backed fake owner could not be represented in the u32 slot at all (the fix lane's first run crashed on truncation). `low_page()` (Windows: VirtualAlloc with hints 0x10000000… stepping 0x01000000, all < 4 GiB; unix: mmap MAP_32BIT) supplies a zeroed page whose address is exactly the planted u32 — the value production code receives is the true address of the fake owner, so production behaviour (zero-extend, read +0x40) is exercised exactly as canon. It changes only where the fixture lives, not what production does with the values ✓.

### Non-regression
Diff hunks touch only the destroy doc/code and the dtor test module. The struct layout and the flipped +0x1c accessor rows (`field_0x1c: i32` at +0x1c, `set_field_0x1c_to_zero`, their tests) are not in any hunk — unaffected ✓.
Note (cosmetic, not a verdict element): the fix report flags that the struct `owner` field's doc comment still carries the old "pointer width" wording; the destroy doc is corrected. No behavioural effect.

---

## Q2 — TESForm half untouched? YES — PASS carries over
PC `git ls-tree`:
- tes_form.rs @115bafb = `78c790f4853ccb772069462dba582fbee414f25c`
- tes_form.rs @0e4f4ee  = `78c790f4853ccb772069462dba582fbee414f25c`
Identical blob (matches the CK record 78c790f4…). The diff touches no file other than form_accessors.rs, so the RA-F4-M1 PASS on ledger-S003 line 436 carries over without re-audit ✓.

## Scratch
~/workspace/openfallout3/s2-ra-f4-m1-2-scratch/ (diff.txt, form_accessors_raw.rs) — not a deliverable.
