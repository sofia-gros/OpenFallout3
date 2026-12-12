# Integration Round 5 — Crashfix + Phase 11a/11b/11c + ZFIGHT into port/main — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (git/build/test on this project's worktrees pre-authorized; proceed without stopping). Owner is at his PC — NO game launches, NO desktop-session tasks in this lane.

## Inputs (all branched from port/main @ fa42bbd, local only, no push)
- port/main @ fa42bbd (base; canonical repo A:\Project\OpenFallout3)
- DONE crashfix: port/fix-first-frame-crash @ 0ab7899 (clone A:\Project\openfo3-crashfix) — BLUR_FS Vulkan fix, Rgba16Float pipeline formats, Vulkan-first backend selection
- DONE 11b: port/p11b-media @ 3cda9db (clone A:\Project\openfo3-p11b) — Bink player fixes, MUSC/NOTE/TACT/ASPC parsers, MusicManager/RadioManager, loader primary_cell
- DONE 11a: port/p11a-dialogue-voice @ 8002e43 (clone A:\Project\openfo3-p11a) — INFO parser rewrite (drops 167,635→0), TACT typed, .lip parser, dialogue runtime
- PENDING zfight: port/fix-texture-flicker (clone A:\Project\openfo3-zfight) — shadow texel snapping in fo3_render scene/mod.rs; fix landed, full suite running at lane start
- PENDING 11c: port/p11c-ui-settings (clone A:\Project\openfo3-p11c) — lockpick/hacking/barter/INI/gamepad; RE done, implementation in progress at lane start

## Merge order (planned)
crashfix → zfight (when ready) → 11b → 11a → 11c (last). One merge commit per branch, message "Integration R5: merge ...".

## Cross-branch interactions to watch
- crashfix: backend default Vulkan-first; scene/HUD pipelines created for Rgba16Float HDR target.
- zfight: shadow VP math in fo3_render scene/mod.rs (render_shadow → shadow_view_proj) — same file crashfix may touch for pipeline formats; check overlap.
- 11b: LoadedSceneResult.primary_cell added (loader) + ViewerState.current_cell.
- 11a: dialog runtime + SoundEngine lip; INFO/TACT parsers in fo3_esm (11b also added TACT parser — check for overlap!).

## Verify (merged tree, PC)
- cargo test --workspace: ALL green, report N passed / total.
- Harness: loadorder 932,168; scda spot DIFFERENTIAL PASS; ctda-eval 65,688 / 0 fallback; esm census 0 parse errors.
- Release build; repoint both desktop shortcuts to int5 release exe (arguments unchanged), read back. NO game launch.

## Publish
Update A:\Project\OpenFallout3 local port/main ref only. NO push anywhere.

