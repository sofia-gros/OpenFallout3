# S2-RA-GEN-S001-SL5 — STATUS / DELIVERABLE (independent element re-audit)

Lane: S2-RA-GEN-S001-SL5 (STEP 2, ledger-S001 slice SL-5, VM-side, read-only — no code changes, no ledger edits, no flips)
Target: GEN-S001-SL5-IMPL commit **78f77cd431f4e33664d8b48da2d732e177860873** on A:\Project\openfo3-s2-w27 (branch port/s2-w27, stacked on 93d81b4), +137 lines in crates/fo3_gamebryo_core/src/extra_data.rs.
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 ✓ (re-verified this lane).
Fetch verification: `git show --stat` on PC confirms 1 file changed, 137 insertions(+), 0 deletions, tree clean. Full file + diff fetched by scp; SHA-256 matched PC-side certutil hashes exactly (diff ff913240f76d6e755da86570fa4f3697f5eea81cea0a5c6df72df0cb72200c9b; file d1523bcc3f74a4f7b2ef86257c5f661e43fc5d8748f1b0616cada6d28fa0277d; parent file 4e561408f241824fe0293018eb4c7a3e7cb1a94dd2e8982800048882d4999d44). Local CRLF-normalised diff of parent vs commit file = exactly 137 added lines, 0 removed ✓.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-s001-sl5/ (disasm_ra.py, dis_ra.txt — this lane's own capstone listings; sl5.diff; extra_data_78f77cd.rs; extra_data_93d81b4.rs).

## VERDICT TABLE — all 7 rows PASS

| ledger line | VA | type (dec/hex) | verdict | modelled/unproven elements |
|---|---|---|---|---|
| L804 | 0x0041ed40 | 29 / 0x1d | **PASS** | D-SL5-1 (success-branch member pointer value → 0) — NON-BLOCKING, see §4 |
| L811 | 0x0041f030 | 53 / 0x35 | **PASS** | D-SL5-1 — NON-BLOCKING |
| L813 | 0x0041f120 | 27 / 0x1b | **PASS** | D-SL5-1 — NON-BLOCKING |
| L830 | 0x0041f8f0 | 94 / 0x5e | **PASS** | D-SL5-1 — NON-BLOCKING |
| L834 | 0x0041fa20 | 115 / 0x73 | **PASS** | D-SL5-1 — NON-BLOCKING |
| L825 | 0x0041f6c0 | 120 / 0x78 | **PASS** | D-SL5-2 (dead walk → no effect) — NON-BLOCKING, proof §3 |
| L826 | 0x0041f740 | 121 / 0x79 | **PASS** | D-SL5-2 — NON-BLOCKING, proof §3 |

No FAIL rows. No blockers. The only modelled elements in the slice are D-SL5-1 and D-SL5-2, both judged NON-BLOCKING below with reasons; vtable/SEH substrate follows the landed module convention (vtables are not payload values anywhere in this module; SEH/cookie frame is plain control flow) and is not counted as a per-row modelled element.

## 1. Independent disassembly — R4 group (all 5 bodies, this lane's capstone run, dis_ra.txt)

All five bodies are instruction-identical except the type byte and vtable immediate. Element-by-element (addresses from L804; others analogous):

- SEH/cookie substrate: `push -1; push 0xc26918; mov eax,fs:[0]; push eax; push ecx; push esi; mov eax,[0x106ab70]; xor eax,esp; push eax; lea eax,[esp+0xc]; mov fs:[0],eax` — standard frame, plain control flow in the port per landed convention.
- `mov esi,ecx` (this); SEH this-save `[esp+8]=esi`.
- **Type byte (read from the ctor store itself)**: `mov byte ptr [esi+4], imm` — L804 imm 0x1d=29 ✓ · L811 0x35=53 ✓ · L813 0x1b=27 ✓ · L830 0x5e=94 ✓ · L834 0x73=115 ✓. Port uses Self::new(29/53/27/94/115) — exact match, no hex/decimal confusion (none of these five is near the 0x78 trap; see §5 for the R58 trap).
- **Next link**: `mov dword ptr [esi+8], 0` ✓ → port `next: None` via BsExtraData::new ✓.
- **Vtable store**: `mov dword ptr [esi], imm` — t29 0xdb71d4 · t53 0xdb71e0 · t27 0xdb71ec · t94 0xdb724c · t115 0xdb7258 — all five match the IMPL status exactly (verified from the binary, not the lane's table). Not represented as a payload value in the port (module-wide landed convention).
- **Allocation**: `push 8; mov ecx,0x1090a78` (heap handle); `[esp+0x18]=0` (SEH state); `call 0x86b930` = ALLOC(**8**) ✓ — allocation size is exactly 8 bytes in all five.
- **Success branch** (`test eax,eax; je fail` not taken): `mov dword ptr [eax],0; mov dword ptr [eax+4],0` — both member dwords zeroed ✓; falls through to the store.
- **Failure branch** (je taken): `xor eax,eax`.
- **Pointer-or-null store**: `mov dword ptr [esi+0xc], eax` — payload dword 0 = member pointer on success, 0 on alloc failure ✓ (which branch stores what confirmed: the zeroing stores are to [eax]/[eax+4], i.e. the member, never to the payload; the single payload store takes eax as-is).
- **Return**: `mov eax,esi` (returns this), SEH teardown, plain `ret` (no stack args) ✓ → port ctor returns Self ✓.
- **Absence of member ctor call (D-P3)**: the ONLY call instruction in each of the five bodies is the ALLOC call 0x86b930. There is no second call of any kind. The canon traces render these as `data = new Node` / `new Sub41()` / `new Pair41f120` / `data(new EmptyPair)` / `pairs = new SayTopicPair()` — that rendering is false against the binary; the lane's D-P3 confirmation is correct, and the port (no member construction, payload modelled per D-SL5-1) follows the binary.

Port bodies: `new_for_type_29/53/27/94/115() -> Self::new(t, vec![0])` — type byte exact, payload length exactly 1, link empty. The alloc(8) and the member zeroing have no model counterpart (the member is an external heap object); see D-SL5-1.

## 2. Independent disassembly — R58 group (both bodies)

- SEH substrate as R4 but handler immediate 0xc26183 (vs R4's 0xc26918) and extra saved regs ebx/edi — substrate only.
- `xor ebx,ebx`; **type byte from the ctor store**: `mov byte ptr [esi+4], 0x78` (L825) = **120 decimal** ✓ and `0x79` = **121 decimal** ✓ (L826). Port uses Self::new(120/…)/Self::new(121/…) — exact.
- `[esi+8]=ebx` (next=0) ✓; **vtable**: t120 0xdb7234 · t121 0xdb7240 ✓ (match IMPL).
- `[esp+0x1c]=ebx` (SEH state 0); **`mov dword ptr [esi+0xc], ebx`** — payload dword 0 (container head) = 0 ✓.
- Return `mov eax,esi`, plain `ret` ✓.
- Port bodies: `new_for_type_120/121() -> Self::new(t, vec![0])` — every observable element matches.

## 3. Dead-walk proof (R58) — claim CONFIRMED, and stronger than stated

The lane claimed "walk register loaded from a constant-0 register". The binary shows the provenance is entirely **local** — no global is involved at all:

1. `0x41f6ea: xor ebx,ebx` — ebx := 0 (L826: 0x41f76a, same).
2. Between that xor and the compare, the only instructions are stores to [esi+4], [esi+8], [esi], [esp+0x1c], [esi+0xc] and `mov edi,ebx` — **no instruction writes ebx or edi from memory or from any other source** (full listing in dis_ra.txt).
3. `0x41f700: mov edi,ebx` — edi := 0.
4. `0x41f702: cmp edi,ebx` — compares 0 with 0 → ZF=1 unconditionally. (`mov byte ptr [esp+0x1c],1` between cmp and je touches only the stack-local SEH state byte; it does not affect flags or either register.)
5. `0x41f709: je 0x41f725` — **always taken**. The block 0x41f70b–0x41f722 (lea eax,[edi+4]; push eax; `call dword ptr [0xd9b064]` — the InterlockedDecrement import slot, cf. the ledger trace's dllimport note; test/jne; vtable call [node]+4; re-zero [esi+0xc]) is unreachable on every execution.
6. There is **no back-edge**: even if entered, the block falls through to the epilogue after one pass — it is a single conditional block, not a loop. "Walk" is a trace-rendering artefact twice over.

Global-initialisation check (as tasked): the ctor body contains **no load of any global list head** — the only memory reads in the whole body are the security cookie [0x106ab70] (prologue) and, inside the dead block only, the import pointer [0xd9b064]. Since edi's value is produced by `xor ebx,ebx` inside the function itself, no data-section initial value and no writer anywhere in the exe can make it non-zero before or during these ctors. The claim is therefore proven unconditionally, not just for the current global state. Observable behaviour of both ctors = type byte + next=0 + vtable + payload head 0, return this — exactly what the port implements. **D-SL5-2: NON-BLOCKING** — the modelled "no effect" is not an approximation; the skipped block has zero reachable executions, so there is no behaviour to lose.

## 4. Disclosure judgements

### D-SL5-1 (R4 success-branch member pointer represented as 0) — NON-BLOCKING

- **Precedent exists and says what the lane claims.** In the landed tree (fetched file, fn `set_or_remove_paired_pointer`, SL-3 group), the doc states verbatim in substance: the sub-object is an external heap object, its real address has no model counterpart, therefore the generated payload dword 0 is represented as 0 (「副オブジェクトはエントリの外のヒープ対象であり、その実アドレスにはモデル側の対応物が無いため、生成時のペイロード DWORD 0 は 0 として表す」). The SL-5 code docs mirror this language for the member. The lane's secondary precedent also checks out: `new_for_type_95`'s doc states payload DWORD 5 is where canon stores an embedded object's table pointer and is represented as 0 because the model does not represent table pointers as payload values.
- **Reader audit (landed tree @ 78f77cd):** the only landed consumers of types 29/53/27/94/115 entries are `entry_for_type_29`, `entry_for_type_94`, `entry_for_type_115` (return the whole entry / existence) and `remove_entry_by_type_if_present_for_type_29`. There is **no** `field_for_type_<t>_at_dword_0` getter and **no** `differs_from_*` for any of the five types, so no audited reader observes payload dword 0 as a scalar value, and none dereferences it. On the alloc-failure branch canon and model agree exactly (0). The success-branch pointer value is a raw heap address — not a stable observable in any case (it differs run to run in canon itself).
- Residual risk, named for the record (not a blocker for this slice): a future destructor/assign row for these types that frees or dereferences the member will need the member's existence modelled at that time; that belongs to those rows' audits, and the SL-5 doc comments disclose the member's existence, its 8-byte size and its zeroed contents, so the information is preserved in-tree.
- Judgement: **NON-BLOCKING** — accepted modelling, identical in kind to two landed precedents, unobservable through every audited reader of these types.

### D-SL5-2 (R58 dead walk modelled as no effect) — NON-BLOCKING

- Proof in §3: the walk block is unreachable by construction (local constant-0 compare, always-taken je, no back-edge, no global provenance). Modelling it as no effect loses no observable behaviour on any path. **NON-BLOCKING.**

## 5. Naming grep + test audit

**Naming (on the +137 added lines only, extracted from the fetched diff):** grep for decompiler identifiers and addresses (`FUN_`, `DAT_`, `unk_`, `param_`, any hex literal ≥4 digits, canon VAs/vtable/alloc addresses) — **NONE FOUND**. The added text is Japanese descriptive prose + `new_for_type_<decimal>` names in the module's established style. Clean.

**Tests (3 new; file-level count verified: 119 #[test] in extra_data.rs @ 93d81b4 → 122 @ 78f77cd, exactly +3, consistent with the lane's crate-level 131 vs 128 claim):**
- `member_and_container_ctor_tables_cover_every_row` — table lengths exactly 5 and 2; all 7 type bytes pairwise distinct; explicitly asserts type **78 is absent** from the tables — this is the 0x78-hex vs decimal-78 trap guard (canon type byte 0x78 = decimal 120; a ctor written as decimal 78 would also fail the per-row data_type assertions below).
- `every_member_ctor_builds_single_dword_entry` — per row: data_type() == exact type, next is None (empty link), payload_dwords.len() == **exactly 1**, payload_dword(0xc) == 0.
- `every_container_ctor_builds_empty_head_entry` — same discriminations for 120/121 plus an explicit 120 ≠ 121 assertion.
- **Weaknesses (named, none blocking):** (a) The tests verify the *modelled* surface only — by construction they cannot discriminate the canon alloc size (8), the member's zeroed contents, or the success-vs-failure branch, because those elements have no model counterpart under D-SL5-1; those elements rest on the disassembly evidence in §1 alone. (b) The R4 payload assertion `payload_dword(0xc)==0` would also pass for a hypothetical wrong implementation that never allocated — indistinguishable within the model, again a consequence of D-SL5-1, not a test defect. (c) No test asserts the two groups' tables are disjoint from the strict-ctor tables (a duplicate-type ctor elsewhere would not be caught here), though the pairwise-distinct check covers the 7 new rows among themselves. Within the accepted modelling, the tests discriminate every modelled element: exact type bytes, payload length exactly 1, payload value 0, empty link.

## 6. Dedupe spot-check (13 excluded rows) — claim CONFIRMED

Ledger source: canonical ledger-S001 snapshot `step2-scratch-batch-gen-s001-sl4/ledger-S001.before.tsv` (843 data rows; taken by the SL-4 batch after the STRICT-CTOR flips, before SL-5 — field 5 = verdict). Tree source: the fetched extra_data.rs @ 78f77cd (contains the landed 93d81b4 tree).

| VA | type | ledger verdict | implementation in landed tree |
|---|---|---|---|
| 0x0041cf10 (L684) | 46 | 合格 | new_for_type_46 ✓ |
| 0x0041d330 (L703) | 37 | 合格 | new_for_type_37 ✓ |
| 0x0041d410 (L706) | 38 | 合格 | new_for_type_38 ✓ |
| 0x0041d480 (L708) | 39 | 合格 | new_for_type_39 ✓ |
| 0x0041d500 (L710) | 40 | 合格 | new_for_type_40 ✓ |
| 0x0041d5f0 (L714) | 48 | 合格 | new_for_type_48 ✓ |
| 0x0041d6f0 (L720) | 74 | 合格 | new_for_type_74 ✓ |
| 0x0041d800 (L724) | 49 | 合格 | new_for_type_49 ✓ |
| 0x0041e340 (L775) | 72 | 合格 | new_for_type_72 ✓ |
| 0x0041e400 (L777) | 78 | 合格 | new_for_type_78 ✓ |
| 0x0041ea90 (L794) | 117 | 合格 | new_for_type_117 ✓ |
| 0x0041f1c0 (L815) | 83 | 合格 | new_for_type_83 ✓ |
| 0x0041f380 (L818) | 87 | 合格 | new_for_type_87 ✓ |

All 13 are 合格 in the ledger AND each implementation exists exactly once in the landed tree (grep count 1 per type). All 7 implemented rows show 関数がない未実装 in the same snapshot — they were genuinely open. The 20 → 7 shrinkage is legitimate; nothing was double-implemented (the commit diff contains only the 7 new ctors) and nothing already-合格 was re-done. Cross-check against the STRICT-CTOR record (actual file S2-GEN-S001-STRICT-CTOR-STATUS.md; the brief's named S2-GEN-S001-STRICT-STATUS.md does not exist): its 27-row list @ d4b9d74 contains all 13 VAs ✓. Note the STRICT-CTOR record also confirms 0x0041f6c0/0x0041f740 and the R4 VAs were explicitly excluded from its scope (calls/allocation), consistent with them landing here instead.

## Stage log
- Stage 0 DONE: status created; IMPL / STRICT-CTOR / PAIRS-ANALYSIS records read (filename discrepancy for the STRICT record noted above).
- Stage 1 DONE: own capstone disassembly of all 7 bodies (dis_ra.txt) — matches the lane's listings; implementation fetched from 78f77cd with SHA-256 verification; dead-walk proof §3; disclosures judged §4; naming grep + test audit §5; dedupe spot-check §6.
- DELIVERABLE COMPLETE: 7/7 PASS, no blockers; modelled elements = D-SL5-1 and D-SL5-2 only, both NON-BLOCKING with reasons above.
