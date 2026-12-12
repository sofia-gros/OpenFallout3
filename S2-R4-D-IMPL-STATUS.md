# S2-R4-D-IMPL — STATUS: COMPLETE
Lane: S2-R4-D-IMPL (PC implementation). Scope: exactly 2 rows R4-D:
1. bhkLimitedHingeConstraint dtor (0x0091c110, ledger-G051.tsv line 126)
2. bhkRigidBodyT dtor (0x009255d0, ledger-G058.tsv line 15)
Worktree: A:\Project\openfo3-s2-w86, branch port/s2-w86, base d4a0025 (R4-C tip). Local commits only, NO PUSH.
Exe: MD5 cca1519163124089e768cfe336c416a5 (re-verified by this lane).
Placement: APPEND to crates/fo3_nif/src/bhk_runtime_dtors.rs (R4-A/R4-B/R4-C byte-identical).
Baseline: fo3_nif 156 passed / 0 failed at d4a0025 (R4-C reference).

## Progress
- [x] Status file created (early-status rule)
- [x] Binary re-derivation (own objdump + own RTTI run, below)
- [x] bhkRigidBodyT full step list derived BEFORE coding (below)
- [x] Slot-width table (below, BEFORE coding)
- [x] Expected test count stated BEFORE running (below)
- [x] Worktree created / base verified (A:\Project\openfo3-s2-w86, local clone from openfo3-s2-w85, origin re-pointed, identity set, branch port/s2-w86 from d4a0025, clean; HEAD d4a00257cdcef6ea4721014f7a76e64260677e58)

## Model decisions for bhkRigidBodyT (from the binary, BEFORE coding)
- The +0x14 member: 0x8ff270 takes the ADDRESS of the +0x14 sub-object (lea), it does not load the word at +0x14. The shared BhkShapeRuntimeState models offsets only up to +0x14 (exclusive), so the variant destroy passes the member-teardown hook a pointer computed as object base + canon offset 0x14, labelled by that offset; the model never dereferences it (the callee's internal list teardown is the hook's business). This is stated, not silently folded into member_ptr_0x08 (a different field, the +0x08 gate word).
- Header byte: modelled EXPLICITLY in a dedicated deleting-wrapper function for bhkRigidBodyT: it runs the body first, then, only when flag&1 and this != null, reads the caller-supplied header byte (the byte at [this-1]) and calls the manager-free hook with allocation base = this - header_byte and the header byte itself. Canon calls the body before its null gate, so a null this into the wrapper is canon UB (body stores through [this]); the model skips the body for null this and only guarantees the free-side gate — named here per the UB exclusion.
- bhkLimitedHingeConstraint uses the existing parameterised destroy_havok_shape unchanged (uniform shape).

## Expected test count (stated BEFORE running)
Baseline: fo3_nif 156 passed / 0 failed at d4a0025.
New tests planned: 10 — hinge x3 (full-order, gate-off, empty/wrap); rigid body x3 (full-order with member-call BEFORE gated/final releases, gate-off with member call still first, empty/wrap); deleting wrapper x3 (flag&1 frees at this-header_byte for two distinct header values 0x10/0x24, flag&1 clear runs body with no free, null this with flag&1 produces no free); consts x1 (hinge table word + extent 0x10, rigid body table word, no fixed extent: header/manager model consts).
Expected final = 156 + 10 = **166 passed / 0 failed**.
- [x] Implementation written (pure append, +567/-0, SHA-verified transfer 53e8c4ab...)
- [x] Tests run on PC (private CARGO_TARGET_DIR A:\tmp\cargo-s2-w86-target, deleted after)
- [x] Commit (local only, NO PUSH): 658110e on port/s2-w86

## Binary verification verdict (own work, step2-scratch-r4d-impl/disasm_*.txt; RTTI via rtti_wrap.py re-run)
Both bodies CONFIRM prep + corrected ledger traces. NO deviations found so far.
- bhkLimitedHingeConstraint 0x91c110: SEH; [this]=0xe3443c (COL->TD .?AVbhkLimitedHingeConstraint@@ own run); call 0x8f7ef0; sub dword [0x10f3340],1 plain; call 0x8fbad0; SEH epilogue; ret. Base 0x8fbad0 own disasm: [this]=0xe1c304 -> TD .?AVbhkConstraint@@ = bhkConstraint dtor (its own body: call 0x8f7ef0, sub [0x10f31f8], call 0x8f7ff0 — hook only here). Deleting wrapper 0x8fa320 own disasm: call body; test flag,1; push 0x10, push this, call 0x89ec10. Extent 0x10.
- Shared teardown 0x8f7ef0 (prep disasm re-read + R4-A/C own): IF([this+0x08]!=0) CALL [current table+0x8c](0); then re-read table, CALL [table+0xa4](1) unconditional.

## bhkRigidBodyT FULL ordered step list (derived from own disassembly BEFORE coding)
Body 0x9255d0:
1. SEH prologue (push -1 / handler 0xc74e58 / fs:0 chain / cookie 0x106ab70) — frame only, no modelled effect.
2. ASN [this] = 0xe36b44 (vtable reset; own RTTI run: COL->TD .?AVbhkRigidBodyT@@).
3. CALL 0x8ff270 (rigid-body variant teardown, thiscall this=this):
   3a. lea ecx,[this+0x14]; CALL 0x5e3010 — the member at +0x14 is passed AS the this-argument (address of the +0x14 sub-object, not its loaded value). 0x5e3010 own disasm: linked-list teardown over that sub-object ([member+0x04] chain etc.) — hook only here.
   3b. mov ecx,this; pop esi; JMP 0x8f7ef0 (TAIL-JUMP, not a call — control returns directly to the body at step 4): IF([this+0x08]!=0) CALL [current table+0x8c](0); then CALL [table+0xa4](1) unconditional.
