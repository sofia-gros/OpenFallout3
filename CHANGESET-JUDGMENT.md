# OpenFallout3 — Staged Changeset Judgment (2026-12-04)

Owner delegation (2026-12-04 03:03): 「変更が正しいか判断してやって」 — judge
whether the staged changeset in `A:\Project\OpenFallout3` is correct, and act
on the judgment (PLAN.md §4 recommendation: commit as its own commit on its
own branch, with a test run as mitigation).

## Safety backup (done first, before any evaluation)

- `git diff --cached` in the tree: **20 files, +772 / −113** — matches the
  PREP.md record exactly.
- Backup patch saved: `A:\Project\openfo3-re\staging\staged-changeset-20261204.patch`
  (77,440 bytes; byte-identical copy verified on the VM,
  SHA-256 `27cbc5c0df28884e235a34dc4e18bca859118f546c27f9681d92d8ec75aba7f1`).
  The full changeset is recoverable from this patch regardless of any later
  git operation.

## What the changeset is (one coherent body of work)

A single, internally consistent work unit: the M0-A new-game intro fixes
diagnosed in the new `docs/development_milestones.md` (startup stall, inaudible
`playSound` SFX, black-screen timer crawl), plus the CTDA correctness fixes
(3 function IDs + voice-type plumbing) that PLAN.md §4 already identified.

## Per-file verdicts

