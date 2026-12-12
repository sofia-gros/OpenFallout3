# S2-RA-19 STATUS — independent re-audit lane RA-19 (judge ≠ implementer)

- Scope: the 8 rows VV-20 fixed in canon file src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp (ledger-G072), final form = commit e21edfe in clone ~/workspace/openfallout3/vm-drafts/vv-20, port file crates/fo3_gamebryo_core/src/b057_strip_data.rs.
- Method: for each row I read the canon body in f3_decomp/src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp and the ledger-G072 canon trace, built the element-v1 trace (condition evaluation + order, iteration count/order, assignment/computation/call order, side effects, constants, field offsets), and compared element by element against the port code at e21edfe (read directly from the vv-20 clone working tree, HEAD verified = e21edfe).
- RA-19 did not implement any of the judged code. No ledger edits, no flips, no push.
- Owner pre-authorization (2026-12-07 14:57 JST) noted; no execution-risk flag was encountered in this lane's tool output.

## Per-row element-v1 traces and verdicts

### 1. 00ac46e0 — ctor (canon FUN_00c24c90) — PASS
- Canon elements: base-class ctor runs first (base row 0085a380, different file, out of scope); member-initializer list in order m70(+0x70, int)=0, m74(+0x74, int)=0, m78(+0x78, short)=0; ctor body: m7a(+0x7a, short)=0. No other assignments.
- Port (new_strip_data): StripData::default() then explicit assignments in order v70=0, v74=0, v78=0, v7a=0. Field widths match canon (v70/v74 u32 = 4 bytes, v78/v7a u16 = 2 bytes); signedness differs (u32/u16 vs int/short) but the only value ever assigned is 0, so the stored bits are identical. The four fields exist (the pre-fix draft had none of them).
- Verdict: PASS — every canon element (4 zero assignments, order, offsets, widths) has an identical port counterpart.

### 2. 00ac5340 — ResetEntry (canon FUN_00c25d40) — PASS
- Canon elements: entry = table(+0x7c)[index]; fill f = *(u16*)(this+0x80) (m_uiFilterValue, the stream-loaded field). Assignment order: unk04=0; unk06=0; unk10=f; unk1c=kNegMax.f (bit pattern 0xff7fffff = −FLT_MAX); unk14=−1; unk18=0; unk0c=f; unk08=f.
- Port (reset_entry): f = d.f80 as u32, where f80 is exactly the +0x80 field the port stream loader (load_strip) stores from the stream — same source field as canon, not the never-written filter_value alias (that was the pre-fix defect). Order: v04=0; v06=0; v10=f; v1c=−f32::MAX (bits 0xff7fffff, identical to kNegMax); v14=−1; v18=0; v0c=f; v08=f. Exact 1:1 match of all 8 assignments, order, source, and constants.
- Verdict: PASS.

### 3. 00ac5420 — GetInnerValue (canon FUN_00c25e20) — PASS
- Canon elements: base = *(ptr*)(this+0x7c); inner = (S84*)base[outer].p; RET inner[inner_idx].v, where S84_25e20 layout = char _0[124] then float v at +0x7c, record stride 0x84 (124+4+4 pad). Effective read offset = inner_idx*0x84 + 0x7c, f32.
- Port (inner_value): operates on the outer entry's data bytes (the port representation of base[outer].p); off = inner*0x84 + 0x7c; f32 LE read. Identical offset arithmetic, stride, width.
- Verdict: PASS.

### 4. 00ac5440 — accessor (canon FUN_00c25e40) — PASS
- Canon elements: RET (*(Outer**)(this+0x7c))[a].p[b].v, where the inner record layout = char _0[0x80] then float v at +0x80, stride 0x84. Effective read offset = b*0x84 + 0x80, f32. This is a DIFFERENT slot field than row 00ac5420 (+0x7c).
- Port (inner_value_tail): off = inner*0x84 + 0x80; f32 LE read. The pre-fix conflation is resolved: inner_value (+0x7c) and inner_value_tail (+0x80) are separate functions, and the b057 test 内側の値はスロット内オフセットで変わる asserts the two offsets read different values.
- Verdict: PASS.

