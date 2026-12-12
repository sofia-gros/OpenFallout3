# S2-CLEAN-03 — PC C: drive cleanup + consumer investigation (2026-12-07)

Lane: CLEAN-03. Executed 2026-12-07 ~18:05–18:09 JST via `~/workspace/horizon-pc-setup/ssh-pc.sh` (SSH session 0, windowless). Owner's standing delegation (2026-12-04): delete regenerable caches to maintain C:/A: ≥30,000,000,000-byte floors; user data never touched. This lane's extra mandate: MEASURE BEFORE DELETING, because C: fell below the floor again only ~40 min after CLEAN-02 restored it.

## VERDICT — what is consuming C: (measured, not guessed)

**Primary consumer: Visual Studio Community's automatic background update download.**
- Process: `BackgroundDownload.exe` (`C:\Program Files (x86)\Microsoft Visual Studio\Installer\resources\app\ServiceHub\Services\Microsoft.VisualStudio.Setup.Service\BackgroundDownload.exe`), run by the scheduled task `\Microsoft\VisualStudio\Updates\BackgroundDownload` (Enabled, repetition pattern; LastRunTime 2026-12-07 18:04:05, LastTaskResult 0).
- It was downloading the update from **VS Community 17.14.19 (build 17.14.36623.8) → 17.14.45 (build 17.14.37906.3)**, staging payloads in `C:\Users\metal\AppData\Local\Temp\ld5xqjt1\` (folder created 2026-12-07 17:59:11).
- Evidence (captured BEFORE any deletion): Temp logs `dd_BackgroundDownload_20261207175859.log` (run 1, 17:58:59–18:00:05) and `dd_BackgroundDownload_20261207180405.log` + `_result_Success.log` (run 2, 18:04:05–18:05:41, finished "Success"). Largest staged files: `Microsoft.VisualStudio.IntelliCode.vsix` 201,885,876 B; VC CRT / ASAN `.vsix` packages 27–88 MB each; Win11 SDK 10.0.26100 installers (WPT MSIs 77–85 MB, SDK CABs 27–55 MB); .NET 8/10 runtime zips 36–49 MB — all timestamped 17:59–18:05.
- The run-2 log itself records: System Drive Space Before (18:04:12) = 29,678,821,376 B; After (18:05:40) = 28,394,323,968 B; **Delta consumed by that single 88-second run = 1,284,497,408 B (~14.6 MB/s burst)**.

**Secondary consumer in the same window: Overwolf auto-update.**
- `C:\ProgramData\Overwolf\Setup\0.317.1.1\OverwolfSetup.exe` — 460,549,840 B, **created 2026-12-07 17:54:54**, by scheduled task `Overwolf Updater Task` (ran 17:54:43, result 0; **next run 19:54:42**). NOT deleted by this lane (ProgramData setup payload, outside the CLEAN-02 cache scope) — see countermeasure proposal.

**Ruled out / not the cause:**
- `C:\ProgramData\RustWTM\history.sqlite` (615,632,896 B, wtm-service.exe actively appending, +5,178,872 B WAL) looks large but was created 2026-11-22 — accumulated history, not this window's growth.
- Windows Update: `C:\Windows\SoftwareDistribution\Download` empty (SoftwareDistribution total 44,552,698 B); `C:\Windows\Temp` only 47,401 B.
- NVIDIA/browser caches had NOT meaningfully regrown since CLEAN-02 (DXCache 4,354,048 B; GLCache 286,499 B; D3DSCache 1,180,432 B; Chrome cache 2,040 B; Edge cache empty).
- `.cargo` 558,978,923 B and `.rustup` 6,954,592,347 B — static, no recent growth. No build artifacts landing on C: were found.

## Growth accounting (reconciles the CLEAN-02 → CLEAN-03 drop)

| Point in time | C: free (bytes) | Source |
|---|---:|---|
| CLEAN-02 final (~17:25) | 32,981,639,168 | S2-CLEAN-02-STATUS.md |
| 18:04:12 | 29,678,821,376 | VS BackgroundDownload run-2 log's own measurement |
| 18:05:30 (this lane, first measure) | 28,657,909,760 | Get-PSDrive |
| 18:05:40 | 28,394,323,968 | VS run-2 log "System Drive Space (After)" |
| 18:06:40 | 28,173,148,160 | Get-PSDrive |
| Cleanup start (~18:08) | 27,991,531,520 | Get-PSDrive |

- Drop CLEAN-02 → 18:04:12: **3,302,817,792 B in ~39 min (~1.41 MB/s sustained)**.
- Identified components of that drop: user Temp regrowth **+2,765,123,773 B** (116,633,952 B after CLEAN-02 → 2,881,757,725 B at ~18:07; of which the VS staging folder `ld5xqjt1` alone = **2,512,325,076 B**) + Overwolf setup **460,549,840 B** = 3,225,673,613 B ≈ **98% of the drop** (residual ~77 MB = VS logs, puppeteer temp profiles, RustWTM WAL, normal concurrent activity).
- Other size references measured pre-cleanup: `AppData\Local` total 54,185,560,799 B; `C:\ProgramData` total 22,090,086,235 B; `AppData\Local\Microsoft` 1,461,153,731 B; VS package cache `C:\ProgramData\Microsoft\VisualStudio\Packages` only 98,814,872 B (not a factor).

## Cleanup performed (STEP 2 — same regenerable-cache scope as CLEAN-02)

| Location | Before (bytes) | After (bytes) | Reclaimed |
|---|---:|---:|---:|
| `C:\Users\metal\AppData\Local\Temp` (incl. the VS `ld5xqjt1` staging + dd_ logs) | 2,828,483,448 | 99,917,491 | 2,728,565,957 |
| `C:\Windows\Temp` | 47,401 | 16,924 | 30,477 |
| `C:\Windows\SoftwareDistribution\Download` | 0 | 0 | 0 (still empty) |
| `C:\Users\metal\AppData\Local\D3DSCache` | 1,180,432 | 0 | 1,180,432 |
| `C:\Users\metal\AppData\Local\NVIDIA\DXCache` | 4,354,048 | 1,724,416 | 2,629,632 |
| `C:\Users\metal\AppData\Local\NVIDIA\GLCache` | 286,499 | 286,499 | 0 (in use, skipped) |
| Chrome `...\Default\Cache` | 2,040 | 2,040 | 0 |
| Edge `...\Default\Cache` | 0 | 0 | 0 |

- **C: free AFTER: 30,723,014,656 B** (cleanup-run measurement); final verification 18:09:01 JST: **30,722,756,608 B** — above the 30,000,000,000 floor, but margin is only **+722,756,608 B (~0.72 GB)**, far thinner than CLEAN-02's +2.98 GB, because the growth source is an update download, not ordinary cache creep. Temp is stable at 99,917,491 B residual and `ld5xqjt1` is gone (Test-Path False) at verification; the VS downloader had already exited (no BackgroundDownload process present).
- A: free 74,030,522,368 B at final verification — healthy, untouched.
- Skipped: 99,917,491 B of locked/in-use Temp files (skipped silently, no processes killed). NOT touched: Overwolf setup payload, RustWTM data, user documents/data, project trees, installed programs, Recycle Bin, pagefile/hiberfil, any credential/key material (none encountered; nothing opened beyond VS installer text logs named above).

## COUNTERMEASURE PROPOSAL (not applied — coordinator decides)

Deleting Temp does NOT fix this: the VS update to 17.14.45 is still pending (download finished but update not applied), so the `\Microsoft\VisualStudio\Updates\BackgroundDownload` task can re-stage the same ~2.5–3.8 GB into Temp on a later run. Options, in order of permanence:

1. **Apply the pending VS update (17.14.19 → 17.14.45) once** — removes the pending-download state entirely; the staged payloads get consumed instead of re-downloaded. Costs one VS update cycle; C: needs headroom during it.
2. **Disable VS background downloads / automatic updates** — turn off "automatically download updates" in VS Installer settings (or disable the `\Microsoft\VisualStudio\Updates\BackgroundDownload` scheduled task). Stops recurrence completely; updates become manual.
3. **Point Temp / VS download cache at A:** (A: has 74 GB free) — e.g. set user TEMP to A: or relocate the VS package cache; keeps auto-update but moves the staging off C:. Broader side effects (all apps' temp moves) — needs owner's call.
4. **Overwolf (secondary, ~460 MB per update, task runs every ~2 h when an update is pending):** let it update/apply, disable its auto-update, or accept it — it is ~1/7 the VS volume but will recur at 19:54 if the setup is not applied.

Recommendation: (1) then (2) — apply the already-downloaded update once, then disable background downloads so C: stops being a staging disk. Until one of these is applied, expect C: to breach the 30 GB floor again on the next VS BackgroundDownload cycle; a repeat cache cleanup alone only buys hours-to-days.

## Scope confirmation

- Measurement preceded all deletion; searches were scoped to explicit directories with time filters (no unbounded drive-root recursion).
- Only the locations in the cleanup table were deleted. No settings, tasks, services, or programs were changed.
