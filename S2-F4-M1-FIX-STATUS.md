# S2-F4-M1-FIX — PC fix lane (family #4 slice M1: MagicHitEffect owner-slot width)

Lane: S2-F4-M1-FIX (PC fix lane; branch port/s2-w76, PC worktree A:\Project\openfo3-s2-w76)
Target commit base: 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f
Scope: ONLY crates/fo3_esm/src/form_accessors.rs (MagicHitEffectState::destroy owner access + its test module). TESForm half NOT touched.
NO PUSH. Windowless PC work only.

## Stage log
- EARLY-STATUS written; RA record read (S2-RA-F4-M1-STATUS.md: MHE row FAIL — owner load/clear at pointer width vs canon 32-bit dword at +0x18; +0x1c independent dword).
- PC w76 entry state VERIFIED: HEAD 0e4f4ee30babb2729b45bbdbb0fc61fd1493f92f, branch port/s2-w76, clean tree.
- Canon VERIFIED by my own disasm (see below). Port destroy + test module read in full.
- Pre-stated post-fix expectation: baseline 821 (esm lib 351, esm integration 37, core lib 433) + 1 net new test (Class A) = **822 total, 0 failed** (esm lib 352). Fixture corrections (full-path owner plant, null-list owner plant, Class B restore inside the existing null-owner test) change no counts.
- BASELINE at 0e4f4ee (PC, private target dir target-f4m1fix): esm lib 351 passed, esm integration 37 passed (9+1+6+8+5+6+2 across suites), core lib 433 passed — **821 total, 0 failed** ✓ matches FIN2 expectation exactly.
- Fix prepared in VM scratch (s2-f4-m1-fix-scratch/form_accessors.rs): production owner load/clear at u32 width + destroy doc updated to match; test module: hook owner-slot observation at u32 width; full-path fixture corrected (owner planted as 32-bit dword, 0x77 at +0x1c now genuinely survives to entry); null-list fixture corrected (owner planted as 32-bit dword); Class B fixture restored in the null-owner test (+0x1c = 0x11223344, owner = 0); Class A test added (+0x18 owner dword nonzero, +0x1c = 0xa5a5a5a5, remove hook must receive the list from the real owner's +0x40 and observe +0x1c already zeroed / owner not yet cleared).
- [in progress] Applying fix to PC worktree and running full test.
- FIRST POST-FIX RUN FAILED (esm lib, STATUS_ACCESS_VIOLATION): root cause found — this x64 test process's heap addresses are ~0x21b_2d7b6840 (probe-verified with rustc on the PC), far above 4 GiB, so a Vec-backed fake owner block's address cannot be planted in the 32-bit owner slot (truncation → unmapped address). Canon is a 32-bit process where every address fits the dword. Fixture remedy (test module only, production code unchanged): fake owner blocks are placed on a page allocated below 4 GiB (VirtualAlloc with low hints on Windows; mmap MAP_32BIT on unix), so the planted u32 owner value is the block's exact address. The three owner-present tests (full-path, Class A, null-list) use it.

## Width-table note (Window 60 gate) — slot widths for MagicHitEffect destroy
| slot | canon | port (post-fix) |
|---|---|---|
| +0x18 owner | 32-bit dword (load, null-test, 4-byte clear; zero-extended for owner->+0x40 list read) | u32 access |
| +0x1c field | dword, zeroed by independent 4-byte store before owner branch | i32 (4-byte zero store, unchanged) |
| +0x00 table word | caller-supplied vtable word | caller-supplied, as before |

## Baseline / final counts
- Baseline @0e4f4ee: esm lib 351, esm integration 37, core lib 433 = **821, 0 failed**.
- Final @115bafb: esm lib **352**, esm integration **37**, core lib **433** = **822, 0 failed** — exactly the pre-stated expectation (baseline + 1 net new Class A test; fixture corrections count-neutral).

## Result — COMPLETE
- Commit: **115bafb** on port/s2-w76 (local only, NO PUSH), parent 0e4f4ee. Tree clean after cleanup.
- Production diff (form_accessors.rs, MagicHitEffectState::destroy only): owner load `(base.add(0x18) as *const *mut u8).read()` → `(base.add(0x18) as *const u32).read()`; null test on the u32; list read uses `owner as usize as *const u8` (zero-extended dword as address); owner clear `(base.add(0x18) as *mut *mut u8).write(null_mut())` → `(base.add(0x18) as *mut u32).write(0)`. Destroy doc comment updated to state the 32-bit width. Nothing else in production code; TESForm half untouched.
- Test-module changes (all named): (1) NEW Class A test `destroy_with_owner_and_nonzero_field_0x1c_uses_real_owner` (owner dword nonzero, +0x1c = 0xa5a5a5a5; remove hook receives the list from the real owner's +0x40; hook observes +0x1c already zeroed and owner slot not yet cleared). (2) Class B fixture RESTORED in `destroy_with_null_owner_skips_removal_but_runs_base` (+0x1c = 0x11223344, owner = 0 → base hook only, +0x1c zeroed, +0x18 stays 0). (3) Fixture correction, full-path test: owner planted as a 32-bit dword (was pointer-width, clobbering the claimed 0x77 at +0x1c; 0x77 now genuinely present at entry). (4) Fixture correction, null-list test: owner planted as a 32-bit dword. (5) Remove-hook owner-slot observation read at u32 width. (6) `low_page()` test helper: fake owner blocks sit on a page below 4 GiB (VirtualAlloc low hints / mmap MAP_32BIT) because this x64 host's heap is above 4 GiB and a 32-bit owner slot cannot hold a heap address — canon's 32-bit process has no such constraint. All other pre-existing MHE/TESForm tests unmodified.
- Note for coordinator (out of my scope, left untouched): the `owner` field's doc comment on the struct still says the teardown reads/clears the slot "at pointer width through the raw layout" — now stale wording on the field doc only; the destroy doc is corrected.
- Cleanup: private target dir target-f4m1fix deleted; probe/test-log scratch on PC deleted. PC free space after cleanup: A: 107,968,458,752 bytes (~100.6 GiB), C: 34,868,551,680 bytes (~32.5 GiB) — both above the 30 GB floor.

## Canon verification (binary governs) — DONE, own disasm
- Exe MD5: cca1519163124089e768cfe336c416a5 ✓ (matches brief).
- Dtor 0x006b1ea0 disasm (objdump, VM copy): 0x6b1eca `movl $0xe0b30c,(%esi)` vtable word; 0x6b1ed0 `mov 0x18(%esi),%eax` — **32-bit owner load**; `test %eax,%eax`; 0x6b1edd `movl $0,0x1c(%esi)` — **independent 4-byte +0x1c zero, unconditional, before the branch**; if owner != 0: `mov 0x40(%eax),%eax`, if list != 0 `call 0x421610`; 0x6b1eff `movl $0,0x18(%esi)` — **4-byte owner clear AFTER the remove call**; base call last. Confirms RA exactly: owner is the zero-extended 32-bit dword at +0x18; +0x1c is never part of the owner value or clear.
