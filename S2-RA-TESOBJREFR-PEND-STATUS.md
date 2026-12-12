# S2-RA-TESOBJREFR-PEND — fresh FULL re-audit of TESOBJREFR pending rows (excl. coordinator-held)

- Done 2026-12-05 JST. VM-only, read-only audit: no commits, no ledger edits, no builds/tests (audit lane; build/test PASS at this HEAD already on record in S2-BATCH-1-STATUS.md).
- Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 verified cca1519163124089e768cfe336c416a5, capstone 5.0.7 (PE image base 0x400000; ledger row VA = the function's binary address, verified by exact trace match at 008f9fc0).
- Port under audit: w23 lineage @ b835b87, crates/fo3_physics/src/refr_runtime.rs. VM copy read whole-file: step2-scratch-tesobjrefr/refr_runtime.rs (774 lines). Currency for the 3 in-scope bodies: S2-RA-TESOBJREFR-FIX2-STATUS.md diff-scope check proves FIX2 (b835b87) touched only 6 other bodies (0090acd0/0090ad10/0090c4f0/0090e130/009142c0/00914320) + doc comments; none of the 3 in-scope bodies was touched, so the copy read is the b835b87 shape for these rows.
- Standing pattern applied: where canon dereferences/operates unconditionally, the port must express that in its ownership model; "identical when data present" is NOT sufficient. PASS only when every element is proven.
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-tesobjrefr-pend/ (disasm.py, disasm2.py/txt, disasm3.py/txt).
- Flagged project output: none encountered (no rule-guard flags on this lane's own output).

## Scope enumeration (from STEP2-STATUS.md totals line + S2-RR-TESOBJREFR-STATUS.md + ledger-G051)

TESOBJREFR: 38 rows, 34 flipped, 4 pending.

EXCLUDED (coordinator-held, NOT audited here):
- 008f9cf0 — ledger-G051 line 94, canon FUN_00c85f20 LoadObject — coordinator overrule (port guards post-clear steps where canon dereferences unconditionally). No verdict from this lane.

IN SCOPE — 3 rows, all src/fallout_shared/tesobjectrefr_o2_variant.cpp:
1. 008f9fc0 — ledger-G051 line 96 — port `collect_world_object_debug_strings`
2. 008fb600 — ledger-G051 line 97 — port `shared_registry_entry`
3. 009261e0 — ledger-G051 line 130 — port `construct_singleton_helper`

## Row 1 — 008f9fc0 (canon bhkWorldObject debug-string builder, binary FUN at 0x008f9fc0) — FAIL / STAY PENDING

Binary element enumeration (0x008f9fc0–0x008fa0d8, ret 4):
1. `call 0x8f80d0` (BaseDebugInfo, this + arr) FIRST. ✓ port: `base_debug_info(strings)` first.
2. `eax = [0x010f31dc]; call 0x847b50` (header-string builder; binary format at 0x00e235b0 = `"--- %s ---"`), then array Add (inlined append at 0x8fa012–0x8fa01a). Port: `strings.push(header_line)` second — the finished header line is supplied as a parameter (collaborator result externalised, the file's standing closure/param pattern). Element order/content ✓ as expressed.
3. Helper value chain (0x8fa01f–0x8fa036): `this` null → 0; `[this+8]` null → 0; `+0x10` sentinel → 0; else field at `+0x1c` — i.e. `b ? b->unk1C : 0`; helper constructed on the stack and `call 0x8f6540` (helper Fill(arr)) UNCONDITIONALLY (0x8fa03f). Port: `fill_body_debug(strings, body_debug_value)` called unconditionally, third; the conditional extraction is externalised into the plain `u64` parameter (0 represents the absent case). ✓
4. Second body chain (0x8fa044–0x8fa0c1), all guarded: body → shape at body+0x10 → user-data object at shape+8 → virtual slot +8 (RTTI) → name = RTTI word 0; `call 0x403230` sprintf_s(buf, 0x80, fmt, name, object) with fmt at 0x00e34360 verified from the binary = `"%s: 0x%8X"`; then `call 0x847e70` with label at 0x00df4350 verified = `"Shape"` and buf; then array Add. The label builder 0x847e70 composes with format at 0x00e23618 verified = `"%s = %s"`, so the element canon appends is the string **`Shape = <name>: 0x<addr>`**.
   Port: `if let Some((type_name, shape_id)) = shape_type_name_and_id { strings.push(format!("{}: 0x{:8X}", type_name, shape_id)) }` — guard chain collapsed to the Option parameter ✓; RTTI name externalised ✓; format `"%s: 0x%8X"` reproduced exactly (`{:8X}` = width-8 space-padded uppercase hex) ✓.
   **FAIL ELEMENT (named): the `MakeDebugLine("Shape", buf)` composition is not expressed.** Canon appends `"Shape = " + buf` (label `"Shape"` at 0x00df4350, format `"%s = %s"` at 0x00e23618, builder 0x847e70); the port appends `buf` alone. The resulting array element differs in content on every execution of this branch. This is exactly the carried-over modelled item in S2-V / S2-RA-TESOBJREFR-FIX2 / S2-RR — independently re-proven here from the binary, not merely carried.
   (Minor, not a separate fail basis: canon's sprintf_s bound of 0x80 on buf is not expressed by the port's unbounded `format!`.)

## Row 2 — 008fb600 (canon singleton accessor, binary at 0x008fb600) — FAIL / STAY PENDING

Binary element enumeration (complete body, 6 bytes): `mov eax, 0x010f31f0; ret` — returns, unconditionally, the address of the one specific static at **0x010f31f0**.
- Binary-vs-ledger note (binary arbitrates): the ledger-G051 canon trace for this row reads `RET &DAT_012683c8` — that is the decompilation's own address for the static; in the actual executable at the ledger VA the returned address is 0x010f31f0. The element itself (return the specific static's address) is the same under either naming.
Port: `pub fn shared_registry_entry() -> u64 { 0 }`.
**FAIL ELEMENT (named): the return value.** Canon returns the non-zero identity address of a specific static (binary: 0x010f31f0); the port returns 0. No substrate identity is expressed in the port's ownership model — 0 is not the canon static under any reading. Same modelled item as recorded in S2-V / S2-RR, re-proven from the binary.

## Row 3 — 009261e0 (canon bhkLiquidAction pooled placement-construction, binary at 0x009261e0) — FAIL / STAY PENDING

Binary element enumeration (0x009261e0–0x00926240, __cdecl, 4 pointer args never read — unused ✓ port takes no args):
1. `push 0x50; ecx = 0x01090a78` (the shared allocator object); `call 0x86b930` — allocate 0x50 bytes from that allocator.
2. Alignment fixup on the returned block: `dl = al & 0xf; cl = 0x10 - dl; eax += cl; byte [eax-1] = cl` (allocator alignment header byte).
3. `ecx = eax; call 0x926070` — construct the object in the allocated storage. Constructor elements (binary 0x00926070): base-construct call 0x8f7c10; successive vftable writes at +0 (0x00dcdc8c → 0x00dcdd5c → 0x00dce6ec → final **0x00e36b44**); zeroes at +0xc, +0x10, +0x14, +0x18; and increments of four global counters, each by 1: [0x010f31d8], [0x010f3240], [0x010f321c], [0x010f33b0].
Port: `pub fn construct_singleton_helper() -> [u64; 10] { [0; 10] }` — size matches (10×8 = 0x50 bytes) and the zeroed fields coincide with the constructor's zeroed offsets, but:
**FAIL ELEMENTS (named):**
- (a) **Allocator allocation absent**: no allocation of 0x50 bytes from the shared allocator (binary object at 0x01090a78, routine 0x86b930) and no alignment-header fixup; the port fabricates a local by-value array. The constructed object's storage identity (a block owned by the shared allocator) is not expressed.
- (b) **Construction absent**: no vftable word — canon's offset-0 word ends as 0x00e36b44, the port's is 0; and none of the constructor's four global counter increments (0x010f31d8 / 0x010f3240 / 0x010f321c / 0x010f33b0) occurs. Canon operates unconditionally here; the port expresses none of it.
Same modelled item as recorded in S2-V / S2-RR, re-proven and extended from the binary (the counter increments and final vftable value are additional concrete elements beyond the earlier record's "zeroed block" summary).

## Verdict summary

| Row | Ledger line | Port function | Verdict |
|---|---|---|---|
| 008f9fc0 | G051:96 | collect_world_object_debug_strings | **FAIL / STAY PENDING** — MakeDebugLine("Shape", buf) composition (`"Shape = %s"`) not expressed; port appends buf alone |
| 008fb600 | G051:97 | shared_registry_entry | **FAIL / STAY PENDING** — returns 0 instead of the canon static's address (binary: 0x010f31f0; ledger trace names it DAT_012683c8) |
| 009261e0 | G051:130 | construct_singleton_helper | **FAIL / STAY PENDING** — no shared-allocator allocation/alignment fixup, no construction (final vftable 0x00e36b44 at +0, four global counter increments) |

- PASS: 0 of 3. No row in this scope may flip on this record; all 3 stay pending with the elements above named. No unproven markers attach to any PASS row (there are none).
- Excluded row 008f9cf0 was not audited and receives no verdict here (coordinator-held).
- This lane flipped nothing, edited no ledger, and changed no code.
