# S2-GEN-S001-SL7 — STATUS

Lane: S2-GEN-S001-SL7-IMPL (STEP 2, ledger-S001 slice SL-7, plain flag/predicate rows, worktree A:\Project\openfo3-s2-w27, branch port/s2-w27, base HEAD a865b3e SL-6).
Scope: SL-7 = 22 rows per PAIRS-ANALYSIS §3: R5(4) R13(3) R14(3) R28(2) R12(3) R15(3) R35(2) R30(2) — non-extra owner structs: flag bits, inverted flags, conditional int->float getters, sign tests, chained flag-ref. Task brief names crates/fo3_gamebryo_core/src/extra_data.rs for the tree grep; PAIRS-ANALYSIS §2 says these are plain methods on trace-named owner structs (mostly fo3_esm-side) — grep covers both, placement decided from landed conventions for these owners.
Baseline: ledger-S001 843 rows, 334 合格 (per brief). Exe MD5 cca1519163124089e768cfe336c416a5 (VM copy, to verify).
Stage 0: status created; PAIRS-ANALYSIS SL-7 sections (R5/R13/R14/R28/R12/R15/R35/R30) read; w27 HEAD = a865b3e confirmed via PC git log, tree clean.
Stage 1 DONE: candidate table (ledger verdicts from canonical ledger-S001.tsv field 5; tree grep against w27 fo3_gamebryo_core/src/extra_data.rs + rtti_objects.rs + lib.rs @ a865b3e — all absent; these rows are NOT ExtraDataList methods, so they land as a new module flag_predicates.rs in fo3_gamebryo_core, the brief's scoped-test crate):

| ledger line | VA | group | params (binary-pinned, see Stage 2) | ledger verdict | tree grep | disposition |
|---|---|---|---|---|---|---|
| 17 | 0x004017e0 | R5 | dword[+8] bit 6 | 関数がない未実装 | absent | IMPLEMENT |
| 19 | 0x00401800 | R5 | dword[+8] bit 17 | 関数がない未実装 | absent | IMPLEMENT |
| 20 | 0x00401810 | R5 | dword[+8] bit 25 | 関数がない未実装 | absent | IMPLEMENT |
| 21 | 0x00401820 | R5 | dword[+8] bit 30 | 関数がない未実装 | absent | IMPLEMENT |
| 23 | 0x00401860 | R13 | byte[+0xbc] inverted bit 0 | 関数がない未実装 | absent | IMPLEMENT |
| 163 | 0x00405e00 | R13 | byte[+0xa0] inverted bit 0 | 関数がない未実装 | absent | IMPLEMENT |
| 203 | 0x00408d70 | R13 | byte[+0x28] inverted bit 0 | 関数がない未実装 | absent | IMPLEMENT |
| 25 | 0x00401890 | R14 | byte[+0x80] bit 2 | 関数がない未実装 | absent | IMPLEMENT |
| 200 | 0x00408ce0 | R14 | byte[+0x28] bit 5 | 関数がない未実装 | absent | IMPLEMENT |
| 201 | 0x00408cf0 | R14 | byte[+0x28] bit 6 | 関数がない未実装 | absent | IMPLEMENT |
| 24 | 0x00401870 | R28 | byte[+0xbc] bit 0 setter (inverted) | 関数がない未実装 | absent | IMPLEMENT |
| 164 | 0x00405e10 | R28 | byte[+0xa0] bit 0 setter (inverted) | 関数がない未実装 | absent | IMPLEMENT |
| 13 | 0x00401630 | R12 | flag byte[+0x80]&1 → fild dword[+0x7c]; else tail-delegate | 関数がない未実装 | absent | EXCLUDE (see below) |
| 146 | 0x00405550 | R12 | flag byte[+0x1c]&1 → fild dword[+0x18]; else tail-delegate | 関数がない未実装 | absent | EXCLUDE |
| 160 | 0x00405ce0 | R12 | flag byte[+0x64]&1 → fild dword[+0x60]; else tail-delegate | 関数がない未実装 | absent | EXCLUDE |
| 84 | 0x00403250 | R15 | dword[+0xc] (int* index 3) > 0 (setg) | 関数がない未実装 | absent | IMPLEMENT |
| 116 | 0x00404590 | R15 | dword[+0xac] > 0 (setg) | 関数がない未実装 | absent | IMPLEMENT |
| 122 | 0x00404650 | R15 | dword[+0xa8] > 0 (setg) | 関数がない未実装 | absent | IMPLEMENT |
| 117 | 0x004045a0 | R35 | dword[+0xac] < 0 (setl) | 関数がない未実装 | absent | IMPLEMENT |
| 123 | 0x00404660 | R35 | dword[+0xa8] < 0 (setl) | 関数がない未実装 | absent | IMPLEMENT |
| 56 | 0x004022f0 | R30 | holder dword[+0x58] bit 8 set → 0; else dword[+0] | 関数がない未実装 | absent | IMPLEMENT |
| 58 | 0x00402330 | R30 | holder dword[+0x58] bit 7 set → 0; else dword[+8] | 関数がない未実装 | absent | IMPLEMENT |

Shrinkage: 22 → 19. R12 (3 rows) EXCLUDED with binary evidence: each body tests its flag byte and, when the bit is clear, overwrites the argument slot with 0 and tail-jumps to the chain-sum function at ledger line 97 (itself 関数がない未実装, a bespoke singleton) — which in turn calls the unimplemented rows at ledger lines 63 and 44. The flag-clear return value is entirely that function's result, so an R12 row cannot be implemented element-faithfully in the current model without implementing three out-of-slice rows first. The flag-set branch alone (fild of the value dword) is NOT implemented: a half-row would be a false port.

Stage 3 DONE: implemented in w27 as NEW module crates/fo3_gamebryo_core/src/flag_predicates.rs (+1 line in lib.rs registering the module; extra_data.rs untouched — these owners are not ExtraDataList). Contents: DwordFlagSet (R5, bits 6/17/25/30 of the +8 dword), InvertedFlagByteBc / InvertedFlagByteA0 (R13 getters + R28 setters on the +0xbc / +0xa0 bytes), ByteFlagAt80 (R14 bit 2), ByteFlagsAt28 (R14 bits 5/6 + R13 inverted bit 0), dword_index_3_is_positive (R15 free-function row), CounterAtAc (R15/R35 on +0xac), CounterAtA8 (R15/R35 on +0xa8), ChainedFlagRef (R30, holder bit 8 gates +0 dword, bit 7 gates +8 dword). 11 discriminating tests (per-bit isolation with neighbouring-bit plants, inverted setter complement + other-bit preservation, getter/setter round-trip, sign zero/ MIN/MAX edges, chained-ref gate independence). Expected test total = 140 + 11 = 151.
Stage 4 DONE: scoped PC check+test (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-w27, script A:\Project\openfo3-re\staging\run-sl7.ps1): cargo check OK (2 pre-existing manifest warnings only); cargo test -p fo3_gamebryo_core = **151 passed, 0 failed** (140 baseline + 11 new, exactly as expected). Pre-commit process check: no cargo/rustc running. flag_predicates.rs MD5 verified identical VM↔PC (e0097e89a8b20fc4961b4b30bbd11ebe); lib.rs diff verified as exactly +1 line (module registration).

## COMMIT (COMMIT-THEN-RECORD)
- Commit: **dde9279** on branch port/s2-w27, stacked on a865b3e (SL-6). Local only, no push. Tree clean after commit. 2 files changed, 467 insertions(+), 0 deletions (new flag_predicates.rs 466 lines + lib.rs 1 line).
- Implemented rows (19):
  - L17 0x004017e0 R5 bit 6 — DwordFlagSet::flag_bit_6
  - L19 0x00401800 R5 bit 17 — DwordFlagSet::flag_bit_17
  - L20 0x00401810 R5 bit 25 — DwordFlagSet::flag_bit_25
  - L21 0x00401820 R5 bit 30 — DwordFlagSet::flag_bit_30
  - L23 0x00401860 R13 byte +0xbc inverted bit 0 — InvertedFlagByteBc::inverted_bit_0
  - L163 0x00405e00 R13 byte +0xa0 inverted bit 0 — InvertedFlagByteA0::inverted_bit_0
  - L203 0x00408d70 R13 byte +0x28 inverted bit 0 — ByteFlagsAt28::inverted_bit_0
  - L25 0x00401890 R14 byte +0x80 bit 2 — ByteFlagAt80::bit_2
  - L200 0x00408ce0 R14 byte +0x28 bit 5 — ByteFlagsAt28::bit_5
  - L201 0x00408cf0 R14 byte +0x28 bit 6 — ByteFlagsAt28::bit_6
  - L24 0x00401870 R28 byte +0xbc inverted setter — InvertedFlagByteBc::set_inverted_bit_0
  - L164 0x00405e10 R28 byte +0xa0 inverted setter — InvertedFlagByteA0::set_inverted_bit_0
  - L84 0x00403250 R15 dword index 3 > 0 — dword_index_3_is_positive
  - L116 0x00404590 R15 dword +0xac > 0 — CounterAtAc::is_positive
  - L122 0x00404650 R15 dword +0xa8 > 0 — CounterAtA8::is_positive
  - L117 0x004045a0 R35 dword +0xac < 0 — CounterAtAc::is_negative
  - L123 0x00404660 R35 dword +0xa8 < 0 — CounterAtA8::is_negative
  - L56 0x004022f0 R30 holder bit 8 gates dword +0 — ChainedFlagRef::dword_at_0_gated_by_holder_bit_8
  - L58 0x00402330 R30 holder bit 7 gates dword +8 — ChainedFlagRef::dword_at_8_gated_by_holder_bit_7
- Excluded rows (3, with binary evidence — see Stage 1): L13 0x00401630, L146 0x00405550, L160 0x00405ce0 (R12) — flag-clear path tail-delegates to the unimplemented chain-sum function at ledger line 97, which itself depends on unimplemented lines 63 and 44; not implementable element-faithfully in the current model. Slice shrinkage: 22 → 19.
- Analysis defect found (for the repair-pass list; nothing edited): PAIRS-ANALYSIS §2 R28 reverses the setter's branch assignment; the binary (and the ledger traces) show arg!=0 CLEARS the stored bit 0 and arg==0 SETS it. Implemented per the binary.
- Disclosures D-SL7-1/2/3: see Stage 3 block above.
- No ledger edits, no flips (RA/CK/batch chain follows).

## Telemetry at build
- RAM free 17,953 MB / total 32,690 MB; GPU 2,888 MiB used / 8,188 MiB; A: free 92.6 GB; C: free 33.2 GB (both above the 30 GB floor).

Modelling decisions (DISCLOSURES for the RA):
- D-SL7-1 (R30 holder): canon dereferences the holder pointer at +0x14 unconditionally and reads its +0x58 dword; a null holder faults in the original (undefined, not a return value). The model stores the holder's +0x58 flag dword directly on ChainedFlagRef; the pointer chase itself and the null case are not represented.
- D-SL7-2 (return widths): canon signatures vary per row for the same 0/1 or predicate values (bool / unsigned char / unsigned int / int). The model matches each row's declared width where the rows are separate methods (R13/R14 getters return u32 or i32 per signature; CounterAtA8::is_positive returns bool per its signature, its is_negative returns i32). R5's four getters return u8 uniformly following the landed flag_bit_* convention in extra_data.rs; one of the four canon signatures is bool — the returned value (0 or 1) is identical.
- D-SL7-3 (owner identity): the canon owners are distinct classes whose other fields are outside these rows; each model struct stores only the field(s) its rows read/write, with the byte offset stated in its doc. No other field behaviour is claimed.

Stage 2 DONE: binary verification (exe MD5 cca1519163124089e768cfe336c416a5 ✓; own capstone listings in step2-scratch-gen-s001-sl7/dis.txt):
- R5 (all 4): mov eax,[ecx+8]; shr eax,{6,17,25,30}; and al,1; ret. No presence gating, no other fields.
- R13 (all 3): movzx eax, byte[ecx+{0xbc,0xa0,0x28}]; not al; and eax,1; ret — inverted bit 0 only (higher bits of the byte are irrelevant; `not al` then &1).
- R14: movzx eax, byte[ecx+{0x80,0x28,0x28}]; shr eax,{2,5,6}; and eax,1; ret.
- R28 (both): cmp byte[esp+4],0; jne → and byte[ecx+{0xbc,0xa0}],0xfe (CLEAR bit 0); fall-through (arg==0) → or byte,1 (SET bit 0); ret 4. **The setter is inverted relative to its argument**: arg true clears the stored bit, arg false sets it — the exact complement of the R13 inverted getter on the same byte, so getter == argument after a set. NOTE: PAIRS-ANALYSIS §2 R28 states the opposite branch assignment ("jne jumps to the OR branch"); the binary shows jne targets the AND 0xfe branch (0x401881 / 0x405e21). The ledger traces agree with the binary. Binary arbitrates.
- R15/R35 (all 5): xor eax,eax; cmp dword[ecx+{0xc,0xac,0xa8}],0; setg/setl al; ret. Strict >0 / <0; zero gives 0 on both.
- R30 (both): eax=[ecx+0x14]; edx=[eax+0x58]; shr edx,{8,7}; test dl,1; je → return [ecx+{0,8}]; else xor eax,eax → 0. The holder is dereferenced unconditionally (a null holder faults in the original; not modelled — see disclosures).
- R12 + tail target: see exclusion above. Tail target body verified: returns 0.0 when [this+8]==0 && [this+4]==0, else walks the [this+8] chain summing per-node helper results and post-processes — a full separate function, not a constant default.

