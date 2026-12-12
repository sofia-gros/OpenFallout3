# OpenFallout3 — Phase 6 V4 Real-Save Verification — STATUS

Lane started: 2026-12-04 (JST). Closes the Phase 6 "real-save verification
PENDING" gap (V4a) using the 10 real .fos saves found in SAVE-HUNT.md.
Working copy: A:\Project\openfo3-saveverify (local clone of
A:\Project\OpenFallout3), branch port/save-real-verify from port/main @
84cf378. Local commits only, NO push. Originals are read-only ground truth —
never modified/moved/deleted; all work on copies in
A:\Project\openfo3-saveverify\staging\.

Standing rules in force:
- Canon = original binary (Ghidra project `fallout3`) + real data; real saves
  outrank the synthetic-derived FORMAT.md where they disagree.
- Owner pre-authorization: git, cargo builds/tests, and edits in this
  project's own worktrees on the PC proceed without stopping (owner
  2026-12-04 02:20 / 03:11). Runtime flags on the project's own output are
  noted here and work CONTINUES.

## Log
- Lane started. Read PHASE6-STATUS.md, phase6-notes/FORMAT.md, SAVE-HUNT.md.
  Ground truth: 10 saves at
  C:\Users\metal\OneDrive\<ドキュメント>\My Games\Fallout3\Saves\
  (character "sofiad", Anchorage DLC areas, 2.26–2.91 MB).
- Clone set up: A:\Project\openfo3-saveverify @ 84cf378, branch
  port/save-real-verify created, origin re-pointed to GitHub, identity set,
  tree clean. NOTE: a runtime execution-risk flag attached to this lane's
  own git clone output (the project's own repo/worktree output). Per the
  owner's standing pre-authorization (2026-11-26 rule + this lane's brief),
  noted here and CONTINUING.
- Saves copied: all 10 from the OneDrive Saves folder to
  A:\Project\openfo3-saveverify\staging\ — SHA-256 of every copy MATCHES its
  original; originals untouched.
- Harness written: crates/fo3_save/examples/verify_real_saves.rs
  (parse + write-back byte compare + header/plugin/quest sampling, with
  region localization for any diff).

## Results so far (run 1, all 10 saves)

**FILE LEVEL: 10/10 PARSE OK, 10/10 ROUND-TRIP BYTE-IDENTICAL.** The
reader's directory cross-checks (offsets/counts vs measured positions)
passed on every real save; no trailing bytes; global-data table 1 = 12
entries (types 0..11) + 1 type-1000 entry in every save; string table 0
entries in every save; directory reserved bytes all zero. Change records
per save: 8,983–11,917. Plugin lists include the DLC masters
(Anchorage.esm etc.) and user .esp's (10–29 plugins).

**HEADER SEMANTICS — Phase 6 labels are wrong for 3 of the string slots**
(real data + writer FUN_006d24d0 write order, decompile-1.txt):
writer order is [version][shotW][shotH][field4][stringA][stringB][level]
[stringC][stringD]. Content across all 10 saves:
- stringA = player name "sofiad" ✓ (as modelled)
- stringB (modelled as "playerLocation") = **karma title**: "Vault Martyr"
  (Lv2), "Defender" (Lv4), "Dignitary" (Lv5), "Peacekeeper" (Lv6) — NOT a
  location. Source: FUN_0044f3e0(DAT_0107a104,0).
- stringC (modelled as "playTime") = **location/cell name** (matches the
  filename location in all 10). Source: FUN_006d5d20.
- stringD (modelled as "locationName") = **play time** "%03i.%02i.%02i"
  (matches the filename time in all 10). Source: FUN_006d4510.
- field4 = **save counter**: equals the game's own "Save N" number in all
  9 numbered saves (12,14,24,28,30,31,32,33,34); autosave = 38.
Byte layout is unaffected (round-trip identical); the fix is semantic
(field assignment/naming) in header.rs + state.rs + FORMAT.md.

