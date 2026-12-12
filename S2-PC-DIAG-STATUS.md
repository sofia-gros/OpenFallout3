# S2-PC-DIAG STATUS — PC diagnostics (read-only)

Lane: S2-PC-DIAG, run 2026-12-05 ~00:25–00:40 JST. PC: DESKTOP-RF3JTNI
via ssh-pc.sh, windowless, read-only (event-log queries + telemetry
sampling only; no builds, no code changes, no settings changes).
Scripts staged at A:\Project\openfo3-re\staging\{job1-detail,job1-extra,
telemetry}.ps1; raw outputs in
~/workspace/openfallout3/step2-scratch-pc-diag/.

## Job 1 — the 2026-12-04 blackout(s): TWO dirty shutdowns, not one

The 13:30–14:30 JST window contains **two** unexpected-shutdown /
reboot cycles, not a single blackout:

### Event A — the ~13:56 blackout (owner's reported event)
- Boot: **2026-12-04 13:58:15** (Kernel-General ID 12 / Kernel-Boot
  sequence). Kernel-Boot ID 20 at 13:58:15: "The last shutdown's
  success status was **false**."
- **Kernel-Power Event 41 at 13:58:41** (Critical), full EventData:
  - `BugcheckCode=0`, `BugcheckParameter1..4=0x0`
  - `SleepInProgress=0`, `PowerButtonTimestamp=0`,
    `LongPowerButtonPressDetected=false`
  - `BootAppStatus=0`, `Checkpoint=0`, `BugcheckInfoFromEFI=false`
  - `WHEABootErrorCount=0`
- **EventLog ID 6008 at 13:58:55**: "The previous system shutdown at
  **13:54:03** on 2026/12/04 was unexpected."
- No ID 6006 (clean shutdown), no ID 1074/1076 (initiated
  shutdown/restart) anywhere on 2026-12-04 before this boot.
- Last System-log event before the boot: 12:47:09 (DCOM 10016
  warning, routine). No System or Application events at all in
  13:30–13:58 — the machine logged nothing in the run-up.

### Event B — second dirty shutdown ~28 min later
- Boot: **2026-12-04 14:26:14**. Kernel-Boot ID 20 again: "The last
  shutdown's success status was **false**."
- **Kernel-Power Event 41 at 14:26:38**, EventData identical in all
  key fields: `BugcheckCode=0`, all parameters 0,
  `PowerButtonTimestamp=0`, `LongPowerButtonPressDetected=false`,
  `WHEABootErrorCount=0`, `SleepInProgress=0`.
- **EventLog ID 6008 at 14:26:52**: "The previous system shutdown at
  13:58:55 on 2026/12/04 was unexpected" (13:58:55 is the timestamp
  the previous session's EventLog service recorded; the session's
  last System events are at 14:10:03, WindowsUpdateClient ID 19 —
  i.e. the second session died sometime after 14:10 with no
  shutdown sequence logged).

### Negative evidence (full day 2026-12-04, System log)
- **No BugCheck**: no Event 1001 (WER-SystemErrorReporting /
  BugCheck) on 2026-12-01…12-05 at all; no volmgr dump events
  (161/162); **C:\Windows\Minidump exists but is EMPTY (0 files)**;
  **no C:\Windows\MEMORY.DMP**.
- **No WHEA-Logger events** on 2026-12-04 (and KP41 reports
  WHEABootErrorCount=0 for both boots).
- **No display-driver reset**: no Display ID 4101, no nvlddmkm
  events on 2026-12-04.
- **No disk errors**: no disk/Ntfs error events; Ntfs ID 98 reports
  volumes C:, A:, D: "healthy" at both boots.
- Application log 13:30–14:30: only post-boot service noise
  (CodexSandboxService 1003, CoworkVMService, certificate
  auto-enrollment warnings, and a user-mode lghub_system_tray.exe
  Application Error 1000 at 14:00:03 / CrosshairX hang 1002 at
  14:00:12 — both AFTER reboot A, neither kernel-relevant). No
  application crash precedes either shutdown.

