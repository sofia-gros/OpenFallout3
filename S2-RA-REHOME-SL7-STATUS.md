# S2-RA-REHOME-SL7 — Independent element re-audit of REHOME-SL7-IMPL @ d695f6e

Lane: S2-RA-REHOME-SL7 (VM-side, read-only, independent re-audit). No code changes, no ledger edits, no flips.
Target: commit **d695f6e82b77fe5b42ea5f86eef7b929ff059aef** on A:\Project\openfo3-s2-w42 (branch port/s2-w42, base int6 @ ba5800b) — NEW `crates/fo3_gamebryo_core/src/flag_predicates.rs` (+466) + lib.rs +1.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-rehome-sl7/ (archive copy, LF-normalized copy, dis_spot.txt).
Binary arbiter: Fallout3.exe VM copy, MD5 **cca1519163124089e768cfe336c416a5** — re-verified by this lane (matches the w27 RA record).

## 1. Identity verdict — BYTE-IDENTICAL to w27 @ dde9279; CRLF/LF hash explanation CONFIRMED

Measured by this lane (PC git via ssh-pc.sh + own hash work on the fetched copy):

- PC `git rev-parse d695f6e:crates/fo3_gamebryo_core/src/flag_predicates.rs` = **940629c28e99821b1e69c6a070a61cd79021fe31**; PC `git rev-parse dde9279:…` (w27 tree) = **940629c28e99821b1e69c6a070a61cd79021fe31**. Same git blob ⇒ same content, by definition.
- Fetch: PC `git archive -o A:\tmp\ra-rehome-sl7.tar d695f6e <2 files>` → PC certutil SHA-256 `b3a0a7c9f11ce20018999f91e20f2dc7dd78d5f97c5f76865256c96a857d36fb`; scp copy SHA-256 **identical**.
- Own hash work on the extracted file:
  - As extracted (CRLF form, 17,530 bytes, 466 CRLF pairs): SHA-256 = **f2228d2555261b982dac8e7cea41a249a8adb997293675c78614d929b3cea729** — exactly the analysis/RA hash. (git archive on the Windows PC emits the CRLF working-tree form; the w27 RA lane's fetched copy in step2-scratch-ra-gen-s001-sl7/ is byte-identical to this extraction — verified by direct byte comparison.)
  - LF-normalized (17,064 bytes): SHA-256 = `473c2209b6d810a9afcbfb3e8dfa9133dec97078c118b2a6197dc7a0fc53f862`; git blob SHA-1 computed by this lane over the LF form = **940629c2…fe31**, matching both commits' tree entries exactly.
- **Disposition of the hash-form flag: the impl lane's explanation is CONFIRMED by independent reproduction.** `f2228d25…729` is the SHA-256 of the CRLF working-tree encoding of the same content; the canonical repo blob is the LF form (SHA-256 `473c2209…f862`). The difference is purely a line-ending encoding artefact of the hashed copy, not a content deviation. The verdict rests on blob identity (940629c2…) and on the reproduced LF/CRLF hash pair, per the brief.

## 2. Scope limit — CONFIRMED (SL-8 did NOT ride along; lib.rs exactly +1)

- New file is **466 lines**, blob 940629c2… (the dde9279 version). The SL-8 extension @ 5781ee3 has blob `5ae2f80ad503bcdb7534f9c8cf20ba3fd9451d08` and **846 lines** (measured on PC) — a different blob; none of its +380 lines are present.
- PC `git diff --stat ba5800b d695f6e` = exactly 2 files, **467 insertions, 0 deletions** (flag_predicates.rs +466, lib.rs +1). The lib.rs diff is exactly one added line, `+pub mod flag_predicates;` after `pub mod facegen_accessors;`. No other file touched.
- The port is strictly verbatim: no Q-ADJ-2 test additions (the A8 test still plants only 7/0/−7 and the A0 setter test still starts from 0x00 — see W1/W2 below), no renames, no width changes. 11 `#[test]` functions, matching the SL-7 set.

## 3. Per-row verdicts (19) — row set exact; 3 rows independently re-derived from the binary

Row-set check (a): this lane read ledger-S001.tsv directly — lines **17, 19, 20, 21, 23, 24, 25, 56, 58, 84, 116, 117, 122, 123, 163, 164, 200, 201, 203** carry VAs 0x4017e0, 0x401800, 0x401810, 0x401820, 0x401860, 0x401870, 0x401890, 0x4022f0, 0x402330, 0x403250, 0x404590, 0x4045a0, 0x404650, 0x404660, 0x405e00, 0x405e10, 0x408ce0, 0x408cf0, 0x408d70, all verdict 合格 — exactly the SL-7 flip list, no more, no fewer. The ported file's surface (8 structs, 2 private helpers, 1 free fn) maps onto these rows exactly as in the w27 RA table.

Independent spot-verification (b) — this lane's own capstone disassembly of the VM Fallout3.exe (scratch dis_spot.txt), NOT inherited from w27 RA:

- **L24 (R28 inverted setter, +0xBC) — re-derived.** Bytes: `cmp byte[esp+4],0; jne 0x401881; (arg==0) or byte[ecx+0xbc],1; ret 4; 0x401881: (arg≠0) and byte[ecx+0xbc],0xfe; ret 4`. **arg≠0 CLEARS stored bit 0; arg==0 SETS it.** Impl `apply_inverted_bit_0` (enabled→`&=0xFE`, else `|=1`) and the module doc match the binary exactly. R28 polarity re-settled from the bytes.
- **L56 (R30 chained flag-ref, bit 8 → dword +0) — re-derived.** Bytes: `mov eax,[ecx+0x14]; mov edx,[eax+0x58]; shr edx,8; test dl,1; je → mov eax,[ecx]; (else) xor eax,eax; ret`. Impl `dword_at_0_gated_by_holder_bit_8` (holder_flags bit 8 set → 0, else first_dword as i32) matches exactly, including the unconditional holder dereference and the signed return.
- **L19 (R5 bit row, bit 17) — re-derived.** Bytes: `mov eax,[ecx+8]; shr eax,0x11; and al,1; ret`. Impl `flag_bit_17` = `(flags>>17)&1` as u8 matches exactly.

The remaining 16 rows rest on the w27 RA's per-body disassembly of the **byte-identical** file (blob identity above makes the w27 element verdicts applicable to this copy verbatim); each was also checked by this lane for presence and shape in the ported source (struct/method/width per row, read in full).

| Ledger | VA | Row | Impl | Verdict |
|---|---|---|---|---|
| L17 | 0x4017e0 | R5 bit 6 | DwordFlagSet::flag_bit_6 | **PASS** |
| L19 | 0x401800 | R5 bit 17 | flag_bit_17 — *independently re-derived* | **PASS** |
| L20 | 0x401810 | R5 bit 25 | flag_bit_25 | **PASS** |
| L21 | 0x401820 | R5 bit 30 | flag_bit_30 | **PASS** |
| L23 | 0x401860 | R13 +0xBC inv b0 | InvertedFlagByteBc::inverted_bit_0 (u32) | **PASS** |
| L163 | 0x405e00 | R13 +0xA0 inv b0 | InvertedFlagByteA0::inverted_bit_0 (u32) | **PASS** |
| L203 | 0x408d70 | R13 +0x28 inv b0 | ByteFlagsAt28::inverted_bit_0 (i32) | **PASS** |
| L25 | 0x401890 | R14 +0x80 bit 2 | ByteFlagAt80::bit_2 (u32) | **PASS** |
| L200 | 0x408ce0 | R14 +0x28 bit 5 | ByteFlagsAt28::bit_5 (i32) | **PASS** |
| L201 | 0x408cf0 | R14 +0x28 bit 6 | ByteFlagsAt28::bit_6 (i32) | **PASS** |
| L24 | 0x401870 | R28 setter +0xBC | InvertedFlagByteBc::set_inverted_bit_0 — *independently re-derived* | **PASS** |
| L164 | 0x405e10 | R28 setter +0xA0 | InvertedFlagByteA0::set_inverted_bit_0 | **PASS** |
| L84 | 0x403250 | R15 idx3 >0 | free fn dword_index_3_is_positive | **PASS** |
| L116 | 0x404590 | R15 +0xAC >0 | CounterAtAc::is_positive | **PASS** |
| L122 | 0x404650 | R15 +0xA8 >0 | CounterAtA8::is_positive (bool) | **PASS** |
| L117 | 0x4045a0 | R35 +0xAC <0 | CounterAtAc::is_negative | **PASS** |
| L123 | 0x404660 | R35 +0xA8 <0 | CounterAtA8::is_negative | **PASS** |
| L56 | 0x4022f0 | R30 bit8→+0 | ChainedFlagRef::dword_at_0_gated_by_holder_bit_8 — *independently re-derived* | **PASS** |
| L58 | 0x402330 | R30 bit7→+8 | ChainedFlagRef::dword_at_8_gated_by_holder_bit_7 (u32) | **PASS** |

**Result: 19 / 19 PASS, 0 FAIL.**

## 4. Disclosures D-SL7-1/2/3 — PRESERVED IDENTICALLY (verbatim port); W1–W3 carry over

- **D-SL7-1 (R30 holder modelled as its +0x58 flag dword; pointer chase and null-holder fault not represented) — PRESERVED, NON-BLOCKING.** ChainedFlagRef is byte-identical, holder_flags field and doc (保持者は無条件に参照される…) intact. This lane's own L56 disassembly re-confirms the unconditional dereference with no null check in canon (null path is canon-undefined, outside the 100% target per the owner's 2026-12-05 UB ruling).
- **D-SL7-2 (return widths) — PRESERVED, NON-BLOCKING.** Verbatim file: R5 unified u8, R13 u32/u32/i32, R14 u32/i32/i32, CounterAtA8::is_positive bool vs is_negative i32, L56 i32 / L58 u32 — all as RA-SL7 judged them against the ledger SIGs.
- **D-SL7-3 (owner structs store only the fields their rows touch, offsets in docs) — PRESERVED, NON-BLOCKING.** The 8 minimal structs and their offset doc comments are unchanged; separate Bc/A0 structs for the two distinct canon owners carry over.
- **W1 — carries over:** CounterAtA8's tests plant only 7/0/−7; no MIN/MAX edge on the A8 owner itself (confirmed in the ported source; no Q-ADJ-2 addition was made).
- **W2 — carries over:** the A0 setter test starts from 0x00, so A0 other-bit preservation rests on the shared `apply_inverted_bit_0` helper + the Bc preservation test (confirmed in source).
- **W3 — RE-NOTED against the int6 copy (per the analysis's RA scope):** `dword_index_3_is_positive(values: &[i32])` indexes `values[3]` and would panic on a slice of len < 4, whereas canon reads `[ecx+0xC]` unconditionally; neither the doc comment nor any test states the len ≥ 4 precondition. This is a modelling surface of the free-function form (ledger L84's SIG is a free fastcall on `int*`); no binary element is misrepresented for any in-domain input. NON-BLOCKING.

