# S2-RA-F4-M5B — Re-audit of commit 7f61fc3 (NiNode + NiTriStripsData destroys, family #4 slice M5b)

Lane: S2-RA-F4-M5B, VM-side, READ-ONLY (no code edits, no ledger edits). Started 2026-12-06 02:57 JST.
Subject: commit 7f61fc3 on branch port/s2-w82 (PC worktree A:\Project\openfo3-s2-w82), base b6192dc.
One file, append-only (+782/-0): crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs.
Rows: ledger-G353 line 28 (canon 0x0082e4f0, NiNode); ledger-G069 line 217 (canon 0x00840610, NiTriStripsData).
Judged against the BINARY only. Disassembly dumps: step2-scratch-ra-f4-m5b/disasm/; fetched file copies:
step2-scratch-ra-f4-m5b/ni_runtime_dtors_{7f61fc3,b6192dc}.rs, appended_m5b.rs.

## Progress
- [x] Exe MD5 verified: **cca1519163124089e768cfe336c416a5** (local copy p12-3-scratch/Fallout3.exe) ✓
- [x] Own disassembly: 0x0082e4f0, 0x00840610 + helpers 0x0082e590, 0x00830d00, 0x00854ea0,
      wrappers 0x0082eae0 / 0x00840770, plus spot checks 0x00538690, 0x008557c0, 0x00826b80
- [x] Port diff fetched at 7f61fc3; blob SHA-1 verified vs PC ls-tree; append-only / prefix check vs b6192dc
- [x] G353:28 NiNode element-by-element audit
- [x] G069:217 NiTriStripsData element-by-element audit
- [x] Width audit (Window 60 gate)
- [x] Tests audit (10 new) + naming grep + M5 rows byte-identical check
- [x] Verdicts

## Provenance / append-only verification
- PC `git ls-tree`: 7f61fc3 blob = `0f954a694543997ddb294f9b8e5e9cee3dca5123`; b6192dc blob =
  `60fef1a61a7e7ed0fdf72445912d3a1898265b8d`. Locally fetched copies hash (git hash-object) to
  **exactly those two values** ✓.
- Line counts 1397 vs 615 → +782. `diff` between the two fetched files: **782 added lines, 0 removed
  lines**. The base file is an **exact byte prefix** of the new file (cmp-verified) → the two M5
  destroys (G022:358/370) in the same file are **byte-identical to base** ✓, and the commit is purely
  append-only as claimed.
- Ledger rows spot-checked on disk: G353:28 = 0082e4f0 ??1NiNode, G069:217 = 00840610
  ??1NiTriStripsData, both 関数がない未実装 (repair-round-3 traces). Not used as audit source.

## Canon facts (my own objdump of the verified exe)
### NiNode body 0x82e4f0
- `cmp word [esi+0xa6], 0` then `mov [esi], 0xe213cc` (reset; the pre-check has no intervening visible
  effect), `jbe` skips the loop when size == 0.
- Loop: `eax=[esi]` (current table re-read), `edx=[eax+0xec]`, call (this, index=edi, &out=0);
  child=out; if child != 0: `call [0xd9b064]` (InterlockedDecrement) on child+4; if result == 0:
  `edx=[child_table+0x04]`, call it. Loop tail: `movzx eax, word [esi+0xa6]` — **size re-read from
  memory every iteration**; edi++; `cmp edi,eax; jb` loop.
- After loop: `ecx=[esi+0xa0]` read, `[esi+0x9c]=0xdbfcac` stored, `call 0x538690` **unconditionally**
  (entry itself null-tests its arg; element dtor 0x424aa0 passed to iterator 0xc00799, count at
  [buffer-4], manager free 0x86ba60 — all inside the entry/hook).
- Tail `jmp 0x826b80`. Only stores in the body: [this], [this+0x9c] — **no zero stores**.
- Accessor 0x82e590: bounds-checks index against `movzx [this+0xa6]`, reads buffer[index] from
  [this+0xa0], InterlockedIncrement via [0xd9b068] on the returned child — bounds-check and incref are
  **inside the callee**, not the dtor ✓.
- Wrapper 0x82eae0: call body; if flag&1 free(this, **0xac**) via 0x89ec10 → state extent 0xac ✓.

