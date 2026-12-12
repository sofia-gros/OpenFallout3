# S2-VV-90 STATUS — row 007ed3c0 (cparent make_command) flags fix

Updated: 2026-12-07 23:04 JST (start) / completed same session — DONE

## Task
- Canon: `src/f3staging/f3blk_007e0000_o2.cpp`, command ctor at 0x007ed3c0.
- Draft: `vm-drafts/cparent/crates/fo3_esm/src/rest.rs :: make_command`
- Spec from INV-15 (`inv-15/findings.md`): return value lacked flags; final flags should be 6.

## Self-verification against canon (not taking spec on trust)
- Canon 007ed3c0 body (f3blk_007e0000_o2.cpp:13367-13369): first steps are the
  seam call with argument 22, then `flags |= 6; useForm = true;`. In that
  struct, `flags` follows `type`, i.e. offset 0x1C.
- Base construction (f3blk_005a0000_o2.cpp:2530-2535): sets form type 0x49,
  calls the reset routine, then clears field at 0x7C; it does not write flags
  directly.
- Reset routine (same file, Owner at ~21980): `flags = 0;` unconditionally;
  later conditional `flags &= ~0x800` still leaves 0.
- Seam(22) routine (same file, Package at ~18336): argument 22 is not 17 (no
  conversion), type byte starts at -1 so body runs, neither switch has a
  case 22, and the only flags write in the whole routine is case 16
  (`flags |= 0x800000`), which is not taken for 22. Common tail sets
  unk24 = 0 and type byte = 22 only. So flags stays 0 through seam(22).
- Binary spot check: VM analysis copy `p12-3-scratch/Fallout3.exe`
  md5 = cca1519163124089e768cfe336c416a5 (matches INV-15 / original v1.7.0.3).
  Disassembly excerpts in inv-15: at 0x007ed41a `orl $0x6,0x1c(%esi)`
  immediately after the call at 0x007ed411; at 0x005a776d the reset stores
  0 to 0x1c(%esi). Consistent with canon text.
- Conclusion: NO discrepancy with INV-15 spec. Final flags = 0 | 6 = 6,
  and `|= 6` is a meaningful change, not idempotent.
- Caller check (own full search): `make_command` in
  `vm-drafts/cparent/**/*.rs` — only the definition in rest.rs; 0 call sites.
  Changing the return tuple breaks no caller.

## Fix applied
- File: `vm-drafts/cparent/crates/fo3_esm/src/rest.rs`, `make_command` only.
- Return type changed from `(i32, bool, f32, bool)` to
  `(i32, bool, f32, bool, u32)`: existing elements `(19, use_form, -1.0, true)`
  keep their exact order and types; `flags` is appended as the 5th element.
- Computation, in canon order immediately after `log.rec("seam(22)")`:
  `let mut flags: u32 = 0; flags |= 6;` — with comments noting flags starts
  at 0 because the base construction assigns 0 unconditionally and seam(22)
  does not change it. No decompilation-derived identifiers (no FUN_/DAT_
  style names) were introduced in code or comments.
- Local commit in cparent repo: `77cc806` "VV-90: fix make_command flags
  (007ed3c0)" — not pushed. PC tree and MG frozen payload were not touched.

## Tests
- Added discriminating test `rest::tests::t_vv90_make_command_flags`:
  asserts the full returned tuple equals `(19, true, -1.0, true, 6u32)`
  with no form, `(19, true, -1.0, true, 6u32)` with form only,
  `(19, false, -1.0, true, 6u32)` with owner, and
  `(19, false, -1.0, true, 6u32)` with reference — i.e. flags is present
  and exactly 6 in every branch and the other elements are unchanged.
- Run (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  dedicated CARGO_TARGET_DIR=vv-90/target, deleted after the run):
  `cargo test -p fo3_esm` (full crate, after an initial `rest::`-filtered run).
- Result, read from the actual log `vv-90/cargo-test.log` after the run:
  **457 passed, 0 failed** in total (420 unit tests in lib, including
  `t_vv90_make_command_flags ... ok`, plus 9+1+6+8+5+6+2 integration tests
  and 0 doc-tests). Exit code 0.
- Note: cargo is not on the default PATH on this VM; the toolchain binary
  under `~/.rustup/toolchains/1.99.1-*/bin/` was used explicitly.

## Open / unproven points
- None for this row. The tuple position of the new flags element (appended
  last) is a draft-side choice; INV-15 left the position to integration
  conventions, and there are no call sites to break.

