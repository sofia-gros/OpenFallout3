# S2-RA-R4-D — VM re-audit, READ-ONLY — COMPLETE

Subject: commit 658110e751062c8df2484a96429f2fe8eca7f412 on branch port/s2-w86 (PC worktree A:\Project\openfo3-s2-w86), base d4a0025. One file, crates/fo3_nif/src/bhk_runtime_dtors.rs, +567/-0.
Rows: G051:126 bhkLimitedHingeConstraint, G058:15 bhkRigidBodyT (repair round 4 slice R4-D, closing the 13-row bhk set).
Verdicts: **G051:126 PASS / G058:15 PASS**. No FAIL, no diverging element in any defined input class.

## Provenance / integrity (own checks)
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe). All disassembly below is my own objdump (intel) run, saved in step2-scratch-ra-r4d/dis_*.txt.
- PC ls-tree at 658110e: blob 156e88838e018997b7bfc8b18d379bf5c2addcc8. File fetched by scp (inline quoted options, explicit project path only); its LF-normalised content hashes to exactly 156e8883… (working copy is CRLF, git blob is LF — that is the whole difference). git diff --numstat d4a0025..658110e = 567 insertions / 0 deletions, 1 file.
- Append-only / R4-A/B/C byte-identity: the first 55,684 bytes of the 658110e file hash to blob 85cf032e6982fa913bf2a3397517f298b0e9a7c0 = the ls-tree blob at base d4a0025. So every pre-existing byte (all R4-A/R4-B/R4-C code) is byte-identical to base; the R4-D code is a pure 567-line tail append.
- Note (one line, per lane brief): one PC git-diff pipeline above returned a nonzero exit from a findstr count of zero deletion lines — project output flag, data only; the count itself (0 deletions) is the append-only evidence. Continued.

## Canon identities (my own RTTI walk: vtable−4 → COL → TD+8 name)
- 0xe3443c → COL 0xee2554 → TD 0xf7a1f4 → `.?AVbhkLimitedHingeConstraint@@` ✓
- 0xe36b44 → COL 0xee3c54 → TD 0xf7b180 → `.?AVbhkRigidBodyT@@` ✓
- Base 0x8fbad0 resets [this]=0xe1c304 → COL 0xed7a2c → `.?AVbhkConstraint@@` ✓ (bhkConstraint)
- Base 0x900710 resets [this]=0xdce6ec → COL 0xec677c → `.?AVbhkRigidBody@@` ✓ (bhkRigidBody; its own body also lea [esi+0x14]→0x5e3010, calls 0x8f7ef0, sub [0x10f321c],1, calls 0x5e4e20/0x90ac60 — hook-only here, as specified)

## G051:126 bhkLimitedHingeConstraint — PASS (element-by-element)
Canon body 0x0091c110 (my disassembly):
1. SEH prologue (handler 0xc70a08, cookie 0x106ab70) — frame only.
2. `mov [esi],0xe3443c` at 0x91c138 — vtable reset ✓. Port: destroy_bhk_limited_hinge_constraint → destroy_havok_shape with own_vtable = BHK_LIMITED_HINGE_CONSTRAINT_TABLE_WORD = 0xe3443c, assignment `state.vtable = tables.own_vtable` first ✓.
3. `call 0x8f7ef0` at 0x91c146 — shared teardown. My disasm of 0x8f7ef0: `cmp [esi+0x8],0 / je` skip; gated: `mov eax,[esi]; mov edx,[eax+0x8c]; push 0; call edx`; then re-read `mov eax,[esi]; mov edx,[eax+0xa4]; push 1; mov ecx,esi; call edx` unconditional ✓. Port: teardown_havok_shape_members — gated_release(state,0) iff member_ptr_0x08 non-null, then final_release(state,1) unconditional (shared R4-A code, byte-identical to base) ✓.
4. `sub dword [0x10f3340],1` at 0x91c14b — PLAIN wrapping dword decrement, after teardown, before base ✓. Port: decrement hook after teardown_havok_shape_members, before base_destroy; shared decrement_bhk_instance_counter is `wrapping_sub(1)` on &mut u32 ✓.
5. `call 0x8fbad0` at 0x91c15c (ecx=esi) — bhkConstraint base (identity above) ✓. Port: base_destroy hook last ✓.
6. SEH epilogue, ret.
Deleting wrapper 0x8fa320 (my disasm): `call 0x91c110; test byte [esp+8],1; je done; push 0x10; push esi; call 0x89ec10` — fixed extent 0x10 via the fixed free entry ✓. Port: BHK_LIMITED_HINGE_CONSTRAINT_EXTENT = 0x10 const, free rides on the wrapper per the family precedent; the const is pinned by the consts test ✓.

## G058:15 bhkRigidBodyT — PASS (element-by-element vs the derived step list)
Canon body 0x009255d0 (my disassembly):
1. SEH prologue (handler 0xc74e58) — frame only.
2. `mov [esi],0xe36b44` at 0x9255f8 ✓. Port: `state.vtable = BHK_RIGID_BODY_T_TABLE_WORD (0xe36b44)` as step 1 of destroy_bhk_rigid_body_t ✓.
3. `call 0x8ff270` at 0x925606. My disasm of 0x8ff270:
   - (3a) `lea ecx,[esi+0x14]` at 0x8ff273 then `call 0x5e3010` — the argument is the ADDRESS of the +0x14 sub-object, NOT the loaded value at +0x14 (no `mov ecx,[esi+0x14]` anywhere) ✓✓. Port: teardown_rigid_body_members computes `member_address = (state as *mut u8).wrapping_add(BHK_RIGID_BODY_T_MEMBER_OFFSET = 0x14)` and passes that pointer to the member_teardown hook; it never loads/dereferences the word at +0x14 and never folds it into member_ptr_0x08 ✓.
   - (3b) `mov ecx,esi; pop esi; jmp 0x8f7ef0` at 0x8ff27b–0x8ff27e — TAIL JUMP into the shared teardown (gate +0x8c arg 0 iff [+0x08]≠0, then +0xa4 arg 1 unconditional; verified in my 0x8f7ef0 disasm above) ✓. Port: member_teardown first, then teardown_havok_shape_members, inside teardown_rigid_body_members ✓.