### Cause assessment
**Unexpected power loss / hard reset — NOT a bugcheck, NOT a driver
reset.** Both KP41 records carry BugcheckCode=0 with no bugcheck
parameters, no minidump was produced, and there is no WHEA, display,
disk, or BugCheck event anywhere around either event. The evidence
pattern (dirty shutdown, zero bugcheck, zero dumps, zero precursor
events) is what Windows records when power is cut or the machine is
hard-reset / fully hangs and is power-cycled. The logs cannot
distinguish an external power cut from a manual power-button reset
(PowerButtonTimestamp=0 and LongPowerButtonPressDetected=false argue
against a logged long-press) or from a total hang cleared by reset —
that distinction is **unknown from the log alone**.

### Distinction from the 2026-11-22 outage
Different failure, different signature:
- 2026-11-22 has **no Kernel-Power 41 and no reboot at all**. Its
  System log shows the Intel I211 NIC (e1rexpress) flapping:
  ID 27 "Network link is disconnected" / ID 32/35 "link established"
  repeatedly 09:56:16–10:29:23, ending established at only **10 Mbps**
  — the owner-diagnosed network-adapter crash; the machine stayed up.
  (The nearest KP41 in that period is a separate one on
  2026-11-23 13:38:06, 6008 shutdown 13:36:28.)
- On 2026-12-04 the e1rexpress entries are only the normal boot-time
  pattern (ID 27 link-disconnected during NIC init at 13:58:51 and
  14:26:49, ID 33 link established at 100 Mbps ~22 s later) — the
  same disconnect/reconnect pair also occurs at 00:27, 21:30 and
  22:27 on 2026-12-04 with no crash. The NIC did not cause the
  Dec 4 blackouts; the Dec 4 events are power-loss-class, the
  Nov 22 event was a link-layer failure with the OS alive.


## Job 2 — current telemetry (two samples, ~2 min apart)

Fans were reported audibly loud by the owner at ~00:24 JST under the
3-job verification load. Both samples were taken windowless via
telemetry scripts; raw outputs in step2-scratch-pc-diag/.

### Sample 1 — 2026-12-05 00:26:57–00:27:36 JST
- CPU % Processor Time (6 readings, 5 s apart): **4.8, 2.8, 2.9, 6.4,
  1.1, 3.0** (mean ~3.5%)
- CPU temperature: **NOT READABLE** — MSAcpi_ThermalZoneTemperature
  (root/wmi) errored, and the `\Thermal Zone Information(*)\Temperature`
  performance counter is not available on this machine. No CPU
  temperature is reported; none is guessed.
- GPU (RTX 4060, nvidia-smi csv): temperature.gpu field **39.12**,
  power.draw **[N/A]** (driver reports no power reading), utilization
  **0%** GPU / 0% memory, memory **1061 / 8188 MiB**, fan.speed **0%**.
  (Note: the temperature field's decimal value is atypical for
  nvidia-smi; the value is reported exactly as returned. Either way
  the GPU was at idle: 0% util, fan stopped.)
- Memory: physical total **32690 MB**, free 24167 MB (**26.1% used**);
  committed **12,634,591,232 B** vs commit limit **35,352,170,496 B**
  (**35.7%**); Available 24195 MB.
- Pagefile (RUNNING system, Win32_PageFileUsage): **only
  C:\pagefile.sys active — Allocated 1024 MB, CurrentUsage 82 MB,
  PeakUsage 115 MB.** Win32_PageFileSetting shows both configured
  entries (C: 1024/1024 and A: 16384/32768,
  AutomaticManagedPagefile=False), but **the A: pagefile is NOT
  active**: it does not appear in PageFileUsage, and the commit
  limit (35.35 GB ≈ RAM 32.69 GB + 1 GB) confirms only the 1 GB C:
  pagefile is in effect. The 2026-12-04 pagefile change is
  configured but, as of this sampling, has not taken effect in the
  running system (pagefile settings normally activate at reboot;
  whether the two 12-04 boots predate the change is not in
  evidence, and no later reboot has activated it).
