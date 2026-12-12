# S2-MG-39 STATUS — merge lane: FAST-02 lineage proof-complete rows (up to 23)

Date: 2026-12-07 19:58– JST
Proof: FAST-02 (28 rows judged) → RA-65 PASS 20 / MISMATCH 3 → VV-65 fixes → RA-72 PASS 3.
Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No push by this lane.

## Definitive flip list (from S2-RA-65-STATUS.md + S2-RA-72-STATUS.md, verified on disk)
RA-65 PASS (20): 00baea20, 00833470, 00979390, 00618820, 007ab550, 0043ec40, 006f7fa0, 00501250, 00a49650 (sky.cpp — YES, inside RA-65's 23 and PASSed), 00981330, 00e4a5a0 (fix 2d54311), 0066afb0 (fix 60a4f6a), 00924050 (fix 0c625ad), 00a23410 (fix ae588b8), 009435a0, 009d45d0, 009f8780, 006a37a0, 005512f0, 00a76e00.
RA-72 PASS (3): 008fb4e0 (SPECIAL — see below), 0090de70, 0098aaa0 (both VV-65 edcd26b in nb6_d.rs).
Total candidates: 23. Rerouted 5 (00c22390, 00983070, 00be75a0, 00984190, 00a02b30) NOT in scope ✓.

## Pre-state (verified by MG-39)
- Ledger live verdicts (target chunk per fast-02/maps/index.json, field 5): all 23 = non-合格 (00833470 = 関数あるが中身が違う; rest = 関数がない未実装) ✓.
- PC integrate @ 80d2d52 clean, branch integrate; PC local main @ 8049cc5; push pending origin/main..main = 13 ✓ (all as briefed).
- ledger-reflect-85 = highest on disk → this lane uses 86 ✓.

## Payload homes investigation (in progress)
- vv-65/clone physics/gamebryo files = wv-res scratch drafts + FAST-02/VV-65 fixes only (diff vs scratch: wb1_b 16 lines, wb2_c 14, wb2_e 4, wb3_i 6, nb6_d 140; all other shared files 0).
- PC integrate tree does NOT contain most wv draft files (no nb6_d.rs, wb2_c.rs, wb3_f.rs, wb3_g.rs, wb3_i.rs, nb5_i.rs, wb2_f.rs, physics_agents6.rs, core_small2.rs, nb6_c.rs; no B002 files lighting_info.rs / dynamic_effect_load.rs / havok_geometry_utils.rs). PC already HAS: hotkey_wheel_present (gamebryo wb1_a.rs:105), script_world_move (physics wb1_b.rs:62), closest_ray_hit_collect (physics wb2_e.rs:122), edge_map_manifold_check (physics wb4_f.rs:471), load_dynamic_effect (fo3_nif stream_load_save.rs:2781 — different implementation from B002's dynamic_effect_load.rs; trace equivalence to be checked).
- 008fb4e0 SPECIAL: make_resource exists ONLY in step2-scratch-cparent/crate/src/rest.rs (grep over vv-65/fast-02 clones = 0 hits; PC grep = 0 hits). cparent is a standalone scratch crate (cparent_drafts, modules be_a/be_b/f54_a/f54_b/f56/aa/f62/rest) with NO counterpart modules in the repo trees. Determination pending final repo-home search; likely NO HOME → do not flip.

## Machine-diff accounting (PC integrate vs payload sources, CRLF-normalized)
- wb4_f.rs: PC byte-identical to clone → 00a76e00 flip-only, no payload.
- wb1_a.rs (gamebryo): PC diverged ONLY in renderer_init_gate (lines 164–182, another row's richer verified form on PC); hotkey_wheel_present (00618820) region byte-identical → flip-only, payload file NOT transferred (PC form preserved).
- wb1_b.rs: clone = PC + broadphase_allocator_pair only (15 lines, 0x1006/0x1007) → merged payload = clone file; script_world_move (00981330) identical.
- wb2_e.rs: clone = PC + exactly 2 lines (hit_fraction param + `*hit_fraction = src[4];` store) → merged payload = clone file (00924050).
- fo3_nif stream_load_save.rs load_dynamic_effect is a DIFFERENT body (real stream loader) — not the f3iso_00833470 body; 00833470 payload = B002 dynamic_effect_load.rs added to fo3_gamebryo_core.
- All other rows' files ABSENT on PC (verified by directory listing + git grep, incl. alternate-name search) → payload = whole audited file added + `pub mod` appended to the crate lib.rs (PC registrations preserved verbatim; lib.rs payload = PC normalized lib.rs + appended mods only).
  - fo3_physics new: wb2_c (00e4a5a0), wb3_i (00a23410), nb5_i (009435a0), wb3_f (009d45d0), wb3_g (009f8780), wb2_f (006a37a0), physics_agents6 (005512f0), nb6_d (0090de70+0098aaa0, VV-65 edcd26b form), havok_geometry_utils + its dependency havok_vector_math (00979390, B002).
  - fo3_gamebryo_core new: core_small2 (007ab550+0043ec40), wb2_a (00501250+00a49650), nb6_c (006f7fa0), dynamic_effect_load (00833470, B002).
  - fo3_render new: lighting_info (00baea20, B002).
- No FUN_/DAT_ identifiers in any payload file (grep clean). Payload files have no crate:: deps except havok_geometry_utils → crate::havok_vector_math (included).
- Pre-flip raw recount: PASS 7,717 / バグ修正済み 8 / total 81,851 ✓. Per-file census: every flipped file's only non-qualifying row is its target row EXCEPT f3blk_00ba0000_o2_3.cpp (00baea20; SPLIT-FOLDED×2 remain) and hkmotionstate.cpp (0090de70; SPLIT-FOLDED×2 remain) — those two files do NOT complete; the other 20 flipped files complete (all remaining rows 合格/現代化層).
- Flip set = 22 rows (23 candidates minus 008fb4e0 no-home).

## PC transfer + tests + commits
- All 20 payload files SHA-256-verified on PC (Get-FileHash == payload, every file). git status showed exactly: 5 modified (3× lib.rs, wb1_b, wb2_e) + 15 new files.
- Integrate test: `cargo test --offline -p fo3_physics -p fo3_gamebryo_core -p fo3_render` → EXIT 0 (log A:\Project\mg39_test_int.log; VM copy mg-39/mg39_test_int.utf8.log): fo3_gamebryo_core lib 1178 passed + integration 2+9+4; fo3_physics lib 358 + integration 14+7+1+2; fo3_render lib 96 + shadow_stability 1; doc-tests 0/0/0 (1 ignored); 0 failed everywhere.
- Commit integrate: a457f50 (amended from f8fcf9b to correct the provenance count in the message), 20 files +8034/-0.
- Main replay: main's fo3_gamebryo_core/lib.rs diverged from integrate's by 7 missing mod registrations (menu_dtors_extra, tes_small_form_dtors, misc_single_dtors, magic_dtors, combat_package_dtors area) — main payload lib.rs was rebuilt from MAIN's own lib.rs + the same 4 appended mods (SHA 1c97736a…), all other files identical. Test on main → EXIT 0 (log A:\Project\mg39_test_main.log): gamebryo lib 1008 (lower than integrate's 1178 because main lacks those other registered mods — pre-existing main/integrate divergence, not caused by this payload) + 2+9+4; physics 358 + 14+7+1+2; render 96 + 1; 0 failed.
- Commit main: 7e4bc6b, 20 files +8034/-0. PC left on integrate @ a457f50, clean. Push pending = 14 (13 + 1; NOT pushed). No exe rebuild.

## Ledger flip + recount (ledger-reflect-86/)
- Script reflect_mg39.py; change_log_mg39.tsv (per-row provenance); backups backup-before/*.mg39-pre (19 chunks); payload/ holds the 17 new/patched source files (lib.rs changes are in the PC commits a457f50/7e4bc6b).
- Live verdicts asserted before flip for all 22 rows (00833470 = 関数あるが中身が違う; other 21 = 関数がない未実装). Machine diff vs backup = exactly those 22 rows, field 5 only, across 19 chunks.
- Raw recount: PASS 7,717 -> 7,739 (+22 exactly); バグ修正済み 8 unchanged; total 81,851 unchanged.
- Per-file census after: 20 files COMPLETE (all rows 合格/現代化層); 2 not: f3blk_00ba0000_o2_3.cpp (合格1/現代化層1/SPLIT-FOLDED2) and hkmotionstate.cpp (合格1/SPLIT-FOLDED2).
- Completed files (merge-record derivation, same as MG-37/38): 66 -> 86 (+20).

## 008fb4e0 home determination (NOT flipped)
- make_resource (VV-65-fixed form, rest.rs:147) exists ONLY in ~/workspace/openfallout3/step2-scratch-cparent/crate/src/rest.rs. The cparent scratch crate is a standalone package `cparent_drafts` (modules be_a, be_b, f54_a, f54_b, f56, aa, f62, rest) that is not part of the repository workspace.
- Repo-home search: grep over vv-65/clone + fast-02/clone crates = 0 hits for make_resource; PC integrate git grep for `make_resource|make_patrol_data|append_param|make_spectator|clone_nodes|cparent` over crates/ = 0 hits. No cparent module (rest/be_a/f54_*/f62/aa) has any counterpart file in the PC trees, and no existing repo module is the natural owner of rest.rs's mixed canon blocks (004a/0050/0072/007a/007e/007f/008f/0094/00a6 per its header).
- Where it would belong: the coordinator must decide a repo home for the whole cparent_drafts crate's contents (its rows span many canon files, not just 008fb4e0) — e.g. a new draft module file in fo3_gamebryo_core (rest.rs's neighbours are GameBryo/Fallout misc constructors) registered in lib.rs, or a per-file split of rest.rs into the crates owning each row. Forcing only make_resource into an unrelated existing file would break the one-file-per-canon-source organisation. Row left at 関数がない未実装, ledger-G034.tsv line 18.

## Bottom line
22 of 23 proof-complete rows flipped (all RA-65 PASS 20 + RA-72 PASS 2 of 3); 008fb4e0 held for the home question above. PC integrate a457f50 + PC main 7e4bc6b, tests green on both trees, PASS 7,739. Completed files 86 (+20). State (a) 部品として検証済み for all 20 completed files — NOT (b): this lane confirmed no live int6 call path for any of them; (b) determination belongs to the build lane. Remaining: coordinator push (14 pending) + exe rebuild in build cycle. RA-72 tracking note preserved in change_log: 0098aaa0's match_test seam still folds canon Match's &pRecord argument (separate element; flip covers the dispatch defect only).