4. ASN sub dword [0x10f33b0],1 — plain (not interlocked) counter decrement. POSITION: AFTER the entire variant teardown (i.e. after both the +0x14 member call AND the tail-jumped shared teardown have completed), BEFORE the base call. The counter decrement is NOT inside 0x8ff270.
5. CALL 0x900710 (base: own disasm resets [this]=0xdce6ec -> TD .?AVbhkRigidBody@@ = bhkRigidBody dtor; its own body also calls 0x5e3010 on its +0x14 and 0x8f7ef0 — hook only here).
6. SEH epilogue; ret.
Deleting wrapper 0x925660 (own disasm, VARIABLE-SIZE):
- call body 0x9255d0; test flag byte [esp+8],1; je done (flag&1 gate).
- test this,0 / test esi,esi; je done (null-this gate — wrapper only; body has no such gate).
- movzx eax, byte [this-0x01] (allocation-header size byte at [this-1], zero-extended).
- ecx = this - eax (allocation base pointer); push ecx; ecx = 0x1090a78 (memory manager); CALL 0x86ba60 (manager free entry; own disasm: manager-object free, ret 4).
- return this in eax.
Header-byte treatment (model decision): the wrapper is the caller's shape per family precedent, BUT the [this-1] byte read is explicitly modelled (not dropped): a dedicated deleting-wrapper function reads a caller-supplied header byte via hook/state and emits a variable-size free event carrying (header_byte, base_offset = this - header_byte, manager identity), gated on flag&1 AND this != null. Tests pin gate-off, null-this, and two distinct header-byte values.

## Slot-width table (BEFORE coding; shared state is R4-A BhkShapeRuntimeState, reused unchanged — verify on PC before coding)
| offset | canon width | port field | port width | neighbour / notes |
|---|---|---|---|---|
| +0x00 | u32 table word | vtable | usize | reset to own class word before any other effect; neighbour +0x04 |
| +0x04..+0x08 | u32 unmodelled | reserved_0x04: [u8;4] | bytes | never read/written by either body / shared teardown / variant helper (0x8ff270 reads only +0x14 address and +0x08 via tail) |
| +0x08 | ptr (dword) | member_ptr_0x08 | *mut u8 | gate word of shared teardown: only null-tested; neighbours +0x04/+0x0c |
| +0x0c..+0x14 | 8 bytes unmodelled | reserved_0x0c: [u8;8] | bytes | never read/written (but +0x14 is the next field) |
| +0x14 | sub-object (address taken) | member_0x14 (address-of passed to member-teardown hook) | modelled as distinct hook event carrying offset 0x14 | 0x8ff270 does lea ecx,[this+0x14] — the ADDRESS is the argument, the value at +0x14 is NOT loaded by 0x8ff270 (0x5e3010 internally reads [member+0x00]/[member+0x04]); neighbours +0x10 (in reserved) / +0x18. State struct must be extended or the hook receives (state, offset) — follow existing code on PC; do NOT silently reuse member_ptr_0x08 |
| -0x01 (i.e. [this-1]) | u8 allocation-header size byte | header byte supplied to deleting-wrapper model | u8 | OUTSIDE the object extent (precedes +0x00); read only by wrapper 0x925660, only when flag&1 and this!=null; free base = this - header_byte |
Virtual slots (current table word, re-read per call): +0x8c arg0 gated on +0x08 member != null; +0xa4 arg1 unconditional.
| class | own table word | counter global (canon dword) | port counter | base call | extent |
|---|---|---|---|---|---|
| bhkLimitedHingeConstraint | 0xe3443c | 0x10f3340 | &mut u32, plain wrapping decrement via counter hook | 0x8fbad0 bhkConstraint (hook) | 0x10 fixed (wrapper 0x8fa320 via 0x89ec10) |
| bhkRigidBodyT | 0xe36b44 | 0x10f33b0 | same | 0x900710 bhkRigidBody (hook) | VARIABLE — no fixed extent const; wrapper 0x925660 header-byte free via 0x86ba60, manager 0x1090a78 |
Counters: PLAIN dword wrapping decrements, position after teardown, before base.
UB entry states (outside match target, named not guarded): null this into either BODY (canon stores through [this] unconditionally; only the RigidBodyT WRAPPER null-gates); table word not pointing at a real table; for RigidBodyT wrapper, a header byte larger than the allocation (canon computes this-size unchecked).

## Deviations prep/ledger vs binary
NONE so far.

## Tests
PC run (private CARGO_TARGET_DIR, cargo test -p fo3_nif): **166 passed / 0 failed** (lib) + doc-tests 0 — exactly baseline 156 + 10 new as predicted. All 10 new tests name-verified ok in the log (s2_r4d_bhk_dtor_tests). Cleanup: private target dir + PC log deleted (verified). PC free space after cleanup: A: 96.1 GB / C: 32.2 GB (both above the 30 GB floor).
Commit: 658110e on port/s2-w86 over d4a0025; 1 file, +567. Tree clean after commit.
