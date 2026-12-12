# S2-EXE-34 STATUS — milestone exe update (fo3_viewer release, int6 @ 61d20f1)

Started: 2026-12-06 08:33 JST
Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04 23:33). Continue on risk flags, note here.
Build-verified ONLY — exe NOT launched. Ledgers / STEP2-STATUS.md NOT edited.

## Target
- Tree: PC A:\Project\openfo3-int6, HEAD must == 61d20f1ddb983c29947de0c97a40e3cc354901a4, tracked clean.
- Deploy target: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (shortcut target)
- Previous exe (EXE-33) must verify BEFORE replacement: size 10,956,800 B, SHA-256 8927C6A1E5E8EEE13F43ABB2B8CE6E44D5493A605E62AB1790366EC57B308DEF. If differs -> STOP.
- Preservation: current fo3_viewer.exe -> fo3_viewer_prev.exe (overwrites EXE-32 prev), then new build placed at fo3_viewer.exe.
- PC windowless via ssh-pc.sh; release build is SOLE heavy build; telemetry RAM ≤85%, stop-and-report on anomaly.

## Contained derivation (derived, not assumed) — DONE at lane start
- EXE-33 base (final, per S2-CONTAINED-RECOUNT-STATUS.md, superseding EXE-33 status brief values): presence-verified 5,903 / INT-credited 5,687 (5,903 + 33 absent = 5,936 ledger census at 6a0fa42).
- INT-40 integrated groups, per-group flipped rows from batch records:
  N6-A 10 (S2-BATCH-N6A), N6-B 9 + N6-C 11 = 20 (S2-BATCH-N6BC), N6-D 7 + N6-E 6 = 13 (S2-BATCH-N6DE), GD 44 (S2-BATCH-GD-2), HK-TESTFIX 0 (test-only).
  SUM = 10+20+13+44+0 = **87**, NOT 97.
- Cross-check (independent route): ledger global 合格 moved 5,936 -> 6,023 across exactly these batches (N6A -> 5,946, N6BC -> 5,966, N6DE -> 5,979, GD-2 -> 6,023) = +87. The "97" in the INT-40 title / STEP2-STATUS Window 72 entry is an arithmetic error in that record (its own listed addends 10+9+11+7+6+44 sum to 87).
- **EXE-34 contained: presence-verified 5,903 + 87 = 5,990 / INT-credited 5,687 + 87 = 5,774.** (Coordinator prediction 6,000 / 5,784 in STEP2-STATUS 08:32 entry rests on the same 97 miscount; not used.)

## Checklist
- [x] Early status file created; contained derivation done (87, see above)
- [ ] Verify int6 HEAD == 61d20f1 / tracked clean; telemetry baseline — BLOCKED (PC unreachable)
- [ ] Verify current deployed exe SHA-256 == EXE-33 value — BLOCKED (PC unreachable)
- [ ] Build cargo build --release -p fo3_viewer (sole heavy build); record warnings — NOT STARTED
- [ ] Deploy: current -> prev, new -> fo3_viewer.exe; record new size / SHA-256 — NOT DONE
- [ ] Final record

## STOP REPORT — PC UNREACHABLE (2026-12-06 ~08:34-08:37 JST)
- Three ssh-pc.sh attempts (full verify command, then two PC_ALIVE probes, spaced) all failed identically: "proxy closed connection / Connection closed by UNKNOWN port 65535", exit 255. The Tailscale tunnel proxy closes before CONNECT completes — PC-side endpoint unreachable (PC down / Tailscale down; cannot distinguish from here). INT-40-FIN reached the PC successfully earlier this morning (~08:09-08:30), so this is a fresh outage.
- NOTHING was changed on the PC: no build started, deployed EXE-33 exe untouched, prev untouched.
- Additional standing-rule note: MEMORY.md was updated during this lane (owner decision 2026-12-06) — while the owner is gaming, PC builds/tests are now FULLY prohibited (light included), superseding the earlier light-build allowance. INT-40-FIN recorded the owner gaming earlier; even after SSH recovers, EXE-34's release build should only run once the coordinator confirms the owner is not gaming (or explicitly clears it).
- Resume conditions: (1) ssh-pc.sh PC_ALIVE probe succeeds; (2) coordinator confirms build window OK under the new gaming rule. Then resume from checklist step 2 (HEAD/clean/telemetry + EXE-33 hash verification) — contained derivation above (5,990 / 5,774) is already done and stands.

## Stage log
- INIT: status created; INT-40 + INT-40-FIN + EXE-33 + CONTAINED-RECOUNT records read; derivation reconciled to +87 (see above).
- ~08:34-08:37: 3x SSH failures (proxy closed connection). STOPPED and reported; no PC state changed.

