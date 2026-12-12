# S2-RA-N3D-2 — Narrow re-audit of N3D-FIX test addition

DONE 2026-12-06. **VERDICT: PASS** (all 4 checks). Target commit 017d71f112719e3d24727b529afe70a0895c2018 on port/s2-w96 (PC worktree A:\Project\openfo3-s2-w96), parent a8a920f73a176b1a159c5d95a632ed5d2bd46799 (confirmed via `git show -s --format=%H %P` on PC; HEAD == 017d71f). VM-side reading only, no builds, nothing mutated. Scratch: ~/workspace/openfallout3/step2-scratch-ra-n3d-2/ (bhk_017d71f.rs, bhk_a8a920f.rs, full.diff, added.txt).

## 1. Diff / blob verification — PASS
- PC `git diff --stat/--numstat/--name-status a8a920f 017d71f`: exactly 1 file (crates/fo3_nif/src/bhk_runtime_dtors.rs), **28 insertions / 0 deletions**.
- PC `git diff -U0`: **single hunk** `@@ -4221,0 +4222,28 @@ mod s2_n3d_bhk_dtor_tests {` — pure insertion, no deletions anywhere.
- Blob hashes (PC `git ls-tree` vs local `git hash-object` on fetched `git show` output, exact match):
  - 017d71f blob = **b19d05bbb467a211edac3a2113609ccfcbea5790**
  - a8a920f blob = **a4263e1b9e7127ff1603cb97335ad057f71756a1** (same hash recorded by RA-N3D for a8a920f — cross-consistent).
- Test module begins at line 3683 (`#[cfg(test)] mod s2_n3d_bhk_dtor_tests`, runs to EOF 4286); insertion at 4222 is entirely inside it. Lines 1–3682 (all production code) of the two blobs are **byte-identical** (`cmp` clean); the only difference in the whole file is the one insertion. `#[test]` count in file: 80 → 81 (exactly +1 test).

## 2. Test polarity pin — PASS
New test `liquid_nonzero_first_gate_word_stops_before_removal` (file lines 4222–4249):
- Setup: `entry = vec![0u8; 64]` (all zero), then `entry[0..4] = 1u32` → **word at +0x00 = 1 (nonzero), word at +0x04 = 0** — exactly the polarity RA-N3D found unpinned. Found ptr installed in REGISTRY_FOUND; name = fake_block(10) non-null and set as state.name_ptr_0x10, so production (destroy_bhk_liquid_action, lines 3653–3681) runs find → attach → gate. Counter starts at 7.
- Assertions are **exact, not vacuous**: `assert_eq!(events(), vec!["registry_find:{name}", "registry_attach:{found}:{owner}", "shape_teardown:{owner}", "base:{owner}"])` — full ordered vector equality. It therefore (a) includes both pre-gate events (registry_find, registry_attach) and both unconditional tail events (shape_teardown, base), and (b) excludes all three removal events (registry_remove, list_head_destroy, manager_free — which the sibling `liquid_full_cascade_removes_destroys_and_frees` test shows would appear between attach and shape_teardown, with distinct recorded strings per hook). Plus `assert_eq!(counter, 6)` pins the unconditional counter decrement 7→6.

## 3. Mutation reasoning — PASS (reasoned, nothing mutated)
Production gate (line 3670): `if gate_word_0x04 == 0 && gate_word_0x00 == 0 { registry_remove; list_head_destroy; manager_free; }`. Under the test setup the +0x04 conjunct is true and the +0x00 conjunct is false, so the block is skipped.
- If the +0x00 gate were dropped, the condition reduces to +0x04==0 = true → the three removal hooks fire → events() gains three entries → exact-vector assert_eq FAILS.
- Likewise any inverted-priority form in which +0x04==0 alone opens the removal block fires the same three events → FAILS. (Precision note: merely swapping the two `&&` operands would be semantically identical — both are pure reads — so it is not a behaviour change and needs no pin; the behaviour-changing mutations above are caught.)
- Complementarity confirmed: pre-existing `liquid_nonzero_gate_words_stop_before_removal` pins the opposite polarity (+0x04 nonzero, +0x00 zero, counter 5→4, same 4-event vector). Both gate words are now individually pinned as necessary.

## 4. Decompiler identifiers — PASS
Scan of the 28 added lines: 0 hits for FUN_ / DAT_ / param_ / Cls_ / LAB_ / UNK_ / SUB_, and no ghidra/decompile mentions. Added names are descriptive port names only.

## Note
The FIX lane's claim of nif tests 198 → 199/0 was a PC test run by that lane; per this lane's VM-reading-only scope it was not re-run, but it is consistent with the verified +1 `#[test]` in the crate file and the single-test diff. No ledgers flipped, STEP2-STATUS.md untouched.
