# S2-RA-NISTREAM-IMPL — VM scoped independent element re-audit (READ-ONLY) of S2-W2-NISTREAM-IMPL — DONE

Lane: S2-RA-NISTREAM-IMPL (VM, read-only; no code changes, no builds, no tests, no flips).
Worktree audited read-only via PC git: A:\Project\openfo3-s2-w13 @ **da8c8fe2b5566fe603ea1114d19223ce4f0f04ff**
(branch port/s2-w13, parent 2030abe1acd52a287e7ac67a53fa88d59382478d). Diff re-fetched by this lane
(`git diff 2030abe..da8c8fe`): 1 file, crates/fo3_nif/src/stream.rs, **+63/−0, purely additive** (verified:
no deletion lines). Records read: S2-W2-NISTREAM-IMPL-STATUS.md (implementation),
S2-RA-NISTREAM-FULL-STATUS.md (prior audit).
Evidence: ledger-G069.tsv traces for all 8 rows; f3_decomp nistream.cpp bodies (stream dtor @fnv
0x00a65300, deleting dtors @fnv 0x00a66030/0x00a66050/0x00a66070/0x00a66350, RegisterThread @fnv
0x00c68050 + caller 0x00c681b0, bhkWorldCinfo ctor @fnv 0x00c681c0); **Fallout3.exe disassembled by
this lane (objdump, VM copy) as arbiter** — bodies at 0x82c310, 0x4031f0, 0x403170, 0x5074c0,
0x402670, 0x403060, callees 0x82b060 / 0x8875d0 / 0x89e890 / 0x86ba60, and a firsthand RTTI walk
(vtable → CompleteObjectLocator → TypeDescriptor) for the four deleting-destructor VAs.
Scratch (diff + disassembly dumps): ~/workspace/openfallout3/step2-scratch-ra-nistream-impl/.

## Verdicts

**Implemented (3): PASS 3 / MISMATCH 0 / UNPROVEN 0.**
**Stopped (5): CONFIRMED-STOPPED 5 / REFUTED 0.**

| Row | Verdict |
|---|---|
| 0082c310 stream destructor | **PASS** (both named seams NON-BLOCKING, below) |
| 004031f0 stream deleting destructor | **PASS** (ICF caveat recorded, below) |
| 005074c0 array deleting destructor | **PASS** (trace↔binary divergence + ownership seam recorded, below) |
| 00402670 deleting dtor (string-map owner) | **CONFIRMED-STOPPED** |
| 00403060 deleting dtor (settings collection map owner) | **CONFIRMED-STOPPED** |
| 00c68050 RegisterThread | **CONFIRMED-STOPPED** |
| 00c681b0 RegisterThread caller | **CONFIRMED-STOPPED** |
| 00c681c0 bhkWorldCinfo ctor | **CONFIRMED-STOPPED** |

## Implemented rows — element-by-element

### 0082c310 — PASS
This lane's own disassembly of the binary body @0x82c310 gives the canon sequence, matched
1:1 by `NifStream::destroy()` (stream.rs, new at da8c8fe):
1. vtable write (ABI detail, no port counterpart needed);
2. stream at **+0x24C**, if non-null, deleting-destructor call with argument 1 → port
   `underlying = None` (drops the owned BinaryStream), first ✓;
3. stream at **+0x250**, same → port `backing = None`, second ✓;
4. call 0x82b4a0 = ClearTopLevelObjects → port `clear_top_level_objects()` at the same
   position ✓;
5. background pointer at **+0x2A4**, if non-null, deleting call with argument 1 — **after**
   ClearTopLevelObjects, as in the port's documented order ✓ (seam judged below);
6. map at **+0x274**: vtable reseat + RemoveAll (callee 0x6bd950), second vtable reseat +
   RemoveAll again, then free of the map storage at +0x27C via 0x89e890 → port
   `object_to_index.clear()` (seam judged below) ✓;
7. free of **+0x264** (0x89e890), then 8. free of **+0x254** → port releases
   `link_id_blocks` (= the +0x264 set; identity fixed by the flipped next-link-id-block
   row, whose canon reads the +0x264 base) before `link_ids` (= +0x254) — same order ✓;