## Log
- Lane started. Inputs read: INTEGRATION4-STATUS.md (template), PHASE11A/B/C, CRASHFIX, ZFIGHT.
- Tips verified on PC: canonical port/main fa42bbd; crashfix 0ab7899; p11b 3cda9db; p11a 8002e43 — all as briefed. zfight and p11c both still at fa42bbd with uncommitted work (zfight: scene/mod.rs + tests/; p11c: Cargo.tomls, fo3_viewer files, new crates/fo3_ui/) — PENDING confirmed.
- Clone A:\Project\openfo3-int5 created (git clone --local from canonical, origin re-pointed to GitHub URL, identity set), port/main @ fa42bbd, clean.
- Overlap map: crashfix = post.rs + app/init.rs. 11b = fo3_esm media parsers + viewer music/radio/bink/loader. 11a = fo3_esm dial/tact/query + fo3_render lip + viewer dialog/audio. Shared files: app/init.rs (crashfix x 11b), fo3_esm master/reader/types/records-mod + records/tact.rs (11a x 11b — both lanes wrote a TACT parser).
- MERGE crashfix: clean, b8e5c87.
- MERGE 11b: clean, 127aafb (app/init.rs auto-merged).
- MERGE 11a: single conflict, records/tact.rs add/add; everything else auto-merged but with duplicate registrations (REC_TACT x2 in types.rs, pub use x2 in records/mod.rs, use x2 in master.rs, TactRecord/REC_TACT in both reader.rs import lists). Resolution (scripted, anchors asserted): deduped the identical second definitions; tact.rs = 11a base + union of 11b's fields (texture_hashes/script/sound/dest_models as aliases populated by the same parse) + parse() alias + 11b's loudspeaker unit test. Both master maps kept (talking_activator_map via read_talking_activator_map/from_record; tact_map via read_media_maps/parse) — nothing dropped. Committed b8f011f. cargo check -p fo3_esm OK (warnings only).
- Chain: fa42bbd -> b8e5c87 (crashfix) -> 127aafb (11b) -> b8f011f (11a).
- Poll 1 (12:23): zfight still uncommitted, suite cargo processes running on PC; 11c still implementing (more viewer files touched). Both pending — waiting per protocol.
- Poll 2: zfight committed ea29972, ZFIGHT-STATUS records suite 277 passed / 0 failed / 1 ignored. Poll 3: tip stable at ea29972 (two-poll rule satisfied).
- MERGE zfight: clean, 5cc9943 (scene/mod.rs shadow_view_proj + tests/shadow_stability.rs). cargo check -p fo3_render OK.
- Chain: fa42bbd -> b8e5c87 (crashfix) -> 127aafb (11b) -> b8f011f (11a) -> 5cc9943 (zfight).
- 11c: all 5 items marked implemented in PHASE11C-STATUS (fo3_ui crate: lockpick/hacking/barter/container/ini/gamepad + viewer gamepad adapter); still uncommitted at last poll — waiting for its commit + suite record.
- 11c COMPLETE recorded: commits 382465c + 49d37af, workspace tests 310/310 green. Tip stable at 49d37af across two polls.
- MERGE 11c: one conflict, root Cargo.toml — HEAD (11b) added rodio "mp3" feature; 11c side had the base rodio line; 11c's own change (members += crates/fo3_ui) had auto-merged. Resolved by keeping the mp3 line (union). main.rs / update.rs auto-merged. Committed aaed3c1. cargo check --workspace OK (warnings only).
- ALL FIVE MERGED. Chain: fa42bbd -> b8e5c87 (crashfix) -> 127aafb (11b) -> b8f011f (11a) -> 5cc9943 (zfight) -> aaed3c1 (11c).
- NOTE (surfaced, not fixed): PHASE11C-STATUS seam S10 — viewer interact.rs prompt_for_lock bands do not match the binary's FUN_0041cda0 boundaries; the measured band function is in fo3_ui::lockpick::lock_band, but which value the original's activate prompt feeds it was not traced, so the caller was deliberately left unedited. Needs a tracing lane (Phase 12 material), not a merge-time guess.
- Verification battery started.
- Battery catch 1 (cross-branch interaction, 11a x 11b): fo3_viewer failed to compile — 11a added `lip`/`elapsed` fields to audio::Subtitle; 11b's radio.rs Subtitle literal (RADIO_SPEAKER registration) predates them (E0063). NOTE: the resolve5-step `cargo check --workspace` tail was warnings-only in the visible tail but the error sat above it — the full test run is the real gate. Fix: radio.rs literal gains `lip: None, elapsed: 0.0` (11a's own defaults; preserves 11b behaviour — radio subtitles never carried a lip). Fix commit 710d30f on top of aaed3c1.
- **cargo test --workspace on the merged tree: exit 0 — 327 passed / 0 failed / 1 ignored (43 suites)**, incl. both real-data streaming tests and the new shadow_stability GPU repro test. Log: staging\int5_ws_test.log.
- MANAGER STEER (owner waiting to play): release path prioritized ahead of the remaining census runs.
- **Release build: exit 0** — A:\Project\openfo3-int5\target\release\fo3_viewer.exe (10,629,120 B) at tree 710d30f.
- **Shortcuts repointed + read-back verified**: both OpenFallout3 Downtown DC.lnk and OpenFallout3 Megaton.lnk now target the int5 release exe, working dir A:\Project\openfo3-int5\target\release, arguments preserved exactly (args-preserved=True on read-back; DC: world "…\Data" DCWorld08 17 -8; Megaton: world "…\Data" MegatonWorld). Game NOT launched (owner launches himself).
- **Published locally**: canonical A:\Project\OpenFallout3 port/main fast-forwarded fa42bbd -> 710d30f (fetch from openfo3-int5); canonical checkout untouched (port/staged-changeset @ f2ad34e, clean). NO push anywhere.
- Census battery (loadorder/vfs/context, SCDA vm differential, ctda-eval, lip, esm census via diff-harness-r5/r5g/r5b/r5d re-pointed at int5): RUNNING in parallel (staging int5_driver); results appended below as they land.
- Census battery COMPLETE (all driver runs EXIT=0; logs staging\int5-*.log):
  - loadorder: 932,168 walked / 930,306 unique / 1,862 overrides / 62 deleted (R4 identical).
  - vfs: 16/16 archives, 159,155 entries checked, 0 NOT resolving.
  - context: model 8823->14177, script 1257->2303, quest 192->294, info 22327->28516, light 368->467, navm 7198->8407, pack 3266->4560 (all R4 identical).
  - scda (r5 vm execute check): execute_bytecode Ok 9,992 / Err 0. Full differential (diff-harness-r5e, p2 lineage): decode 9,992 ok / 0 err; structural opcode mismatches 0; call function mismatches 0; 38,703 statements; 9,216 modelled; 6,491 seam; UNKNOWN 0; **SCDA DIFFERENTIAL: PASS**.
  - ctda-eval: 65,688 evaluated Ok, 0 parse failures, 0 UnsupportedFunction (0 fallback), 130/130 indices, 0 census mismatches, 1,139 spot checks 0 failures.
  - lip: parse ok 58,750 / errors 0 (all BSAs).
  - esm census: typed parse ERRORS 0 for every type run (DIAL/INFO/TACT/VTYP, effects SPEL/MGEF/ENCH/EFSH/INGR/ALCH, environment WTHR/CLMT/WATR/PWAT/REGN/LGTM/GRAS/TREE, IMGS, GMST, LTEX, MUSC 31, NOTE 1063, ASPC 73 — all 0 not-consumed). INFO not-consumed 0 (was 167,635 pre-11a). TACT 85: 0/0. IMAD: 0 errors; 1,098 not-consumed = the documented harness-table representational limit (R4 identical; parser consumes the control-char IAD slots via the byte-pattern arm). CELL: 51,106 records, 0 errors, not-consumed 561 = exactly 11b's documented residual (XEZN 403, XCET 81, XOWN 58, XCMT 17, XRNK 1, IMPF 1 — non-media subrecords, Phase 11/12 material); XCMO 616 + XCAS 636 now consumed (R4 residual was 1,813).

