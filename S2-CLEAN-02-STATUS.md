# S2-CLEAN-02 — PC C: drive emergency cleanup (2026-12-07)

Lane: CLEAN-02. Executed 2026-12-07 ~17:20–17:25 JST via `~/workspace/horizon-pc-setup/ssh-pc.sh` (SSH session 0, windowless). Scope: regenerable cache/temp content only, under the owner's standing delegation recorded 2026-12-04 (maintain C:/A: ≥30 GB floors by deleting regenerable items). Same scope as the previous round (2026-12-07 13:29).

## Result

- **C: free BEFORE (measured by this lane): 29,649,543,168 bytes** — below the 30,000,000,000-byte floor. (Reference figure from 17:19 JST: 29,730,418,688 bytes.)
- **C: free AFTER (final verification measurement): 32,981,639,168 bytes** — above the floor, margin +2,981,639,168 bytes (~2.98 GB).
- Total free-space increase: 3,332,096,000 bytes. Sum of per-location reclaimed bytes below is 3,323,666,765 bytes; the small difference (~8.4 MB) is normal concurrent system activity during the cleanup.

## Locations cleaned (contents only; folders themselves kept)

| Location | Before (bytes) | After (bytes) | Reclaimed (bytes, approx.) |
|---|---:|---:|---:|
| `C:\Users\metal\AppData\Local\Temp` | 2,780,382,336 | 116,633,952 | 2,663,748,384 |
| `C:\Windows\Temp` | 640,165 | 16,670 | 623,495 |
| `C:\Windows\SoftwareDistribution\Download` (Windows Update download cache) | 0 | 0 | 0 (already empty) |
| `C:\Users\metal\AppData\Local\D3DSCache` (shader cache) | 10,088,448 | 0 | 10,088,448 |
| `C:\Users\metal\AppData\Local\NVIDIA\DXCache` (shader cache) | 580,243,456 | 614,400 | 579,629,056 |
| `C:\Users\metal\AppData\Local\NVIDIA\GLCache` (shader cache) | 25,831,485 | 286,499 | 25,544,986 |
| `C:\Users\metal\AppData\Local\Google\Chrome\User Data\Default\Cache` (browser cache) | 43,476,988 | 2,040 | 43,474,948 |
| `C:\Users\metal\AppData\Local\Microsoft\Edge\User Data\Default\Cache` (browser cache) | 557,448 | 0 | 557,448 |

The three primary locations alone restored free space to 32,333,373,440 bytes; the shader/browser caches were additionally cleared (same regenerable-cache spirit) to widen the margin.

## Skipped due to locks / in use

- `C:\Users\metal\AppData\Local\Temp`: 116,633,952 bytes remained after deletion (116,682,899 bytes at final verification — the folder is actively written by running processes). Locked/in-use items were skipped with `-ErrorAction SilentlyContinue`; no processes were force-killed.
- `C:\Windows\Temp`: 16,670 bytes remained (locked/in-use items, skipped the same way).
- Small residuals in NVIDIA DXCache (614,400 bytes) and GLCache (286,499 bytes) likewise remained — in-use cache entries, skipped.
- Delivery Optimization cache path `C:\ProgramData\Microsoft\Windows\DeliveryOptimization\Cache` did not exist — nothing to clean there.
- `C:\Users\metal\AppData\Local\CrashDumps` (17,729,714 bytes) was measured but deliberately NOT deleted — crash dumps are diagnostic data, not clearly regenerable cache, and they were not needed to reach the target.
- Recycle Bin: not touched (per instructions, skipped by default).

## Scope confirmation

- Only the locations listed above were touched. Nothing outside the scope was deleted or modified.
- No user data was touched: no Documents/Desktop/Downloads/Pictures content, no project trees (`A:\Project\*` or user project folders), no installed programs, no registry changes, no pagefile changes, nothing under any `.ssh` or credential store.
- No processes were killed; locked items were skipped.
- A: drive was not touched (this task concerned the C: floor only).
