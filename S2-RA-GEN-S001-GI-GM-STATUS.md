# S2-RA-GEN-S001-GI-GM — INDEPENDENT re-audit STATUS

Lane: S2-RA-GEN-S001-GI-GM (read-only, VM-side). No code changes, no ledger edits, no flips.
Scope: 30 rows — G-I lines 297–302, G-J 534–539, G-K1 716–719/796/810, G-L 746/748/751/753/757/792, G-M 778–783 of ledger-S001.
Commit audited: 5395d449ece9a8423b63f1de646b1526e0acbbff on port/s2-w27 — parent verified via PC `git log -1 --format=%P` = 171e008bc59f755d65382f1ac9ce9baee28dbc40 ✓; `git show --stat` = one file, extra_data.rs, +638 ✓.
Method: element-level capstone 5.0.7 disassembly of the VM exe copy (MD5 cca1519163124089e768cfe336c416a5 — re-verified this lane) vs the port diff (PC `git show 5395d44`, saved to step2-scratch-ra-s001-gi-gm/diff.txt; disassembly in step2-scratch-ra-s001-gi-gm/dis.txt). Binary arbitrated every point; ledger traces / prep labels / lane summaries were checks only. Base seams (BsExtraData::new, get_extra_data, remove_found_entry, add_entry_at_tail, cast_to_kind) read from the parent tree (171e008) on the PC.
Stages: [x] inputs + candidate list [x] G-I/G-J binary derivation [x] callees (lookup/remove/add/base-compare) [x] G-K1/G-M stores [x] G-L casts + RTTI + ctor-store type bytes [x] port diff + tests + naming grep [x] verdict.

## Per-row verdicts (30/30 PASS)

### G-I — triple copy-out (lookup → [eax+0xC] dword, [eax+0x10] BYTE, [eax+0x14] dword; absent → out = (-1, 0, 0))
All 6 bodies byte-verified: `push type; call 0x40a4c0; xor ecx,ecx; cmp eax,ecx; je absent`; found path copies in the order dword +0xC → out+0, byte +0x10 → out+4 (`mov dl, byte ptr [eax+0x10]` / `mov byte ptr [ecx+4], dl` — byte width confirmed), dword +0x14 → out+8; absent path writes dword -1, byte 0 (cl, from the zeroed ecx), dword 0 (ecx). Normalised op sequences of all 6 bodies are identical. Port `triple_or_default` + `BsExtraData::triple` (flag = low byte of DWORD 1 only) matches element-for-element.
| line | VA | type (push imm, binary) | verdict |
|---|---|---|---|
| 297 | 0x0040ad40 | 0x4f = 79 | PASS |
| 298 | 0x0040ad80 | 0x7d = 125 | PASS |
| 299 | 0x0040adc0 | 0x8a = 138 | PASS |
| 300 | 0x0040ae00 | 0x83 = 131 | PASS |
| 301 | 0x0040ae40 | 0x86 = 134 | PASS |
| 302 | 0x0040ae80 | 0x87 = 135 | PASS |

### G-J — set-or-create triple (SEH frame in binary; port plain control flow, established convention)
All 6 bodies byte-verified, identical element sequence: lookup by type; found + arg dword0 == -1 → `push 1; push <found entry>; ecx=list; call 0x40ecb0`; found otherwise → copy arg triple in place (dword → +0xC, BYTE [arg+4] → [entry+0x10] byte store only, dword [arg+8] → +0x14); absent → validity = `cmp dword ptr [arg], -1; setne al` (single first-dword test in ALL 6 rows, incl. 536–538 — the lane's ruling on the trace's IsSet()/IsValid() rendering is CONFIRMED from the bytes); valid → alloc 0x18 (24 bytes) via 0x86b930, construct via the same kind's G-M ctor, `call 0x40a320` (list-add).
| line | VA | type | G-M ctor called (binary) | verdict |
|---|---|---|---|---|
| 534 | 0x004103e0 | 125 | 0x0041e450 (type 125) | PASS |
| 535 | 0x004104d0 | 138 | 0x0041e480 (type 138) | PASS |
| 536 | 0x004105c0 | 131 | 0x0041e4b0 (type 131) | PASS |
| 537 | 0x004106b0 | 134 | 0x0041e4e0 (type 134) | PASS |
| 538 | 0x004107a0 | 135 | 0x0041e510 (type 135) | PASS |
| 539 | 0x00410890 | 79 | 0x0041e420 (type 79) | PASS |
Seam judgements (see below): remove seam = remove-FOUND (0x40ecb0) — port matches, NON-BLOCKING; add seam = tail for these types — port matches, NON-BLOCKING; byte write width — port matches, NON-BLOCKING.