## FINAL — INTEGRATION ROUND 5 COMPLETE
port/main tip: **710d30f02d9cbd99f7540645079f901a71bb5b75**
(fa42bbd -> b8e5c87 merge crashfix -> 127aafb merge 11b -> b8f011f merge 11a -> 5cc9943 merge zfight -> aaed3c1 merge 11c -> 710d30f radio.rs Subtitle fix)

### Verification on the integrated tree (all green)
- cargo test --workspace: **327 passed / 0 failed / 1 ignored** (43 suites; 1 ignored = pre-existing fo3_render doctest ignore). Both streaming tests PASS; shadow_stability GPU repro PASS.
- Harness: loadorder 932,168; vfs 159,155/0; SCDA DIFFERENTIAL PASS; ctda-eval 65,688 / 0 fallback; lip 58,750/0; esm census 0 parse errors for every type (details above).
- Release build green; desktop shortcuts repointed to the int5 release exe and read-back verified (arguments preserved).

### Published locally
- A:\Project\OpenFallout3: local branch port/main fast-forwarded fa42bbd -> 710d30f by fetch from openfo3-int5. Canonical tree NOT checked out (still port/staged-changeset @ f2ad34e, clean). NO push anywhere.

### Judgment calls / surfaced items
- TACT union (11a x 11b): see merge log — both parsers' surfaces preserved (fields + both constructors + both master maps); duplicate registrations deduped.
- Cargo.toml: 11b's rodio mp3 line kept over 11c's base line (11c's fo3_ui member auto-merged).
- radio.rs Subtitle fix (710d30f): lip: None / elapsed: 0.0 at 11b's call site.
- SEAM S10 (from 11c, NOT addressed here): viewer interact.rs prompt_for_lock bands vs the binary's FUN_0041cda0 boundaries — the prompt-side input value was never traced; needs a tracing lane, not a merge-time guess.
