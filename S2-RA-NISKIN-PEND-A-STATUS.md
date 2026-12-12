# S2-RA-NISKIN-PEND-A STATUS — fresh FULL re-audit, FIRST HALF of NISKIN UNPROVEN rows (VM, read-only)

Lane: S2-RA-NISKIN-PEND-A. No commits, no ledger edits, no builds/tests.
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 (verified this lane). All disassembly by capstone (scratch: step2-scratch-ra-niskin-pend-a/cap*.py/.txt).
Port audited (whole-file context): step2-scratch-ra-niskin-full/skin_partition.rs (the w29 @ 7d2e099 copy certified in S2-RA-NISKIN-FULL).
Source of enumeration: S2-RA-NISKIN-FULL-STATUS.md §(c) UNPROVEN — 8 rows in listed order:
1.00840280 2.00851500 3.0084dcb0 4.0084f370 5.006ce510 6.0083a420 7.0084b5c0 8.0084ba30
Sibling PEND-B takes rows 5–8.

## MY SCOPE — rows 1–4 (exact set, stated BEFORE auditing)
1. **00840280** — ledger-G069.tsv (audit/chunks/ledger-G069.tsv) line 209, VA 0x00840280 — skin_partition_shared_data, niskinpartition.cpp
2. **00851500** — ledger-G069.tsv line 293, VA 0x00851500 — TransformHolderObject::init_from_data (canon MyCls::InitFromData), niskinpartition.cpp
3. **0084dcb0** — ledger-G069.tsv line 257, VA 0x0084dcb0 — WeightedPairArray::set_size (canon FUN_00a826b0), niskinpartition.cpp
4. **0084f370** — ledger-G069.tsv line 271, VA 0x0084f370 — SkinPartitionSet::save_binary (canon SaverA83C::FUN_00a83ce0), niskinpartition.cpp

## Verdicts

### 1. 00840280 — FAIL (MISMATCH; overturns FULL's UNPROVEN — the missing initializer was located in the binary)
Binary: `mov eax, 0x0108f468; ret` — sole element is returning that address, so the row stands or falls on what lives there. FULL left it UNPROVEN because 0x0108f468 is in .data's BSS tail (verified again: .data VA 0xf46000, raw end 0x106c800 < 0x108f468, no file bytes) and no initializer was found. This lane found it:
- Static initializer at 0xd00310 (its address is stored in the CRT initializer pointer table at file offset 0x9a5d60): `push 0x108f41c; push 0xe23198; mov ecx, 0x108f468; call 0x7bb010; ret`.
- Ctor 0x7bb010 in full: `[this] = arg1; [this+4] = arg2; ret 8` — a 2-dword record.
- arg1 = 0xe23198 = the string "NiDirectionalLight" (read from .data image); arg2 = 0x108f41c, itself a record initialized at 0xd00240 with name 0xe22814 = "NiLight" and parent 0x108f380.
So the returned object is an 8-byte RTTI-style record { name = "NiDirectionalLight", parent = &NiLight record }, runtime-initialized before main. Canon callers also dereference it (0x84035c loads dword [0x108f468], the name pointer) in addition to address-identity comparisons (0xae3198, 0xb1fe7b).
Port: `SkinPartitionSharedData` is a zero-sized struct (`_private: [u8; 0]`) and `skin_partition_shared_data()` returns its static — it carries neither the name pointer nor the parent pointer.
**Differing element (proven): the returned record's contents — name "NiDirectionalLight" @+0 and parent-record pointer @+4. The port matches only the stable-address aspect.**

