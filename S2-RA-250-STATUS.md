# S2-RA-250 STATUS — FINAL
- Lane: RA-250 independent re-verification, row 004ed800 refresh_actor (f3blk_004e0000_o2.cpp), target VV-243 fixed form ~/workspace/openfallout3/vv-243/crate. Verifier ≠ implementer (VV-243) ✓. VV-243's claims were not taken on trust; every point below is self-measured.
- Verdict: **PASS** — the single RA-237 MISMATCH element (tail process60 receiver re-read) is fixed exactly as canon + binary require, and nothing else changed.

## 1. Binary self-measurement (Fallout3.exe, md5 self-verified cca1519163124089e768cfe336c416a5 ✓; own objdump of 0x4ed800 tail)
- esi = actor (0x4edb1d mov esi,[esp+0x1c]).
- Tail [esi+0x60] reads = **3**: 0x4edb25 `cmp [esi+0x60],0` (event0 condition); 0x4edb6d `cmp [esi+0x60],0` (data-block condition, je 0x4edb99); 0x4edb8a `mov ecx,[esi+0x60]` (SetFlag464 receiver).
- Data fetch call 0x4edb78 `call 0x449ee0` sits between read 2 and read 3; after it: 0x4edb80 test eax,eax (je exit), 0x4edb84 `cmp [eax+0x4],0` (je exit), then read 3 at 0x4edb8a. Position relation exactly as RA-237/VV-243 stated.
- Canon body (self-read, f3blk_004e0000_o2.cpp lines 53669/53672/53675) agrees: `actor->process60` in event0 condition, in data-block condition, and as receiver `actor->process60->SetFlag464(true)` after `FUN_00449ee0(obj)` returns with `d && d->unk04`. Canon and binary agree; no binary-priority conflict.

## 2. Fixed tail block (self-read vv-243 lib.rs tail)
- Fresh `process_of(actor)` is called only inside all three gates: tail_process2.is_some() → data_of_obj returns Some → unk04 != 0; the fresh value, when Some, is passed to set_proc_flag (cached tail_process2 no longer passed). Call order: after data_of_obj, immediately before set_proc_flag ✓.
- No extra call in any missing-gate branch — proven by own tests below (data None → process_of calls stay 3; unk04==0 → stay 3; 2nd tail read None → data_of_obj never called).

## 3. None re-read handling — VV-243 judgment VALID
- Binary after 0x4edb8a: 0x4edb8d `mov eax,[ecx]` (receiver vtable deref), 0x4edb8f `mov edx,[eax+0x464]`, push 1, `call *edx` — **no null check between the 0x60 load and the vtable deref**. A null fresh value crashes in the original = UB domain with no defined behavior. Skipping set_proc_flag on None is consistent with the existing null-actor UB hold handling. Judgment upheld.

## 4. Change scope (own diff vv-229/crate vs vv-243/crate)
- lib.rs: only (a) header lane note (VV-243 paragraph), (b) process_of doc comment "末尾で2回→3回再読", (c) the tail block above. Nothing else.
- Cargo.toml/Cargo.lock: package rename vv229→vv243 only.
- tests/refresh_actor.rs: import rename, harness queue (process_q/process_calls) addition, +2 new tests. No existing test altered in substance.
- Difference groups (1)–(8), (10) and the UB record are byte-unchanged in lib.rs (diff shows no hunks outside the tail/doc/header). RA-237's PASS on those groups stands unrevisited and undisturbed.

## 5. Tests (self-run; flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, dedicated CARGO_TARGET_DIR per tree, all targets deleted after; logs in ~/workspace/openfallout3/ra-250/logs/)
- VV-243 fixed crate, run in place: **12 passed / 0 failed** (existing 10 + 2 new) — matches VV-243's claim, verified from my own execution log.
- Discrimination (scratch-old: pre-fix vv-229 lib + VV-243 tests, in ra-250/scratch-old only): **10 passed / 2 failed** — both new tests fail with process_of calls left:3 vs right:4, exactly the missing re-read. VV-243's discrimination claim CONFIRMED.
- Own independent tests (scratch-mine: fixed lib + 4 RA-250 tests appended, distinct values): **16 passed / 0 failed**, including:
  - ra250_fresh_value_7_to_42_and_ordering: process 7→42 across data fetch; flag lands on 42, calls==4, ProcFlag logged after DataOfObj.
  - ra250_no_extra_reread_when_data_missing: data None → calls==3, no flag.
  - ra250_no_extra_reread_when_unk04_zero: unk04==0 → calls==3, no flag.
  - ra250_no_data_fetch_when_second_tail_read_none: 2nd tail read None → no DataOfObj event, calls==3, no flag.

## Corrections to past lane records
- None. RA-237's MISMATCH finding and VV-243's fix/test claims are all confirmed as stated (binary addresses, call counts 12/10+2, discrimination 3-vs-4).

- No ledger flip, no PC use, no key material touched.