**QUEST PAYLOAD FRAMING — Phase 6's BLOK model does not occur in real
saves.** split_blocks fails on 182–196/182–196 QUST records in EVERY save
(state.rs from_save_file therefore extracts ZERO quests from real saves).
Real QUST payloads are spacer-framed (0x7C after primitives), no 'BLOK'
magic anywhere. Decompiles (save-decompile-5.txt) show the BLOK header in
TESQuest/TESScript SaveGame is CONDITIONAL on FUN_006daa00() — false on
the production save path. Fresh Ghidra decompilation of the buffer
primitives (FUN_006db460/490, FUN_00454330, FUN_004553f0, FUN_006daa00)
is running to pin the exact payload grammar before fixing.
- NEXT: decompile results → fix header.rs semantics + payload.rs/state.rs
  real-payload quest/script decoding → re-run all 10 → test suites.

## Resolution (2026-12-04, later the same morning)

**Canon pinned by fresh Ghidra decompilation** (project `fallout3`):
FUN_006daa00() is nonzero iff the save-buffer version byte is in 31..=89 —
the BLOK header in TESQuest/TESScript SaveGame/LoadGame exists ONLY in that
version dialect. Production saves (file-entry version domain 125) carry
**spacer-framed field streams** (form writers' writes land in the section
buffer, FUN_006e15f0/FUN_006e0750). TESForm base FUN_004553f0 writes one
u32 only when changeFlags & 1 (not set on any real QUST record).

**QUST payload grammar — PROVEN EXACT on 1,848/1,848 real payloads**
(diagnostic harnesses dump_quest.rs..dump_quest10.rs, all 10 saves, every
flag combination 100%):
sections in order, each field spacer-framed (bytes + 0x7C):
- &0x2: questFlags u8
- &0x4: one f32 field (semantics unmodelled, preserved)
- &0x80000000: stages — [countField = 4×stageCount][per stage: stageIndex
  u8, byte2 u8, logCountField = 4×logCount, per log: logByte u8, flag u8,
  formID u32 LE iff flag != 0]
- &0x40000000: script — [countField = 4×varCount][per var: u32 id
  (+0x80000000 ⇒ value is a **u24 big-endian** save-namespace formID;
  else f64)][hasTail u8][8-byte tail iff hasTail][reserved u8 = 0]
- &0x20000000: pairs — [countField = 4×N][N × (u32 key, u32 value)]
  (keys look like stage indices; semantics unmodelled, preserved)
All list count fields are 4× the element count (mechanism unresolved;
used as an integrity check). Script-only payloads: 1,560/1,560 exact.

**Fixes implemented on branch port/save-real-verify:**
- payload.rs: QuestBlock/ScriptBlock rewritten on the spacer grammar
  (SpacerReader/SpacerWriter with spacer verification; QuestBlock gains
  base_data/float_field/script/pairs sections; ScriptVarValue::Ref is the
  24-bit value; log entries carry flag + Option<formID>). BLOK helpers
  kept, re-documented as the 31..=89 dialect.
- header.rs: field4 → `save_counter`; player_location → `karma_title`;
  stringC/stringD semantics corrected (`location_name` / `play_time`).
  Byte order unchanged.
- state.rs: SaveMeta renamed likewise; from_save_file decodes QUST
  payloads with the real grammar; to_save_file emits one spacer-framed
  payload per quest (script as a section, as in real saves).
- lib.rs doc + tests/roundtrip.rs updated; FORMAT.md corrected (framing
  layers, header block, TESQuest/TESScript sections, honest-list update).