9. fixed-string table at +0x234/+0x238 via callee 0x82b060 → port `fixed_strings.remove_all()`.
   This lane disassembled 0x82b060: it reads the count prefix at base−4, releases each
   string handle backward (skipping the null singleton at 0xe207a8), then deallocates the
   storage — the port's drop of each owned String + storage clear is the ownership
   equivalent ✓;
10. top-level array at +0x21C/+0x220 via ReleaseObjectArray 0x8875d0 → port
    `top_level_objects.remove_all()` (0x8875d0 disassembled: per-element refcount decrement
    with destructor call at zero, then storage deallocation = the port's SharedObject drop) ✓;
11. free of object-size storage at **+0x208** → port `object_sizes.remove_all()` (plain
    u32 data; canon frees storage only, port additionally drops no-op u32 values) ✓;
12. loaded-object array at +0x1EC/+0x1F0 via 0x8875d0 → port `loaded_objects.remove_all()`,
    the first and only release of loaded objects in the sequence, as in canon ✓;
13. free of object-group storage at **+0xCC** → port `object_groups.remove_all()` (plain
    group data, no per-element canon destructor) ✓.
Steps already emptied by `clear_top_level_objects` (top-level list, fixed strings,
object-size counters) find empty storage at their later turns in both canon (free/release
of an already-cleared array) and the port (remove_all on an empty array) — no double
release in either. `impl Drop for NifStream` calls `destroy()`; field drops afterwards
operate on emptied fields. `destroy()` is idempotent (all steps are clears/removals on
possibly-empty containers), so an explicit `destroy()` followed by drop is safe.

**Named seam 1 — background-task pointer absent: NON-BLOCKING.** This lane read the full
`NifStream` field list at da8c8fe: there is no background-load task pointer field at all
(only the `thread_status` / `thread_active` scalars and a `pause_hook`). Canon step 5 is
conditional on a non-null pointer; the port's pointer is constitutively absent, so the
conditional can never fire, nothing was ever allocated for that step, and nothing can leak
or be observed. The step's position in the order is preserved in the code's documentation.

**Named seam 2 — allocator-stage collapses under Rust ownership: NON-BLOCKING.** Two
collapses, both allocator/ABI detail with no observable data behaviour: (i) the map's two
RemoveAll stages (derived/base vtable phases over one hash table; the second pass runs on
an already-empty table) collapse into one `HashMap::clear()`; (ii) `clear()` retains the
bucket allocation where canon frees the map storage at that statement — the storage is
released when the stream itself is dropped (in the Drop path, immediately after
`destroy()` returns, as part of the same drop), which is the only point at which the canon
object also ceases to exist. The port additionally zeroes the link-id sets' counters where
canon leaves them stale on a dead object — a Rust-safety divergence on a dying object, not
observable in any defined canon behaviour.

### 004031f0 — PASS (flags&1 semantics verified in the binary; ICF caveat)
Binary shell @0x4031f0 (this lane's disassembly): call dtor body 0x403170; `testb $1` on
the flags argument's low byte; if set, deallocate `this` through the memory manager at
0x1090a78 (callee 0x86ba60); return `this` (eax = esi) on both paths. The ledger trace is
the same shape with the stream destructor as the callee. Port
`NifStream::destroy_deleting(flags) -> bool`: runs `destroy()`, returns `flags & 1 != 0`.
Every trace element matches: teardown first, deallocation predicate = bit 0 only (other
bits ignored, as `testb $1` does), and the canon "return this" is the identity under Rust
ownership — the caller already holds the stream, and the bool carries exactly the
deallocate-or-not information the canon caller acts on.
**Caveat (disclosed by the implementation lane, confirmed firsthand by this lane):** the
RTTI owner of the binary VA 0x4031f0 is `SettingT<GameSettingCollection>` (vtable
0xdb3a94, slot 0; this lane's RTTI walk), and its callee 0x403170 is that type's own
destructor body (disassembled: reseats vtable 0xdb3a94, calls 0x403080) — not the stream
destructor at 0x82c310. The NiStream deleting destructor is an identical-code-folded
sibling of this shell; the row's canon is the ledger trace (NiStreamDtor @fnv 0x00a66350),
and the implementation follows the trace exactly. The verdict rests on the trace, with the
folding noted for the coordinator.

### 005074c0 — PASS (ownership seam NON-BLOCKING; trace↔binary divergence recorded)
Ledger trace / decomp body @fnv 0x00a66070 (Holder66070): save the base pointer at +4,
reseat the vtable to the constant DAT_0109bd4c, call FUN_00a644a0 on the saved pointer,
deallocate `this` iff flags&1, return `this`. Port `LargeArray::destroy_deleting(flags)`:
`remove_all()` (drops every element and the storage), returns `flags & 1 != 0`. The
flags&1 return semantics match the binary shell pattern verified at 0x4031f0 / 0x402670 /
0x403060 / 0x5074c0 (all four shells: `testb $1`, conditional deallocate, return `this`).
**Divergence recorded:** the binary body at the row's own VA 0x5074c0 (this lane's
disassembly; RTTI owner `NiTArray<BGSCameraPath*, NiTMallocInterface<BGSCameraPath*>>`,
vtable 0xdd0840) reseats the vtable to 0xdd0840 and calls only the plain storage free
0x89e890 on the +4 pointer — no per-element release — whereas the trace's FUN_00a644a0 is
the element-releasing routine (its binary counterpart pattern is 0x82b060, disassembled
above). The two are folded lookalikes for different instantiations: the trace's holder is
the fixed-string-table-shaped holder (its vtable constant DAT_0109bd4c is the same one the
stream destructor writes at +0x234), whose elements are owned handles and are released;
the binary VA's instantiation holds non-owning raw pointers, whose storage-free-only step
has no port counterpart type (the port's `LargeArray<T>` never holds raw pointers).
**Seam judgement: NON-BLOCKING** — dropping elements is forced by Rust ownership (a
`Vec<T>` storage cannot be freed without dropping its elements), it matches the ledger
trace element-for-element, and for every element type the port's array actually holds
(owned strings, refcounted objects, plain data) the corresponding canon holder does
release its elements. The method has no call sites in the tree (verified by git grep at
da8c8fe: definitions only), so the divergence is latent in an uninstantiated template
form, not live behaviour.

## Stopped rows — blocker claims independently verified

### (a) 00402670 / 00403060 — CONFIRMED-STOPPED (both)
This lane's own RTTI walk of Fallout3.exe: vtable **0xdb399c**, slot 0 = 0x402670, type
descriptor `.?AV?$NiTStringTemplateMap@V?$NiTMap@PBDPAVSetting@@@@PAVSetting@@@@`
(NiTStringTemplateMap over Setting*); vtable **0xdb39e0**, slot 0 = 0x403060, type
`.?AV?$SettingCollectionMap@VSetting@@@@`. Both VAs are deleting destructors of
game-settings map types, not NiStream/NISTREAM types — exactly the implementation lane's
claim. Their shells (disassembled) call the settings-map destructor bodies 0x402490 /
0x402b10 respectively, then the same flags&1 deallocate pattern. This lane re-ran the
worktree check at da8c8fe (`git grep` over crates for GameSetting / SettingCollection /
BGSCameraPath / TaskManager / bhkWorldCinfo): **zero hits** — no owner type exists in this
worktree, so there is no port home for either row here. Blocker stands.

### (b) 00c68050 / 00c681b0 — CONFIRMED-STOPPED (both)
- Modernization category: RULES.md (owner-confirmed exception, 2026-12-04) lists
  CPU-thread execution substrate (「CPUスレッド実行基盤」) in the modernization layer,
  ledger-classified out of the 100% scope. RegisterThread is Havok TaskManager thread
  registration (critical section, <16 threads, 0x5000 stack block, thread-router init) —
  thread substrate by category and role, not game behaviour. Classification claim holds.
- Missing callee bodies: in the decomp unit, `hkMemorySystem::InitializeThreadRouter`
  (line 7366) and `PointerCallback::HandlePointer` (line 7371) appear only as
  declarations; the RegisterThread body (lines 7421–7441, read by this lane) calls both.
  No bodies exist in the unit, so the router-initialization element cannot be written
  faithfully. This lane also confirmed the thread-name string **"bhkTaskletThread" is
  absent from Fallout3.exe** (strings scan: 0 hits), so the binary cannot supply the
  missing elements either. (The 0x00c68xxx addresses are decomp-build addresses; the
  corresponding Fallout3.exe locations contain unrelated SEH/cookie stubs, so no binary
  body arbitrates these rows.)
- 00c681b0's whole body is the single call `g_01267830.RegisterThread()` (decomp lines
  7449–7453, read by this lane) on a global task-manager instance; with 00c68050 stopped
  and no TaskManager type in the worktree (git grep: zero hits), the caller row stops
  with it. Both blockers stand.

### (c) 00c681c0 — CONFIRMED-STOPPED
Decomp body read by this lane (lines 7546–7563) plus its constant block:
- **Runtime-initialised global:** `extern float FNV_f_01267b38; // runtime initialised
  (.bss)` — the +0x68 field is assigned from a global with no file value in the binary or
  the decomp. Cross-check in hkpworld.cpp: `extern float DAT_01267b38;` (line 1307) used
  live at line 1422 (`DAT_012677ac = DAT_011ac3a0 * DAT_01267b38`), exactly as the
  implementation lane reported. Assigning +0x68 would be a guess. Claim holds.
- **Missing base ctor body:** `FNV_bhkBaseCinfo` declares its constructor
  (`FNV_bhkBaseCinfo();`) with **no definition anywhere in the decomp tree** (this lane's
  grep for `FNV_bhkBaseCinfo::` across f3_decomp/src: zero hits). The derived ctor
  delegates to it, so the full body is not provable from evidence. Claim holds.
- **Binary side:** Fallout3.exe carries bhkWorldCinfo only as the plain-struct type
  descriptor `.?AUbhkWorldCinfo@@` (strings scan: the sole hit; no class-type descriptor,
  complete-object locator, or vtable), so no original ctor address is locatable that way.
  Claim holds.
- The provable elements the implementation lane recorded are also correct against the
  decomp constants this lane read: +0x29 byte = 0, +0x54 = bits 0x3DCCCCCD (0.1f),
  +0x24 = bits 0x7F7FFFEE, +0x10 vector setr (0.0, bits 0xC2C43334, 0.0, 0.0),
  +0xD1 = 3 (via FNV_b_011afe5c, commented 3), +0xA7 = 0, +0x28 = 3. Blocker stands on
  the two missing-evidence items alone.

No blocker was refuted; no stopped row returns to the implementable set.

## Flipped-row safety

The diff is +63/−0 in one file: two new methods on existing types
(`LargeArray::destroy_deleting`, `NifStream::destroy`, `NifStream::destroy_deleting`) and
one new `impl Drop for NifStream`. No existing function body, signature, or field is
modified, so no already-flipped NISTREAM row's code path changes. The only new runtime
behaviour is at `NifStream` lifetime end (Drop → destroy()): no flipped row executes
during drop, and the releases Drop performs are the same storages the previous
field-by-field drop released, now in canon order with the canon ClearTopLevelObjects
step included. `destroy_deleting` (both forms) has no call sites in the tree (git grep at
da8c8fe: definitions and the Drop-internal `destroy()` call only). **Confirmed: the diff
cannot change any already-flipped row's behaviour.**

## Naming grep

Decompiler identifiers (FUN_ / DAT_ / Cls_ / GlobalObjectO2) over the full diff text:
**ZERO hits** (this lane's grep over the re-fetched diff).

## Build/test evidence statement

None run by this lane (per assignment: no builds, no tests, no flips). The
implementation lane's record carries a VM `cargo check -p fo3_nif` PASS at da8c8fe;
this audit neither re-runs nor relies on it beyond noting it exists.

## Exact PASS list (flip-eligible on this record)

**0082c310, 004031f0, 005074c0** (3 rows) — with the 004031f0 ICF caveat and the
005074c0 trace↔binary divergence recorded above for the coordinator's ledger notes.

Held stopped: 00402670, 00403060 (settings-owner port-home), 00c68050, 00c681b0
(modernization category + missing callee bodies), 00c681c0 (runtime-initialised global +
missing base ctor body) — all CONFIRMED-STOPPED.
