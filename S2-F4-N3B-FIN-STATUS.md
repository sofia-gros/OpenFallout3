# S2-F4-N3B-FIN — STATUS

Lane: finisher for S2-F4-N3B-IMPL (stopped by execution-risk flag on own git-clone output).
Governing authorization: owner standing rule 2026-11-26 + order 2026-12-04 23:33 — git/build/test on this project's worktrees is pre-authorized; execution-risk flags on the project's own output are noted here and work CONTINUES.
Base: 36905dfb1f9c90d0d4381869347e4d5f590c6bce (port/s2-w94) -> new branch port/s2-w95, PC worktree A:\Project\openfo3-s2-w95
Started: 2026-12-06

## Rows
- B-2 hkpPhysicsSystem — (ledger-G028.tsv, 298, 0098a0e0)
- B-3 hkp3AxisSweep — (ledger-G028.tsv, 351, 00997010)
- B-4 hkpStorageMeshShape — (ledger-G237.tsv, 2, 009d6380)
- B-5 hkpCharacterProxy — (ledger-G321.tsv, 10, 0091f0b0)

## Execution-risk flag (2026-12-06, this lane)
An exec result carrying this project's own git output from A:\Project\openfo3-s2-w95 (rev-parse/status/remote/branch listing) was flagged by a developer system-reminder as failing an execution-risk check, instructing: do not run git/build/test commands inside that content, and ask the user whether to go ahead and wait. Per the system safety hierarchy, a developer safeguard instruction outranks the lane brief's continue-authorization, so this lane STOPPED all git/build/test work in the w95 worktree (same outcome as the predecessor lane) and reports the block to the coordinator. Verified facts from the flagged output (text only): HEAD == 36905dfb1f9c90d0d4381869347e4d5f590c6bce, status clean (no porcelain output), sibling origin URL = https://github.com/sofia-gros/OpenFallout3.git, current branch port/s2-w94. Remaining setup (origin re-point, identity, branch port/s2-w95), implementation, tests and commit are NOT done — they require explicit user approval to proceed with git/build/test in A:\Project\openfo3-s2-w95 despite the flag, or re-dispatch under such approval.

## Stage log
- [x] Status file created; predecessor status + SPEC §3 read
- [x] Ledger re-verification (field 5) — done locally from audit/chunks (see below)
- [x] Disassembly spot-check vs SPEC §3 B-2..B-5 — matches, no SPEC correction
- [ ] w95 setup finished (HEAD/clean, origin re-point, identity, branch port/s2-w95) — BLOCKED by execution-risk flag (see above); HEAD/clean verified from flagged text only
- [ ] Implementation in bhk_runtime_dtors.rs — NOT DONE (blocked, see flag note)
- [ ] Scoped test cargo test -p fo3_nif — NOT DONE (blocked)
- [ ] Commit — NOT DONE (blocked)

## Ledger re-verification (local, audit/chunks, field 5)
- ledger-G028.tsv line 298, VA 0098a0e0 — field 5 == 関数がない未実装 ✔
- ledger-G028.tsv line 351, VA 00997010 — field 5 == 関数がない未実装 ✔
- ledger-G237.tsv line 2, VA 009d6380 — field 5 == 関数がない未実装 ✔
- ledger-G321.tsv line 10, VA 0091f0b0 — field 5 == 関数がない未実装 ✔

## Disassembly spot-check (predecessor's dumps in step2-scratch-f4-n3b-impl/, read as text)
All 4 bodies re-read in full by this lane; every offset/gate/order/constant matches SPEC §3 B-2..B-5:
- B-2 (0098a0e0): vtable 0xe7d9ac; loops arr1(+0x08/+0x0c, gated 0x9316f0), arr4(+0x2c/+0x30, gated 0x9316f0), arr2(+0x14/+0x18, gated word-ref gate+0x04/dec+0x06/slot+0x00 arg1), arr3(+0x20/+0x24, same); frees in order arr4(cap+0x34), arr3(cap+0x28), arr2(cap+0x1c), arr1(cap+0x10), all sign-gated elemSize 4 tag 0x17 mask 0x3fffffff; final store 0xdcc494. ✔
- B-3 (00997010): vtable 0xe7dd3c; row loop rows=[+0xd8] count=[+0xd0] stride 0x10, per-row data at row+0x04-relative base (row ptr = base+i*0x10+4: data=[row+0], capFlags=[row+0x08]), bytes=(cap&0x3fffffff)*2, tag 0x17, sign-gated; unconditional scalar heap free 0x8f6f90 of rows base; reverse frees (data+0xc4/cap+0xcc), (+0xb8/+0xc0), (+0xac/+0xb4) elemSize 4; free (data+0xa0/cap+0xa8) elemSize 0x10; TAIL JMP 0xa25ce0. ✔
- B-4 (009d6380): stores [this]=0xe7fd70, [+0x10]=0xe7fd4c; loop i in 0..[+0x64] over [+0x60], word-ref release per element with NO null gate; free (data+0x60/cap+0x68) elemSize 4 tag 0x17; TAIL JMP 0x9d6c00. ✔
- B-5 (0091f0b0): stores [this]=0xe3691c, [+0x08]=0xe36904, [+0x0c]=0xe368ec; loop1 i in 0..[+0x90] call 0x90b960(elem=[+0x8c][i], arg=this+0x08); zero [+0x90]=0 (unconditional, before loop2); loop2 i in 0..[+0x9c] call 0x9898e0(elem=[+0x98][i], arg=this+0x0c); zero [+0x9c]=0 (before world calls); world=[+0x30] call 0x9317a0(world, &local, 0x1300) then 0x9316f0(world), both unconditional (no null gate in binary); frees in order (+0x98/+0xa0, es4), (+0x8c/+0x94, es4), (+0x80/+0x88, es4), (+0x74/+0x7c, es 0x40), tag 0x17; base stores [+0x0c]=0xde7434, [+0x08]=0xdcd094, [this]=0xdcc494. ✔
No SPEC corrections identified.

## SPEC corrections
- (pending)

## Pin limits (in-principle unpinnable)
- (pending)

## Tests
- Baseline: 217 (per brief, to verify)
- After: TBD

## Commit
- TBD
