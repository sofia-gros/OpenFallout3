# S2-RA-F4-M5 — Re-audit (READ-ONLY)

Lane: S2-RA-F4-M5 (VM re-audit, read-only — no code edits, no ledger edits)
Subject: commit **b6192dc** on branch `port/s2-w81` (PC worktree A:\Project\openfo3-s2-w81), base e9bd36b.
Change: NEW `crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs` (+615) + one lib.rs registration line (+1) = +616, 2 files.
Rows: ledger-G022 line 358 (canon 0x00846060, NiTriShapeData) and line 370 (canon 0x008553d0, NiTriShape/NiTriStrips shared body) — family #4 slice M5.

## VERDICTS
- **G022:358 (0x00846060 NiTriShapeData) — PASS**
- **G022:370 (0x008553d0 NiTriShape/NiTriStrips shared) — PASS**

## Evidence base (all first-hand, this lane)
- Exe MD5 verified on the local canon copy `~/workspace/openfallout3/p12-3-scratch/Fallout3.exe`:
  **cca1519163124089e768cfe336c416a5** ✓ (matches the required value).
- Own objdump disassembly (intel syntax) of 0x846060, 0x8553d0, wrapper 0x83f5a0, deleting call
  0x845fc0 and its body 0x846030 — dumps in `step2-scratch-ra-f4-m5/disasm/`.
- Own .rdata reads (PE .rdata VMA 0xd9b000 / file off 0x999a00): slot-0 words read directly from the file.
- Port file fetched from the PC worktree via ssh-pc.sh `git show b6192dc:…/ni_runtime_dtors.rs`;
  **git blob SHA-1 verified**: fetched bytes hash (git blob framing) to
  `60fef1a61a7e7ed0fdf72445912d3a1898265b8d` = the PC `git ls-tree b6192dc` value exactly ✓.
  The audited text below is therefore exactly the committed text.
- Ledger check: G022 line 358 = VA 00846060, line 370 = VA 008553d0 ✓ (audit/chunks/ledger-G022.tsv).

---

## Row 1 — G022:358, canon 0x00846060 (NiTriShapeData), extent 0x58 — PASS

Canon trace (my disassembly, in order) vs port `destroy_tri_shape_data`:

| # | Canon element (binary) | Port element | Verdict |
|---|---|---|---|
| 1 | `mov [esi],0xe233d4` — reset [this] to own table 0xe233d4 (vtable @0xe233d4 slot 0 = 0x846060, read from .rdata by me: the body IS the deleting dtor) | `state.vtable = tables.own_vtable` (tests supply 0xe233d4), first statement | ✓ |
| 2 | `mov eax,[esi+0x48]; test eax,eax; je skip; push eax; call 0x89e890` (NiFree) — NiFree([+0x48]) iff non-null. Canon loads [+0x48] BEFORE the reset store retires; no effect intervenes, so the load/store order is externally invisible | vtable store, then `if !triangle_points_0x48.is_null() { ni_free(…) }` | ✓ |
| 3 | `mov edi,[esi+0x54]; test edi,edi; je 0x8460a5` — whole step 3 gated on head non-null | `if !linked_head_0x54.is_null() { … }` | ✓ |
| 3a | `mov eax,[edi]; push eax; call 0x89e890` — NiFree([head+0x00]) UNCONDITIONAL inside the branch (no null test on the stored word) | `ni_free((*head).first_word_0x00)` unconditional in branch | ✓ |
| 3b | `mov ecx,[edi+0x10]; test ecx,ecx; je skip; push 0x1; call 0x845fc0` — deleting call on [head+0x10] iff non-null, flag fixed 1. Read of [head+0x10] happens AFTER the 3a NiFree returns | reads `next_node_0x10` after the 3a `ni_free`, `if !next_node.is_null() { (hooks.delete_linked_node)(next_node) }`, flag 1 fixed inside the hook's canon shape | ✓ |
| 3c | `push edi; mov ecx,0x1090a78; call 0x86ba60` — manager-free(head), after the deleting call | `manager_free(state.linked_head_0x54)` after the delete hook | ✓ |
| 4 | `mov ecx,[esi+0x4c]; push ecx; mov ecx,0x1090a78; call 0x86ba60` — manager-free([+0x4c]) UNCONDITIONAL (value pushed as-is, incl. null) | `manager_free(state.second_array_0x4c)` unconditional | ✓ |
| 5 | `mov ecx,esi; call 0x8557c0` — base body (NiTriBasedGeomData), after all member releases | `(hooks.base_destroy)(state)` in same position | ✓ |
| 6 | `test byte [esp+0xc],0x1; je skip; push 0x58; push esi; call 0x89ec10` — flag&1-gated scalar free (this, 0x58) IN-BODY; then `mov eax,esi; ret 4` (returns this) | `if delete_flags & 1 != 0 { scalar_free(this as *mut u8, 0x58) }` in-body; function returns `state` | ✓ |
| 7 | Zero stores: the ONLY store in the body is the reset at step 1; no member is ever zeroed (full instruction scan by me) | The destroy writes only `state.vtable` (grep-verified: the only assignment in the function); no zero stores | ✓ |
| 8 | Extent 0x58 (scalar-free size immediate) | scalar_free size literal 0x58; field widths sum to 0x58 in canon widths (4+0x3c+2+2+4+4+4+2+2+4) | ✓ |

