# S2-RA-61 STATUS — re-audit of VV-45 fix on hkclass.cpp (chunk ledger-G111)

Started: 2026-12-07 18:59 JST. Role: re-audit JUDGE (never modify port code, never flip ledger).
Target: commit 0461700 on branch nextwave-b020-draft in ~/workspace/openfallout3/vv-45/clone (parent 38dfa1a).
Canon: ~/workspace/openfallout3/f3_decomp/src/havok/common/base/reflection/hkclass.cpp (read-only).
Fix file: crates/fo3_physics/src/b020_havok_class.rs (+ tests in b020_havok_tests.rs).

## VERDICTS (final)
- G111:6  InitBitOffset — PASS (merge-queue for flip)
- G111:22 get member value — PASS (merge-queue for flip)
- G111:23 WriteToStream — fixed elements PASS; row NOT flippable — (c) HOLD remains on parent-class recursion (see below)
- G111:24 ComputeSignature — PASS (merge-queue for flip)
- G111:25 hkVariant SetData — PASS (merge-queue for flip)
- The FILE does NOT complete: row 23's hold remains.

## Element evidence

### G111:6 (canon hkclass.cpp InitBitOffset body)
- Canon: m_offset=0; ONE lookup call, result stored in the member-descriptor field; if present, m_offset = baseOffset + descriptor bit offset.
- Fixed code (init_bit_offset): offset=0; `let descriptor = lookup(name);` exactly once; returns (offset, descriptor) — descriptor store side effect restored as the returned stored descriptor; conditional add identical. PASS.

### G111:22 (canon get-member-value body, lines 930-968 region)
- Canon: resolver ONE call; result.value != 0 → early return. Type 0x14: class-descriptor getter ONE call; assignments in order output type=0x14 → output data=input data → output descriptor=d. Type 0x18: enum-descriptor getter ONE call; signed read ONE call; assignments enumValue → descriptor → type=0x18. Fallback: output SetData(data, v{type}), its result returned.
- Fixed code (get_member_value): resolve() once + early return; 0x14 path: class_descriptor() once, then *out_type=0x14, *out_data=data_token, *out_descriptor=descriptor in canon order (the previously missing output->data assignment is present); 0x18 path: enum_descriptor() once, read_signed() once, assignments out_enum_value → out_descriptor → out_type in canon order; fallback seam returns its result. PASS.

### G111:24 (canon ComputeSignature body, lines 537-552 region)
- SIGNATURE_LOCAL = 1 independently verified by this lane: canon staging text f3_decomp/src/f3staging/f3blk_00920000_od.cpp:3197 shows `enum SignatureFlags { SIGNATURE_LOCAL = 1 };` inside class hkClass (3 sibling staging blocks agree). VV-45's citation is correct; not a hold.
- Canon: crc constructed with 0; recurse = !(flags & SIGNATURE_LOCAL); loop: write class, if !recurse break, parent getter ONE call per step; return finish getter ONE call's value.
- Fixed code (compute_class_signature): crc starts 0; recurse = (flags & 1 == 0); write_to_crc per step; parent_of called exactly once per step; crc_finish called exactly once and its value returned. PASS.

### G111:25 (canon hkVariant SetData body, lines 576-587 region)
- Canon: type-info lookup ONE call; (unsigned short)elementCount <= 0x40 gate; m_type = type assigned BEFORE the copy; copy is a memcpy into the fixed 0x40-byte m_data buffer — bytes past the copied count keep prior contents (in-place overwrite semantics); else return 1 with no side effects.
- Fixed code (variant_set_data): lookup_type once; element_count is a u16 field so the <= 0x40 comparison matches the canon unsigned-short cast; type_token assigned before the copy; copy resizes-with-zero ONLY if the buffer is shorter than count, then copy_from_slice into data[..count] in place — trailing bytes preserved. Else branch returns 1 untouched. PASS.

### G111:23 (canon WriteToStream body, lines 467-525 region) — FIXED elements PASS, HOLD confirmed
Fixed elements verified:
- Archive init FIRST: fixed code's first statement is archive.init(false); canon's first call is the archive-init with SmallFlag(false) (swap=false). ✓ (test RecordingArchive asserts log[0] == "init:false".)
- Doubled width lookup removed: exactly ONE lookup_type(subtype) call in the 0x18/0x1f branch. ✓
- Flags XOR arithmetic: fixed code computes `(flags as u32 ^ (width as u32 * 8)) as u16` — canon computes typeWidth*8 in int arithmetic and truncates on assignment to the unsigned-short flags field. Match (no u16 wrap/panic divergence). ✓
- Remaining sequence (interface count, per-enum writes then enum count, alt-type 0x400 block, class-enum write, name/type/subtype/altType-if-nonzero/arraySize/flags order, member count, finish) matches canon as VV-45 recorded. ✓

HOLD element — confirmed exactly the parent-class recursion:
- Canon body: when the member's class is present and the member's ORIGINAL type != 0x14 and ORIGINAL subtype != 0x14, canon obtains the member's class, then in a loop runs the FULL WriteToStream recursively on that class, then follows THAT class's parent getter, repeating until null. The recursive output is the full serialization (init, counts, members, finish) of each ancestor class in chain order.
- Fixed code: the guard condition matches (class_token present, original member_type/subtype != 0x14), but the body iterates a precomputed `parent_chain: Vec<u32>` token list and calls the `write_parent_class` seam per token. That seam has no implementation that performs the recursive serialization (the trait method is a seam; the test double only records tokens), and the token list's provenance/order is not produced by the canon parent-getter walk inside this function.
- Therefore row 23 is NOT flippable until the recursion is implemented (seam replaced by a real recursive WriteToStream over the member's class + parent-getter chain). VV-45's (b)-fixed-in-part + (c) hold disposition is CORRECT.

## Test record (this lane, VM)
- Command: cargo test -p fo3_physics --lib b020 in ~/workspace/openfallout3/vv-45/clone, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/ra-61/target (deleted after the run).
- Note: the first two foreground attempts were killed by service restarts/SIGTERM (infrastructure, not test failures); the run was completed via a background exec writing ra-61/test.log.
- Result: 10 passed / 0 failed (b020 filter; 40 filtered out — consistent with VV-45's 50/50 full-crate claim). 11 warnings, all pre-existing in untouched files. EXIT:0. Log: ~/workspace/openfallout3/ra-61/test.log.

## Notes
- No port code modified by this lane; no ledger flip performed.
- Rows 6/22/24/25 → merge-queue for their flips. Row 23 stays held; hkclass.cpp does not complete.
