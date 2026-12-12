# S2-CLEAN-04 STATUS — PC cleanup lane (owner instruction 2026-12-07 18:41)

Started: 2026-12-07 18:42 JST
Scope: inventory A:\Project\ top level + A:\tmp, classify KEEP/DELETE/DOUBTFUL, delete ONLY clear DELETE classes, measure freed space. When in doubt: DO NOT DELETE, list as DOUBTFUL.

## Keep list (never delete)
- A:\Project\OpenFallout3, A:\Project\openfo3-integrate, A:\Project\openfo3-int6, A:\Project\openfo3-vm-drafts-mirror, A:\Project\openfo3-handover, A:\Project\OpenFallout3-source
- Game installation (A:\SteamLibrary\...), save data, all other user data

## Mirror transfer record (preliminary, VM-side)
- Driver: ~/workspace/openfallout3/step2-verify-coord/mirror-driver.sh
  - TAR=/home/hatch/workspace/openfallout3-mirror.tar, TOTAL=31629209600 bytes, CHUNK=1073741824, N=30 chunks
  - Destination: A:\Project\openfo3-vm-drafts-mirror\chunks\chunk_NN
- Log: ~/workspace/openfallout3/step2-verify-coord/mirror-transfer.log
  - 2026-12-07 06:21 driver start, chunk_00-04 sent, chunk_05 SCP_FAILED (broken pipe)
  - 2026-12-07 09:13 driver restart, chunk_00-04 skip (size match), chunk_05 sent 09:29
  - Log excerpt ends at chunk_05 in the copy read at start; full completion NOT yet verified.
  - Task brief cites tar SHA-256 dfc2dd6e…de53 — verification against PC-side mirror pending inventory.
- STEP2-STATUS notes (grep): mirror transfer was still in progress in later entries; a note says drafts canonical is also on GitHub (309 draft branches), so preservation risk is low, but chunk deletability rule in brief requires PC-side completeness verification (total size + SHA-256 match). If not verifiable, chunks = DOUBTFUL.

## Inventory
PENDING — PC queries running.

## Classification
PENDING — will be written BEFORE any deletion.

## Deletions
NONE YET.

## Doubtful items
PENDING — will be listed in full.

## Free space
BEFORE: PENDING
AFTER: PENDING

## Update 2026-12-07 18:44-18:50 JST

### Free space BEFORE (measured via Get-PSDrive)
- A: 68.04 GB free / 1582.58 GB used
- C: 28.64 GB free / 193.44 GB used  (C: is BELOW the 30 GB floor before cleanup; note A: cleanup does not fix C:)

### A:\Project top level (shallow listing, 2026-12-07)
- KEEP dirs present: OpenFallout3, OpenFallout3-source (2026-12-06), openfo3-int6 (2026-12-07 16:33), openfo3-integrate (2026-12-07 18:41, ACTIVE - do not disturb), openfo3-vm-drafts-mirror (2026-12-07 15:21), openfo3-handover (2026-12-07 17:19)
- ~200 other top-level dirs, mostly: horizon-mods* work trees (2026-11-21..12-03, pre-OpenFallout3, that project is halted), openfo3-* phase/step2 work trees (openfo3-p1..p12-*, openfo3-int/int4/int5, openfo3-s2-w01..w126 + w27-target-fix2 + w99-target, openfo3-claude-*, openfo3-audit, openfo3-re, etc., dated 2026-12-04..12-06), plus many unrelated user projects (ai, ebiten, horizon, nucleus - NEVER TOUCH nucleus, etc.) which are NOT project-related for this cleanup and are KEEP by default (other user data).
- Top-level files: mg25_test_int.log (2026-12-07 18:35, 0.01 MB), mg25_test_main.log (2026-12-07 18:39, 0.01 MB) - TODAY / active lane => DOUBTFUL; nucleus.json (KEEP, nucleus-related, do not touch); snap-r4d.zip (2026-12-06, 7.46 MB) - purpose unverified => DOUBTFUL.

### Mirror / chunks (CRITICAL)
- A:\Project\openfo3-vm-drafts-mirror contains ONLY: chunks\ dir + scp-test.txt (0 MB, 2026-12-07 07:55). NO extracted mirror tree exists there yet.
- chunks\: chunk_00..chunk_05 each exactly 1,073,741,824 bytes (timestamps 2026-12-07 15:36..18:29), chunk_06 = 0 bytes at 2026-12-07 18:29.
- => Transfer is INCOMPLETE and apparently still in progress today (6 of 30 chunks landed, chunk_06 started). Completeness verification FAILS (expected total 31,629,209,600 bytes / 30 chunks).
- CLASSIFICATION: ALL chunk files = DOUBTFUL - DO NOT DELETE.

