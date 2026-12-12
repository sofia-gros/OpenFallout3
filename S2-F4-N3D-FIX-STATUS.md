# S2-F4-N3D-FIX — Status

DONE 2026-12-06.

## Commit
- **017d71f112719e3d24727b529afe70a0895c2018** on branch port/s2-w96 (PC worktree A:\Project\openfo3-s2-w96), parent a8a920f. Local commit only, no push. Worktree clean after commit (private target dir removed).

## Change
- ONE new test in crates/fo3_nif/src/bhk_runtime_dtors.rs, in the existing #[cfg(test)] module s2_n3d_bhk_dtor_tests, modelled on `liquid_nonzero_gate_words_stop_before_removal`:
  - Name: `liquid_nonzero_first_gate_word_stops_before_removal`
  - Setup: found entry word at offset 0 = 1 (nonzero), word at offset 4 = 0; name present; counter starts at 7.
  - Asserts the exact event vector is only [registry_find, registry_attach, shape_teardown, base] — i.e. no registry_remove, no list_head_destroy, no manager_free of the found entry — and counter decrements 7 -> 6 (unconditional tail steps run exactly as prescribed).

## Production-byte-identical proof
- `git diff a8a920f HEAD --stat`: 1 file changed, 28 insertions(+), 0 deletions.
- `git diff -U2` vs a8a920f shows a SINGLE hunk (@@ -4220,4 +4220,32 @@) whose context header is `mod s2_n3d_bhk_dtor_tests` — the whole hunk is pure additions inside the #[cfg(test)] test module (which begins at line 3683 of the file). Zero hunks outside test code; production code byte-identical.

## Tests
- Scoped PC run: `cargo test -p fo3_nif` with private CARGO_TARGET_DIR=A:\Project\openfo3-s2-w96\target-f4-n3d-fix (never shared; removed after the run).
- Result: **199 passed / 0 failed** (baseline a8a920f = 198, +1 = the new test, which appears in the run as `liquid_nonzero_first_gate_word_stops_before_removal ... ok`). Doc-tests 0/0.

## Mutation reasoning (no production code was mutated)
- The production gate is `gate_word_0x04 == 0 && gate_word_0x00 == 0`; the new test sets word+0x00 = 1, word+0x04 = 0 and asserts the exact full event vector.
- If the +0x00 gate were dropped, the condition would reduce to word+0x04 == 0, which is true here, so registry_remove / list_head_destroy / manager_free events would be recorded and the exact-vector assert_eq would FAIL.
- Likewise, any inverted-priority gate in which the first-tested word (+0x04) being zero alone opens the removal block would produce those same three extra events and FAIL. Together with the pre-existing test (word+0x04 nonzero, word+0x00 zero), both gate words are now pinned as individually necessary for the removal cascade.