### NiTriStripsData body 0x840610
- `mov [edi], 0xe231b4`; `call 0x830d00`; test; je → no-holder path.
- Holder getter 0x830d00 = `mov eax, [0x108f280]; ret` — returns the global, **ignores this** ✓.
- Pass 1: re-call 0x830d00 (ecx=edi passed, ignored); `add dword [holder+0x0c], -1` (**plain**, sets
  flags); jne skip; on zero: `call 0x854ea0` (= `mov eax,[ecx+0x04]; push; call 0x89e890` —
  NiFree([holder+0x04]) ✓), then `push 0x10; push holder; call 0x89ec10` (free16).
- Pass 2: re-call 0x830d00 a third time; plain `add [holder+0x0c], -1` with **no null test** on the
  re-fetched holder; on zero the same 0x854ea0 + free16 release. The second pass re-reads only the
  global (via the getter) and the count word at [holder+0x0c].
- No-holder path: `push [edi+0x48]; call 0x89e890` (NiFree), then `push [edi+0x4c]; call 0x89e890` —
  **both unconditional, in that order**.
- Both paths end `jmp 0x8557c0` **last** (0x8557c0 = reset [this]=0xe24c1c; jmp 0x831f90 ✓).
- Only store in the body: [this] vtable — **no zero stores**.
- Wrapper 0x840770: call body; if flag&1 free(this, **0x50**) → state extent 0x50 ✓; holder extent
  0x10 with count @+0x0c ✓ (free16 size + body offsets).

## Row audit — G353:28 NiNode (`destroy_node`, appended lines 1–~200 of the append)
| element | canon | port | verdict |
|---|---|---|---|
| vtable reset | [this]=0xe213cc before loop | `state.vtable = tables.own_vtable` first statement; tests supply 0xe213cc | ✓ |
| loop bound | u16 @+0xa6, re-read per iteration (movzx at loop tail) | `while index < u32::from(state.child_array_size_0xa6)` — field re-read every pass; field stored as u16 | ✓ |
| child accessor | own-table slot +0xec (0x82e590), (index, &out) shape; bounds-check/incref inside callee | hook `get_child_at(state, index) -> *mut u8`; hook contract documents incref as the accessor's own business | ✓ |
| decref | InterlockedDecrement(child+4) via [0xd9b064]; on zero call child vtable[+0x04]; non-null children only | `if !child.is_null() { release_child(child) }`; pattern lives in the release hook (family precedent); test double decrements @+4 and fires the deleting call only on zero | ✓ |
| array table reset | [this+0x9c]=0xdbfcac AFTER loop | `state.child_array_vtable_0x9c = tables.child_array_vtable` after loop, before delete call | ✓ |
| delete[] entry | 0x538690(buffer @+0xa0) UNCONDITIONAL | buffer read first, then `array_delete(buffer)` unconditional (incl. null — pinned by test 2) | ✓ |
| base tail | jmp 0x826b80 last | `base_destroy` hook last | ✓ |
| zero stores | none | only the two table words written; test 5 asserts buffer/size/capacity/grow/base region unchanged | ✓ |
| state extent | 0xac (wrapper free size) | struct documents extent 0xac; fields at canon offsets 0x00/0x9c/0xa0/0xa4/0xa6/0xa8/0xaa | ✓ |

## Row audit — G069:217 NiTriStripsData (`destroy_tri_strips_data`)
| element | canon | port | verdict |
|---|---|---|---|
| vtable reset | [this]=0xe231b4 first | `state.vtable = tables.own_vtable` first; tests supply 0xe231b4 | ✓ |
| holder getter | 0x830d00 returns global [0x108f280], ignores this | hook `shared_holder: fn() -> *mut Holder` (no this parameter at all) | ✓ |
| pass structure | test fetch + TWO passes, each re-fetching via the getter | destroy calls getter once for the test, then `shared_holder_decref(getter)` twice in order; each pass re-fetches through the passed getter (pinned by tests: 3 fetches total) | ✓ |
| decrement | plain `add [holder+0x0c], -1` (non-interlocked), i32 | holder field `refcount_0x0c: i32`; decref hook shape decrements it plainly | ✓ |
| on-zero release | 0x854ea0 = NiFree([holder+0x04]), then free(holder, 0x10) via 0x89ec10 | decref hook shape documents exactly NiFree(array @+0x04) then scalar free extent 0x10; test double emits array-free then free16 events in that order | ✓ |
| pass-2 null test | none on re-fetched holder | none in the port's pass shape; **no guard added** for the count-1 entry state (canon UB, owner carve-out) — destroy adds no check canon lacks | ✓ |
| no-holder path | NiFree([+0x48]) then NiFree([+0x4c]), both unconditional | `ni_free(strip_lengths_0x48); ni_free(strip_points_0x4c)` unconditional, same order (shared NiFreeFn from the base file) | ✓ |
| base tail | jmp 0x8557c0 LAST on both paths | `base_destroy` hook last on both paths | ✓ |
| zero stores | none | only the vtable word written; test 5 asserts all members/base region unchanged | ✓ |
| extents | object 0x50, holder 0x10, count @+0x0c | struct documents 0x50; holder struct fields at +0x04/+0x0c with free extent 0x10 in the pass shape | ✓ |