### 2. 00851500 — PENDING (UNPROVEN, element narrowed and now binary-proven in itself)
Binary trace of 0x851500 (thiscall, ret 0x10): call 0x825800 (base ctor); `[this] = 0xe23e1c` (vtable); `[this+8] = 0`; `rep movsd` 13 dwords from arg3 to this+0xc; `[this+0x44] = arg1`; `[this+0x40] = arg2`; call 0x851400(this, arg4); return this.
Port `init_from_data` matches every one of the body's own stores in order and argument mapping (cleared_field=0 ↔ +8, payload copy ↔ +0xc, stored_second ↔ +0x40, stored_first ↔ +0x44, post_init_argument recording ↔ the 0x851400 call, per the FULL lane's seam judgement).
The base callee is now fully disassembled (0x825800): `[this] = 0xdb7764` (transient vtable), **`[this+4] = 0`**, `call [IAT 0xd9b068]` = KERNEL32 InterlockedIncrement with the pushed address **0x108ed80** (a global dword counter), then `[this] = 0xe2087c`.
**Unproven element (named): the base construction's effect on the +4 word and the global counter.** Canon resets the +4 word (the base class's refcount field) to 0 and increments the global dword at 0x108ed80 on every init_from_data. The port's TransformHolderObject has no +4/refcount field at all and no global counter anywhere in the file, and init_from_data performs neither action. Whether the port's abstraction is trace-equivalent — in particular on re-initialization of an already-used object, where canon's +4 reset is observable — cannot be proven from the evidence available. Stays pending; NOT a PASS.

### 3. 0084dcb0 — FAIL (MISMATCH; two elements proven different from the binary trace itself)
Binary trace of 0x84dcb0 (this layout: +0 buffer ptr, +4 item_count, +8 buffer_capacity; arg n at [esp+8]):
- if n == [this+4] return;
- if n > 0: p = NiMalloc (0x89e810) of n*8 bytes; loop i = 0 while i < **[this+8] (capacity)** copies the 8-byte pair src[i]→dst[i] — the loop bound is the capacity alone, with **no min against n**;
- else p = 0;
- NiFree (0x89e890, null-safe) of old buffer; [this] = p; [this+4] = n; **no store to [this+8] anywhere in the function** (decomp body in f3_decomp niskinpartition.cpp:327–361 is identical, and no other body in that TU writes this shell's m_uiBufferCapacity).
Port `WeightedPairArray::set_size` (skin_partition.rs:1018): early-out ✓, fresh buffer of n ✓, NiFree-equivalent drop ✓, item_count = n ✓ — but:
**Differing element (i), copy count:** port copies `min(old_capacity, new_count)` pairs; canon copies exactly old_capacity pairs regardless of n.
**Differing element (ii), post-call capacity:** canon leaves the capacity field at its previous value; the port's effective capacity (buffer.len(), exposed as `buffer_capacity()`) becomes new_count. Even under the capacity==item_count invariant FULL could not prove, a second call's copy bound therefore diverges (canon re-uses the stale capacity, the port uses the new length). The FULL lane's invariant question is moot: the traces differ as written.

### 4. 0084f370 — PASS (fresh binary proof settles FULL's UNPROVEN)
Binary trace of 0x84f370 (thiscall, stream arg, ret 4):
- `push stream; call 0x78c030` — the base-class call. **0x78c030 is a single `ret 4`: a no-op stub.** The base call writes nothing; this is the evidence FULL lacked (the decomp body FUN_00a89af0 is outside the TU, but the binary callee is decisive).
- Count write: stream object = [stream_arg+0x250]; call [stream_vtable+0xc] with (stream, &count at this+8, size 4, 1) and the returned byte count is added to [stream+4] — a 4-byte write of the u32 count at this+8.
- Loop i = 0..count−1: call 0x84e700 (PartitionSave::WriteToStream, ledger-G069 line 266, already 合格) with ecx = element base [this+0xc] + i*0x2c and the stream arg, in index order.
Port `SkinPartitionSet::save_binary` (skin_partition.rs:1823): `write_u32(partitions.len())` then `partition.write_to_stream(writer)` for each partition in order — and, exactly as canon's no-op base call requires, it has NO base-call element (contrast the load side, where the FULL record noted a recording seam; none is needed here because the canon base body is empty). Every element proven from the binary. No unproven/modelled/disclosed marker attaches to this row.
Flip-eligible on the standing build/test evidence cited in S2-RA-NISKIN-FULL (S2-BATCH-3 PASS at w29 @ 7d2e099), not re-litigated here.

## Summary
PASS 1 (0084f370) / FAIL-MISMATCH 2 (00840280, 0084dcb0) / PENDING-UNPROVEN 1 (00851500, element named above).
No totals in STEP2-STATUS.md were changed by this lane; no ledger edits, no commits.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-niskin-pend-a/ (cap.py/cap.txt full disassembly, cap2–cap6.py xref/initializer probes).
