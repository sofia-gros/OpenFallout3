# S2-GEN-S001-SL8 — STATUS

Lane: S2-GEN-S001-SL8-IMPL (STEP 2, ledger-S001 slice SL-8, counter cluster + node predicate, worktree A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD dde9279 SL-7).
Scope: SL-8 = 15 rows per PAIRS-ANALYSIS §3: R31(2) R32(2) R33(2) R34(2) R16(3) R36(2) R39(2) — counter structs at +0xac/+0xa8 (same owners as SL-7's CounterAtAc/CounterAtA8 in flag_predicates.rs), node-chain predicate, subobject reset/init pairs.
Baseline: ledger-S001 843 rows, 334 合格 per brief (342 when SL-6 batch lands; does not affect this slice). Exe MD5 cca1519163124089e768cfe336c416a5 (VM copy, to verify).
Stage 0: status created; PAIRS-ANALYSIS SL-8 sections read; w27 HEAD = dde9279 confirmed via PC git log, tree clean, branch port/s2-w27. Exe MD5 cca1519163124089e768cfe336c416a5 ✓.
Stage 1 DONE: candidate table (ledger verdict = field 5 of canonical ledger-S001.tsv; tree grep against w27 fo3_gamebryo_core/src/{flag_predicates.rs, extra_data.rs, lib.rs} @ dde9279 — only SL-7's CounterAtAc/CounterAtA8 sign tests exist; no step/decay/round/chain-predicate implementation):

| ledger line | VA | group | ledger verdict | tree grep | disposition |
|---|---|---|---|---|---|
| 112 | 0x004044f0 | R31 | 関数がない未実装 | absent (CounterAtAc sign tests only) | IMPLEMENT |
| 118 | 0x004045b0 | R31 | 関数がない未実装 | absent (CounterAtA8 sign tests only) | IMPLEMENT |
| 113 | 0x00404510 | R32 | 関数がない未実装 | absent | IMPLEMENT |
| 119 | 0x004045d0 | R32 | 関数がない未実装 | absent | IMPLEMENT |
| 114 | 0x00404530 | R33 | 関数がない未実装 | absent | IMPLEMENT |
| 120 | 0x004045f0 | R33 | 関数がない未実装 | absent | IMPLEMENT |
| 115 | 0x00404560 | R34 | 関数がない未実装 | absent | IMPLEMENT |
| 121 | 0x00404620 | R34 | 関数がない未実装 | absent | IMPLEMENT |
| 91 | 0x00403500 | R16 | 関数がない未実装 | absent | IMPLEMENT |
| 92 | 0x00403550 | R16 | 関数がない未実装 | absent | IMPLEMENT |
| 93 | 0x004035a0 | R16 | 関数がない未実装 | absent | IMPLEMENT |
| 180 | 0x00407550 | R36 | 関数がない未実装 | absent | EXCLUDE (see below) |
| 185 | 0x00407830 | R36 | 関数がない未実装 | absent | EXCLUDE |
| 183 | 0x00407650 | R39 | 関数がない未実装 | absent | EXCLUDE (see below) |
| 188 | 0x00407930 | R39 | 関数がない未実装 | absent | EXCLUDE |

Shrinkage: 15 → 11.
- R36 (L180/L185) EXCLUDED with binary evidence: each body is entirely a fixed call sequence into unimplemented out-of-chunk functions — base begin (0x004547d0), subobject reset (0x00456390), two vtable calls on the subobject (slots +0x38/+0x3c), tail-list clear (0x00403280), tail-jump to base end (0x00454860). The row reads/writes no field of its owner itself; nothing element-faithful can be modelled without those callees (SL-7 R12 precedent).
- R39 (L183/L188) EXCLUDED with binary evidence: gate is bit 3 of the owner's +0x8 dword; when clear it calls subobject init (0x004063a0 — walks the subobject's own list, rewrites the subobject's +0x18 count using two unimplemented per-item predicates 0x00401fd0/0x004023b0) and only then the flag setter (0x00454240 with arg 1, whose own body is fully pinned: or dword[owner+8], 8). The subobject state change is part of the row's trace and cannot be reproduced in the current model; implementing only the owner's bit set would be a half-row (SL-7 R12 precedent).

Stage 2 DONE: binary verification (own capstone listings in step2-scratch-gen-s001-sl8/dis.txt; first pass had the va2off image-base bug SL-7 also hit — fixed, listings are from the corrected pass):
- R31 (both): v = dword[ecx+{0xac,0xa8}]; v<0 → v−1 else v+1 (0 steps to +1); store; eax = new value. Plain `add` — i32 wrap at the extremes (MIN−1 → MAX, MAX+1 → MIN). L112 signature returns int; L118 is void (body identical, eax still holds the new value).
- R32 (both): v<0 → v+1; v>0 → v−1; v==0 → unchanged (no store on the zero path — jle to ret). Void.
- R33 (both): v>0 → push string ptr 0xdb40f0 ("GAME EFFECTS: Trying to Queue up an Effect Associated Item which is already loaded", verified in the exe) and call 0x00887da0, reload v, return it WITHOUT storing; v<=0 → v−1, store, return new value. The callee at 0x00887da0 is a no-op stub in this binary (bytes 33 C0 C3 = xor eax,eax; ret, verified) — the call has no observable effect beyond the return path.
- R34 (both): fild dword[ecx+{0xac,0xa8}]; fabs; fstp to an f32 temp; fld temp; call 0x00c00690 (float→int conversion helper); store eax back. Elements: the f32 store rounds the exact integer to nearest-even f32 (values ≥ 2^24 can change: 16777217 → 16777216, i32::MAX → 2147483648.0); fabs is applied AFTER that rounding; the helper converts the integral float exactly, with the indefinite value 0x80000000 (i32::MIN) on overflow (≥ 2147483648.0, which covers i32::MIN via fabs and i32::MAX via rounding). Void.
- R16 (all 3): if dword[node+8]==0 && dword[node+4]==0 → return false. Else walk: node item = dword[node+4]; if item!=0 && dword[item+0xc]==K && ((dword[dword[item+0x14]+0x58] >> 0x16) & 1)==0 → found=true; advance node = dword[node+8], if non-zero node−=4; loop while node!=0 && !found. K = 2 / 1 / 0 per row. Item's holder pointer at +0x14 is dereferenced unconditionally when the kind matches (null holder faults in the original; not modelled — disclosure D-SL8-2).
- Placement decision: extend the landed module crates/fo3_gamebryo_core/src/flag_predicates.rs — R31–R34 are methods of SL-7's CounterAtAc / CounterAtA8 owners, R16 is a plain node-chain predicate of the same non-extra family. extra_data.rs untouched; lib.rs untouched (module already registered).
Stage 3 DONE: implemented in w27 flag_predicates.rs only (+380 lines, 0 deletions): shared element helpers (step away/toward zero, decay, float-rounded absolute value); CounterAtAc + CounterAtA8 each gain value() + step_away_from_zero / step_toward_zero / decay / store_absolute_value_via_float; new ChainItem + NodeChain with has_kind_{2,1,0}_with_holder_bit_22_clear. 10 new discriminating tests (zero-step direction, wrap at MIN/MAX, toward-zero stop, decay positive-unstored, f32 rounding at 2^24+1, float overflow to the indefinite value, kind/bit-22 gating independence, chain walk past empty/non-matching nodes). Expected test total = 151 + 10 = 161.
Stage 4 DONE: scoped PC check+test (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w27, script A:\Project\openfo3-re\staging\run-sl8.ps1): cargo check OK (2 pre-existing manifest warnings only); cargo test -p fo3_gamebryo_core = **161 passed, 0 failed** (151 baseline + 10 new, exactly as expected). Pre-commit process check: no cargo/rustc running. flag_predicates.rs MD5 verified identical VM↔PC (c815a000328da5aa398523aaa7ee0d98).

## COMMIT (COMMIT-THEN-RECORD)
- Commit: **5781ee3** on branch port/s2-w27, stacked on dde9279 (SL-7). Local only, no push. Tree clean after commit. 1 file changed, 380 insertions(+), 0 deletions (flag_predicates.rs only).
- Implemented rows (11):
  - L112 0x004044f0 R31 counter +0xac step away from zero (returns new value) — CounterAtAc::step_away_from_zero
  - L118 0x004045b0 R31 counter +0xa8 step away from zero (void) — CounterAtA8::step_away_from_zero
  - L113 0x00404510 R32 counter +0xac step toward zero — CounterAtAc::step_toward_zero
  - L119 0x004045d0 R32 counter +0xa8 step toward zero — CounterAtA8::step_toward_zero
  - L114 0x00404530 R33 counter +0xac decay (positive: warn-stub call, no store, return current; else −1) — CounterAtAc::decay
  - L120 0x004045f0 R33 counter +0xa8 decay — CounterAtA8::decay
  - L115 0x00404560 R34 counter +0xac absolute value via f32 — CounterAtAc::store_absolute_value_via_float
  - L121 0x00404620 R34 counter +0xa8 absolute value via f32 — CounterAtA8::store_absolute_value_via_float
  - L91 0x00403500 R16 node-chain predicate, kind 2 — NodeChain::has_kind_2_with_holder_bit_22_clear
  - L92 0x00403550 R16 node-chain predicate, kind 1 — NodeChain::has_kind_1_with_holder_bit_22_clear
  - L93 0x004035a0 R16 node-chain predicate, kind 0 — NodeChain::has_kind_0_with_holder_bit_22_clear
- Excluded rows (4, with binary evidence — see Stage 1): L180 0x00407550, L185 0x00407830 (R36 — body is entirely calls into unimplemented out-of-chunk functions incl. two subobject vtable calls; no owner field touched); L183 0x00407650, L188 0x00407930 (R39 — subobject init rewrites subobject state via unimplemented per-item predicates; only the owner's bit-3 set is pinnable, a half-row). Slice shrinkage: 15 → 11.
- No ledger edits, no flips (RA/CK/batch chain follows).

## Telemetry at build
- RAM free 18,091 MB / total 32,690 MB; GPU 2,703 MiB used / 8,188 MiB; A: free 92.5 GB; C: free 33.2 GB (both above the 30 GB floor).

Modelling decisions (DISCLOSURES for the RA):
- D-SL8-1 (R33 warn call): the positive branch's warning callee (0x00887da0, argument = the "GAME EFFECTS: ..." string at 0xdb40f0) is a no-op stub in this binary (bytes 33 C0 C3 = xor eax,eax; ret, verified in the exe). The model therefore performs no call and loses no observable effect; if a debug variant of the callee were ever in scope, the call site and its single argument are pinned here.
- D-SL8-2 (R16 holder + chain shape): canon dereferences the item's holder pointer (+0x14) unconditionally once the kind matches, and walks raw link pointers (next at +0x8, node = next−4). The model stores the holder's +0x58 flag dword on ChainItem and the node sequence as a Vec; the pointer chase, the −4 link adjustment, and the null-holder fault are not represented. An empty Vec (no head node at all) returns false; canon requires a head node to read, so that input has no canon counterpart.
- D-SL8-3 (R34 conversion helper): the float→int helper at 0x00c00690 converts the integral f32 exactly; its overflow result is modelled as the standard indefinite value 0x80000000 (i32::MIN), reached for magnitudes ≥ 2147483648.0 (i32::MAX via f32 rounding up, i32::MIN via fabs). The helper's internal rounding-mode paths do not affect integral inputs.
- D-SL8-4 (return widths): canon signatures vary per row for identical bodies (R31 returns int at +0xac, void at +0xa8). The model matches each row's declared signature (step_away_from_zero returns i32 on CounterAtAc, () on CounterAtA8); the stored value is identical and readable via value().