Flag-1-inside-hook shape of 0x845fc0 — verified against the binary by me: 0x845fc0 =
`call 0x846030` (recursive node body: NiFree([node+0x00]); recurse on [node+0x10] if non-null;
manager-free each node via 0x86ba60), then `test byte [esp+8],0x1; je skip; push esi;
mov ecx,0x1090a78; call 0x86ba60` — i.e. the flag passed by the caller (1 from 0x846060)
gates the manager-free of the sub-object itself inside the callee. The port's
`LinkedNodeDeleteFn` (node pointer only, flag fixed at 1 by the trace) models exactly this. ✓

## Row 2 — G022:370, canon 0x008553d0 (NiTriShape / NiTriStrips shared), extent 0xc4 — PASS

ICF claim — verified from .rdata by me:
- NiTriShape vtable @0xe22d8c (COL ptr @−4 = 0xeda864): **slot 0 = 0x0083f5a0**
- NiTriStrips vtable @0xe2260c (COL ptr @−4 = 0xeda66c): **slot 0 = 0x0083f5a0** (SAME wrapper)
- Wrapper 0x83f5a0 (my disassembly): `call 0x8553d0; test byte [esp+8],0x1; je skip;
  push 0xc4; push esi; call 0x89ec10; ret 4` — reaches body 0x8553d0 and frees **0xc4** under flag&1 ✓

Body 0x8553d0 (my disassembly — complete, exactly 2 instructions):
`mov DWORD PTR [ecx],0xe24a5c` (NiTriBasedGeom table; @0xe24a5c is a real vtable, COL 0xedb204)
then `jmp 0x84b120` (NiGeometry body). Nothing else: no member reads/writes, no frees, no zero stores.

Port `destroy_tri_based_geom`: `state.vtable = tables.base_vtable; (hooks.base_destroy)(state);` — exact. ✓

One-state/one-destroy model — FAITHFUL. The brief's key question: canon's body **never reads the
entry table word** — the reset store is unconditional and the body is only the store + tail jump.
The per-class difference (entry word 0xe22d8c for NiTriShape vs 0xe2260c for NiTriStrips) is entry
state data only, never consumed by the body; the port's single `NiTriBasedGeomState` (extent 0xc4:
table word + [u8; 0xc0] base region) + single destroy, with the two per-class tests pinning each
entry word → 0xe24a5c, models canon exactly. The 0xc4 free lives in the shared wrapper 0x83f5a0,
outside the body — the port likewise keeps it outside the body function (family precedent; the
ledger row's canon address is the body 0x8553d0 itself). ✓

## Width audit (Window 60 gate) — implementer's slot-width table vs the code
- Head node: +0x00 pointer word → `first_word_0x00: *mut u8` ✓; +0x08..+0x10 reserved [u8; 8] ✓;
  +0x10 pointer word → `next_node_0x10: *mut u8` ✓. Both read at pointer width, matching canon dword pointer slots.
- D4 state: +0x00 table word → `usize` (family precedent for table words) ✓; base region [u8; 0x3c]
  (0x04..0x40) ✓; +0x40 `u16` ✓; +0x44 `u32` ✓; +0x48/+0x4c/+0x54 `*mut u8` ✓; +0x50 `u16` ✓;
  pads [u8; 2] at 0x42/0x52 ✓.
- Shared state: table word `usize` + base region [u8; 0xc0] → canon extent 0xc4 ✓.
- No dword-width read of a pointer slot and no pointer-width read of a dword slot anywhere:
  the count/index words (u16/u32) are never read by either destroy; every pointer slot is `*mut u8`. ✓
- Extents: 0x58 (D4, scalar-free immediate + field sum) and 0xc4 (shared, wrapper free + field sum) ✓.

## Tests (8 new — content audited against the trace; execution record is the IMPL lane's PC run: 479 passed / 0 failed)
D4 (5): `tri_shape_data_runs_full_teardown_in_trace_order` (full ordered event vector incl.
scalar_free size 88 = 0x58, return == this, all members retain pre-destroy values = no zero stores);
`tri_shape_data_with_null_points_skips_only_the_first_free`;
`tri_shape_data_with_null_head_skips_the_structure_teardown`;
`tri_shape_data_head_without_next_node_skips_the_deleting_call`;
`tri_shape_data_without_delete_flag_still_frees_the_null_second_array` (flag=0: event log is
exactly [manager_free:0, base] — pins BOTH the unconditional manager-free of a null [+0x4c] AND
the absence of scalar free). D2/D3 (3): `tri_shape_destroy_resets_to_the_shared_base_table_then_runs_base`
(entry 0xe22d8c), `tri_strips_destroy_resets_to_the_shared_base_table_then_runs_base` (entry 0xe2260c),
`tri_based_geom_destroy_leaves_the_base_region_untouched` (fully patterned 0xc0 region byte-identical
after destroy). All pin trace-derived behaviour. ✓
Note: this read-only VM lane audited the test code; it did not re-run the suite (PC-side run is
recorded in S2-F4-M5-IMPL-STATUS.md, 471 baseline + 8 = 479 passed / 0 failed).

## Naming grep / regression
- Naming grep over the diff: no `FUN_` / `DAT_` / `Cls_` / `GlobalObjectO2` / `??` mangled names — CLEAN ✓.
- Regression: `git diff --stat e9bd36b b6192dc` = ni_runtime_dtors.rs +615 (new file) and lib.rs +1;
  the lib.rs diff is exactly the single line `+pub mod ni_runtime_dtors;` (verified from the PC).
  No previously flipped row's code is touched. ✓

## Divergences
NONE. Both rows PASS element-for-element against the binary.