### Additional authorized deletion (owner 2026-12-07 18:43, via manager)
- DELETE A:\Project\openfo3-handover\opencode (OpenCode kit only; handover root + all other contents stay KEEP). Size measurement pending. Known staleness after deletion: MANIFEST.txt will list removed files - coordinator records it, this lane does NOT edit MANIFEST.txt.

## Update 2026-12-07 ~18:52 JST — CLASSIFICATION (written BEFORE any deletion)

### Mirror verification result (VM-side records)
- Expected tar: 31,629,209,600 bytes, SHA-256 dfc2dd6eb5badba0a0fd213438018c3b24e60375df9bae9bc32d04128fe0de53 (STEP2-STATUS.md line 9251; VM tar re-hashed by this lane and MATCHES that value).
- PC side: chunked re-transfer started 2026-12-07 15:21 (STEP2-STATUS line 9929) after the earlier single-file scp partial (8,829,250,560 bytes) was discarded for hash mismatch. PC chunks on disk: chunk_00..05 complete (1,073,741,824 each, mtimes 15:36..18:29 TODAY), chunk_06 = 0 bytes (18:29 TODAY). Only 6/30 chunks landed; NO extracted mirror; NO vm-drafts-mirror.tar on PC now.
- => Mirror is INCOMPLETE and transfer is ACTIVE. All chunks + scp-test.txt = DOUBTFUL (class rule: unverified => do not delete).

### KEEP (explicit)
- A:\Project\OpenFallout3, openfo3-integrate (active, dirty=2, do not disturb), openfo3-int6 (dirty=51, do not disturb), openfo3-vm-drafts-mirror, openfo3-handover (except its opencode subfolder, see DELETE), OpenFallout3-source, openfo3 (old Oct tree, not verified, default keep), all non-OpenFallout3 user projects (incl. nucleus — never touch), game install / saves / all other user data.

