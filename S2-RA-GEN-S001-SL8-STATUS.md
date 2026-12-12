# S2-RA-GEN-S001-SL8 — STATUS / DELIVERABLE (independent element re-audit)

Lane: S2-RA-GEN-S001-SL8 (VM-side, read-only). No code changes, no ledger edits, no flips.
Target: GEN-S001-SL8-IMPL commit **5781ee3** on A:\Project\openfo3-s2-w27, stacked on dde9279.
Binary arbitrates: `playercam-work/Fallout3.exe` MD5 `cca1519163124089e768cfe336c416a5` ✓ (re-verified this lane).
Scratch: `step2-scratch-ra-gen-s001-sl8/` (`dis.txt` = my own capstone listings of all 11 bodies + R36/R39 + callees; `helper.txt` = full 0x00c00690 listing; `sl8.diff`, `added.txt`).

## Stage log
- [18:04] Stage 0: status created; IMPL status + PAIRS-ANALYSIS read (SL-8 VAs taken from IMPL's candidate table, then independently confirmed by my disassembly displacements/callees — the analysis file was not trusted for any element).
- Stage 1 DONE: impl fetched via PC `git archive -o` (zip SHA-256 `a6021795…57d3ec` matched PC-side hash after scp completed). Diff stat verified from PC git: **1 file changed, 380 insertions(+), 0 deletions(-), flag_predicates.rs only** — extra_data.rs / lib.rs untouched claim CONFIRMED. Parent (dde9279) file also archived (SHA-256 `99b9f107…73153` matched); line count 466 → 846 = +380 exactly.
- Stage 2 DONE: own disassembly of all 11 bodies, stub 0x00887da0, conversion helper 0x00c00690 (full), R39 callees 0x004063a0 / 0x00454240, R36 bodies.
- Stage 3 DONE: naming grep, test audit, disclosure + exclusion judgements, verdicts below.

## Per-row verdicts

| Row | VA | Verdict | Element evidence (mine, from the exe) |
|---|---|---|---|
| R31 L112 (+0xac, returns i32) | 0x004044f0 | **PASS** | `mov eax,[ecx+0xac]; test; jge +; add eax,-1` (v<0) / `add eax,1` (v≥0, so 0→+1); store; ret with eax=new value. Plain `add` wraps: MIN−1→MAX, MAX+1→MIN. Impl `wrapping_sub/wrapping_add` + return matches. |
| R31 L118 (+0xa8, void) | 0x004045b0 | **PASS** | Byte-identical body at disp 0xa8. Impl returns `()` per declared signature, stored value identical (D-SL8-4). |
| R32 L113 (+0xac) | 0x00404510 | **PASS** | v<0: `add eax,1`, store. v≥0: `jle ret` — v==0 returns with **no store**; v>0: `add eax,-1`, store. Impl matches branch-for-branch; no wrap is reachable (MIN→MIN+1, MAX→MAX−1), wrapping ops coincide. |
| R32 L119 (+0xa8) | 0x004045d0 | **PASS** | Byte-identical body at disp 0xa8. |
| R33 L114 (+0xac) | 0x00404530 | **PASS** | See §R33 below. |
| R33 L120 (+0xa8) | 0x004045f0 | **PASS** | Byte-identical body at disp 0xa8, same single call target. |
| R34 L115 (+0xac) | 0x00404560 | **PASS** | See §R34 below. |
| R34 L121 (+0xa8) | 0x00404620 | **PASS** | Byte-identical body at disp 0xa8. |
| R16 L91 (K=2) | 0x00403500 | **PASS** | `cmp dword[edx+0xc],2`; gate `shr edx,0x16; test dl,1` = holder bit 22 must be clear. Walk order/termination §R16. |
| R16 L92 (K=1) | 0x00403550 | **PASS** | Identical skeleton, `cmp …,1`. |
| R16 L93 (K=0) | 0x004035a0 | **PASS** | Identical skeleton, `cmp …,0`. |

**11 / 11 PASS.** No FAIL. Modelled / not element-proven items are named under D-SL8-2 and the test-audit weaknesses; none blocks a row verdict because each lies outside the canon-representable input domain or is outcome-identical (details below).

## §R33 — exact branch structure (both bodies)

```
mov eax,[esi+disp]; test eax,eax; jle  decay
; v > 0 path:
push 0xdb40f0                      ; "GAME EFFECTS: Trying to Queue up an Effect Associated Item which is already loaded" — string bytes verified at 0xdb40f0 in the exe
call 0x00887da0                    ; the ONLY call target in either R33 body (verified: one `call` per body, no others)
mov eax,[esi+disp]                 ; RELOAD current value after the call
add esp,4; pop esi; ret            ; returns the reloaded current value, NO store on this path
; v <= 0 path (jle):
add eax,-1; mov [esi+disp],eax; pop esi; ret   ; stores and returns the new value; MIN-1 wraps to MAX via plain add
```
Impl `decay_counter` (v>0 → return `*value` unstored; else `wrapping_sub(1)`, store, return) matches both paths, including the MIN wrap. The reload-after-call is observable only if the callee writes the counter; the callee is the verified no-op stub (below), so omitting the call loses nothing in this binary — that is exactly D-SL8-1.

## §D-SL8-1 verification — callee 0x00887da0

Raw bytes at 0x00887da0: **`33 c0 c3` followed by `cc` padding** = `xor eax,eax; ret`. It is really a no-op stub (returns 0 in eax, touches nothing; R33 discards that eax by reloading). D-SL8-1 claim CONFIRMED from the bytes, not from the IMPL record.

## §R34 — conversion sequence (both bodies)

```
fild dword[esi+disp]     ; exact integer -> x87 (80-bit, no rounding)
fabs                     ; BEFORE the rounding store (see note)
fstp dword[esp+4]        ; <-- the f32 rounding happens HERE (nearest-even): 16777217 -> 16777216.0, i32::MAX -> 2147483648.0
fld  dword[esp+4]        ; reload as double (exact)
call 0x00c00690          ; float->int helper
mov  [esi+disp],eax      ; store; void
```
Helper 0x00c00690 traced in full (`helper.txt`): it is an _ftol2-style helper with two paths, and the task's cvttss2si-vs-fistp question resolves as **both, path-dependent**:
- Fast path (global `[0x117a76c] != 0`, CW check at 0x00c006ac–c4 routes here): `fstp qword[esp]; cvttsd2si eax,[esp]` — note **cvttsd2si (double)**, not cvttss2si, because the argument arrives in st0 and is stored as a double. Out-of-range → indefinite `0x80000000`.
- Slow path (0x00c006c6): `fistp qword` to a 64-bit temp, `fild` back, difference-based rounding correction, returns the **low dword** of the i64 result. For integral inputs the difference is 0 and the correction is a no-op; for magnitude 2147483648.0 the i64 is `0x80000000`, whose low dword is again `0x80000000`.

Both paths therefore agree on every input R34 can produce (non-negative integral floats, max magnitude exactly 2147483648.0): exact conversion below 2^31, `0x80000000` (i32::MIN) at 2147483648.0. Impl `(value as f32).abs()` + `magnitude >= 2_147_483_648.0 → i32::MIN, else magnitude as i32` matches element-for-element, including the 2^24+1 rounding pin (16777217 → 16777216, nearest-even) and i32::MIN (exact −2147483648.0 → fabs → threshold → MIN).
Note (non-material): the IMPL Stage-2 text says "fabs is applied AFTER that rounding"; the bytes show `fabs` **before** the `fstp` f32 store. The shipped code/doc order (convert → abs → convert back) is outcome-identical for every input because f32 rounding is sign-symmetric — a narrative slip in the IMPL status file only, not a code defect.

## §R16 — gate, kind mapping, walk

- Entry gate: `cmp [ecx+8],0; jne walk; cmp [ecx+4],0; jne walk; xor al,al; ret` — head node with no item **and** no next returns false without scanning. Impl reproduces this (single-`None` → false; the general `.any` scan gives the same result on that input).
- Loop: `test ecx,ecx / test al,al` guards (null node or already-found stops); item = `[node+4]`, skipped if null; kind compared at `[item+0xc]` against immediate **2 / 1 / 0** for L91 / L92 / L93 respectively ✓; only on kind match is the holder dereferenced: `[item+0x14]` → `[holder+0x58]`, `shr edx,0x16` = **bit 22**, `test dl,1` — found (`mov al,1`) iff the bit is **clear** ✓. Impl `item.kind == kind && ((holder_flags >> 22) & 1) == 0` with Rust `&&` short-circuit (holder read only on kind match) matches.
- Advance: `ecx = [node+8]; if 0 stop; ecx -= 4; loop while node != 0` — head-to-tail order, stop at first found (the `test al,al` loop guard). Impl's ordered `.any` scan is outcome-identical (pure predicate, no side effects to order).

## Exclusion judgements (both CONFIRMED from the bytes)

- **R36 L180 0x00407550 / L185 0x00407830 — exclusion CONFIRMED.** My listings: body is exactly `call 0x004547d0(this)`; `lea esi,[edi+0x18/0x30]; call 0x00456390(sub)`; vtable calls via `[sub]` slots **+0x38** then **+0x3c**; `lea ecx,[edi+0x24/0x3c]; call 0x00403280`; tail-`jmp 0x00454860`. No instruction reads or writes any field of the owner itself (only `lea` of subobject addresses). Every observable effect runs through unimplemented callees / vtable slots — under the SL-7 R12 standard this row is not element-faithfully implementable yet.
- **R39 L183 0x00407650 / L188 0x00407930 — exclusion CONFIRMED.** Gate verified: `mov eax,[esi+8]; shr eax,3; test al,1; jne ret` = owner's bit 3. Clear path: `call 0x004063a0(this+0x18/0x30, this)` then `call 0x00454240(this, 1)`. I disassembled both callees: 0x004063a0 zeroes `[sub+0x18]`, walks the subobject's list (`[sub+0xc]`, next at +8 with the −4 step) and **rewrites `[sub+0x18]` as a count**, incrementing per item for which the second of two callees returns true — it calls **0x00401fd0 and 0x004023b0 per item** (both unimplemented), so the subobject state change is part of the row's trace and is not pinnable. 0x00454240 with arg 1 is fully pinned (`or dword[ecx+8],8; ret 4`) — but that is only the owner's bit-3 set, i.e. a half-row. Exclusion under the R12 standard is correct.

## Disclosure judgements

- **D-SL8-1 (R33 warn call omitted) — NON-BLOCKING.** Reason: I verified the callee is the 3-byte no-op stub `33 C0 C3` in this binary, the argument string at 0xdb40f0 is the pinned "GAME EFFECTS: …" text, and it is the only call target in either R33 body; the post-call reload returns the unchanged current value, which the model returns directly. No observable effect is lost in this binary. (If a different binary variant ever replaced the stub, the call site + argument are pinned in the IMPL record — disclosed residual risk, accepted.)
- **D-SL8-2 (R16 holder + chain shape) — NON-BLOCKING, with modelled items explicitly named.** The following are **modelled / not element-proven**: the holder's +0x58 dword is stored as a value on `ChainItem` instead of chasing `[item+0x14]`; the chain is a `Vec<Option<ChainItem>>` instead of raw links with the −4 adjustment; the **null-holder fault** (canon dereferences the holder unconditionally once the kind matches) is **not represented**; an empty `Vec` (no head node at all) returns false but **has no canon counterpart** (canon requires a head node to read). Reason non-blocking: for every canon-representable input (a real head node, non-null holders on kind-matching items) I verified the predicate result matches element-for-element — walk order, head-empty gate, kind-before-holder order, bit-22 gate. The unrepresented domain is exactly the inputs where canon faults or cannot be invoked, the same holder-modelling convention already landed for SL-7's ChainedFlagRef.
- **D-SL8-3 (R34 helper modelled as indefinite-value threshold) — NON-BLOCKING.** Reason: I traced the helper's **both** paths in full (cvttsd2si fast path; fistp-qword slow path with its rounding-correction block). For the only inputs R34 can feed it — non-negative integral floats up to exactly 2147483648.0 — the two paths provably agree with the model: exact below 2^31, `0x80000000` at 2147483648.0. The helper's internal rounding-mode paths indeed do not affect integral inputs, as disclosed. This item is therefore element-proven for the reachable input set; the "modelled" residue is only the helper's behaviour on non-integral inputs, which R34 can never produce.
- **D-SL8-4 (return widths) — NON-BLOCKING.** Reason: the two R31 bodies are byte-identical apart from the displacement; the int-vs-void difference is a caller-side signature property recorded in the ledger/analysis, and the model matches each row's declared signature (`step_away_from_zero() -> i32` on CounterAtAc, `()` on CounterAtA8) while the stored value — the row's only in-body observable — is identical and readable via `value()` on both.

## Naming grep (on the +380 added lines, `added.txt`)

- **Clean.** No `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, no decompiler-style identifiers, no canon VAs anywhere in the added lines. The only hex literal is `0x80000000` in a doc comment — a value constant (the conversion indefinite value), not an address. Struct offsets in docs (`+0x14`, `+0x58`, `+0xC`, `+0x4`, `+0x8`) follow the landed convention and are permitted.

## Test audit (10 new tests; file test count 11 → 21, crate total 151 → 161 per the IMPL PC run — the +10 file delta I verified directly)

Discriminating coverage is strong:
- **Wrap plants:** step-away MAX→MIN and MIN→MAX (saturating plant fails); decay MIN→MAX.
- **Zero cases:** step-away 0→+1 (a "0 stays" plant fails); step-toward converges ±2→±1→0 and **stops** at 0 (an away/toward mix-up fails); decay 0→−1 stored.
- **Decay unstored pin:** positive decay called twice returns 5 both times with `value()` still 5 — a store-on-positive plant fails.
- **Rounding pin:** 16777215 exact, **16777217 → 16777216** (the 2^24+1 pin; an integer-abs plant fails), −16777217 → 16777216.
- **Overflow pin:** MAX→MIN and MIN→MIN for the float-abs (a saturating/checked-abs plant fails).
- **Gate-bit plants:** R16 bit 22 set gates, neighbouring bits 21/23 do not (a wrong-shift plant fails); kind 2/1/0 independence checked both ways; walk past `None`, past a bit-22-gated kind-2, to a later clear kind-2.

Weaknesses (named, all non-blocking):
- The +0xa8 owner shares the same element helpers and is spot-checked rather than exhaustive: no A8 step-away MIN-wrap case and no A8 float-abs MIN case (both covered on +0xac through the identical shared helper; the A8 bodies in the binary are byte-identical, so the residual risk is minimal).
- R34 has no test at the largest non-overflowing f32 magnitude (2147483520 stays itself); the MAX/MIN pins already kill the realistic plants (saturating abs, integer abs, strict-`>` threshold), so this is a boundary-completeness gap only.
- No test separates R16's entry head-empty gate from plain scan semantics — in the model the two are outcome-identical on every representable input, so there is nothing observable left untested there.

## Summary

11/11 rows **PASS** on my own disassembly; both exclusions (R36, R39) **CONFIRMED** under the SL-7 R12 standard; D-SL8-1…4 all **NON-BLOCKING** with reasons above; D-SL8-1 and D-SL8-3 independently verified from the bytes (stub `33 C0 C3`; helper's cvttsd2si fast path + fistp slow path agree on all reachable inputs). Modelled / not element-proven residue is confined to D-SL8-2's pointer-domain items (holder stored as a value, Vec chain, null-holder fault not represented, empty-Vec input has no canon counterpart) — disclosed, outside the canon-representable domain. Naming clean; tests discriminate on every plant class named in the brief, with the three minor weaknesses above.
