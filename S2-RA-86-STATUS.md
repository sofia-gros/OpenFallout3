# S2-RA-86 — Independent re-audit of the 18 RA-82 MISMATCH rows after VV-75 design / VV-75F application (wv-b07, f3blk_00540000_o2.cpp)

- Lane: RA-86 (judge only; no port-code edits, no ledger flips, no push, no PC work)
- Owner pre-approval (operative header): project-own git/build/test output risk prompts are covered by the owner's standing pre-approval (2026-11-26, re-confirmed 2026-12-07). None encountered in this lane.
- Scope: the 18 rows RA-82 judged MISMATCH (00544390 / 00554c90 / 005422c0 / 00546070 / 00559c90 / 005400f0 / 00541a00 / 0055e560 / 00543df0 / 00552d40 / 005535e0 / 00541e80 / 00547010 / 00545380 / 0054d590 / 00555360 / 00545660 / 00556050), as fixed by VV-75F in the scratch crate `wv_b07_540000` (`step2-scratch-wv-b07/crate/`, modules m01/m02/m08/m12/m14/m15/m17/m20/m23/m28/m32/m42/m44/m45/m49).
- Method: I read every canon body in full myself from `f3_decomp/src/f3staging/f3blk_00540000_o2.cpp` (via the per-VA extracts in `step2-scratch-wv-b07/bodies/<va>.cpp`, which are that file's bodies) and traced each fixed port function element-by-element (condition evaluation and order, iteration, assignment/calculation/call order, side effects, constants). RA-82/VV-75 conclusions were used only as a cross-check; every verdict below is from my own trace. For every seam VV-75F added, I checked the 00ae2490 rule: a real canon computation exists that produces exactly that seam value on a real path (named per row below) — no seam carries a value the port fabricates internally; the previously fabricated constants (`Some(1)`, `Some((0,0))`, constant `true`, constant `false`) are gone.

## Totals

- PASS: 18
- MISMATCH: 0
- HOLD: 0
- Total: 18

All 18 rows are flip-ready for MG-45F / a successor MG lane once PC connectivity is restored.

## Per-row verdicts

### 00544390 (m01 `gated_attach`) — PASS
Canon: gate callee first; inside, `list && object` required; `flag & 1` branch does `part = object->Part(); if (part) part->FUN_00518c40(key,0,0,0)`, else list insert. Port: gate event + early returns on gate/list/object absence (no side effects between the two null checks, so the reordered test is unobservable), and `part-update:{key}` is now emitted only when the new `part_present` seam is true. Seam producer: the canon `object->Part()` result's null-ness itself. The dropped gate element is restored.

### 00554c90 (m02 `forward_or_null`) — PASS
Canon: `object ? object->FUN_00824a50(singleton) : 0`, callee result returned verbatim (may be null). Port returns the `callee_result` seam verbatim on the present path (event only there) and `None` when the object is absent. No constant remains. Seam producer: the canon callee call itself.

### 005422c0 (m08 `broadcast_item_flags`) — PASS
Canon per slot: `m = item ? item->Get() : obj->Get()`; skip on null mid, null inner (unkBC), or failed cast; then the 15-step loop ((index+100,1) at k==index, else (k,0)+(k+200,0), plus (k*1000,0) always). Port now resolves a `None` slot through the `fallback` seam (the passed object's own mid/inner/cast chain, same encoding) and only skips when that chain also fails; non-null slots keep their own chain; the 15-step emission matches canon step-for-step (verified count 44 events for index 0 in the VV-75F test, which I re-ran). Seam producer: the canon `obj->Get()` chain.

### 00546070 (m08 `clone_quest_entry`) — PASS
Canon order: alloc, construct, `result->data = data; result->flag0C = flag0C; result->CopyFrom(this)`, return result. Port takes `data: u32, flag0c: u8` as inputs, emits heap-alloc → copy-data-and-flag → base-copy-from in that order, and returns `Some((data, flag0c))`. The fabricated `(0,0)` is gone. Seam producers: the source object's own `data`/`flag0C` fields. (Alloc-failure null store remains recorded UB, not reproduced — standing rule.)

### 00559c90 (m12 `vector_insert`) — PASS
Canon branch selection and growth policy unchanged by the fix and verified by me: count 0 no-op; size-overflow → noreturn length error (modelled as the `length-error` event, pre-existing); capacity short → grow to `cap + cap/2` (0 if that would pass 0x3fffffff), at least `size+count`, realloc with head copy / gap fill / tail copy / old free. Both in-place branches now perform a real insertion via `splice(at..at, repeat(value).take(count))`: short-tail net effect (memmove tail up, fill past old end, `last += count`, fill gap) and long-tail net effect (rotate last `count` to the end, back-fill) are each exactly "insert `count` copies at `at`, tail shifted, length grows by `count`" — I stepped both canon branches by hand. RA-82's counterexample now yields [0,1,9,9,9,2,3]; the long-tail case yields [0,9,9,1,2,3,4,5]. Mutation-confirmed (below).

### 005400f0 (m14 `read_script_token`) — PASS
Canon: `*len = 0`; kind = i16 at offset (+2); for 0x1C: slot i16 (+2); if !skip, entry lookup — `hasRef = entry->unk0C > 0`, and `*ref = dynamic_cast(entry->unk08)` only when the entry exists AND its form is non-null (otherwise `*ref` keeps its incoming value); kind re-read (+2); error + false when `!skip && !*ref && !hasRef`. Non-0x1C: `*ref = 0` unconditionally. Then `*len` i16 (+2), true. Port carries exactly this, including VV-75's canon nuance (stricter than RA-82's spec): entry seam `(has_ref, form_cast: Option<Option<u32>>)` distinguishes entry-missing/form-null (no write) from a cast result that may itself be None; `initial_ref` carries the incoming `*ref`; `TokenRead.ref_value` returns it; non-0x1C zeroes it; the error branch tests the post-write `ref_value`. Seam producers: the canon entry lookup, its form field, and the dynamic_cast.

### 00541a00 (m15 `search_file`) — PASS
Canon multi path: count = data-bearing nodes; `selected = draw % count`; the copy loop decrements `selected` in the for-update for EVERY node and copies only when it reaches 0 on a data-bearing node; data freed per data node; list destroyed + deleted; returns true whenever count > 0 even if nothing was copied; count == 0 deletes the list and returns false; null list returns false with no delete. Port now decrements an i64 counter for every node (passes through 0 exactly once — equivalent to canon's unsigned wrap for the ==0 test), copies only inside the data branch at 0, and returns `(bool, Option<String>)` so (true, None) is representable. RA-82's counterexample [None, Some(a), Some(b)], draw%2=0 → (true, None); control [Some(a), Some(b)] → (true, Some(a)). Mutation-confirmed (below).

### 0055e560 (m17 `guarded_apply`) — PASS
Canon order: part apply; save TLS error; InterlockedIncrement + clamp-to-0-if-negative; zero TLS error; sub apply; InterlockedDecrement + clamp again; `err = tls; tls = saved; if (err) log(...)`; then the form resolution tail. Port now emits `restore-tls-error` BEFORE the log event, and carries `counter: &mut i32` state with the clamp store (and `clamp-counter` event) after both the increment and the decrement, in canon positions; the rest of the trace (part-apply first, cast/resolve tail) matches. Seam producer: the canon global counter DAT_0116d6bc itself, now modelled as state instead of bare inc/dec events. Mutation-confirmed for the order swap (below).

### 00543df0 (m44 `guarded_script_init`) — PASS
Same dance as 0055e560 around the member init (FUN_005187a0), with the InitItem error log. Port: restore before `log:inititem-errors`; `counter: &mut i32` with both clamp stores in canon positions (inc → clamp → zero → init → dec → clamp → read/restore → conditional log). I traced the canon body in full (save previous, inc+clamp, zero, init, dec+clamp, read, restore, conditional log with form id) — port matches element-for-element.

### 00552d40 (m20 `unlink_idle`) — PASS
Canon: flag 0x40 branch — manager list 2, RemoveAt at found idx, compact, clear the flag, return. Main branch: erase-at (FUN_00455150) + compact, `parent44 = 0` unconditional, then `nextIdle = list->data[idx]` read AFTER the erase/compact and only when non-null: successor prev48 write (flag-conditional value: successor HasFlag → this prev48; else this prev48 ? its formID0c : 0) and `prev48 = 0`. Port now gates both the successor write and clear-own-prev on the new `next_exists` seam, keeps `clear-parent` unconditional, and keeps the pre-existing (correct) value computation. Seam producer: the canon post-compact `list->data[idx]` read itself.

### 005535e0 (m20 `clone_idle_form`) — PASS
Canon: `clone->parent = (map hit && mapped) ? mapped : parent`, identically for previous; then the children block (compact source, reserve to size, per-child vtable-slot clone + Set at the same index). Port takes `orig_parent`/`orig_previous` inputs and returns the mapped value only on `Some(Some(m))`, otherwise the original — covering miss and mapped-to-null exactly. Seam producers: the clone source's own `parent`/`previous` fields.

### 00541e80 (m23 `resolve_body_part`) — PASS
Canon: null owner or owner deleted-flag → return; each field whose stored id is nonzero is replaced by `dynamic_cast(lookup(remap(id)))`, including null on failure, in the order 6C, 68, 80, 7C, A0, A4. Port now writes `resolved[i]` back into each nonzero field in that order (kinds array matches: explosion, debris, explosion, debris, impact-set, impact-set), and leaves zero fields untouched — exactly equivalent per VV-75's canon nuance, which I verified against the body (each block is guarded by `if (id)`). Seam producer: the canon FUN_00454a40 remap + FUN_00455190 lookup + dynamic_cast chain per field.

### 00547010 (m28 `perk_differs`) — PASS
Canon order: cast (fail → 1); playable, trait, minLevel, numRanks, isHidden compares; FUN_00454550 base compare; conditions compare; `node->FUN_0049fa20() != peer->FUN_0049fa20()` → 1; then the pairwise walk (one-sided null → differs, with (own present, other null) returning 1 immediately inside canon). Port now compares `own_count`/`other_count` from the extended cast seam at exactly that position — after base/conditions, before the walk — and returns 1 on any difference, including other-longer, which the pairs walk alone could never see. Seam producer: the canon FUN_0049fa20() count call on each list.

### 00545380 (m32 `save_note`) — PASS
Canon: type 1 writes TNAM only when `GetNoteText()` is non-null (cType==1-gated pNoteData), type 2 writes XNAM only when `GetNoteTexture()` is non-null. Port's type-1 and type-2 arms now test `payload.first().copied().flatten().is_some()` — the flattened inner Option, same as its own (already correct) type-0/3 arms. With payload = [None] neither event fires; with [Some(3)] both fire. Mutation-confirmed (below).

### 0054d590 (m42 `load_object_record`) — PASS
Canon DATA handling: full-size shapes (base+0x1C typed read; other non-24 plain 0x1C read) run `m_data.FUN_54d260()` after the read when the file flag is set; the 24-byte legacy shape reads the temp struct, runs `data.FUN_54d230()` on the TEMP (flag-gated) BEFORE scattering its fields into m_data (unk10/14/19/18/00/04/08 order). Port now emits `endian-fix-data` inside the Data arm: after the read and before `scatter-data24` for both 24-byte shapes (typed base+0x18 and plain 0x18), and keeps it after the read for the two full-size shapes. Post-loop byte-18 range check (zero + log, in that order) also matches canon. Mutation-confirmed (below).

### 00555360 (m45 `fetch_actor_node`) — PASS
Canon fast path: `list.FUN_0044f600() && actor && !actor->FUN_004e7a00()` → insert actor into the list, return `actor->unk1c->v094(actor)` verbatim (may be null). Port returns the `v094_result` seam verbatim on that path — the fabricated constant `true` is gone. Slow path unchanged and re-traced by me: build node, existing-anim branch feeds/updates only on a found Bip01 node, no-anim branch creates + sets the anim object only on a found Bip01 node, returns the built node (`Some(node_id)`); no actor → None. Seam producer: the canon v094 virtual call itself.

### 00545660 (m49 `load_note_record`) — PASS
Canon: the DATA chunk reads one byte and calls `ChangeNoteType(type)`, mutating `m_noteType`; the default arm dispatches on the CURRENT type (0: SNAM→6C; 1: TNAM→description load; 2: texture chunks→note texture; 3: SNAM→70, TNAM→6C). Port now carries `note_type: &mut i8`, `NoteChunk::TypeByte(i8)` stores the chunk's byte into it, and the Sound/Text/TextureChunk arms dispatch on the current value — I verified each arm against canon's default switch, plus the fixed arms (EDID/OBND/FULL/MODL/MODT/ICON/YNAM→64/ZNAM→68/ONAM/XNAM) unchanged. Seam producer: the canon DATA chunk's own byte read, carried by the chunk value instead of a frozen parameter.

### 00556050 (m49 `get_or_create_anim`) — PASS
Canon: scope guard; `result = actor->Get()`; if result, log and return it; else `result = new FUN_00470fd0(actor, 0); actor->Set(result); return result` — a non-null pointer on BOTH paths. Port's create path now returns `true` (non-null), like the existing path. Mutation-confirmed (below).

## Test backing (own runs)

- Full suite, run once by me in the original crate: `cargo test` in `step2-scratch-wv-b07/crate/`, under `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR` under `ra-86/` (deleted after the run), toolchain PATH pinned as VV-75F did. Result read from `ra-86/test.log`: **41 passed / 0 failed / 0 ignored** (unit) + 0 doc-tests, exit 0. All 18 `vv75_*` tests listed `ok`. This independently reproduces VV-75F's 41/41.
- Mutation check (discrimination): in a throwaway copy of the crate under `ra-86/` (original crate untouched, copy and its target dir deleted after), I reintroduced the pre-fix defect in 6 rows while keeping the new signatures, and ran the suite once (`ra-86/mutation.log`): exactly the 6 corresponding `vv75_*` tests FAILED and everything else passed (35 passed / 6 failed):
  - 00559c90 — in-place branches overwrite instead of inserting → `vv75_00559c90_vector_insert_inplace` FAILED
  - 00541a00 — counter decrements only on data-bearing nodes → `vv75_00541a00_search_counter` FAILED
  - 00545380 — type 1/2 test the outer Option → `vv75_00545380_save_note_payload_level` FAILED
  - 0054d590 — endian fix moved after `scatter-data24` → `vv75_0054d590_endian_before_scatter` FAILED
  - 00556050 — create path returns false → `vv75_00556050_get_or_create_returns_true` FAILED
  - 0055e560 — log emitted before restore → `vv75_0055e560_guarded_apply_order_clamp` FAILED
- The remaining 12 `vv75_*` tests are C-kind (VV-75's classification, verified by me against RA-82's record of the pre-fix shapes): they call the functions with the new seam parameters / return types, so against the pre-fix code they fail to compile — the seam's absence was the defect. Their runtime assertions are concrete (e.g. 005422c0 expects the full 44-event broadcast through the fallback; 005400f0 expects ref_value 42 / zeroed / incoming-preserved with no error event; 00541e80 expects the stale id overwritten by None and by 99).

## Files

- `ra-86/test.log` — my own full-suite run (41/41).
- `ra-86/mutation.log` — mutation run (35 passed / 6 failed, exactly the mutated rows).

## Notes

- No port code was edited by this lane; the mutation copy lived only under `ra-86/` and was deleted, as were both private target dirs.
- PASS rows are flip-ready for MG-45F / a successor MG lane after PC connectivity recovers (per the brief; this lane flips nothing).