### G-K1 — type-only ctors (3 stores ONLY: type byte +0x4, dword 0 at +0x8, vtable at +0x0; NO call, NO payload store)
| line | VA | type byte store | vtable store | vtable→COL→TD name (binary) | verdict |
|---|---|---|---|---|---|
| 716 | 0x0041d670 | 0x1f = 31 | 0xdb6fa8 | ExtraGhost | PASS |
| 717 | 0x0041d690 | 0x16 = 22 | 0xdb6fb4 | ExtraWorn | PASS |
| 718 | 0x0041d6b0 | 0x17 = 23 | 0xdb6fc0 | ExtraWornLeft | PASS |
| 719 | 0x0041d6d0 | 0x3e = 62 | 0xdb6fcc | ExtraCannotWear | PASS |
| 796 | 0x0041eaf0 | 0x80 = 128 | 0xdb7170 | ExtraIgnoredBySandbox | PASS |
| 810 | 0x0041f010 | 0x18 = 24 | 0xdb6ff0 | ExtraPackageStartLocation | PASS |
D1 ruling CONFIRMED: no `call` instruction exists in any of the 6 bodies (each is exactly mov eax,ecx + 3 stores + ret) — the trace's colon-initialiser/base-ctor rendering is a phantom. Port `Self::new(type, vec![0])` (next=None via base `new`, payload zero = the established unwritten-payload convention) matches every observable element.

### G-L — direct cast-compare (cast → dword compare at +0xC, NO base compare)
All 6 bodies byte-verified: pushes (0, kind-desc, 0xf46e68 = .?AVBSExtraData@@, 0, arg), single call 0x00c0050a (__RTDynamicCast); null → `mov al,1; ret 4` (differs=true); else `mov ecx,[eax+0xC]; cmp ecx,[esi+0xC]; setne al; ret 4`. The ONLY call in each body is the cast — there is NO call to the base-compare 0x0040a130 (whose body I disassembled separately: null→1, else type-byte setne) in any of the 6 rows. Port `differs_from_kind_dword_direct` (cast_to_kind → payload DWORD 0 compare, no base_differs call) matches.
Kind type bytes verified independently from each kind's OWN ctor store in the exe (scan: `mov byte ptr [eax+4], imm` paired with that kind's vtable store, vtable resolved via COL→TD):
| line | VA | kind descriptor (push) | RTTI name | ctor store (VA → byte) | port kind | verdict |
|---|---|---|---|---|---|---|
| 746 | 0x0041dd80 | 0x00f48010 | ExtraRandomTeleportMarker | 0x0041dd64 → 59 | 59 | PASS |
| 748 | 0x0041dde0 | 0x00f48038 | ExtraLinkedRef | 0x0041ddc4 → 81 | 81 | PASS |
| 751 | 0x0041de60 | 0x00f48078 | ExtraMerchantContainer | 0x0041de44 → 60 | 60 | PASS |
| 753 | 0x0041dec0 | 0x00f480a0 | ExtraLevCreaModifier | 0x0041dea2 → 30 | 30 | PASS |
| 757 | 0x0041df80 | 0x00f474dc | ExtraPoison | 0x0041df66 → 63 | 63 | PASS |
| 792 | 0x0041e9f0 | 0x00f47658 | ExtraPrimitive | ctor at 0x0040cd9f → 107 | 107 | PASS |
Discriminating test VERIFIED as discriminating: `every_direct_compare_ignores_receiver_type` builds a receiver of type 0x7E with payload equal to a kind-typed other and asserts NOT differs. Under a G-H-shaped implementation (base compare first: receiver type 0x7E != kind type → differs) this assertion fails; under the port's direct shape it passes. It tests the canon trace difference, not surface.

### G-M — 3-arg ctors ((dword, byte, dword); ret 0xC)
All 6 bodies byte-verified, identical sequence: `mov dl,[esp+8]` (byte arg); next=0 → +0x8; type byte → +0x4; vtable → +0x0; `mov dword ptr [eax+0xC], 0xffffffff` THEN `mov [eax+0xC], <arg1>` (double store, net = arg1 — port stores arg1 only, intermediate store unobservable, correct); `mov byte ptr [eax+0x10], dl` (byte store only); arg3 dword → +0x14. No other field touched; no call in any row.
| line | VA | type byte | vtable | vtable→TD name | verdict |
|---|---|---|---|---|---|
| 778 | 0x0041e420 | 0x4f = 79 | 0xdb7110 | ExtraSound | PASS |
| 779 | 0x0041e450 | 0x7d = 125 | 0xdb711c | ExtraCreatureAwakeSound | PASS |
| 780 | 0x0041e480 | 0x8a = 138 | 0xdb7128 | ExtraCreatureMovementSound | PASS |
| 781 | 0x0041e4b0 | 0x83 = 131 | 0xdb7134 | ExtraWeaponIdleSound | PASS |
| 782 | 0x0041e4e0 | 0x86 = 134 | 0xdb7140 | ExtraWeaponAttackSound | PASS |
| 783 | 0x0041e510 | 0x87 = 135 | 0xdb714c | ExtraActivateLoopSound | PASS |
Lane rulings CONFIRMED from the bytes: (a) 0x0041e480 contains NO call — the trace's `CALL Base()` is the D1 phantom; (b) 0x0041e4b0 is the plain (dword, byte, dword) store sequence identical to the other five — the trace's "BSSoundHandle" argument is just the 12-byte by-value triple on the stack.

