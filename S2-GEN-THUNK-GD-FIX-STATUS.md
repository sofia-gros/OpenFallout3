# S2-GEN-THUNK-GD-FIX — Status

- Started: 2026-12-06 07:21 JST
- Task: GD-C2 modelled static initial vtable must be canon base vtable 0x00dbf320, not 0. Nothing else changes.
- PC worktree: A:\Project\openfo3-s2-w112, branch port/s2-w112, HEAD verified 9edef1860596b4f35222335945bb5eca5ea70cee, tracked tree clean apart from untracked target-w112/
- File: crates/fo3_ui/src/exit_cleanup_thunks.rs
- Scratch: ~/workspace/openfallout3/step2-scratch-gen-thunk-gd-fix/
- Authorization: git/build/test pre-authorized (owner 2026-11-26 + 2026-12-04). Execution-risk flags on project output: note and continue.

## Canon verification (own, from the exe)
- Exe: A:\SteamLibrary\steamapps\common\Fallout 3 goty\Fallout3.exe, MD5 (certutil) = cca1519163124089e768cfe336c416a5 — matches brief.
- PE: imagebase 0x00400000; .data RVA 0x00b46000, raw ptr 0x00b44200. VA 0x00f4bf78 -> file offset 0x00b4a178.
- 16 bytes at that offset (read on PC via .NET File seek): `20 f3 db 00 00 00 00 00 00 00 00 00 00 00 00 00`
  => +0x00 = 0x00dbf320 (LE), +0x04/+0x08/+0x0c = 0. CONFIRMED.

## Edit
- Existing constant used: `pub const GD3_SPECIAL_BASE_VTABLE: u32 = 0x00db_f320;` (line 565, pre-existing).
- Local copy edited (CRLF preserved), scp back with inline quoted options.
- SHA-256 local = PC = 97478e4beb6d7cb072489d921456033a0ab8223b5e7f89d7a08a56315ce16b46.
- git diff (PC, pre-commit): exactly 2 lines in 1 file:
  - line 627 (production): `static GD3_SPECIAL` initialiser `vtable: 0` -> `vtable: GD3_SPECIAL_BASE_VTABLE`
  - line 984 (test reset_gd_state): `vtable: 0` -> `vtable: GD3_SPECIAL_BASE_VTABLE`
  - lib.rs untouched; no other files.

## Progress
- [x] Verify HEAD / clean tracked tree on PC
- [x] Verify canon value from exe
- [x] Inspect current file (GD3_SPECIAL init, test reset)
- [x] Edit local copy, scp inline quoted, SHA-256 verify
- [x] Scoped test: cargo test -p fo3_ui, CARGO_TARGET_DIR=target-w112 — EXIT=0, suites 234+1+2+0 = **237 passed / 0 failed** (unchanged count). Full log on PC: A:\tmp\gd-fix-test.log. (First piped run showed exit 1 from PowerShell NativeCommandError stderr noise; the file-redirected rerun is authoritative: EXIT=0, all suites ok.)
- [x] Commit on port/s2-w112

## Commit
- New commit: **9d563450baa2167eb971a8fde6c154924dc498d4** on port/s2-w112, parent 9edef1860596b4f35222335945bb5eca5ea70cee.
- Message: `fix(fo3_ui): GD3_SPECIAL initial vtable is canon base vtable 0x00dbf320`
- git diff HEAD~1 HEAD proof: exactly the 2 lines above (1 production initialiser at line 627, 1 test reset at line 984), 1 file changed, 2 insertions / 2 deletions. lib.rs untouched. Tracked tree clean after commit (only untracked target-w112/).
- Ledgers NOT flipped; STEP2-STATUS.md NOT edited (per brief).

## Log
- 07:21 lane started, status created.
- 07:22 canon verified; edit applied and diff proven (2 lines).
- 07:23 tests 237/0; committed 9d56345. Lane DONE.
