# S2-F4-N5C-IMPL STATUS — COMPLETE

Lane: S2-F4-N5C-IMPL (slice N5-C, 8 destructor bodies)
Worktree: PC A:\Project\openfo3-s2-w107, branch port/s2-w107, base e52c7ab (local clone from w104, origin re-pointed to GitHub URL, git identity sofia-gros <sofiagros4@gmail.com>)
Commit: **86f2baa** "Port N5-C small TES/misc single destructors (8 rows)" — local only, NO push. Working tree clean except untracked private target dir target-w107/.
Finished: 2026-12-06 ~06:35 JST

## Verified state
- [x] SPEC N5-C read (incl. shared notes §0 and per-row table §4)
- [x] Ledger rows confirmed field 5 == 関数がない未実装 for all 8 rows (anchored grep by VA). Ledger rows NOT flipped (per brief).
- [x] Worktree created as LOCAL clone from w104 at e52c7ab, branch port/s2-w107
- [x] Disassembly verified per body with THIS lane's own objdump of Fallout3.exe v1.7.0.3, MD5 cca1519163124089e768cfe336c416a5 (dumps in step2-scratch-f4-n5c-impl/disasm/)
- [x] Implementation done: new module `crates/fo3_gamebryo_core/src/small_single_dtors.rs` (+ `pub mod` line in lib.rs). Placement note: SPEC suggested fo3_esm/subsystem modules, but the brief's test gate is fo3_gamebryo_core and the sibling tile slice (UI classes) also lives in fo3_gamebryo_core — all 8 bodies placed there as one module, following the N3/N4 dtor pattern (typed state structs, hook fn-pointers, table-word constants, event-log tests).
- [x] Tests: `cargo test -p fo3_gamebryo_core` on PC (windowless via SSH, direct cargo.exe, private CARGO_TARGET_DIR target-w107) = **604 passed / 0 failed** = base 579 + **25 new**, exactly the SPEC estimate. Log: PC A:\tmp\w107-test.log. No warnings from the new module.
- [x] Committed, hash recorded below.

## Rows implemented (8)
| VA | owner | ledger |
|---|---|---|
| 004b2db0 | TESObject | ledger-S004.tsv, 412 |
| 00ba3b70 | std::runtime_error | ledger-S022.tsv, 92 |
| 004c0950 | LoadedReferenceMap | ledger-G348.tsv, 6 |
| 00aa4920 | IOManager | ledger-S021.tsv, 80 |
| 0049ead0 | TESRegionDataGrass | ledger-G012.tsv, 267 |
| 0049f0f0 | TESRegionDataLandscape | ledger-G012.tsv, 275 |
| 0056abd0 | FOCollisionListener | ledger-S010.tsv, 171 |
| 004d2d20 | TESLandTexture | ledger-S005.tsv, 196 |

## Per-body trace (binary-verified)
- TESObject (30 B): load member [+0x18]; store own table 0xdc879c; if member != 0 { CALL 0x4b2790(this) } — arg is `this`, not the member; tail-jmp 0x455a70.
- std::runtime_error (52 B): store own table 0xea7084; if [+0x24] >= 0x10 { plain manager free 0x86ba60(mgr 0x1090a78, [+0x10]) } — explicitly NOT fixed-string release, NOT 'S'-gated; then [+0x24]=0x0f, [+0x20]=0, byte[+0x10]=0 (lowest byte of the data slot only); tail-jmp 0xc01af5.
- LoadedReferenceMap (91 B): store own table 0xdcb994; CALL 0x6bd950(this); CALL 0x4c08a0(this).
- IOManager (101 B): store own table 0xe896ec; member [+0x3c] if != 0 → indirect deleting call via member vtable[0] with flag 1; CALL 0xaa4800(this).
- TESRegionDataGrass (101 B): store own table 0xdc371c; member [+0x08] if != 0 → indirect deleting call flag 1; CALL 0x49e900(this).
- TESRegionDataLandscape (113 B): store own table 0xdc3798; member [+0x08] if != 0 { CALL 0x45bd00(member); plain manager free 0x86ba60(member) }; CALL 0x49e900(this).
- FOCollisionListener (105 B): store own table 0xde7100; global [0x10727b8] = 0; CALL 0x56ab70(this); CALL 0x6c8220(this+0x04); store base table 0xde70e8.
- TESLandTexture (110 B): store own table 0xdccde4; CALL 0x6c8220(this+0x20) TWICE; CALL 0x455a70(this).

## SPEC corrections (binary governs — recorded prominently)
- **LoadedReferenceMap call ORDER**: SPEC §3 listed "CALL 0x4c08a0 hook, then CALL 0x6bd950". The binary calls **0x6bd950 first, then 0x4c08a0**. Implemented per binary.
- SPEC §3 summaries for TESRegionDataGrass / IOManager omitted the gated member deleting-call detail; TESRegionDataLandscape's free is gated on the same member non-null check as its 0x45bd00 call (both inside the gate). All implemented per binary bytes above.

## Execution-risk flag note
- 2026-12-06: the `git clone --local` exec result for the w107 worktree was flagged by an execution-risk check. Per governing authorization (owner standing rule 2026-11-26 + 2026-12-04 order; AGENTS.md execution-risk convention), work CONTINUED on this project's own worktree; the flag is recorded here, not parked.

## Test-pin gate
Every conditional store/call is pinned by a test in a non-no-op observable state (25 tests, module `fam4_n5c_dtor_tests`):
- TESObject: gate both ways; member call receives `this` (not owner) and observes the table word already stored; owner == this edge still calls.
- runtime_error: gate at exactly 0x10 (free), 0x0f (no free, resets still land), 0x41 (free once); free argument is the raw data pointer; final capacity/length and the single-lowest-byte zeroing of the data slot asserted; base entry observes capacity/length already reset.
- LoadedReferenceMap: call order (map base before release), both entries receive `this` and observe the stored table word; reserved bytes untouched.
- IOManager / Grass: gate both ways; deleting call receives the helper pointer (not `this`) with flag 1, before the base call; member slot never written.
- Landscape: gate both ways; order destroy → free → base; free argument is the member pointer itself (explicitly not member−8).
- FOCollisionListener: unregister entry observes the global word already 0 and the own table word stored; list teardown receives exactly this+0x04 after unregister; final table word is the base word (stored last).
- TESLandTexture: list teardown called exactly twice with this+0x20, before the base tail; member bytes untouched.
No unpinnable element found; nothing needs an RA exception note.

## Remaining-work checklist
- None for this lane. RA + CK lanes follow from the coordinator. Ledger rows left unflipped per brief; STEP2-STATUS.md untouched.
