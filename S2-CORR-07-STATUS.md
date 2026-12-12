# S2-CORR-07-STATUS — correction lane CORR-07 (step 2, 手順⑦の②) — FINAL

- Run: 2026-12-07 19:27–19:4x JST. VM + one scoped read-only PC check (ssh-pc.sh, findstr on the single file A:\Project\openfo3-int6\crates\fo3_render\src\image_space_manager.rs).
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred in this lane.
- Basis: VV-58 assignment-2 sibling check (S2-VV-58-STATUS.md). No verdict changed. No port code modified. Nothing pushed.
- Reflect dir: step2-verify-coord/ledger-reflect-80/ — backup-before/ledger-G008.tsv.corr07-pre, reflect_corr07.py, change_log_corr07.tsv (full before/after per field), reflect_corr07.log.
- Dir-number check: ledger-reflect-79 is MG-32's (change_log_mg32_g145.tsv / reflect_mg32_g145.py, in progress — untouched by this lane); ledger-reflect-80 was free and is used.

## Fact verification (done by this lane before editing — all hold)

1. Ledger row 00b11240 (ledger-G008.tsv): canon_file src/bsshader/imagespacemanager.cpp; port_location (before) = `port-main/crates/fo3_render/src/post.rs ImageSpaceState::evaluate (BNAM sample)`; verdict 合格; canon_trace = read float at this+0x2F0, `if (afBlurRadius > val) val = afBlurRadius`; difference text falsely attributed the post.rs overwrite divergence to this row.
2. Canon (f3_decomp/src/bsshader/imagespacemanager.cpp:341–352): RaiseBlurRadius reads the float at this+0x2F0 and stores the argument only if greater — one read, one `>` comparison, one conditional store, nothing else.
3. Field identity (f3_decomp/src/bsshader/imagespacemanager_types_ImageSpaceManager.h:424): +0x2F0 = `m_fMenuBackgroundBlendValue` — exactly the port's `menu_background_blend_value`.
4. True port counterpart (verified directly): `crates/fo3_render/src/image_space_manager.rs:1133` `ImageSpaceManager::raise_blur_radius` — `if blur_radius > self.menu_background_blend_value { self.menu_background_blend_value = blur_radius; }` — in vm-drafts/BASE and in PC openfo3-int6 at the same line 1133 (scoped findstr). MATCHES canon element-for-element.
   - Note: the exact path A:\Project\OpenFallout3\crates\... did not resolve on the PC; the PC integrated tree is A:\Project\openfo3-int6, which carries the file at the identical line. Recorded as such in the ledger entry.
5. Wiring: in the integrated tree `raise_blur_radius` currently has only unit-test callers (image_space_manager.rs:1721–1722). VV-58's new `blend_effect_data` (ledger-S005 row 004c7dd0, commit 87fe74f in the vv-58 clone, integration pending) calls it exactly where canon does. Recorded in the row's difference field, not hidden.

## Correction applied (record only)

Row 00b11240, fields 3 / 6 / 7 only:
- port_location: `port-main/crates/fo3_render/src/post.rs ImageSpaceState::evaluate (BNAM sample)` → `crates/fo3_render/src/image_space_manager.rs:1133 ImageSpaceManager::raise_blur_radius (integrated tree: vm-drafts/BASE and PC openfo3-int6, same line)`
- port_trace: rewritten from the false post.rs `evaluate` trace to the true body: `SIG pub fn raise_blur_radius(&mut self, blur_radius: f32) ; IF(blur_radius > self.menu_background_blend_value) ; ASN self.menu_background_blend_value = blur_radius ; ENDIF (menu_background_blend_value is the stored field at canon this+0x2F0, m_fMenuBackgroundBlendValue)`
- difference: false divergence text replaced with a CORR-07-tagged correction note (mis-pairing explained; element-for-element MATCH per VV-58, re-verified by CORR-07; wiring note above).
- Fields 0,1,2,5 preserved verbatim; field 4 (verdict 合格) unchanged.

## Recount proof (from reflect_corr07.log, machine-checked in the same run)

- Global PASS (合格): **7644 → 7644 (delta 0)**. Total rows 81851 → 81851. Full verdict distribution byte-identical before/after (every other verdict count unchanged). (The absolute number is higher than at CORR-05 time because other lanes' reflects landed in between; the before/after pair within this run is what proves this correction moved nothing.)
- Machine diff vs backup: exactly 1 row changed (00b11240); within it only fields [3, 6, 7] moved; verdict identical (script aborts otherwise). Independent shell diff confirms exactly 2 diff lines (old row / new row).
- Per-file census after: imagespacemanager.cpp 51 合格 + 8 現代化層 — unchanged, so that file's completion is unaffected.

## For the coordinator

- The row was NOT a false pass and NOT a divergence — record correction only, as assigned. Verdict untouched, no code touched, nothing pushed.
- Remaining related item (not this lane's assignment): VV-58's blend caller (row 004c7dd0, commit 87fe74f) still awaits integration from the vv-58 clone into BASE / PC int6; once integrated, `raise_blur_radius` gains its production caller.