## 5. Naming grep — CLEAN

On the fetched new file: **no** `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2` (grep exit 1, no hits); **no canon VAs** in code, comments, or tests (VA-pattern grep clean). The only hex present is struct field offsets in doc comments (+0x8, +0x14, +0x58, +0xBC, +0xA0, +0x80, +0x28, +0xAC, +0xA8, +0xC — field documentation, the landed convention), the 0xFE mask, and planted test constants — same as the w27 RA found.

## Test evidence note
The impl lane's run (baseline 169 → **180 passed / 0 failed**, delta +11, log A:\tmp\w42-impl.log) is **recorded from the impl status, not independently re-run in this lane** (read-only lane) — recorded-not-claimed. The 11 tests are present in the audited source (grep count 11) with the same names and bodies as w27.

## VERDICT
**19/19 PASS. 0 FAIL.** The file @ d695f6e is byte-identical to w27 @ dde9279 (git blob 940629c2…; the f2228d25… hash is the CRLF encoding of the same content — impl lane's explanation independently CONFIRMED). SL-8 (5781ee3) did not ride along; lib.rs differs by exactly the one module line. Rows L19/L24/L56 independently re-derived from the binary by this lane (R28 polarity re-settled: arg≠0 CLEARS bit 0). D-SL7-1/2/3 preserved identically, all NON-BLOCKING; W1–W3 carry over, W3 re-noted above. Naming clean. Residual risk: none beyond W1–W3 and the D-SL7-1 modelled item.

## Stage log
- [x] Stage 0: early status written; impl + analysis + w27 RA records read in full.
- [x] Stage 1: identity — PC rev-parse both commits (blob 940629c2… both), archive fetch with matching PC/VM SHA-256, own LF/CRLF hash reproduction (§1).
- [x] Stage 2: scope limit — 466 lines vs SL-8's 846/different blob; diff --stat exactly +467/−0, lib.rs +1 (§2).
- [x] Stage 3: row set verified against ledger-S001.tsv directly; own disassembly of L19/L24/L56 (§3).
- [x] Stage 4: disclosures + W1–W3 verified against the ported source (§4).
- [x] Stage 5: naming/VA grep clean (§5).
- [x] Stage 6: final verdict written (this file).
- Flags: none. No tool result was flagged. PC calls: 3 SSH + 1 scp, all succeeded (Improvement #26 not triggered). No code changes, no ledger edits, no flips, no pushes.
