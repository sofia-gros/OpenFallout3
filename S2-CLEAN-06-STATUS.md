# S2-CLEAN-06 STATUS — PC C: drive cleanup (Job 1) + consumer audit (Job 2, measure-only)

Started: 2026-12-07 19:09 JST. Owner pre-authorized disk-floor maintenance (C:/A: >= 30 GB floor; regenerable-cache deletion delegated). Windowless background work. Nothing deleted beyond Job 1. A: untouched (124.29 GB free at end, same as CLEAN-05 start).

## JOB 1 — delete npm-cache + pip Cache
- BEFORE: C: free 31,635,394,560 B = 29.46 GB (matches CLEAN-05 final). npm-cache 413,846,291 B, pip\Cache 79,346,571 B (both exactly as CLEAN-05 measured).
- pip\Cache: deleted in full (gone).
- npm-cache: deleted except ONE locked file — remainder 873,593 B: `_npx\ad9a3fdbcad992c6\node_modules\rea-agents\native\windows\build\rea-windows-x64.node` (in use by a running process; retry also failed). Left in place per brief.
- AFTER Job 1: C: free 32,142,843,904 B = **29.94 GB** (gain +507,449,344 B ≈ deleted 492,319,269 B + minor variance). Still 0.06 GB below the 30 GB floor.
- Locked remainders retried, ALL still locked, left in place (~9.4 MB total): Local Temp 5 old .tmp files dated 2026-12-06 (8,592,759 B, 0 deleted); NVIDIA DXCache remainder 544,768 B; GLCache 286,499 B.
- **IMPORTANT drift:** by end of Job 2 audit (~19:40 JST) C: free had fallen back to **29.48 GB** (31,657,754,624 B, stable on re-measure) — ~0.46 GB was re-consumed during the ~30 min audit window by active processes (exact writer not pinned; Temp total is only 98,710,447 B and the big .claude log below has not grown since 17:10). Net effect: Job 1's gain was wiped out; C: sits at 29.48 GB, 0.52 GB below floor, with live growth ongoing today (see Job 2 flags).

## JOB 2 — consumer audit (MEASURE ONLY, nothing deleted)

### C:\ root files
- hiberfil.sys: ABSENT (not in root listing — hibernation file not present).
- pagefile.sys: 1,073,741,824 B (1.00 GiB), dated 2026-12-06. (Test-Path reported absent due to system-file protection; size is from the root directory listing.)
- swapfile.sys: 16,777,216 B, dated 2026-12-06.
- Other root files are all small (largest tmp_ni.txt 243,649 B).

### C:\Users\metal\AppData\Local — top 20 (bytes, folder mtime)
| Folder | Bytes | GiB | Date |
|---|---|---|---|
| Packages | 8,791,028,806 | 8.19 | 2026-12-07 |
| mise | 6,002,259,535 | 5.59 | 2026-12-07 |
| FortniteGame | 3,224,231,564 | 3.00 | 2026-09-23 |
| sunrise-mod | 3,048,693,898 | 2.84 | 2026-12-02 |
| VALORANT | 2,763,058,457 | 2.57 | 2025-10-31 |
| Programs | 2,721,955,920 | 2.54 | 2026-12-07 |
| Zed | 2,658,985,371 | 2.48 | 2026-12-07 |
| aim-trainer-updater | 1,666,771,202 | 1.55 | 2026-12-07 |
| Microsoft | 1,461,153,688 | 1.36 | 2026-12-04 |
| Mozilla | 1,099,915,743 | 1.02 | 2025-12-03 |
| Claude-Data | 1,072,745,739 | 1.00 | 2026-11-08 |
| ABInfinite | 1,029,950,135 | 0.96 | 2026-07-15 |
| LINE | 826,165,528 | 0.77 | 2025-10-28 |
| OpenAI | 797,940,027 | 0.74 | 2026-10-14 |
| gankster_desktop | 742,260,292 | 0.69 | 2026-05-26 |
| DiscordPhoenix | 734,095,364 | 0.68 | 2026-12-06 |
| GScript | 730,798,884 | 0.68 | 2026-10-25 |
| PowerToys | 728,315,902 | 0.68 | 2024-11-10 |
| Discord | 655,446,081 | 0.61 | 2026-12-07 |
| JetBrains | 638,932,973 | 0.60 | 2026-07-12 |

