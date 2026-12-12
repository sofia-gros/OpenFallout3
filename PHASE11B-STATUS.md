# Phase 11b — Media (Bink video + music/radio)

Branch: `port/p11b-media` from port/main @ fa42bbd. Clone: `A:\Project\openfo3-p11b`. Local commits only, NO push.

## Owner ruling (OWNER-NOTES.md, binding)
- 07:52: current ffmpeg-substitute route plays, but **subtitles do not appear** — subtitle gap must be closed in Phase 11.
- 08:22 (supersedes): current state NOT acceptable as-is — route verified **only on the title movie**. Phase 11 must census ALL .bik, verify the current route against every video, and move to real Bink decoding if it falls short. Final decision made with that evidence.

## Scope
1. Bink census: every .bik (BSA + loose), size/duration/streams, usage site. Verify current playback route against EVERY file → per-file verdict table.
2. Subtitles: locate subtitle data in the original (embedded / separate files / INI), implement in the port's playback path.
3. Decision evidence: real Bink decoder only if the route fails videos.
4. MUSC / NOTE record completion; music-state logic + radio (GNR/Enclave) survey vs original, implement where missing.

## Progress
- Clone `A:\Project\openfo3-p11b`, branch `port/p11b-media` @ fa42bbd, origin re-pointed to github.com/sofia-gros/OpenFallout3, identity set. DONE.

## Bink census (COMPLETE)
- **35 .bik in the entire install — all loose in `Data\Video`, ZERO inside any BSA.**
  BSA zero proven two ways: full BSA entry enumeration (all 16 BSAs, thousands of
  entries) + raw `.bik` byte scan of every BSA (only hits are random bytes inside
  compressed payloads, never in name buffers).
- All 35: **BIKi (Bink 1), 1280×720, 30000/1001 fps**. One audio track
  (binkaudio_dct, 44.1k or 48k stereo) on 34; **`2 weeks later.bik` has NO audio
  track** (silent by design in the shipped data).
- Inventory: `Fallout INTRO Vsk.bik` (7,299 fr / 243.5 s), endings `B01–B29`
  (216–946 fr), chargen transitions `1/3/6/9 years later` (190 fr each),
  `2 weeks later` (180 fr, BrokenSteel start transition).
- Usage sites (from ESM script text): endings + transitions are played by
  **PlayBink script commands** (endgame script in Fallout3.esm; BrokenSteel.esm
  overrides it, adding B27–B29 + `2 weeks later`). Intro is exe-hardcoded on
  new game. No PlayBink in Anchorage/ThePitt/PointLookout/Zeta ESMs.
- Current port route: `fo3_viewer/src/bink_player.rs` — two ffmpeg subprocesses
  (video → rawvideo rgba pipe, audio → s16le 44.1k pipe → rodio), frames shown
  on a fixed 33 ms timer. ffmpeg on the PC = 8.1.1 full build (binkvideo +
  binkaudio_dct/rdft present). Census data: staging `p11b/census.json`.

## Decode verification (COMPLETE — 35/35 PASS)
- ffprobe -count_frames + full ffmpeg decode error scan, all 35:
  **decoded video frames == header frame count for every file, zero decode
  errors.** Audio: decoded PCM duration matches video duration within
  0.043 s on all 34 audio files (sub-frame packet padding); `2 weeks
  later.bik` has no audio track (by design). Data: staging
  `p11b/verify.json` + `p11b/verify_audio.json`.
