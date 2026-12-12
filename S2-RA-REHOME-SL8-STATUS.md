# S2-RA-REHOME-SL8 — STATUS / DELIVERABLE (independent re-audit)

Lane: S2-RA-REHOME-SL8 (VM-side, read-only; NO code changes, NO ledger edits, NO flips)
Target: REHOME-SL8-IMPL @ **7df32b389023e05796d2fa32db8a1a6f8fa72e8c** (w43, branch port/s2-w43, base int6 @ 92f6225)
Binary arbitrates: `playercam-work/Fallout3.exe` MD5 `cca1519163124089e768cfe336c416a5` ✓ (re-verified this lane).
Scratch: `~/workspace/openfallout3/step2-scratch-ra-rehome-sl8/` (`disasm_mine.py`/`dis.txt` = my own capstone listings; `w43.zip`/`base.zip` = PC git archives; `added.txt` = the +380 added lines; `w43-lf.rs`/`base-lf.rs`).

## VERDICT: PASS — identity exact, append-clean, 11/11 rows PASS, D-SL8-1…4 preserved identically, naming clean.

## Stage log
- [18:29] Stage 0: early status written; impl + analysis + original RA (S2-RA-GEN-S001-SL8, PASS 11/11) records read.
- Stage 1 DONE: identity (below). Stage 2 DONE: append-cleanliness (below).
- Stage 3 DONE: per-row verdicts; independent binary re-derivation of R31, R32, R34 (+helper + stub) and R16 K=2 from my own disassembly.
- Stage 4 DONE: D-SL8-1…4 dispositions; naming grep on the extension.

## §1 Identity — PROVEN (blob identity is canonical)

- PC git (w43 worktree): `git rev-parse 7df32b3:crates/fo3_gamebryo_core/src/flag_predicates.rs` = **5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08**; base `92f6225:…` = **940629c28e99821b1e69c6a070a61cd79021fe31**; `git diff --stat 92f6225 7df32b3` = 1 file, 380 insertions(+), 0 deletions(-); HEAD log = 7df32b3 on 92f6225, tree clean.
- PC git (w27 worktree): `git rev-parse 5781ee3:…flag_predicates.rs` = **5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08** — same blob.
- Archives fetched via PC `git archive` + scp; zip SHA-256 matched PC-side certutil exactly (w43 `a0a62d28…be0bd`, base `280ee687…22db`).
- **Byte identity:** my extracted w43 file is byte-for-byte IDENTICAL (`cmp`) to the original RA lane's SHA-verified w27 @ 5781ee3 extraction, and my base extraction is byte-identical to its w27-parent (dde9279) extraction.
- **Hash-form note CONFIRMED (impl lane correct):** the archive/working-tree form is CRLF, 33,868 bytes, 846 lines, SHA-256 **c57f354342e01495cea1e790f8aeed488b242282dd1bc8f4dd9ea380e7958b46** (the analysis file's number). The LF-normalized form is 33,022 bytes, SHA-256 **c4da2714a11f331950e09a8e72af50007779a2163fa8facba7bec52d4997d107** (the impl lane's number), and its git blob hash (`tr -d '\r' | git hash-object --stdin`) = 5ae2f80a… exactly; base LF blob = 940629c2… exactly. Both numbers are correct; they are different line-ending forms of the same content. Blob identity is the canonical basis and it is exact.

## §2 Append-cleanliness on the int6 side — CONFIRMED

My own LF diff (base-lf.rs → w43-lf.rs): exactly **7 insert-only opcodes, 380 inserted lines, 0 deleted/replaced lines**; the base file is an ordered subsequence of the result. `diff` counts: 380 `>` lines, 0 `<` lines. No SL-7 line is modified, reordered, or deleted. PC numstat agrees: `380  0  flag_predicates.rs`, and that is the only file in the commit diff.

## §3 Per-row verdicts (11) — row set matches the SL-8 flip list exactly

Flip list = ledger-S001 L91, L92, L93, L112, L113, L114, L115, L118, L119, L120, L121. The extension implements exactly these: R16 ×3 (`scan_for_kind(2/1/0)`), R31 ×2, R32 ×2, R33 ×2, R34 ×2 across CounterAtAc (+0xac) / CounterAtA8 (+0xa8) — no extra row, no missing row. Because the file is byte-identical to the w27 file (§1), the remaining rows inherit the original RA's element proof; the rows I **re-derived independently from the binary this lane** are marked ◆.