### C:\ProgramData — top 15 (bytes, folder mtime)
NOTE: "Application Data" (22,028,751,121 B) is a junction re-counting other folders — excluded as double-count.
| Folder | Bytes | GiB | Date |
|---|---|---|---|
| NVIDIA Corporation | 5,053,812,265 | 4.71 | 2026-05-26 |
| LGHUB | 3,063,095,151 | 2.85 | 2026-12-03 |
| Ubisoft | 2,371,365,101 | 2.21 | 2022-02-06 |
| Microsoft | 1,658,150,851 | 1.54 | 2026-10-26 |
| Overwolf | 1,420,584,774 | 1.32 | 2025-08-29 |
| NVIDIA | 1,261,924,414 | 1.18 | 2026-12-06 |
| GOG.com | 1,088,362,665 | 1.01 | 2023-04-28 |
| metal | 1,020,801,034 | 0.95 | 2026-07-30 |
| SteelSeries | 906,739,882 | 0.84 | 2026-10-10 |
| RustWTM | 655,877,980 | 0.61 | 2026-12-06 |
| GameMakerStudio2 | 628,848,331 | 0.59 | 2025-02-26 |
| Epic | 616,981,287 | 0.57 | 2025-12-18 |
| LogiOptionsPlus | 550,101,602 | 0.51 | 2023-08-08 |
| ASUS | 361,934,876 | 0.34 | 2026-06-05 |

### C:\Windows — top 15 (bytes, folder mtime)
| Folder | Bytes | GiB | Date |
|---|---|---|---|
| WinSxS | 20,453,749,953 | 19.05 | 2026-11-29 |
| System32 | 10,925,174,758 | 10.18 | 2026-12-06 |
| Installer | 7,886,798,980 | 7.35 | 2026-11-28 |
| assembly | 3,941,946,151 | 3.67 | 2026-11-27 |
| SysWOW64 | 1,504,195,284 | 1.40 | 2026-12-06 |
| SystemApps | 1,471,539,824 | 1.37 | 2026-09-06 |
| Microsoft.NET | 1,126,855,169 | 1.05 | 2026-12-07 |
| Fonts | 672,605,941 | 0.63 | 2026-11-27 |
| servicing | 478,780,879 | 0.45 | 2026-11-27 |
| LastGood.Tmp | 401,100,591 | 0.37 | 2026-12-03 |
| SystemResources | 233,285,299 | 0.22 | 2026-11-27 |
| Speech_OneCore | 220,277,901 | 0.21 | 2024-04-01 |
| Globalization | 146,722,474 | 0.14 | 2024-04-02 |
| Speech | 126,489,662 | 0.12 | 2024-04-01 |
| InputMethod | 92,441,193 | 0.09 | 2024-04-01 |
Windows root files total: 284,656,457 B.