4. `sub dword [0x10f33b0],1` at 0x92560b — in the BODY (not in 0x8ff270, whose bytes contain no counter access), positioned AFTER the whole variant teardown returns and BEFORE the base call; plain wrapping dword ✓. Port: decrement hook runs after teardown_rigid_body_members returns, before base_destroy hook; &mut u32 wrapping_sub ✓ — position matches exactly.
5. `call 0x900710` at 0x92561c — bhkRigidBody base (identity above) ✓. Port: base_destroy hook last ✓.
6. SEH epilogue, ret.
Deleting wrapper 0x925660 (my disasm, full): `push esi; mov esi,ecx; call 0x9255d0` (body FIRST) → `test byte [esp+8],1; je done` (flag&1 test FIRST) → `test esi,esi; je done` (null-this test SECOND) → `movzx eax, byte [esi-0x1]` → `mov ecx,esi; sub ecx,eax` (this − header_byte) → `push ecx; mov ecx,0x1090a78; call 0x86ba60` → returns esi in eax, ret 4. Test order flag-then-null, movzx zero-extension, and the subtraction are all exactly as the task stated ✓. My disasm of 0x86ba60 confirms a manager-object free entry (ret 4, manager in ecx).

### Header-byte model — judged WITHIN the UB carve-out; every DEFINED trace matches
Port destroy_bhk_rigid_body_t_deleting: dedicated entry; if state non-null { run body; if flag&1 { manager_free(state − alloc_header_byte, alloc_header_byte as u8) } }; returns state.
- Defined traces (non-null this): body → flag&1 gate → free(this − header_byte) with the byte itself passed to the manager-free hook — identical order, values and gating to canon (canon's intervening null test is vacuous for non-null this). Header byte is caller-supplied u8, matching canon's u8 read at [this−1] in width and position (outside the object extent; the model never claims it as an object field) ✓.
- Null this: canon calls the body BEFORE its null gate, and the body stores through [this] unconditionally — null-this into the wrapper is canon UB with no defined result, hence outside the 100% match target under the owner's UB exclusion (same treatment the implementer disclosed). The model skipping the body for null and guaranteeing only the free-side gate (no free for null) therefore diverges on NO defined trace. Treatment accepted.
- Also modelled correctly: wrapper returns this (canon returns esi) ✓; flag tested as &1 on the flag word ✓.

## Width audit (Window 60 gate) — PASS
- +0x14: address-taken sub-object only. Port computes base+0x14 as a raw pointer, passes it to the hook, never dereferences it, and keeps it strictly separate from member_ptr_0x08 (the +0x08 gate word, only null-tested in the shared teardown, never dereferenced, never written) ✓.
- [this−1]: u8 (alloc_header_byte: u8; wrapping_sub(byte as usize)), explicitly outside the object extent; read only in the wrapper model under flag&1 + non-null ✓.
- Counters: &mut u32, plain wrapping_sub(1) (not interlocked, not saturating) for both classes ✓.
- Table words: usize consts 0xe3443c / 0xe36b44, written at +0x00 before any other effect in both destroy fns ✓.
- reserved_0x04 / reserved_0x0c regions: neither new destroy fn touches them; tests assert them unchanged ✓.

## Tests (10 new, in appended mod s2_r4d_bhk_dtor_tests) — PASS as trace pins
Counted 10 #[test] in the append (implementer reported PC run 166 passed / 0 failed = base 156 + 10; re-running tests is the implementer's record, not re-run by this read-only lane):
- Hinge ×3: full order (gated flag=0 → final flag=1 → counter → base, table e3443c pinned at every event); gate-off ([+0x08]=null skips only gated); empty/wrap (counter 0→u32::MAX, final release still runs).
- RigidBodyT ×3: member-call-before-teardown order in all three variants (full / null-member / empty-wrap). The member event records (received_address − owner_base) = offset 0x14 — this genuinely distinguishes address-of from loaded-value, because the live state's +0x08 member word is an unrelated stack pointer in these tests. Counter event sits after final_release and before base in every variant ✓.
- Wrapper ×3 (+1 looped): header bytes 0x10 and 0x24 both produce manager_free with header=byte and base_delta=byte (this − header) AFTER the full body event sequence, and the wrapper returns this; flag-off runs the body with no free; null-this with flag&1 produces no events, no free, counter untouched, returns null.
- Consts ×1: hinge extent 0x10 + table word 0xe3443c, rigid table word 0xe36b44, member offset 0x14, and no fixed extent const for RigidBodyT.

## Naming grep — CLEAN
No FUN_ / DAT_ / Cls_ / GlobalObjectO2 / ??-mangled names anywhere in the 567-line append.

## Final verdicts
- G051:126 bhkLimitedHingeConstraint — **PASS**
- G058:15 bhkRigidBodyT — **PASS**
R4-D closes the 13-row bhk set with no element diverging from the binary in any defined input class. Read-only lane: no code or ledger edits made; files written are this status file and step2-scratch-ra-r4d/ (own disassembly, fetched diff/file copies, appended-section extraction).
