# SAVE-HUNT — real Fallout 3 .fos search (2026-12-04)

## FOUND — 10 real saves, magic verified

Location (folder segment shown mojibake in the agent shell; it is the
Japanese-named Documents folder inside OneDrive — the owner's Documents
is redirected into OneDrive, which is why the Phase 6 lane's check of
the local `Documents\My Games` found nothing):

`C:\Users\metal\OneDrive\<ドキュメント>\My Games\Fallout3\Saves\`

All 10 files' first 11 bytes read `FO3SAVEGAME` (verified read-only,
2026-12-04). Nothing was modified, moved, or copied.

| File | Size (bytes) | Last write (as returned, MM/DD/YYYY) |
|---|---|---|
| autosave.fos | 2,909,516 | 06/11/2026 15:07:36 |
| Save 12 - sofiad, Outcast Outpost, 01.38.49.fos | 2,287,160 | 06/09/2026 23:15:51 |
| Save 14 - sofiad, Outcast Outpost, 01.41.21.fos | 2,267,567 | 06/09/2026 23:39:16 |
| Save 24 - sofiad, Command Tent, 02.54.21.fos | 2,548,044 | 06/10/2026 00:52:49 |
| Save 28 - sofiad, Anchorage, 03.18.52.fos | 2,685,005 | 06/10/2026 01:17:20 |
| Save 30 - sofiad, Anchorage, 03.31.22.fos | 2,633,713 | 06/10/2026 01:33:24 |
| Save 31 - sofiad, Outcast Outpost, 03.38.44.fos | 2,663,532 | 06/10/2026 01:43:30 |
| Save 32 - sofiad, Outcast Outpost, 03.40.17.fos | 2,661,724 | 06/10/2026 01:45:02 |
| Save 33 - sofiad, Bailey's Crossroads, 03.45.21.fos | 2,660,482 | 06/10/2026 01:50:06 |
| Save 34 - sofiad, The Capital Wasteland, 04.06.20.fos | 2,691,457 | 06/10/2026 16:22:32 |

Character "sofiad"; locations are Operation Anchorage DLC areas
(Outcast Outpost / Anchorage / Bailey's Crossroads) plus one Capital
Wasteland save. Good V4 ground truth: DLC content, mid-quest state.

## Searched, zero real saves

- `C:\Users\metal\Documents` (recursive, *.fos + *.ess) — none
- `C:\Users\metal\Saved Games` (recursive) — none
- `D:\Modding\MO2` (recursive, incl. profiles/overwrite) — none
- `C:\Users\Public\Documents` — none; `C:\Users\Public\AppData\Local` — does not exist
- `C:\Users\CodexSandboxOffline\Documents` and `...\AppData\Local` — none
- `C:\Users\.tobii\Documents` / `...\AppData\Local` — do not exist
- Steam userdata: `A:\SteamLibrary\userdata`, `A:\Steam\userdata`,
  `C:\Program Files (x86)\Steam\userdata` — none of these folders exist
- `C:\Users\metal\AppData` (manager's earlier pass) — only a 0-byte
  `t.fos` (Windows Search cache), not a save
- Same OneDrive pass also found unrelated Skyrim SE `.ess` saves under
  the sibling `My Games\Skyrim Special Edition\Saves` — not FO3.

Method: scoped `Get-ChildItem -Recurse` per single absolute directory
via ssh-pc.sh (windowless); no drive-root/profile-root recursion.