### C:\Users\metal — top items (bytes, folder mtime)
NOTE: "Application Data" (22,137,808,748 B), "Local Settings" (50,404,667,171 B), "My Documents", "Cookies" etc. are junctions re-counting AppData/Documents — double-counts, excluded.
| Folder | Bytes | GiB | Date |
|---|---|---|---|
| AppData | 74,187,364,020 | 69.09 | (Local top-20 above; Roaming top: sunrise 7,263,818,725 / horizon-launcher 5,578,577,938 / Code 1,240,917,363 / horizon 1,032,509,531 / Gankster 831,136,656 / discord 803,907,311) |
| .rustup | 6,954,592,347 | 6.48 | 2026-08-24 |
| .cache | 1,840,643,514 | 1.71 | 2026-11-27 |
| Downloads | 1,681,887,010 | 1.57 | 2026-12-07 |
| .claude | 1,464,466,892 | 1.36 | 2026-12-07 |
| .pyenv | 992,984,157 | 0.92 | 2025-10-26 |
| .codex | 866,386,261 | 0.81 | 2026-12-07 |
| .vscode | 612,172,413 | 0.57 | 2026-10-14 |
| Desktop | 269,778,590 | 0.25 | 2026-12-07 |
| OneDrive | 258,239,930 | 0.24 | 2026-10-08 |
| Videos | 184,692,135 | 0.17 | 2026-12-03 |
| Saved Games | 146,623,203 | 0.14 | 2026-09-06 |
| .config | 110,486,958 | 0.10 | 2026-11-15 |
| .clauderipple | 93,946,426 | 0.09 | 2026-12-07 |
| .local | 90,573,805 | 0.08 | 2026-10-27 |
| .cargo | 27,961,246 | 0.03 | 2026-12-07 (registry already cleared by CLEAN-05) |

## ⚠ TODAY (2026-12-07) GROWTH — where the space went
C: fell 30.73 → 28.39 GB during 2026-12-07 (per CLEAN-04/05). Files actually written today, measured per folder:
1. **THE SAME 1.55 GiB installer, twice (3.11 GiB total, both written today 13:24):**
   - `C:\Users\metal\Downloads\openVaim-Setup.exe` — 1,666,771,202 B, 2026-12-07 13:24
   - `C:\Users\metal\AppData\Local\aim-trainer-updater\installer.exe` — 1,666,771,202 B, 2026-12-07 13:24 (updater's cached copy of the same installer)
   This pair alone (3,333,542,404 B) exceeds the whole 2.34 GB drop. USER DATA / updater cache — NOT deleted (outside Job 1); owner decision: deleting one copy after install would free 1.55 GiB and clear the floor on its own.
2. `.claude` session logs: 283,506,074 B written today in 29 files — largest `…\.claude\projects\A--Project-charon-engine\0e6e113c-1e97-4c9e-8da8-6c9b59ef7600.jsonl` = 236,238,366 B (last written 17:10).
3. `AppData\Local\mise`: 271,275,449 B written today in 9,483 files (node 24.15.0 install incl. node.exe 91,694,408 B at 17:30, python 3.13.12 site-packages at 12:51).
4. `AppData\Local\Zed`: 17,959,986 B today (83 files). Packages: only 4,029,066 B today (its 8.19 GiB is pre-existing, folder mtime is misleading). Programs/Discord/.codex: ~0 B today.
5. Plus the unpinned ~0.46 GB re-consumed during this audit window itself (29.94 → 29.48 GB) — C: is still actively shrinking today.

## CONCLUSION for coordinator/owner
- Job 1 done: C: 29.46 → 29.94 GB; audit-end C: **29.48 GB** (floor missed by 0.52 GB) because of ongoing same-day growth, not because caches remain — all delegated cache classes incl. npm/pip are now exhausted (only ~10 MB of locked remainders left).
- The 2026-12-07 shrink is explained: the duplicated 1.55 GiB openVaim installer (Downloads + aim-trainer-updater cache) + .claude logs (+0.26 GiB) + mise installs (+0.25 GiB).
- Owner-decision candidates (NOT touched): delete one/both openVaim installer copies (+1.55 / +3.11 GiB — the single biggest lever); WinSxS 19.05 GiB (DISM component cleanup); Windows\Installer 7.35 GiB (do not hand-delete); .rustup 6.48 GiB (old toolchains?); Roaming sunrise 6.76 GiB / horizon-launcher 5.19 GiB. No hiberfil.sys exists; pagefile is only 1 GiB — neither is a lever.
- No processes left running by this lane; every PC command completed and returned.