## Width audit (Window 60 gate)
- NiNode size word: stored **u16**, converted per-read (`u32::from`), re-read per iteration — no
  widening of the stored slot ✓. Loop index u32 matches canon's 32-bit counter register.
- Holder count: **i32**, plain (non-atomic, non-interlocked) decrement ✓ — no interlocked shape
  imported from the NiNode decref pattern.
- Pointer slots (buffer @+0xa0, strip ptrs @+0x48/+0x4c, holder array @+0x04): `*mut u8` at host
  pointer width ✓. Table words as `usize` per the established family precedent (M5 base file same
  shape); canon offsets carried in field names. No F4-M1-style widening of a narrow canon slot found.

## Tests audit (10 new, all in the appended block; count verified by grep: exactly 10 #[test])
NiNode ×5 — full order at size 3 (get/release interleaved, then array_delete, then base; both table
words asserted); size-0 with null buffer (array_delete:0 still fires, base still fires); null child
mid-walk (no release for index 1, walk continues); decref zero-vs-non-zero via the release double
(deleting_call only for the count-1 child; both counts drop by exactly one); no-zero-stores (only the
two table words change over a fully populated state). All pin trace-derived behaviour ✓.
NiTriStripsData ×5 — holder count 3 (two passes 3→2→1, 3 getter fetches, no frees, no strip frees,
base last); count 2 (release exactly once, on pass 2: array free then free16); no-holder free order
(+0x48 before +0x4c, pointers unchanged after); no-holder both-null (both ni_free calls still fire
with 0); no-zero-stores on the holder path (only vtable word changes). All pin trace-derived
behaviour ✓. (Test execution itself was the implementer's PC run, 489/0; this lane is read-only and
audited the test code against the binary trace, not re-run it.)

## Naming grep
Appended diff grepped for `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, `??`: **clean** — all names are
plain descriptive Rust identifiers (NiNodeState, destroy_node, NiTriStripsDataState,
destroy_tri_strips_data, …) ✓.

## Verdicts
- **G353:28 (NiNode, 0x0082e4f0): PASS** — every element of the binary trace is modelled in order at
  canon widths: reset 0xe213cc; u16 size re-read per iteration; slot-+0xec accessor hook with its
  bounds-check/incref inside the callee; interlocked decref + slot-+0x04 deleting call for non-null
  children only, inside the release hook; array table reset to 0xdbfcac after the walk; unconditional
  0x538690 delete[] on the buffer; base tail 0x826b80 last; no zero stores. Extent 0xac.
- **G069:217 (NiTriStripsData, 0x00840610): PASS** — reset 0xe231b4; getter hook matching 0x830d00
  (global, ignores this); two re-fetching passes with plain i32 decrement of [holder+0x0c] and the
  0x854ea0-shaped release (NiFree([holder+0x04]) + free16) on zero; no pass-2 null test and no added
  guard for the count-1 UB entry state; no-holder path frees [+0x48] then [+0x4c] unconditionally;
  base tail 0x8557c0 last on both paths; no zero stores. Extents 0x50 / holder 0x10.
- Commit hygiene: append-only +782/-0 verified by blob SHA-1 against PC ls-tree and by byte-prefix
  comparison; the M5 destroys in the same file are byte-identical to base b6192dc. No FAILs, no
  diverging element in any input class audited.
