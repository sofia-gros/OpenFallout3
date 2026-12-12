# S2-PC-TELEMETRY-1 — PC telemetry sampling for the cap-raise decision (READ-ONLY)

Lane: S2-PC-TELEMETRY-1, 2026-12-05 ~00:37–00:44 JST. Windowless,
read-only sampling via ssh-pc.sh / PowerShell EncodedCommand; no
builds started, nothing changed on the PC. Purpose (owner
2026-12-05 00:36 JST): catch the SUSTAINED peak of the 3 concurrent
verification builds (TESCORE / ANIMCTL / NIAVOBJECT lanes) that the
earlier S2-PC-DIAG samples missed, as the evidence base for raising
the verification cap 3 → 4 (per-job CARGO_BUILD_JOBS lowered to 4).

Scratch (raw outputs): ~/workspace/openfallout3/step2-scratch-pc-telemetry-1/
(sample1.txt, sample2.txt, sample2-extra.txt, sample3.txt,
sample3-extra.txt, sample*.ps1). One sampling attempt at 00:39:47
JST failed on the agent side (over-long EncodedCommand argument,
ssh exit 1, no PC-side effect); retried successfully with the
original script at 00:40:08. No tool result was flagged.

## Sample 1 — 2026-12-05 00:37:06 JST (PC clock)

- CPU % Processor Time (5 s counter average): **4.21 %**
- Physical RAM: used **8,854 MB / 32,690 MB = 27.08 %** (free 23,836 MB)
- Commit: **12,850,626,560 B / limit 35,352,170,496 B = 36.35 %**
- Pagefile: **8.09 %** (C:\pagefile.sys allocated 1024 MB, current
  82 MB, peak 115 MB; A: pagefile still not active — same finding
  as S2-PC-DIAG)
- GPU (nvidia-smi csv, fields temperature.gpu, power.draw,
  utilization.gpu, memory.used, memory.total):
  **38.09, [N/A], 5 %, 1061 MiB, 8188 MiB**
- Disk free: **A: 108.52 GB / C: 32.65 GB**
- Top-5 processes by cumulative CPU (names): System, Discord, dwm,
  OP.GG, RiotClientServices
- **Build processes: NONE (cargo/rustc count = 0)** — no compilation
  active at this sample.

## Sample 2 — 2026-12-05 00:40:13 JST (PC clock)

- CPU % Processor Time (5 s counter average): **7.23 %**
- Physical RAM: used **9,463 MB / 32,690 MB = 28.95 %** (free 23,227 MB)
- Commit: **13,578,223,616 B / limit 35,352,170,496 B = 38.41 %**
- Pagefile: **8.09 %** (C: current 82 MB, peak 115 MB)
- GPU: **38.09, [N/A], 6 %, 1061 MiB, 8188 MiB**
- Disk free: **A: 106.70 GB / C: 32.65 GB**
- Top-5 processes by cumulative CPU (names): System, Discord, dwm,
  OP.GG, RiotClientServices
- **Build processes: ACTIVE — 1× cargo + 6× rustc**, but every rustc
  had ≤0.6 s cumulative CPU and 11–99 MB working set: the build had
  **just spawned seconds before the sample**.
- Supplement ~30 s later (instantaneous per-process % Processor
  Time, % of one core): **rustc 299.0 / rustc 198.5 / rustc 179.9**,
  mousocoreworker 135.3, system 110.1; rustc count then 5; GPU util
  0 % at that instant. → Compilation genuinely running, early/ramp
  phase of ONE job.

## Sample 3 — 2026-12-05 00:43:17 JST (PC clock)

- CPU % Processor Time (5 s counter average): **7.47 %**
- Physical RAM: used **9,096 MB / 32,690 MB = 27.83 %** (free 23,594 MB)
- Commit: **12,847,521,792 B / limit 35,352,170,496 B = 36.34 %**
- Pagefile: **8.06 %** (C: current 82 MB, peak 115 MB)
- GPU: **38.59, [N/A], 0 %, 1061 MiB, 8188 MiB**
- Disk free: **A: 105.24 GB / C: 32.63 GB**
- Top-5 processes by cumulative CPU (names): System, Discord, dwm,
  OP.GG, RiotClientServices
- **Build processes: NONE (count = 0)**; instantaneous top-5 shows
  only system/powershell/node/wmiprvse/sshd at ≤71.5 %. The sample-2
  build had already finished (it ran ≲3 min total).

## Was a sustained peak captured? NO.

Plainly: the three named verification lanes were **never
simultaneously compiling** during the 00:37–00:44 window. Samples 1
and 3 show zero cargo/rustc processes; sample 2 caught exactly ONE
job's build at spawn/ramp-up (gone again by sample 3). At most one
of the three slots was in its build phase at any sampled moment —
the others were in non-build phases (re-audit / test / idle between
jobs). This window therefore does **not** contain a sustained
3-job compile peak, the same miss as S2-PC-DIAG, for a different
reason: not sampling error, but the jobs were not actually
co-compiling.

## Headroom assessment vs the safety lines (observed values)

- Physical RAM ≤ 85 %: max observed **28.95 %** — far inside.
- Commit comfortably below limit: max observed **38.41 %** of
  35,352,170,496 B — comfortable (limit still ≈ RAM + 1 GB; the A:
  pagefile remains inactive until a reboot, per S2-PC-DIAG).
- Disk ≥ 30 GB: A: min **105.24 GB**, C: min **32.63 GB** — inside;
  C: margin is 2.63 GB and did not move; A: fell 108.52 → 105.24 GB
  across the window (build artifacts, ~3.3 GB).
- Instability signs: none. No disconnects, no errors from the PC,
  GPU idle (0–6 % util, 1061/8188 MiB, first CSV field 38.09–38.59
  as returned, power.draw [N/A] on this GPU — same as S2-PC-DIAG).
  CPU temperature remains unreadable on this machine (known blind
  spot, S2-PC-DIAG).

## Verdict — headroom for a 4th job (per-job CARGO_BUILD_JOBS = 4)?

**CAN'T TELL** — on this lane's evidence standard. Every resource
line showed wide margins even while the one observed job compiled
(RAM ≤ 28.95 %, commit ≤ 38.41 %, total CPU ≤ 7.47 % 5-s average,
GPU idle), and 4 jobs × 4 threads = 16 compile threads equals the
machine's 16 hardware threads. But those margins were measured at
≤1 job compiling, briefly — extrapolating them to a sustained
4-job peak is exactly what the owner's telemetry protocol forbids
substituting for a measured peak. The precondition measurement (3
jobs co-compiling at sustained load) did not occur in this window.

Recommended next step for the coordinator: re-sample at a moment
when 3 batch builds are confirmed mid-compile (queue state, not
lane labels), or take the step to 4 under the standing protocol
with telemetry sampled at the first 4-job batch's start and during
its compile — the protocol already requires sampling before AND
during each step, which is where the missing peak evidence would
be produced.