- fo3_save tests: **14/14 PASS** (9 unit + 5 integration).
- Workspace suite: full run reached the viewer suite with everything
  green, but the known-flaky `streaming_cycles_over_real_data_return_to_baseline`
  hung >7 min (it passed in 368 s in integration round 3; root cause is
  the FIX1 lane's region-walk decompression issue) and was killed.
  Re-run with only that test skipped: **228 passed / 0 failed / 1 ignored
  / 1 filtered out** — i.e. the full 229-test baseline is green apart
  from the skipped flaky test, as the lane brief allows.

**Run 2 (verify_real_saves after the fix): quest decode-fail = 0 in all
10 saves; stage sets and script vars now extract from real saves.**

## Per-file results (final)

| file | parse | round-trip | quests (stages section / stage entries / script vars) | notes |
|---|---|---|---|---|
| Save 12 - sofiad, Outcast Outpost, 01.38.49.fos | OK | byte-identical | 182 (19 / 388 / 230) | Lv2, karma "Vault Martyr", counter 12, 8 plugins |
| Save 14 - sofiad, Outcast Outpost, 01.41.21.fos | OK | byte-identical | 182 (19 / 388 / 230) | Lv2, counter 14, 10 plugins |
| Save 24 - sofiad, Command Tent, 02.54.21.fos | OK | byte-identical | 183 (25 / 417 / 305) | Lv4, karma "Defender", counter 24 |
| Save 28 - sofiad, Anchorage, 03.18.52.fos | OK | byte-identical | 183 (25 / 417 / 310) | Lv5, karma "Dignitary", counter 28 |
| Save 30 - sofiad, Anchorage, 03.31.22.fos | OK | byte-identical | 183 (25 / 417 / 310) | Lv5, counter 30 |
| Save 31 - sofiad, Outcast Outpost, 03.38.44.fos | OK | byte-identical | 183 (26 / 435 / 321) | Lv5, counter 31 |
| Save 32 - sofiad, Outcast Outpost, 03.40.17.fos | OK | byte-identical | 183 (26 / 435 / 322) | Lv5, counter 32 |
| Save 33 - sofiad, Bailey's Crossroads, 03.45.21.fos | OK | byte-identical | 183 (26 / 435 / 322) | Lv5, counter 33 |
| Save 34 - sofiad, The Capital Wasteland, 04.06.20.fos | OK | byte-identical | 196 (29 / 489 / 350) | Lv5, counter 34, 29 plugins (RH_IRONSIGHTS etc.) |
| autosave.fos | OK | byte-identical | 190 (31 / 504 / 369) | Lv6, karma "Peacekeeper", location Point Lookout, counter 38, 20 plugins |

All saves: header name "sofiad"; location string matches the filename
location; play-time string matches the filename time; plugin lists include
Anchorage.esm (and the other DLC masters); global-data table 1 = 12
entries (types 0..11) + 1 type-1000 entry; string table 0 entries;
directory reserved bytes all zero; change records 6,387–11,917 per save.

## Final verdict

**Committed: 8a2e7dc on port/save-real-verify (local only, NO push);
worktree clean.**

**Phase 6 V4(a) gap: CLOSED.** The .fos reader parses all 10 real saves
and writes every one back byte-for-byte identical; every byte region is
modelled or named-and-preserved (global-data payloads and non-QUST change
payloads remain named-preserved opaque bytes, as designed in Phase 6).
Field-level sampling passes: headers (name/level/karma title/location/
play time/save counter), plugin lists (DLC masters present), and quest
stage sets + script variables extract from real saves with plausible
counts (stage-carrying quests 19–31 per save).

What remains (NOT part of V4a):
- V4(b): a port-written save loading in the ORIGINAL game — still
  untested; requires launching the game (owner's call, never done
  without the owner).
- Unmodelled semantics, preserved verbatim and documented: the QUST
  payload's f32 (flags & 4) and pairs (flags & 0x20000000) sections,
  stage byte2 / log bytes, script tail blob, global-data payloads
  (types 0..11/1000), non-QUST change payloads. These are Phase 11/12
  long-tail material; none blocks V4a.
- The ×4 count-field mechanism (empirically exact everywhere; used as
  an integrity check, not yet explained from the binary).