## RESUMED + COMPLETED — 2026-12-06 12:46-12:53 JST (EXE-34 finisher lane, int6 @ afbe5b2)
- Resume conditions met: PC_ALIVE probe OK; owner confirmed PC window open (gaming ended 2026-12-06 11:53 JST). Target superseded: int6 advanced by INT-41 from 61d20f1 to afbe5b2, so EXE-34 builds from afbe5b2 (the 61d20f1 build was never done; deployed exe was still EXE-33).
- Contained derivation for THIS tree (checklist method, presence-verified / INT-credited from actual lineage, not headline):
  - Base at 61d20f1 (from the derivation above): presence-verified 5,990 / INT-credited 5,774 / ledger census 6,023 (= 5,990 + 33 absent-at-census).
  - INT-41 integrated flips (per S2-PC-INT-41-STATUS branch table): OPADAPT 78 + SHORT-3 22 + TJ 253 + INI2 107 + SHORT-1 242 + SHORT-2 151 + CMDVEC 55 = 908.
  - **EXE-34 contained: presence-verified 5,990 + 908 = 6,898 / INT-credited 5,774 + 908 = 6,682 / ledger census 6,023 + 908 = 6,931.**
  - Cross-check: ledger census 6,931 == the coordinator headline 6,931 (independently re-proven 2026-12-06 12:20 by full 435-ledger recount, STEP2-STATUS). Headline is the LEDGER number; the checklist-derived presence/INT-credited pair is 6,898 / 6,682. Both reported per brief.
- Verify (pre-build): int6 HEAD = afbe5b27010327178137e31bb8b3329f44219385, branch port/int-20261205, tracked tree CLEAN (git status: 51 lines, all untracked ?? lane scratch: int31/32/33/35 *.txt + target-int31/32/33/40/40fin/41/; no tracked modifications). Telemetry baseline: RAM used 32.7%, A: free 52.32 GB, C: free 31.77 GB (>= 31 GB gate OK).
- Deployed exe pre-build verified == EXE-33 record exactly: size 10,956,800 B, SHA-256 8927C6A1E5E8EEE13F43ABB2B8CE6E44D5493A605E62AB1790366EC57B308DEF, mtime 2026-12-06 07:00:50.
- Preservation DONE BEFORE build: fo3_viewer.exe -> fo3_viewer_prev.exe (overwrites EXE-32 prev 64BF39A2...). Post-copy verify: prev size 10,956,800 B, SHA-256 8927C6A1E5E8EEE13F43ABB2B8CE6E44D5493A605E62AB1790366EC57B308DEF (== EXE-33 exe, exact).
- Build: `cargo build --release -p fo3_viewer`, C:\Users\metal\.cargo\bin\cargo.exe, CARGO_BUILD_JOBS=2, target dir = int6 tree's own target (CARGO_TARGET_DIR unset), sole heavy build, windowless via ssh-pc.sh + A:\tmp\exe34-build.ps1. BUILD_EXIT=0, 76.1 s, "Finished release profile [optimized] in 1m 16s"; fo3_viewer generated 52 warnings (same count as EXE-33), no errors. Logs on PC: A:\tmp\exe34-build.log / A:\tmp\exe34-build-status.log.
- New exe deployed at A:\Project\openfo3-int6\target\release\fo3_viewer.exe: size 10,956,800 B, mtime 2026-12-06 12:49:29 JST, **SHA-256 EFD39774A6684FB63D4A40DD137D7CCFC74983C41E53E60A776087B469C69239**. (Size coincidentally identical to EXE-33; hash and mtime are new, cargo rebuilt for 76 s.)
- Post-build re-verification (independent second read): HEAD still afbe5b2, tracked tree clean (same 51 untracked lines), new exe hash/size/mtime as above, prev unchanged (8927C6A1..., mtime 07:00:50).
- Telemetry: baseline RAM 32.7% / build-start 33.3% / build-end 32.6% / post 32.3-32.5% (stop line 85% never approached; build ran as one synchronous 76 s SSH session, samples are start/end). Disk end: A: free 51.91 GB, C: free 31.77 GB (gate maintained throughout).
- Exe NOT launched (build-verified milestone only). Nothing pushed. No execution-risk stop occurred. Ledgers / STEP2-STATUS.md NOT edited by this lane.
- Note: VM home quota (os error 122) blocked one scratch write during this lane; build script was staged via /tmp instead. This STATUS section was appended successfully after the build.