- Disk free: **A: 111.76 GB, C: 32.65 GB** (floor 30 GB each — both
  above, C: margin only 2.65 GB).
- Top processes by CPU: System 1.4%, everything else ≤0.2% — no
  build process was consuming CPU at sample time.

### Sample 2 — 2026-12-05 00:29:01–00:29:40 JST
- CPU % Processor Time (6 readings, 5 s apart): **5.8, 3.5, 4.4,
  12.0, 28.3, 28.3** — rising at the end of the window; build
  processes were present but newborn (cargo PID 2912/5576 and rustc
  PID 15144/28632, each with 0–2 s cumulative CPU).
- GPU: temperature.gpu field **38.76**, power.draw **[N/A]**,
  utilization **0%**, memory **1061 / 8188 MiB**, fan **0%**.
- Memory: physical **27.8% used** (free 23600 MB); committed
  13,472,739,328 B vs limit 35,352,170,496 B (**38.1%**).
- Pagefile active: again only C:\pagefile.sys 1024 MB (Current 82 MB,
  Peak 115 MB). (Test-Path on pagefile.sys returns False for both
  drives from this session — protected system file; PageFileUsage +
  commit-limit arithmetic are the authoritative sources used here.)
- Disk free: **A: 111.44 GB, C: 32.65 GB.**
- Top processes by CPU (instant): System 0.7%, all others ≤0.1%.

### What the samples actually show
At both sample moments the machine was **idle-to-light, not under
sustained 3-job load**: the verification jobs were between runs /
just spawning (cargo+rustc present in Sample 2 with ~0 s CPU each).
The loud fans at ~00:24 are therefore NOT explained by load at
00:27–00:29 — consistent with fan spin-down lag after the preceding
build burst, or ramping on the short CPU bursts (28% peaks), but
CPU temperature is unreadable on this machine so a thermal cause
can neither be confirmed nor excluded. This is a blind spot, stated
plainly.

## Headroom assessment (input to the cap decision)

- **CPU utilization**: low at sample times (means ~3.5% and ~14%);
  no saturation observed. But the samples caught the queue between
  jobs, so they do NOT prove headroom under a sustained 3-job peak.
- **GPU**: idle and cool (0% util, fan stopped, ~39 as reported) —
  irrelevant to the cargo load, no concern.
- **Memory**: comfortable — physical ~26–28% used (~24 GB free),
  commit 36–38% of limit. BUT the commit limit itself is only
  ~35.4 GB because **the A: 16–32 GB pagefile is configured yet
  inactive**; only 1 GB of pagefile backs the system right now.
  Three parallel rustc jobs are exactly the workload that spikes
  commit; the intended pagefile headroom does not exist until a
  reboot activates the A: setting.
- **Disk**: A: comfortable (111 GB). **C: 32.65 GB free — only
  2.65 GB above the 30 GB floor**; tight, unchanged.
- **Thermals**: GPU fine; **CPU temperature unreadable** — thermal
  headroom is unverifiable from the available instrumentation.

**Plain verdict: headroom is NOT proven.** Memory/disk/GPU numbers
are comfortable on their face, but (1) the samples missed the
sustained peak, (2) CPU temperature cannot be read at all, and
(3) the A: pagefile that was supposed to add commit headroom is not
active in the running system. Nothing here justifies raising the
cap. **Standing decision input: the build/test cap stays at 3.**
Separately flagged for the coordinator/owner: rebooting the PC at a
convenient point would activate the A: 16384/32768 pagefile and
raise the commit limit by 16–32 GB; until then, commit-charge
spikes under 3 parallel jobs are the thinnest margin after C: disk.