| Row | VA | Verdict | Evidence |
|---|---|---|---|
| R31 L112 (+0xac, →i32) ◆ | 0x004044f0 | **PASS** | My listing: `mov eax,[ecx+0xac]; test; jge +1; add eax,-1` (v<0) / `add eax,1` (v≥0, so 0→+1); store; ret eax=new. Plain `add` wraps: MIN−1→MAX, MAX+1→MIN. Impl `step_counter_away_from_zero` (`wrapping_sub`/`wrapping_add`, store, return) matches branch-for-branch. |
| R31 L118 (+0xa8, void) | 0x004045b0 | **PASS** | Byte-identical content (verbatim file); impl `CounterAtA8::step_away_from_zero() -> ()`, stored value identical (D-SL8-4). |
| R32 L113 (+0xac) ◆ | 0x00404510 | **PASS** | My listing: v<0 `add eax,1`, store; v≥0: `jle ret` — **v==0 returns with no store**; v>0 `add eax,-1`, store. Impl `step_counter_toward_zero` (`if <0 wrapping_add(1); else if >0 wrapping_sub(1)`) matches, including the no-store-at-0. No wrap reachable. |
| R32 L119 (+0xa8) | 0x004045d0 | **PASS** | Verbatim; A8 body byte-identical apart from displacement (original RA). |
| R33 L114 (+0xac) | 0x00404530 | **PASS** | Verbatim; impl `decay_counter` (v>0 → return `*value` unstored; else `wrapping_sub(1)`, store, return) matches the original RA's branch trace incl. MIN wrap and reload-after-call equivalence. Stub re-verified by me: bytes at 0x00887da0 = `33 c0 c3` + `cc` padding (see D-SL8-1). |
| R33 L120 (+0xa8) | 0x004045f0 | **PASS** | Verbatim; same single call target. |
| R34 L115 (+0xac) ◆ | 0x00404560 | **PASS** | My listing: `fild [esi+0xac]; fabs; fstp dword[esp+4]` (the f32 rounding happens at this store); `fld; call 0x00c00690; mov [esi+0xac],eax`. Helper traced by me: fast path `fstp qword; cvttsd2si`; slow path `fistp qword` + correction — both give exact conversion below 2^31 and `0x80000000` at 2147483648.0. Impl `(value as f32).abs()`, `>= 2_147_483_648.0 → i32::MIN else as i32`. **Rounding pin re-derived numerically:** 16777217 → f32 16777216.0 (nearest-even, 2^24+1) → 16777216; 16777215 exact; MAX → 2147483648.0 → MIN; MIN → fabs → MIN. (fabs-before-rounding in canon vs abs-after-`as f32` in Rust is outcome-identical: f32 rounding is sign-symmetric.) |
| R34 L121 (+0xa8) | 0x00404620 | **PASS** | Verbatim; A8 body byte-identical apart from displacement (original RA). |
| R16 L91 (K=2) ◆ | 0x00403500 | **PASS** | My listing: head-empty gate `cmp [ecx+8],0 / cmp [ecx+4],0 → xor al,al; ret`; loop guards null-node / already-found; item `[node+4]` skipped if null; `cmp dword[edx+0xc],2`; only on kind match holder dereferenced `[item+0x14] → [holder+0x58]`, `shr edx,0x16` = **bit 22**, `test dl,1` — found iff bit **clear**; advance `[node+8]`, −4 step, head-to-tail, stop at first found. Impl `scan_for_kind(2)`: head-empty early-false + ordered `.any` with `item.kind == kind && ((holder_flags >> 22) & 1) == 0` and Rust `&&` short-circuit (holder read only on kind match) matches. |
| R16 L92 (K=1) | 0x00403550 | **PASS** | Verbatim; identical skeleton, `cmp …,1` (original RA). Impl `scan_for_kind(1)`. |
| R16 L93 (K=0) | 0x004035a0 | **PASS** | Verbatim; identical skeleton, `cmp …,0` (original RA). Impl `scan_for_kind(0)`. |

**11 / 11 PASS.** No FAIL.

## §4 Disclosures D-SL8-1…4 — all PRESERVED IDENTICALLY (NON-BLOCKING, do not re-open)

The file is byte-identical to the w27 file (§1), so preservation is by construction; I additionally spot-confirmed each in the shipped text:

- **D-SL8-1 (R33 warn call omitted; callee is the no-op stub) — PRESERVED, NON-BLOCKING.** `decay_counter` doc states the warning call's target is a no-op stub; I re-verified the stub bytes `33 C0 C3` at 0x00887da0 from the exe this lane.
- **D-SL8-2 (R16 holder stored as its +0x58 dword on ChainItem; Vec chain; null-holder fault not represented; empty Vec has no canon counterpart) — PRESERVED, NON-BLOCKING.** `ChainItem { kind, holder_flags }` carries the +0x58 dword as a value (doc: holder's +0x58 flag DWORD); chain is the modelled node list. Unrepresented domain remains exactly the canon-faulting / non-invocable inputs.
- **D-SL8-3 (R34 helper modelled as the indefinite-value threshold) — PRESERVED, NON-BLOCKING.** `absolute_value_via_float` doc states the threshold/indefinite-value model; I re-traced both helper paths this lane — they agree on every input R34 can produce.
- **D-SL8-4 (R31 return widths: i32 on CounterAtAc, () on CounterAtA8) — PRESERVED, NON-BLOCKING.** Verified in the shipped code: `CounterAtAc::step_away_from_zero(&mut self) -> i32` vs `CounterAtA8::step_away_from_zero(&mut self)` (no return); stored values identical.

The original RA's named test weaknesses (A8 spot-checked, no R34 test at 2147483520, R16 head-empty gate inseparable from scan semantics) carry over verbatim with the file — unchanged, non-blocking.

## §5 Naming grep (on the +380 added lines, `added.txt`)

- **Clean.** No `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, no decompiler-style identifiers, no canon VAs (no 5+-digit hex address anywhere). The only hex literal is `0x80000000` in a doc comment — the conversion indefinite **value**, not an address. Struct offsets in docs (`+0x14`, `+0x58`, `+0xC`, `+0x4`, `+0x8`) follow the landed convention and are permitted.

## Summary

Identity **exact** (blob 5ae2f80a… on both 7df32b3 and w27 @ 5781ee3; byte-identical files; CRLF c57f3543… / LF c4da2714… hash-form note **CONFIRMED** — both are the same content). Append-cleanliness **confirmed** (7 insert-only hunks, +380/−0, base is an ordered subsequence — no SL-7 line touched). **11/11 rows PASS**, with R31, R32, R34 (+helper, +stub) and R16 K=2 independently re-derived from the binary this lane (exe MD5 re-verified). D-SL8-1…4 **preserved identically, all NON-BLOCKING**. Naming clean. No code changes, no ledger edits, no flips by this lane. PC failures: 0 (one direct scp attempt failed on a missing `-i` flag in my own command; re-run with the full inline quoted option set succeeded — not a PC failure; Improvement #26 not triggered). No tool result was flagged.
