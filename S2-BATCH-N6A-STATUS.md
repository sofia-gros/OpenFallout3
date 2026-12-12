# S2-BATCH-N6A — snapshot-test + ledger flip lane for slice N6-A (10 menu dtors)

- Snapshot commit: b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc on port/s2-w108 (PC A:\Project\openfo3-s2-w108)
- Expected archive SHA-256: 814b91bd5af3c9393f681bbe5da54cc9155ea38781062e566068d8de76d2b50e, 17,612,800 bytes, 476 files
- Expected blobs: menu_dtors_extra.rs 57be687cc554788bd35a35f22ee527e0eaf7837e; lib.rs a739f244bd96629fbfc84f4f980ee9455132518a
- Expected VM test: cargo test -p fo3_gamebryo_core = 887 passed / 0 failed
- Flip rows: G015 006421e0,00649c10,0065a270; G016 00666ca0,0066cc10,0067f3f0; S014 0062e040,006313b0,00633eb0,00639770
- FROM (coordinator): total 5956; G015=9, G016=19, S014=28. TO: G015=12, G016=22, S014=32; total 5966
- Scratch: ~/workspace/openfallout3/step2-scratch-batch-n6a/
- Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04 23:33). Continue on risk flags, note here.
- Lane started: 2026-12-06 (JST)
- Status: DONE — PASS. 10 rows flipped, full proof chain below. STEP2-STATUS.md NOT edited (coordinator records landing).

## Measured record

### Pre-flip gates (VM, before snapshot test)
- FROM counts verified by own mechanical count (field5 == 合格 over all ledger-*.tsv): total 5,956; G015=9, G016=19, S014=28 — exactly the coordinator FROM values ✓
- ROW-REFERENCE GATE: all 10 rows found, field1 == VA and field5 == 関数がない未実装 at check time ✓ (G015 lines 20/81/210; G016 lines 69/150/375; S014 lines 136/199/237/319)
- UNPROVEN-MARKER GATE: grep -i 'unproven|modelled|not-element-proven|spot-check|unpinnable|modelling' over S2-RA-N6A / S2-RA-N6A-2 / S2-F4-N6A-IMPL / S2-F4-N6A-FIX status files. Hits: (1) BarterMenu 'Modelling judgement' in RA-N6A — RA states the typed model reproduces the binary's observable trace exactly and PASS stands; (2) StartMenu 'unpinnable element' in RA-N6A — the zero-store ORDER, unobservable by test but judged from the binary, was the FAIL element, fixed in b9f163d and re-audited PASS in RA-N6A-2; (3) IMPL 'Modelling note (Barter)' — same Barter item as (1). No 'unproven', 'not-element-proven', or 'spot-check' hits. No genuine unproven marker on any of the 10 rows → no exclusions ✓

### PC-side verification
- HEAD == b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc ✓
- Branch: port/s2-w108 ✓
- Tracked tree clean ✓ (git status --porcelain --untracked-files=no empty)
- git ls-tree HEAD blobs: menu_dtors_extra.rs 57be687cc554788bd35a35f22ee527e0eaf7837e ✓; lib.rs a739f244bd96629fbfc84f4f980ee9455132518a ✓

### Archive
- git archive --format=tar (uncompressed) of b9f163d created on PC at A:\tmp\batch-n6a-b9f163d.tar
- SHA-256 PC: 814b91bd5af3c9393f681bbe5da54cc9155ea38781062e566068d8de76d2b50e ✓ (matches brief)
- Size PC: 17,612,800 bytes ✓
- Transfer via scp with inline quoted options (no shell-variable option storage), waited for completion ✓
- SHA-256 VM: 814b91bd5af3c9393f681bbe5da54cc9155ea38781062e566068d8de76d2b50e == PC == brief ✓; size VM 17,612,800 ✓
- Extracted file count: 476 ✓

### Blob check (extracted files, LF-normalized git hash-object)
- menu_dtors_extra.rs: 57be687cc554788bd35a35f22ee527e0eaf7837e ✓
- lib.rs: a739f244bd96629fbfc84f4f980ee9455132518a ✓

### VM snapshot test
- Stale-binary guard: all extracted files' mtimes reset to NOW before building ✓
- flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in lane scratch, rustup 1.99.1 (rustc 1.99.1 verified)
- cargo test -p fo3_gamebryo_core: exit 0 — **887 passed / 0 failed** exactly ✓ (plus 0-test doc target). Log: step2-scratch-batch-n6a/test.log

### Flip (only after exact test match)
- Backups: ledger-G015.tsv.bak-batch-n6a, ledger-G016.tsv.bak-batch-n6a, ledger-S014.tsv.bak-batch-n6a (in audit/chunks/)
- ROW-REFERENCE GATE re-verified at edit time for every row (field1 == VA, field5 == 関数がない未実装); flip = field5 → 合格 only.
- Programmatic diff vs backups: exactly 10 lines changed across the 3 ledgers (G015 lines 20/81/210; G016 lines 69/150/375; S014 lines 136/199/237/319), differing field index == [4] only for every changed line, all other fields byte-identical, line counts unchanged (271/395/407) ✓
- Full census after: total **5,966** ✓; G015=12 (+3) ✓, G016=22 (+3) ✓, S014=32 (+4) ✓ — all TO values exact.

## VERDICT: DONE — 10/10 rows flipped with full proof chain.