- → **The ffmpeg route covers every video. No native Bink decoder needed** —
  the evidence does not demand it (task decision rule #3).
- Player fixes applied in `bink_player.rs` (branch): frame interval now taken
  from the Bink header fps (30000/1001 = 33.37 ms, was a fixed 33 ms);
  letterbox filter (scale-to-fit + black pad) so movies present at native
  1280×720 aspect like the original's BinkCopyToBufferRect path instead of
  stretching to the window; zero-frame EOF now logs a decode-failure warning
  instead of ending silently.
- Known remaining seam (documented, unchanged): PlayBink's numeric script
  params are still ignored by the VM queue (filename only) — all observed
  call sites play the movie modally to completion, which is what the port
  does.

## Data layer (DONE, fo3_esm 136/136 tests green)
Previously MUSC/NOTE/TACT/ASPC had NO parser at all (silently dropped) and
CELL XCMO/XCAS were dropped. Now implemented + wired into
EsmMasterContext (musc_map + musc_edid_map, note_map, tact_map, aspc_map;
reader.read_media_maps; merge_part + rebuild_indexes updated):
- MUSC (31): EDID + FNAM → Silent/Folder/File target classification.
- NOTE (1,063): DATA type byte proven by correlation — 1=Text (TNAM=body),
  2=Image (XNAM=texture), 3=Voice (SNAM→NPC_, TNAM=DIAL FormId), 0=none.
  ONAM→quest/topic, FULL/ICON/MODL/OBND/MODB parsed.
- TACT (85): talking activators; VNAM voice type, SNAM loop sound, SCRI,
  MODT raw, destructible DEST/DSTD/DSTF via shared DestructibleData + DMDL.
- ASPC (73): ANAM env preset u32, SNAM ambient SOUN, RDAT raw u32.
- CELL: XCMO→music_type, XCAS→acoustic_space parsed; `is_public_area()`
  (DATA bit 0x0020) added for the music default rule.
- Music model (survey, real data): XCMO override on 616 cells; default =
  interior+public flag → DefaultPublic, interior → DefaultDungeon,
  exterior → DefaultExplore; combat → DefaultBattle; special cues
  DefaultDeath/DefaultSuccess. Radio: DIAL type 7 = Radio (146 topics);
  stations are quests owning type-7 topics via QSTI (GNR 79 topics,
  Enclave 17, …); sequencing is CTDA/script-var gated INFO selection —
  the same evaluate_conditions machinery SoundEngine already uses for Say.
- Harness proof over all 6 ESMs (diff-harness-p11b, esm mode):
  **MUSC 31/31, NOTE 1063/1063, TACT 85/85, ASPC 73/73 — 0 parse errors,
  0 dropped subrecords**; subrecord occurrence counts match the census
  exactly. CELL 51,106/51,106 parse OK with **XCMO 616 + XCAS 636 fully
  consumed**. Remaining CELL drops (XEZN 403, XCET 81, XOWN 58, XCMT 17,
  XRNK 1, IMPF 1) are pre-existing and non-media (encounter zone /
  ownership) — outside this lane's scope, recorded here for the record.
- fo3_esm tests: 136/136 green (incl. 7 new parser unit tests).

## Viewer implementation (fo3_viewer 36/36 green)
- `music.rs` — MusicManager: desired-MUSC resolution is a pure function
  (XCMO override → context default Public/Dungeon/Explore → combat
  override to DefaultBattle for the exploration family only; radio
  playing silences BGM). Folder MUSCs play via a no-immediate-repeat
  shuffle bag over VFS paths (`music\<folder>\`, subfolders included —
  Battle\Finale rides along); file MUSCs loop; 1NoMusic = silence;
  1 s fade-in per track. `play_special_cue(Death|Success)` API stops BGM,
  plays the one-shot, then normal selection resumes. Unit tests cover the
  resolution matrix (defaults / XCMO / combat / silent).
- `radio.rs` — RadioManager: stations discovered from DIAL type 7 grouped
  by QSTI quest (shared pool = FormId(0)); sequencer rotates topics,
  CTDA-evaluates INFOs with the same ConditionContext construction as
  SoundEngine's Say path, anti-repeat window of 8 (mirrors the original's
  LastSongPlayed script vars). Voice lines resolve by the voice-file
  suffix convention and register subtitles on SoundEngine under a
  dedicated pseudo-speaker (RADIO_SPEAKER 0xFF0000AA) so result scripts
  and subtitle lifetime reuse the proven Say machinery. Song topics with
  no voice file draw from the station's song pool — folders proven from
  the real BSA: `sound\songs\radio\licensed` (GNR), `enclave`,
  `vault101`, `violin` (MS17). API: `tune(Option<usize>)`,
  `is_playing()`, `current_station_name()`. No UI control calls it yet —
  tuning is exposed for the Pip-Boy radio UI (sibling lane surface).
- Wiring: rodio gains the `mp3` feature (workspace root) — music files
  are MP3/WAV and previously undecodable. `ViewerState.current_cell`
  added, fed by a new `LoadedSceneResult.primary_cell` (loader takes the
  first processed cell, same rule as XCIM image space), set at init,
  door transitions, and interior streaming loads. Music/radio tick in
  app/update.rs right after SoundEngine; combat input from the VM's
  per-actor `{formid}.in_combat` locals (the IsInCombat store).
  Documented seam: during exterior streaming the current-cell record is
  not retained by the app, so music uses the context default outdoors
  (exterior XCMO cells: 7 of 616, 6 of them DefaultExplore = the default
  anyway).
- Full workspace cargo test: **285 passed / 0 failed** (base 274 @ fa42bbd
  + 11 new: 7 ESM parser tests, 2 music, 2 radio).
- **COMMITTED: `3cda9db` on `port/p11b-media`** (20 files, +1753/−8,
  local only, no push). Lane complete.

## Subtitles — verdict: THE ORIGINAL HAS NO MOVIE SUBTITLES (proven)
Owner's note said subtitles didn't appear in the port. Evidence says the
original doesn't have them either — there is no subtitle data to implement:
1. .bik files carry only video + audio tracks (header census, all 35). Bink 1
   has no text track.
2. No sidecar files: `Data\Video` holds exactly the 35 .bik, nothing else.
3. Fallout3.exe imports from binkw32.dll are playback-only (BinkOpen,
   BinkDoFrame, BinkNextFrame, BinkWait, BinkPause, BinkClose,
   BinkCopyToBufferRect, BinkSetSoundSystem, BinkOpenDirectSound). Every
   subtitle string in the exe belongs to the **dialogue** HUD system
   (`SubtitleData@HUDMainMenu`, `ShowSubtitle`, `bDialogueSubtitles:GamePlay`,
   `bGeneralSubtitles:GamePlay`, `fSubtitleSpeechDelay`) — spoken-line
   subtitles, not movie subtitles.
4. The intro narration text ("War. War never changes") does not exist anywhere
   in the exe (0 string hits).
→ Port behaviour (no movie subtitles) already matches the original 1:1.
Dialogue-line subtitles are a HUD/dialogue feature (Phase 11 dialogue scope),
not part of the movie path. Nothing to implement here; recorded as a grounded
verdict, not an omission.