| # | File | Verdict | Reason |
|---|------|---------|--------|
| 1 | `crates/fo3_esm/src/records/npc.rs` | ✅ Sound | Adds VTCK (voice type) subrecord parsing to NPC_ — VTCK is the real FO3 NPC_ subrecord; field plumbed into the struct cleanly. |
| 2 | `crates/fo3_esm/src/types.rs` | ✅ Sound | Adds the `SUB_VTCK` FourCC constant used by #1. |
| 3 | `crates/fo3_render/src/mesh.rs` | ✅ Sound | Skinned-vertex update switches from recreating the GPU vertex buffer every frame to in-place `queue.write_buffer` (buffer gains `COPY_DST` at creation). Correct wgpu usage; removes a per-frame allocation/driver stall. |
| 4 | `crates/fo3_render/src/scene/actor.rs` | ✅ Sound | Threads `queue` through `update_animated_skins` and the 3 call sites of #3's new signature. Complete propagation. |
| 5 | `crates/fo3_script/src/ast_vm.rs` | ✅ Sound | Dotted-variable assignment (`Quest.Var` / `Ref.Var`) now also stores hex-FormID-keyed copies (upper/lower) in locals+globals — exactly the key forms the rewritten GetScriptVariable lookup (#6) searches. Internally consistent pair. |
| 6 | `crates/fo3_script/src/conditions.rs` | ✅ Sound (one quirk noted) | GetScriptVariable: adds the quest-variable resolution path (quest → its script → var name → quest var store, then the hex-key maps, `pending_var_updates`, EDID key) before the refr path. Adds `FN_GET_IS_VOICE_TYPE` handler comparing `ctx.speaker_voice_type` to param1 — the real semantics of GetIsVoiceType. Quirk: the refr path is gated on `val == 0.0`, so a quest variable whose true value is 0.0 can fall through to the refr path — a heuristic imperfection, not a wrong-result bug in practice (the refr path only returns a value if the same target also has an attached script variable of the same index). Recorded for Phase 3 to tighten. |
| 7 | `crates/fo3_script/src/opcodes.rs` | ✅ Sound — the headline correctness fix | The three CTDA function IDs were wrong/colliding: `FN_GET_DISTANCE` was `0x0035` = **53**, which is GetScriptVariable's ID; `FN_GET_SCRIPT_VARIABLE` was `0x01AB` = **427**, which is GetIsVoiceType's ID; GetIsVoiceType didn't exist. Fixed to GetDistance = 35, GetScriptVariable = 53, GetIsVoiceType = 427, each citing the OpenMW ESM4 table (`references/openmw/components/esm4/script.hpp`). Consequence of the old state: every GetDistance condition in real data was unmatched, and every real GetScriptVariable condition was evaluated as a distance. This is precisely the fix PLAN.md §4 said Phase 3 would otherwise have to redo. |
| 8 | `crates/fo3_script/src/vm.rs` | ✅ Sound | Adds `refr_base_map` (REFR→base reverse lookup, populated in #13, consumed in #11) and **removes a leftover debug `println!`** in `resolve_form_id` (hardcoded `cg00dadref`/`cg00` probe). Cleanup in the right direction. |
| 9 | `crates/fo3_viewer/src/action/interact.rs` | ✅ Sound | Wires the speaker's NPC voice type (from the new VTCK parse, #1) into the dialogue `ConditionContext`. |
| 10 | `crates/fo3_viewer/src/ai.rs` | ✅ Sound | Adds `speaker_voice_type: None` to the AI-side `ConditionContext` construction — required by the new field (#6). |
| 11 | `crates/fo3_viewer/src/audio.rs` | ✅ Sound | (a) PlaySound SFX sinks are now retained in `active_sounds` until `Sink::empty()` — fixes the diagnosed bug where the returned `Arc<Sink>` was dropped immediately and non-dialogue SFX (e.g. the CG00 baby cry) stopped instantly; finished sinks are reaped each frame. (b) Speaker voice type resolved via `refr_base_map` → NPC VTCK for the dialogue condition context. (c) INFO matching: removes `[SoundEngine DEBUG]` println spam; the rewritten match logic is **semantically equivalent** to the old two-pass logic (first pass: skip any already-spoken INFO, match on empty conditions or evaluated true; fallback: unspoken non-Say-Once candidates only) — verified line by line. |
| 12 | `crates/fo3_viewer/src/app/handler.rs` | ✅ Sound | Startup restructure: a "Loading game data" window is created immediately and VFS + master-context loading moves to a background thread (`mpsc` hand-off); `ViewerState` is built from preloaded data when it arrives. Fixes the diagnosed unresponsive-window startup stall. `App` struct moved to `app/mod.rs` (#14); close-request during loading exits cleanly. |
| 13 | `crates/fo3_viewer/src/app/state.rs` | ✅ Sound | Populates `vm.refr_base_map` for interactables and actors during script registration — the producer side of #8/#11. |
| 14 | `crates/fo3_viewer/src/app/mod.rs` | ✅ Sound | Hosts the moved `App` struct (with new `loading_window` / `preload_receiver` fields) and the new `PreloadedGameData` type. |
| 15 | `crates/fo3_viewer/src/app/init.rs` | ✅ Sound — includes a verified data fix | Splits `ViewerState::new` into a synchronous wrapper + `new_with_preloaded` (the #12 refactor's other half). Also changes the NewGame start cell EDID `Vault101Infirmary` → `Vault101d`: **verified against the real data** — byte search of `Fallout3.esm` finds `Vault101Infirmary` **0 times** and `Vault101d` **8 times**. The old value could never resolve; this is a genuine fix, not a preference. |
| 16 | `crates/fo3_viewer/src/app/update.rs` | ✅ Sound | Removes a duplicate `scene.update_actors(...)` call: the per-actor NPC loop below already performs the same update, so the old code ran CPU skinning + GPU buffer writes twice per frame for cell actors. Comment documents why the loop is the single update site. Consistent with #3's perf fix. |
| 17 | `crates/fo3_viewer/src/controller.rs` | ✅ Sound — includes the plan's 2 staged tests | Removes the 1/60 s cap on logic `dt` (at ~10 FPS each frame's real 0.1 s was truncated to 0.0167 s of game time, so the CG00 10-second timer took ~60 real seconds — the diagnosed black-screen cause). New `simulation_delta` clamps only to [0.001, 0.5] s (spike protection retained). Adds 2 unit tests for exactly these two properties (no truncation at low FPS; long stalls capped). |
| 18 | `crates/fo3_viewer/src/main.rs` | ✅ Sound | Initializes the two new `App` fields (#14). |
| 19 | `docs/development_milestones.md` (+479) | ✅ Honest | Current-state section checked against COMPARISON.md and the code: SCDA limited to the 5 named opcodes ✓, CTDA true-fallback flagged as non-compatible ✓, streaming ownership/async incomplete ✓, save/combat/Pip-Boy/lockpick/barter/load-order listed as unimplemented ✓. The M0-A section documents the three diagnoses the code changes implement, with root-cause evidence (log observations, the Sink-drop mechanism, the dt-truncation arithmetic) and explicitly lists what is NOT yet verified (rimod timing, ISFX heuristics). It claims no fix as proven that the changeset doesn't contain. No overclaiming found. |
| 20 | `tests/e2e_game_test.py` | ✅ Sound | Prefers the release viewer binary when present (falls back to debug), extends the run to 75 s and the scenario wait to 35 s so the CG00 10-second timer can actually elapse — consistent with the #17 fix it exercises. |

**Summary: 20/20 files sound.** No debug leftovers (two debug prints are
*removed* by the changeset), no unrelated edits, no game-specific hardcoded
branches of the kind the milestones doc itself forbids. The three CTDA IDs
match the ESM4 function table; the one canon-checkable string change
(start cell EDID) is verified against the real `Fallout3.esm`.

## Build / test verification

`cargo test --workspace` on the PC with the changeset in place (log:
`A:\Project\openfo3-re\staging\changeset-test.log`):

- **23 test suites, 99 passed / 0 failed / 1 ignored** — the whole workspace
  compiles with the changeset and every test passes, including the 2 new
  `simulation_delta` controller tests from the changeset itself.
- No failures → no control run at pristine `58cfc508` was needed.

## Action taken (PLAN.md §4, option A)

- Branch **`port/staged-changeset`** created from `58cfc508`; the changeset
  committed as its own commit: **`f2ad34e`** "Preserve pre-port staged work:
  M0-A intro fixes and CTDA corrections" — 20 files, +772 / −113, exactly the
  staged content. Git identity set locally (`sofia-gros <sofiagros4@gmail.com>`).
- Post-commit verification: `main` still at
  `58cfc5080c07e96887564819a1a63f4c2169377c`; HEAD on `port/staged-changeset`;
  `git status` = **working tree clean** (file contents unchanged — the commit
  recorded exactly what was already in the working tree).
- **Nothing pushed to GitHub.** Local branch only.
- The tree is left checked out on `port/staged-changeset` (per instruction —
  switching back to `main` would have reverted the 20 files in the working
  tree). The backup patch remains at
  `A:\Project\openfo3-re\staging\staged-changeset-20261204.patch`.

**Overall verdict: the changeset is correct and coherent — preserved in full.**
