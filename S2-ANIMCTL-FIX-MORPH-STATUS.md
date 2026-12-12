# S2-ANIMCTL-FIX-MORPH — fix ledger-G061 VA 008b5000 (GetMorphVertices)

Lane: S2-ANIMCTL-FIX-MORPH. Started 2026-12-05 21:23 JST.
Worktree: A:\Project\openfo3-s2-w21 (PC). Scratch: ~/workspace/openfallout3/step2-scratch-animctl-morph/
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (verified by RA lane; re-verify this lane).

## Defect (from S2-RA-ANIMCTL-PEND-STATUS.md, row 3)
- Canon build callee (0x830ee0) is a pure SETTER: stores count->[data+8], buffer->[data+0x20] (cache slot),
  stream ptrs [data+0x24/0x28/0x2c]->themselves, flags := (old & 0xFFE)|(arg&1)|argHigh (identity for this call).
  Reads NO stream contents, computes NO vertex values.
- Port build_vertices computes dest[i] = a[i]+b[i]+c[i] (no canon counterpart) AND
  port get_morph_vertices never installs built array into cached_vertices.
- Fix: build path installs a fresh default-filled array of vertex_count Vec3 into cached_vertices
  without stream summation, and returns it.

## Stages
- [x] 1. Status file created; binary re-derivation of 008b5000 + 0x830ee0; port shape recorded.
- [x] 2. Overlap check vs ANIMCTL-FIX-SENTINEL lane (git status on w21).
- [x] 3. Implement fix + tests.
- [x] 4. PC build/test scoped (cargo test -p fo3_render, geom_morpher module; file is in fo3_render, see note above). Expectation pre-stated before run.

## Test expectation (stated BEFORE running, 2026-12-05)
- Baseline @1aedccf (from RA record / S2-BATCH-16): cargo test -p fo3_render = 42 passed / 0 failed / 1 ignored.
- Scoped run `cargo test -p fo3_render geom_morpher`: the 7 new geom_morpher tests pass, 0 failed.
- Full run `cargo test -p fo3_render`: 49 passed / 0 failed / 1 ignored (42 baseline + 7 new), no regressions.
- [x] 5. Commit on w21 branch; hash recorded here. No ledger edits.

## Results
- Scoped `cargo test -p fo3_render geom_morpher`: 7 passed / 0 failed (the 7 new tests).
- Full `cargo test -p fo3_render`: 49 passed / 0 failed / 1 ignored (lib 48 = 41 baseline + 7 new;
  shadow_stability 1; doc 0 passed / 1 ignored) — matches the pre-stated expectation exactly, no regressions.
- Telemetry: before C: 32.5 GB free / A: 115 GB; mid A: 112.7 GB. Private target
  A:\tmp\s2t-w21-animfix2 DELETED after the runs (W50 rule); run logs deleted.
- COMMIT: 3211843 on branch port/s2-w21 (parent 1aedccf), 1 file
  crates/fo3_render/src/geom_morpher.rs, +174/-31. Local only, no push.
- Sentinel-lane overlap: NONE. git status was clean before editing and showed only
  geom_morpher.rs modified before commit; tree clean after commit.
- No flagged tool results; no ledger edits.

## Binary-verified traces (this lane, capstone disassembly in scratch: getter_8b5000.txt, setter_830ee0.txt)

Getter (row VA):
1. target ptr [this+0x2c] == 0 -> return 0 (null).
2. data = [target+0xb8]; cached = [data+0x20]; if cached != 0 -> return cached.
3. count = u16 [data+8]; buffer = alloc(count * 12) (overflow-aware mul; allocator call, no zeroing).
4. Call build setter on data with args in order: (count, buffer, [data+0x24], [data+0x28], [data+0x2c],
   flags_word & 1, flags_word & 0xF000) where flags_word = u16 [data+0xc].
5. Return buffer.

Build setter (callee), this=data, ret 0x1c (7 args), stores ONLY:
- [data+8]  (u16) := arg count
- [data+0x20]     := arg buffer        (the cache slot)
- [data+0x24]     := arg stream ptr 1
- [data+0x28]     := arg stream ptr 2
- [data+0x2c]     := arg stream ptr 3
- [data+0xc] (u16) := (old & 0xFFE) | (arg flag byte & 1) | arg flag-high word
No loads of stream contents, no arithmetic on vertex data. For the getter's own call the
stream args are the data's current streams and the flag args are derived from the data's own
flags word, so streams and flags are unchanged (identity); the observable effects are the
count store and the cache install of the fresh buffer.

## Port shape before fix (geom_morpher.rs @ 1aedccf, crates/fo3_render/src/)
- MorphGeometryData::build_vertices(&self, count, dest, flag0, flagHigh) computed
  dest[i] = stream_a[i]+stream_b[i]+stream_c[i] (no canon counterpart).
- GeomMorpherController::get_morph_vertices built that array locally and returned it
  WITHOUT storing it into model_data.cached_vertices.
- Note: the file lives in crate fo3_render (not fo3_gamebryo_core as the brief said);
  tests are run against fo3_render scoped to the geom_morpher module.

## Overlap check
- 2026-12-05 21:2x JST: w21 git status CLEAN at HEAD 1aedccf, branch port/s2-w21.
  No uncommitted changes from the sentinel lane; target file geom_morpher.rs untouched.
  Will re-check git status immediately before committing.

## Log
- 21:23 lane start; RA record read.
- 21:2x binary re-derived (matches RA record exactly); port shape recorded; PC file pulled, MD5 matches VM copy @1aedccf.
