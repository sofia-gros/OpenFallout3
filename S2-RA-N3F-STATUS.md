# S2-RA-N3F STATUS — independent re-audit of slice N3-F
Lane: RA-N3F (VM-side reading only, no builds)
Target: commit f0f226f23c32a69dfcb6bbaff8bf4af278d27c04, branch port/s2-w98, parent 83c95e9
File: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs
Started: 2026-12-06 05:23 JST — COMPLETE

## Verdict: ALL 7 ROWS PASS
- F-1 BSParticleSystemManager 00aae5e0 PASS
- F-2 NiBSBoneLODController 00aafff0 PASS
- F-3 BSPortalGraph 00ab4500 PASS (ledger trace one line for 438 B body — F-N3-9 confirmed; judged against binary)
- F-4 BSFile 00bcd9b0 PASS
- F-5 BSAudioManager 00bd1ff0 PASS
- F-6 BSWin32AudioListener 00bd8270 PASS
- F-7 BSWin32GameSound 00bdaa50 PASS

## Method evidence
- Ledgers: all 7 rows field5 == 関数がない未実装 (S021:297/323/372, S023:250/422/517/539).
- Target file fetched via git cat-file blob from PC worktree; git hash-object of fetched
  target = 7208f9083061c7fdd3e163107086e313c1a81775 == commit tree blob; parent fetch =
  16fa02b81d6cc7f16cbaa027243881961ba3ad9f == parent tree blob.
- Diff vs parent: 1783 insertions, 0 deletions/modifications, in two hunks (after old
  line 2690: +920; at old line 3752: +863) — insertions-only, not a single EOF append.
- Decompiler-id scan (FUN_/DAT_/param_/Cls_) over both inserted regions: clean.
- Independent disassembly: objdump of Fallout3_ref.exe, MD5 cca1519163124089e768cfe336c416a5
  verified == required. All 7 bodies disassembled by this lane (scratch dis_*.txt).
- Blast radius: checked_ref_release + ref_object_base_teardown are pre-existing,
  unmodified by this commit; arithmetic verified at all 4 BSPortalGraph call sites.
  New helper release_until_zero verified at all 4 BSWin32GameSound call sites.
- Test-pin gate: 33 tests in mod fam4_n3f_dtor_tests; spot-checked portal skipped-branch
  (size/capacity survive), listener exactly-once (release returns 2, 1 call), game-sound
  counter placement (first release observes counter=9), BSFile both gate conditions.
  Finisher's "no in-principle pin limits" claim holds on spot check.
- No ledgers flipped, STEP2-STATUS.md untouched.
