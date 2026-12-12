# S2-SYNC-PREP STATUS
Started 2026-12-06 11:54 JST. VM-side analysis only. DONE 2026-12-06.

Deliverable: ~/workspace/openfallout3/step2-scratch-sync-prep/MANIFEST.md (496 lines; generator gen.py beside it)

- Branches inventoried (ready, with full per-file SHA-256 tables): 21 — CMDVEC (cmdvec-fix @ cf1c298), SEHGSC (sehgsc-draft @ 48adbb8), HAVOKGET (ff0750b), DELDTOR (dad0e5e), ID16 (578f7f8), ID7 (6eff097), INIT4 (ab814fc), CREATEWRAP (c045276), SHORT4 (6cb8834), SCRIPTCTX (408c694), GUARDCMP (de1eb6b), DATALAYOUT S1 7b774cc / S2 a2e10e7 / S3 76e2dfc / S4 2a4a33a / S5 3a5a5e2 / S6A 69298e7 / S6B 542864d, NEXTWAVE-B001 e198acd, NEXTWAVE-B003 89a604d, HKSTRINGPTR-TESTFIX d0cbbbb. All based on VM draft base da77641 (= PC 8cd9ea5 snapshot).
- Files total: 161 file entries across the 21 branches.
- Overlaps found: 7 shared paths, ALL of them lib.rs registration files (fo3_gamebryo_core lib.rs shared by 11 branches; fo3_physics by 7; fo3_ui by 7; fo3_script by 4; fo3_esm by 2; fo3_combat by 2; fo3_render by 2). No non-lib.rs file is shared between ready branches. Plus 2 semantic/PC-side overlaps recorded: SEHGSC setting_collection.rs vs INI2-on-PC, INIT4↔CMDVEC seam mirroring (reconcile note).
- Sync-time edits: exactly 1 known — ID7 identified_id7.rs header +0x28→+0x24 (from S2-RA-ID7-STATUS.md), recorded as mandatory edit in the manifest. No others found in lane STATUS files.
- Pending/excluded: DATALAYOUT-S6C (no commits), NEXTWAVE-B002 (commit 6aafb38 + uncommitted work, still running), B004 (uncommitted only, landing in progress), B005 (uncommitted only), SMALLWAVES (uncommitted only), S6A-FIX3 (UNCOMMITTED changes in the s6a work clone incl. havok_filescope_data.rs — manifest hashes committed 69298e7 only; warning in manifest).
- Method/limits: hashes from `git show HEAD:<path>` blobs, spot-verified (setting_collection.rs SEHGSC hash matches). new/replace judged vs BASE tree as proxy for PC int6 HEAD 61d20f1; PC tree not read in this lane — limits stated in manifest, no PC hashes invented.
- Recommended sync order in manifest: CMDVEC → SEHGSC → independent families → INIT4 (after CMDVEC, seam reconcile) → SHORT4/SCRIPTCTX → DATALAYOUT S1..S6B numeric → NEXTWAVE B001 → B003; lib.rs landings treated as merges.
