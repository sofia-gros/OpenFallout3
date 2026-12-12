# S2-VV-174-STATUS
- Lane: VV-174 (dedicated fix lane, single row 0042ea50, canon f3blk_00420000_o2.cpp L40686-41556, 871 lines)
- Binary md5 verified: cca1519163124089e768cfe336c416a5
- Canon fully read (scratch/canon_0042ea50.txt); trace memo: vv-174/trace-memo.md
- .rdata strings byte-verified at file offsets (see memo); objdump spot-check of 0x42ea50 confirms call order and Female/Male suffix direction (006f4a50()==1 -> 0x00db854c Female).
- Progress: trace memo done; implementation in progress (canon L40686-41556, whole function).

## Final (2026-12-08)
- Deliverable: ~/workspace/openfallout3/vv-174/crate/ (lib.rs + f0042ea50.rs + f0042ea50_tests.rs). Full transcription of canon L40686-41556, no shrink/summary form.
- Restored vs draft: 5-arg cast (model,0,0x00f461c4,0x00f4915c,0) + race-list walk with per-item alloc(strlen+1)/bounded copy/AddHead; all bounded copies with canon limits (260, 260-extra, 260-dir-1, strlen+1); special branch weapon_get evaluated twice + two-stage table lookup; character branch list creation + char_load(path,0,list) -> global_pass chain; skeleton/character branches join tail after common submit, plain branch goes straight to tail, special branch never reaches tail; second GetModelPath call in tail.
- Constants byte-verified in .rdata (offsets in trace-memo.md): "Skeleton", "Data\\", "Meshes\\", "\MTIdle.KF", "\%sHolster.KF", "\PA%sHolster.KF", "\Death.KF", Child/Female/Male locomotion suffixes, "\SpecialAnims\\". objdump confirms call order and gender==1 -> Female (0x00db854c).
- Tests: cargo test (flock-serialized, CARGO_BUILD_JOBS=2, dedicated target dir, deleted afterwards): 9 passed / 0 failed (log vv-174/test.log).
- Discrimination: mutant scratch (cast tokens zeroed, extraList limit reverted to 260, second weapon_get removed, character suffix -1 dropped): 5 failed / 4 passed (log vv-174/mutant.log). Same tests all pass on the corrected crate.
- HOLD: none. Whole 871-line segment transcribed.
- Modelling note (documented in code, not a trace claim): actor==null in the non-special IsCharacter evaluation is UB in canon and out of scope per the 100% rule; the model treats it as false and proceeds to the tail.
- No ledger flip, no PC access, existing draft trees unmodified.