## Seam judgements
- **G-J remove seam — NON-BLOCKING, port correct.** Binary callee 0x0040ecb0 is remove-by-ENTRY: it receives the already-found entry pointer, splices it out via its predecessor (0x40a590 lookup of predecessor; head-case writes list head), clears the type's present-flag/index slot, and with flag byte 1 invokes the entry's vtable destructor. It is NOT remove-by-type (no type search inside). The port's `set_or_remove_triple` calls `remove_found_entry(data_type)`, whose parent-tree body removes the FIRST chain entry of that type — which is exactly the entry the preceding `get_extra_data(data_type)` returned (the lookup returns the first of-type entry; nothing mutates in between) — and drops it (≈ vtable dtor) and clears the present flag. Same entry, same flag effect, same order. No trace difference.
- **G-J add position — NON-BLOCKING, port correct.** Add callee 0x0040a320 branches on the entry's type byte: types with (type-0xC) ≤ 0x1F consult a jump table (head-insert path 0x40a351 for index 0); all six sound types (79/125/131/134/135/138, type-0xC = 67…126 > 0x1F) take the 0x40a3a4 path, which walks to the node whose next==0 and links the new entry there — TAIL append. Port `add_entry_at_tail` matches for exactly these types.
- **G-J/G-I byte width — NON-BLOCKING, port correct.** Binary writes/reads a single byte at +0x10 in both directions. Port `set_triple` masks DWORD 1 with !0xFF and ORs the flag (upper 3 bytes preserved); `triple()` takes DWORD 1 & 0xFF. Matches.
- **G-M upper bytes of DWORD 1 — NON-BLOCKING note.** The binary's byte store leaves +0x11..+0x13 as allocator memory; the port's ctor model zeroes them (flag as u32). Unobservable through any audited reader (G-I/G-J/triple read only the low byte) and consistent with the established payload-model convention of prior slices.
- **G-J allocation-failure path — NON-BLOCKING note.** If 0x86b930 returned null the binary passes null on to 0x40a320 (which would dereference it); Rust-side construction cannot fail, so there is no modelled counterpart — same convention as the G-E slice. No canon behaviour is lost.

## Tests (19 new, counted in the diff: 19 #[test])
Each behavioural test runs over the full 6-row table of its cluster, so every row is exercised: type-only ctor (type + empty link + zero payload); triple ctor (all three elements at 0xC/0x10/0x14, negative-id bit pattern -2 → 0xFFFFFFFE); triple read (planted DWORD 1 = 0xAABBCCDD → flag 0xDD, i.e. byte-width discriminating; absent → (-1,0,0), incl. wrong-type-present case); triple set (create-at-tail chain order [7, type]; sentinel-absent creates nothing; in-place update preserving DWORD 1 upper bytes 0x12345600+0xAB → 0x123456AB; sentinel removes present entry only; set→read round-trip); direct compare (equal → false, unequal → true, cast-fail via None and wrong type → true, and the receiver-type discriminator above). The 5 `*_table_covers_every_row` tests are surface (count + distinct types) but are paired with the per-row behavioural tests over the same tables. Assessment: the tests pin the canon traces (absent paths, byte-width effects, tail-link, no-base-compare), not the implementation's surface.

## Naming grep (brief item 7)
Grep of all added lines in the diff for FUN_ / DAT_ / Cls_ / GlobalObjectO2 and canon address literals (0x004…/0x00…) returned ZERO matches. Port identifiers are semantic (triple_for_type_*, set_or_remove_triple_*, differs_from_*, new_for_type_*) with Japanese doc comments describing behaviour only.

## Overall verdict
**PASS — 30/30 rows.** Every element of every row (lookup types, copy widths and order, absent triple, sentinel test, remove/add callees and their branch behaviour for these types, ctor stores incl. the +0xC double-store, vtable pointers resolved through COL→type-descriptor names, G-L descriptors and ctor-store type bytes, and the absence of the base-compare call in G-L and of any call in G-K1/G-M) was verified against the real EXE. All seam judgements are NON-BLOCKING with the reasons above. No FAILs; nothing blocks a flip of these 30 rows on element grounds.