### 5. 00ac5600 — CloneStrip (canon FUN_00c26000) — PASS
- Canon elements, in order: (1) CALL base CopyMemberData FUN_00c24f20(dest, proc) FIRST; (2) dest->unk80=unk80 (u16); (3) dest->unk84=unk84 (f32); (4) dest->unk88=unk88 (f32); (5) dest->unk8c=unk8c (u8); (6) n = base unk08 (u16 count at +0x08); (7) items = alloc(n*32); (8) loop i=0..n−1 ascending: items[i].unk1c, unk04, unk06, unk0c, unk08, unk10, unk14, unk18 copied in that order; items[i].unk00 = alloc(items[i].unk10 * 0x84); memcpy(items[i].unk00, src.unk7c[i].unk00, src.unk7c[i].unk04 * 0x84); (9) dest->unk7c = items LAST.
- Port (clone_strip): (1) base_copy_calls seam incremented first, before any field copy; (2–5) dest.f80=src.f80, dest.f84=src.f84, dest.f88=src.f88, dest.f8c=src.f8c in canon order (f84/f88 are stored as u32 bit patterns in the port, so the copy is bit-identical to canon's f32 assignment); (6) count = src.entries.len() — the port representation of the base +0x08 count (documented in the function doc comment); (7–8) iterates src.entries ascending, field copy order v1c, v04, v06, v0c, v08, v10, v14, v18 — exact canon order; allocation size = copied v10*0x84, copy length = v04*0x84; (9) dest.entries = items assigned last.
- Representation note (not a mismatch): the port's copy length is min(v04*0x84, src data length). Canon memcpy reads exactly v04*0x84 bytes from a live allocation of v10*0x84 bytes; the min-guard can only differ where the port's byte buffer is shorter than canon's allocation, i.e. where canon itself would read out of bounds. On well-formed data the traces are identical.
- Verdict: PASS.

### 6. 00ac5b90 — SaveBinary (canon FUN_00c26570) — PASS
- Canon elements, in order: (1) CALL base SaveBinary FUN_00c25560(owner) FIRST; then four writes, each reloading s = owner->m_250 (stream ctx) and accumulating s->m_04 += write(s, &field, size, &n, 1) with n preset to the size: &m_80 size 2; &m_84 size 4; &m_88 size 4; &m_8C size 1.
- Port (save_strip): base_save_calls seam incremented first; then writes f80 as 2 LE bytes (written+=2), f84 as 4 LE bytes (+=4), f88 as 4 LE bytes (+=4), f8c as 1 byte (+=1); returns (bytes, written=11). Field order, sizes, and accumulation match canon exactly. In the canon SaveBinary shell struct the four fields are unsigned-int storage written at widths 2/4/4/1, matching the port's f80:u16 / f84:u32 / f88:u32 / f8c:u8 serialization. The per-write stream-ctx reload re-reads the same pointer each time and has no observable effect beyond the writes themselves; the port's byte sink + written counter is its representation.
- Verdict: PASS.

### 7. 00ac5c50 — GetViewerStrings (canon FUN_00c26630) — PASS (with template caveat recorded below)
- Canon elements, in order: a = (ArrHdr*)pArray; (1) CALL base GetViewerStrings FUN_00c255b0(a) FIRST; (2) pArray = FUN_00a7d330(g_01202680) [RTTI-object helper]; a->Add; (3) pArray = FUN_00a7d490(str_010be5ec, m80) [unsigned-int helper, m80 is u16 at +0x80]; a->Add; (4) pArray = FUN_00a7d550(str_010be5dc, m84) [FLOAT helper, m84 f32 at +0x84]; a->Add; (5) pArray = FUN_00a7d550(str_010be5d0, m88) [FLOAT helper, m88 f32 at +0x88]; a->Add; (6) pArray = FUN_00a7d370(str_010be5c4, m8c) [unsigned-int helper, m8c u8 at +0x8c]; a->Add.
- Port (append_strip_strings): out starts as a copy of base_strings (the base class's strings, i.e. the base call's additions come first — the pre-fix omission is restored); then pushes rtti_name; then "m80 = {f80}" formatted as an unsigned integer; then "m84 = {f32::from_bits(f84)}" formatted as a float; then "m88 = {f32::from_bits(f88)}" as a float; then "m8c = {f8c}" as an unsigned integer. Helper sequence, order, and argument types (RTTI / uint / float / float / uint) match canon 1:1. f84/f88 are stored as u32 bit patterns in the port and converted with f32::from_bits before formatting, so the float helper receives the actual f32 values at +0x84/+0x88.
- TEMPLATE CAVEAT (explicit, per assignment): the literal format templates are the canon data-table strings str_010be5ec / str_010be5dc / str_010be5d0 / str_010be5c4, whose text is NOT present in the decompiled source available to this audit. The port's template text ("m80 = {}", "m84 = {}", …) is therefore unverifiable from canon source. Judged on what is traceable — helper choice, call order, argument fields and types — the row is exact. If the canon template text later becomes available, only the literal label text needs re-checking; no computation is affected.
- Verdict: PASS, with the template caveat above carried as a residual note (same residual VV-20 recorded).

### 8. 00c25ee0 — RTTI accessor (canon FUN_00c25ee0) — PASS
- Canon elements: no arguments, no computation; RET &g_01202680 — the address of the BSStripPSysData RTTI object itself (not its name string).
- Port (strip_rtti): returns &'static RttiObject = &crate::rtti_objects::BS_STRIP_P_SYS_DATA_RTTI. I verified that object in the final tree (rtti_objects.rs:1171): RttiObject::new("BSStripPSysData", Some(&NI_P_SYS_DATA_RTTI)) — the BSStripPSysData RTTI object with base NiPSysData. The function returns a reference to the object itself, replacing the pre-fix name-string-only accessor.
- Verdict: PASS.

## Scoped test (run by RA-19, fresh local clone)

- Clone: git clone --local from ~/workspace/openfallout3/vm-drafts/vv-20 to ~/workspace/openfallout3/vm-drafts/ra-19, checkout e21edfe (HEAD verified).
- Command: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.ra19-target (deleted after the run), PATH prepended with ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin.
- cargo test -p fo3_gamebryo_core b057 → **29 passed; 0 failed**; 0 ignored; 1013 filtered out; exit code 0. (Matches VV-20's reported b057 29/29.)
- Note: the first attempt's process was lost in a runtime restart while queued on the shared flock (many lanes contending); the run was re-issued detached with output to test-ra19.log in the ra-19 clone and completed green. No code was changed by RA-19.

## Summary

- 8/8 rows PASS on element-level re-audit: 00ac46e0, 00ac5340, 00ac5420, 00ac5440, 00ac5600, 00ac5b90, 00ac5c50 (template caveat recorded), 00c25ee0.
- Scoped test green: b057 29/29.
- Combined with VV-20's (a) audit of the other 7 rows (flip-ready per S2-VV-20-STATUS.md), all 15 queue rows of bsstrippsysdata.cpp now have independent confirmation — the file is merge-ready from RA-19's side. RA-19 made no ledger edits and no flips.