### DELETE class A — old work trees preserved in git (evidence per tree)
Criteria applied to every A:\Project\openfo3-* git tree (measured 2026-12-07 by this lane):
  (1) `git status --porcelain` = 0 entries (no tracked changes, no untracked files);
  (2) HEAD commit is contained in a branch of the canonical A:\Project\OpenFallout3 (`git branch -a --contains`, incl. remotes/origin/* = GitHub history);
  (3) EVERY local branch/stash ref tip in the tree is likewise contained in canonical history.
122 trees pass ALL THREE. Their names + per-tree sizes: see the measurement table appended below (measure run in progress at classification time; deletion will use the same re-verified criteria in the delete script itself, so a tree that changed state in between is skipped).
Full raw evidence saved VM-side: S2-CLEAN-04-gitcheck-pc.txt (HEAD + dirty counts for all 188 openfo3-* dirs).

### DELETE class B — explicitly authorized (owner 2026-12-07 18:43)
- A:\Project\openfo3-handover\opencode — 3 files (OPENCODE-BRIEF.md, OPENCODE-START.md, opencode.json), measured 23,170 bytes total. Handover root + census/docs/ledger/status/MANIFEST.txt stay KEEP. MANIFEST.txt will contain stale entries for these 3 files after deletion (coordinator records; this lane does not edit it).

### DELETE class C — old logs / temp driver files from completed operations
- A:\tmp TOP-LEVEL ONLY (non-recursive): files with extension .cmd / .log / .out and LastWriteTime before 2026-12-01.
  Measured: .cmd 736 files / 581,234 bytes; .log 1,383 files / 242,429,177 bytes; .out 31 files / 282,282 bytes. Total 2,150 files / 243,292,693 bytes.
  These are November horizon-mods/Sunrise one-shot schtasks drivers, push logs and search outputs; that work was completed in November and the whole line was halted 2026-12-04. Files whose names contain cred/secret/token/key are EXCLUDED from deletion (safety) and fall to DOUBTFUL if any match.
  NOT included (=> DOUBTFUL, see below): .txt/.py/.ps1 in A:\tmp (mixed content/tools), anything dated 2026-12-01 or later, all A:\tmp subdirectories, large bundle/zip/tar files.

### DOUBTFUL (do NOT delete — for the manager)
1. A:\Project\openfo3-vm-drafts-mirror\chunks\chunk_00..chunk_06 + scp-test.txt — mirror transfer INCOMPLETE (6/30 chunks) and ACTIVE today; completeness + SHA-256 verification impossible. ~6.44 GB.
2. Clean-but-NOT-contained openfo3 trees (HEAD and/or refs not in canonical history = unpushed local work): openfo3-audit, openfo3-claude-adep, openfo3-claude-b141, openfo3-claude-f1, openfo3-claude-f2, openfo3-claude-f3, openfo3-claude-pilot, openfo3-claude-pilot3, openfo3-p12-anim, openfo3-p12-arb, openfo3-p12-dx12, openfo3-p12-save, openfo3-s2-w03, openfo3-s2-w04, openfo3-s2-w11, openfo3-s2-w12, openfo3-s2-w21, openfo3-s2-w27, openfo3-s2-w108..w115 (clean subset), openfo3-s2-w120, openfo3-s2-w122..w126, openfo3-snap-20261206, openfo3-staging26 (also dated today).
3. Dirty openfo3 trees (uncommitted changes present): openfo3-flicker2 (2), openfo3-p10c (4), openfo3-p12-av (5), openfo3-p12-data (4), openfo3-p12-dx12-base (1), openfo3-p12-facegen (15), openfo3-p12-gatewire (12), openfo3-p12-hud (31), openfo3-p12-parsers (15), openfo3-p12-runtime (36), openfo3-p12-seams (8), openfo3-p12-surface (21), openfo3-p12-vatscam (10), openfo3-reengine (69), openfo3-s2-w70 (1), openfo3-s2-w71 (2), openfo3-s2-w72 (1), openfo3-s2-w114 (2), openfo3-s2-w116 (3), openfo3-s2-w117 (3), openfo3-s2-w118 (1), openfo3-s2-w119 (1), openfo3-s2-w121 (3), openfo3-saveverify (1). (openfo3-int6 dirty=51 and openfo3-integrate dirty=2 are KEEP/active, not doubtful-deletion candidates.)
4. No-.git openfo3 dirs (content preservation unverifiable): openfo3-newengine, openfo3-push-work (dated TODAY 14:32), openfo3-re (staging/scripts area incl. pool setup scripts and logs), openfo3-s2-w27-target-fix2, openfo3-s2-w99-target (both look like target/ build-cache dirs but parentage/purpose unverified).
5. A:\Project top-level files: mg25_test_int.log + mg25_test_main.log (TODAY 18:35/18:39 — active lane output), snap-r4d.zip (2026-12-06, 7.46 MB, purpose unverified).
6. horizon-mods* trees in A:\Project (~35 dirs, Nov 21–Dec 3) — different (halted) project, not verified for git preservation in this lane; out of verified scope.
7. A:\tmp as a whole: 1,133 subdirectories + 30,426 top-level files (top-level files alone 9,689,743,921 bytes). Only class C above is cleared. Notable large items left DOUBTFUL: v110-pc-twin.bundle (960.9 MB, 2026-11-30), rust-gnu.tar.xz (285.69 MB), s1-mnew.zip / s1-mold.zip (235 MB each), horizon-mods-v0.0.1-bundle.zip (158 MB), register-plutolib.bundle (81 MB) — git bundles may be sole copies of some history; f3decomp-src.tar (151.79 MB, 2026-12-06, OpenFallout3-related but recent), sunrise-move-robocopy*.log (Dec 2, 184.75+113.14 MB), cycle*.tar / ck-*.tar (Dec 6–7, recent lane artifacts), all A:\tmp subdirs incl. today's c32/c35/c39/c40/c41ret, cycle29..42, fulltest-cycle25..42, ft36/ft43 (2026-12-07, possibly referenced by today's lanes).
8. C: drive: 28.64 GB free (below 30 GB floor) — this cleanup's verified classes are all on A:; nothing on C: was inventoried for deletion (out of brief scope: A:\Project + A:\tmp only). Manager may want a separate C: lane.

## Deletions
PENDING — measurement of class A in progress.

### Class A measurement (2026-12-07, per-tree recursive file sum, PS Get-ChildItem -Recurse -File -Force)
122 trees, TOTAL 72,213,482,042 bytes (67.25 GiB), 600,426 files. Full per-tree table: S2-CLEAN-04-measure.txt (same folder). Largest:
openfo3-int5|bytes=4419975356|files=11785
openfo3-int4|bytes=4100643200|files=11027
openfo3-crashfix|bytes=3818316369|files=9820
openfo3-zfight|bytes=3576549742|files=8647
openfo3-p11a|bytes=3523228645|files=9374
openfo3-playercam|bytes=3244042274|files=9163
openfo3-p10b|bytes=3028349919|files=8860
openfo3-int|bytes=2991184173|files=8968
openfo3-p5|bytes=2951974127|files=8074
openfo3-p11c|bytes=2951316400|files=8386

Deletion executing next: delete script RE-VERIFIES criteria (1)(2)(3) per tree immediately before removing it; any tree failing re-verification is SKIPPED and reported. Method: cmd rd /s /q (handles read-only git objects), verified by Test-Path afterwards.

## RESULTS — 2026-12-07 ~19:05 JST (FINAL)

### Deleted (all verified post-deletion)
- Class A: 122 openfo3-* work trees, 72,213,482,042 bytes (67.25 GiB), 600,426 files. Method: cmd rd /s /q after in-script re-verification of criteria (1)(2)(3); delete run reported 122/122 DELETED, 0 failures. Spot-verified gone: openfo3-int, openfo3-s2-w01, openfo3-p1. Remaining openfo3-* dirs in A:\Project: 66 (= 188 inventoried - 122 deleted, matches).
- Class B: A:\Project\openfo3-handover\opencode — 23,170 bytes (3 files). Verified gone; handover root, MANIFEST.txt, census/docs/ledger/status all still present. KNOWN STALENESS: MANIFEST.txt still lists the 3 removed opencode files (OPENCODE-BRIEF.md, OPENCODE-START.md, opencode.json) — coordinator to record; this lane did not edit MANIFEST.txt.
- Class C: A:\tmp top-level pre-2026-12-01 .cmd/.log/.out — 2,150 files, 243,292,693 bytes. Post-check: 0 such files remain. No cred/secret/token/key-named files were in the deleted set (selection excluded them; deleted count/bytes exactly match the pre-measure).
- TOTAL FREED (per-item measured): 72,456,797,905 bytes = 67.48 GiB.

### Free space
- BEFORE: A: 68.04 GB free, C: 28.64 GB free.
- AFTER:  A: 124.27 GB free, C: 28.39 GB free.
- Observed A: delta = +56.23 GB, LESS than the 67.48 GiB deleted: concurrent activity during the ~1 h window consumed the difference — mirror chunks grew from 6 complete to 8 complete (+chunk_08 started) = +2 GiB, and the acceleration mainline (openfo3-integrate etc.) was writing concurrently. C: delta (-0.25 GB) is unrelated system activity; this lane deleted/added nothing on C:.
- A: is now comfortably above the 30 GB floor. C: remains BELOW the 30 GB floor (28.39 GB) — untouched by this brief; flagged for the manager.

### Keep-list integrity (post-check)
OpenFallout3, openfo3-integrate, openfo3-int6, openfo3-vm-drafts-mirror, openfo3-handover, OpenFallout3-source all exist. Mirror chunks untouched and transfer still progressing (chunk_06 and chunk_07 completed during this lane, chunk_08 in progress at final check). No scheduled tasks created; no processes left running by this lane (clean04-dummy never created, verified absent).

### Doubtful list
As in the classification section above (items 1-8). Headlines for the manager: (1) mirror chunks ~8.6 GB now and GROWING — delete only after the chunked transfer completes and PC-side concatenated SHA-256 matches dfc2dd6eb5badba0a0fd213438018c3b24e60375df9bae9bc32d04128fe0de53; (2) 33 clean-but-not-contained trees hold unpushed local commits (incl. all openfo3-claude-*, snap-20261206, staging26, several s2-w*); (3) 25 dirty trees hold uncommitted changes; (4) horizon-mods* trees unverified/out of scope; (5) A:\tmp bundles (v110-pc-twin.bundle 960.9 MB etc.) may be sole history copies; (6) C: below floor needs its own lane.

### Evidence files (this folder)
- S2-CLEAN-04-gitcheck-pc.txt — HEAD + dirty counts, all 188 openfo3-* dirs
- S2-CLEAN-04-measure.txt — per-tree bytes/files for the 122 deleted trees
- S2-CLEAN-04-delete-log.txt — deletion record (reconstructed after a service restart wiped VM /tmp; counts taken from the delete run's delivered output)
