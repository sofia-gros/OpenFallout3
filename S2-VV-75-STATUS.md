# S2-VV-75 — Fix lane for RA-82's 18 MISMATCH rows (wv-b07, f3blk_00540000_o2.cpp)

- Lane: VV-75 (fix only; no ledger flips, no push, no PC work; verdicts belong to a later independent re-audit lane)
- Owner pre-approval (operative header): project-own git/build/test output risk prompts are covered by the owner's standing pre-approval (2026-11-26, re-confirmed 2026-12-07); if one appears, record and continue. None encountered so far.
- Edit target (identified from S2-RA-82-STATUS.md / crate layout): the scratch crate `wv_b07_540000` in `~/workspace/openfallout3/step2-scratch-wv-b07/crate/` (modules m01–m52). This placement is NOT git-managed (`git status` in step2-scratch-wv-b07: not a git repository), so on edit I will record the changed-file list here instead of committing.
- Canon: `~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00540000_o2.cpp`, cross-checked against the per-VA extracts in `step2-scratch-wv-b07/bodies/<va>.cpp`.

## GATE STATUS — EDITING NOT YET RELEASED

Brief gate: do not edit until the next MG-45 lane freezes the same lineage's payload — i.e. until `~/workspace/openfallout3/mg-45/payload/` exists.

- Checked 2026-12-07 21:41 JST and again during this session: `~/workspace/openfallout3/mg-45/` does not exist at all. **Gate is CLOSED.**
- Per the brief, while the gate is closed I have done only: (1) full first-hand re-read of every canon body for the 18 rows, (2) read of every current port segment, (3) concrete fix + discriminating-test design per row (below). No port code has been modified, no tests run yet.
- Remaining work once the gate opens: apply the 18 fixes, add the 18 discriminating tests (plus update the one existing test that calls `read_script_token`, tests.rs:323), run the suite once (flock + CARGO_BUILD_JOBS=2 + private CARGO_TARGET_DIR under vv-75/, deleted after), save the log to vv-75/, and complete this file with per-row dispositions and counts read from that log.

## Canon verification summary

I re-read all 18 canon bodies in full myself (not just RA-82's notes). **RA-82's MISMATCH finding is confirmed against canon for all 18 rows.** Three rows carry a canon nuance that refines (does not contradict) RA-82's fix spec; canon wins per the brief:

- **005400f0**: canon writes `*ref` only when the entry exists AND `entry->unk08` is non-null (`if (entry->unk08) *ref = dynamic_cast<...>(entry->unk08);`). If the entry is missing or its form is null, `*ref` keeps its incoming value; for non-0x1C kinds `*ref = 0` unconditionally. The fix below models exactly that (incoming-ref seam + conditional write), which is stricter than RA-82's "return the entry ref identity".
- **00552d40**: the successor write is gated on the successor existing, and its value is itself conditional: successor HasFlag → successor.prev48 = this->prev48; else successor.prev48 = this->prev48 ? this->prev48->formID0c : 0. The port already computes that value correctly (`next_has_flag` arm); only the existence gate is missing. `parent44 = 0` is unconditional once idx != -1 (port's `clear-parent` matches).
- **00541e80**: canon writes back only for fields whose stored id is nonzero (`if (id) { ...; unkXX = dynamic_cast(...); }`); a zero field is already null, so "write resolved-or-None for nonzero fields, leave zero fields untouched" is exactly equivalent.

## Per-row fix design (to apply after the gate opens)

Discrimination key: **R** = the designed test fails at runtime against the pre-fix code; **C** = it fails to compile against the pre-fix code because the fix adds the missing seam input (the seam's absence is the defect); logic is still asserted concretely.

### 00544390 (m01 `gated_attach`) — dropped Part() null gate
- Canon: flag&1 branch does `part = object->Part(); if (part) part->FUN_00518c40(key,0,0,0);`
- Fix: add `part_present: bool` parameter; emit `part-update:{key}` only when `part_present` is true.
- Test (C): flag&1, gate/list ok, `part_present=false` → trace has no `part-update`; and `part_present=true` → it does.

### 00554c90 (m02 `forward_or_null`) — fabricated constant return `Some(1)`
- Canon: `object ? object->FUN_00824a50(singleton) : 0` — the callee's result pointer is returned verbatim (may be null).
- Fix: add `callee_result: Option<usize>` parameter; return it when the object is present, `None` otherwise; keep the `forward-call:global-singleton` event only on the present path.
- Test (C): present + `callee_result=None` → returns `None`; present + `Some(7)` → `Some(7)`. Pre-fix code returns `Some(1)` for both.

### 005422c0 (m08 `broadcast_item_flags`) — dropped null-item fallback to passed object
- Canon: `m = item ? item->Get() : obj->Get();` per slot; skip only when the resolved mid is null, its inner (unkBC) is null, or the cast fails.
- Fix: the slot encoding already distinguishes null item (`None`) / null mid (`Some(None)`) / cast result (`Some(Some(b))`). Add a `fallback: Option<Option<bool>>` parameter carrying the passed object's own mid/inner/cast chain, used whenever the slot is `None`.
- Test (C): items = `[None]`, fallback = `Some(Some(true))`, index 0 → the 15-step flag-call sequence is emitted; pre-fix emits nothing.

### 00546070 (m08 `clone_quest_entry`) — fabricated `Some((0,0))`
- Canon: `result->data = data; result->flag0C = flag0C; result->CopyFrom(this);` in that order.
- Fix: add `data: u32, flag0c: u8` parameters; on alloc success return `Some((data, flag0c))`. (Alloc-failure null-store remains recorded UB, not reproduced.)
- Test (C): `data=0x1234, flag0c=9` → `Some((0x1234, 9))`.

### 00559c90 (m12 `vector_insert`) — in-place branches never grow the Vec
- Canon: short-tail branch memmoves the tail up by `count`, fills the overflow past the old end, advances `last += count`, fills the gap; long-tail branch rotates the last `count` elements to the end and back-fills. Net computation in both branches: insert `count` copies of `value` at `at`, tail shifted, length grows by `count`.
- Fix: keep canon branch selection (realloc / short-tail / long-tail) and growth policy untouched; implement both in-place branches as an actual insertion (`values.splice(at..at, std::iter::repeat(value).take(count))`), which carries the canon computation instead of overwriting live tail data.
- Tests (R, same signature): RA-82's verified counterexample — values=[0,1,2,3], capacity 16, at=2, count=3, value=9 → [0,1,9,9,9,2,3] (pre-fix yields [0,1,9,9,3]); long-tail — values=[0,1,2,3,4,5], capacity 16, at=1, count=2, value=9 → [0,9,9,1,2,3,4,5].

### 005400f0 (m14 `read_script_token`) — dropped `*ref` out-param
- Canon: see nuance above. Error branch tests `!*ref && !hasRef` after the conditional write.
- Fix: replace `entry: Option<(bool, bool)>` with an entry seam carrying (a) `has_ref` = entry count field > 0, (b) `form_cast: Option<Option<u32>>` — outer None = entry missing or form null (no write), inner = the dynamic_cast result (may be None); add `initial_ref: Option<u32>` (the incoming `*ref`); add `ref_value: Option<u32>` to `TokenRead`. Logic: non-0x1C kind → `ref_value = None`; 0x1C + skip → `ref_value = initial_ref`; 0x1C + !skip + form present → `ref_value = form_cast`; otherwise `ref_value = initial_ref`. Error branch fires when !skip && ref_value.is_none() && !has_ref.
- Tests (C): kind 0x1C, entry with form_cast=Some(42) → `ref_value == Some(42)`; non-0x1C → `ref_value == None`; entry without form, initial_ref=Some(9) → `ref_value == Some(9)` and no error event. The existing tests.rs:323 call must be updated to the new seam shape.

### 00541a00 (m15 `search_file`) — selection counter decrements on the wrong subset
- Canon: `selected = draw % count` (count = data-bearing nodes); the copy loop decrements `selected` in the for-update for EVERY node; a copy happens only when the countdown reaches 0 on a data-bearing node; data is freed per data node; the function returns true whenever count > 0, even if nothing was copied.
- Fix: decrement for every node (an i64 counter passes through 0 exactly once, equivalent to canon's unsigned wrap for the ==0 test); copy only inside the data branch when the counter is 0. Return type becomes `(bool, Option<String>)` so "true, copied nothing" is representable: multi path with count>0 → `(true, chosen)`; count==0 → `(false, None)`; single path → `(found, single_found)`.
- Test (R in behaviour; signature change makes it C against pre-fix): RA-82's counterexample matches=[None, Some("a"), Some("b")], draw%2=0 → `(true, None)`; pre-fix returns `Some("a")`. Control: matches=[Some("a"), Some("b")], draw%2=0 → `(true, Some("a"))`.

### 0055e560 (m17 `guarded_apply`) — TLS restore/log order swap + missing counter clamps
- Canon: `err = tls; tls = saved; if (err) log(...)`; counter `DAT_0116d6bc` is incremented then clamped to 0 if negative, and decremented then clamped again.
- Fix: move the `restore-tls-error` event before the error-log event; add `counter: &mut i32` state — increment, clamp-to-0-if-negative (emit `clamp-counter` when a clamp fires), decrement, clamp again, in canon positions.
- Test (C): sub_error != 0 → trace index of `restore-tls-error` < index of the log event; counter starting at -5 ends at 0 with both clamps applied (inc: -4→0, dec: -1→0).

### 00543df0 (m44 `guarded_script_init`) — same two defects as 0055e560
- Canon: identical dance around the member init (FUN_005187a0), restore before the InitItem error log, clamps after both the increment and the decrement of DAT_0116d6bc.
- Fix: same shape as 0055e560: restore event before `log:inititem-errors`; add `counter: &mut i32` with both clamp stores.
- Test (C): trace order restore < log; counter starting at -3 ends at 0.

### 00552d40 (m20 `unlink_idle`) — successor fix-up unconditional
- Canon: after erase+compact, `nextIdle = list->data[idx]; if (nextIdle) { successor prev48 write (flag-conditional value); prev48 = 0; }`; `parent44 = 0` unconditional.
- Fix: add `next_exists: bool` to `IdleUnlink`; emit `fix-successor-prev:{...}` and `clear-own-prev` only when `next_exists`; keep `clear-parent` unconditional and keep the existing value computation.
- Test (C): `next_exists=false` → trace contains `clear-parent` but neither `fix-successor-prev` nor `clear-own-prev`; `next_exists=true` → both present.

### 005535e0 (m20 `clone_idle_form`) — remap fallback to original dropped
- Canon: `clone->parent = (map hit && mapped) ? mapped : parent;` and identically for previous.
- Fix: add `orig_parent: Option<u32>, orig_previous: Option<u32>` parameters; each result is the mapped value on `Some(Some(m))`, otherwise the original.
- Test (C): parent_map = None (miss), orig_parent = Some(77) → parent == Some(77); parent_map = Some(None) (mapped to null), orig_parent = Some(77) → Some(77); parent_map = Some(Some(5)) → Some(5).

### 00541e80 (m23 `resolve_body_part`) — resolved pointers never stored back
- Canon: each nonzero field is replaced by `dynamic_cast(lookup(remap(id)))`, including null on failure, in the order 6C, 68, 80, 7C, A0, A4.
- Fix: add `resolved: &[Option<u32>; 6]` seam (the lookup+cast result per field); for each field that holds `Some(id)`, emit the resolve event and write `*field = resolved[i]`.
- Test (C): fields[0] = Some(5), resolved[0] = None → after the call fields[0] == None (pre-fix leaves Some(5)); resolved[1] = Some(99) with fields[1] = Some(7) → fields[1] == Some(99).

### 00547010 (m28 `perk_differs`) — entry-count equality not enforced
- Canon: `if (node->FUN_0049fa20() != peer->FUN_0049fa20()) return 1;` before the pairwise walk.
- Fix: extend the cast seam tuple with `own_count: u32, other_count: u32`; return 1 when they differ, before walking pairs.
- Test (C): counts 2 vs 3 with only pairwise-equal entries supplied → returns 1 (pre-fix returns 0 because the longer side's extra entries never appear in `pairs`).

### 00545380 (m32 `save_note`) — payload-presence tested at the wrong Option level (types 1/2)
- Canon: type 1 writes TNAM only when `GetNoteText()` is non-null; type 2 writes XNAM only when `GetNoteTexture()` is non-null. In the port's encoding that is the flattened inner Option, as its own type-0/3 arms already do.
- Fix: arms 1 and 2 use `payload.first().copied().flatten().is_some()`.
- Test (R, same signature): note_type=1, payload=&[None] → trace has no `write-text:TNAM` (pre-fix emits it); note_type=2, payload=&[None] → no `write-xnam` event. Control: payload=&[Some(3)] still emits both.

### 0054d590 (m42 `load_object_record`) — endian fix after the scatter in the 24-byte branch
- Canon: in the legacy branch, `data.FUN_54d230()` runs on the 24-byte temp (only when the file flag is set) BEFORE the field scatter into m_data; the full-size branches run `m_data.FUN_54d260()` after their reads.
- Fix: move the `endian-fix-data` event inside the Data arm: for the 0x18 / base+0x18 shapes emit it after the read event and before `scatter-data24`; for the two full-size shapes keep it after the read as now.
- Test (R, same signature): chunks=[Data(0x18)], base_size=0x100, endian_fix=true → trace order `endian-fix-data` before `scatter-data24` (pre-fix: after); full-size control keeps fix after read.

### 00555360 (m45 `fetch_actor_node`) — fast-path return fabricated as constant true
- Canon: fast path returns `actor->unk1c->v094(actor)`, a pointer that may be null; slow path returns the built node (non-null when an actor is present, null when there is none).
- Fix: add `v094_result: Option<u32>` and `node_id: u32` inputs; return type becomes `Option<u32>` — fast path returns `v094_result`, slow path with actor returns `Some(node_id)`, no actor returns `None`.
- Test (C): fast path with `v094_result=None` → returns `None` (pre-fix returns true); fast path with `Some(11)` → `Some(11)`.

### 00545660 (m49 `load_note_record`) — note type frozen across the chunk loop
- Canon: the DATA chunk calls `ChangeNoteType(type)`, mutating `m_noteType`; the default arm dispatches SNAM/TNAM/texture chunks on the CURRENT type (type 0: SNAM→6C; type 3: SNAM→70, TNAM→6C).
- Fix: `NoteChunk::TypeByte` carries the new type byte (`TypeByte(i8)`); `note_type` becomes `&mut i8`; the TypeByte arm stores the byte into `*note_type`; Sound/Text/TextureChunk arms dispatch on the current `*note_type`.
- Test (C): chunks=[TypeByte(3), Sound], initial type 0 → `store-id:70` (pre-fix logic dispatches on the frozen 0 → `store-id:6c`); chunks=[TypeByte(0), Text] with initial 3 and a description present → no `store-id:6c`.

### 00556050 (m49 `get_or_create_anim`) — create-path return contradicts canon
- Canon: returns the anim object pointer in BOTH paths — the existing one, or the newly created `FUN_00470fd0` result (non-null) after `actor->Set(result)`.
- Fix: the create path returns `true` (non-null), like the existing path.
- Test (R, same signature): has_anim=false → returns true (pre-fix returns false); has_anim=true → true.

## Status

- Canon re-verification: DONE for all 18 rows (all RA-82 findings confirmed; 3 canon nuances recorded above).
- Fix design + discriminating-test design: DONE for all 18 rows (above).
- Code edits: BLOCKED by the MG-45 gate (see top). No files modified yet.
- Tests: not run yet (nothing to run until edits land).

---

## VV-75F finisher — fixes applied (2026-12-07)

- Lane: VV-75F (finisher for VV-75). Gate check: `~/workspace/openfallout3/mg-45/payload/` EXISTS (crates/fo3_esm + fo3_gamebryo_core incl. wv_b07 modules) — MG-45 payload frozen in scratch, gate RELEASED (PC transfer hold noted in brief does not block; freeze is what the gate required).
- Owner pre-approval header: no execution-risk prompt appeared during this lane's git/build/test output.
- Method: each fix applied exactly as VV-75's per-row design above, after comparing the design against the current code in `step2-scratch-wv-b07/crate/src/`. No design/current-code divergence required a canon-priority deviation; all 18 current-code shapes matched VV-75's description of the pre-fix code.
- No ledger flips, no push, no PC work, no sync to vm-drafts/wv-b07 (next MG lane's job).

### Changed files (scratch crate, not git-managed)
- `step2-scratch-wv-b07/crate/src/m01.rs` — 00544390
- `step2-scratch-wv-b07/crate/src/m02.rs` — 00554c90
- `step2-scratch-wv-b07/crate/src/m08.rs` — 005422c0, 00546070
- `step2-scratch-wv-b07/crate/src/m12.rs` — 00559c90
- `step2-scratch-wv-b07/crate/src/m14.rs` — 005400f0 (incl. `TokenRead.ref_value`)
- `step2-scratch-wv-b07/crate/src/m15.rs` — 00541a00 (return type now `(bool, Option<String>)`)
- `step2-scratch-wv-b07/crate/src/m17.rs` — 0055e560
- `step2-scratch-wv-b07/crate/src/m44.rs` — 00543df0
- `step2-scratch-wv-b07/crate/src/m20.rs` — 00552d40 (`IdleUnlink.next_exists` added), 005535e0
- `step2-scratch-wv-b07/crate/src/m23.rs` — 00541e80
- `step2-scratch-wv-b07/crate/src/m28.rs` — 00547010 (cast seam extended with own/other counts)
- `step2-scratch-wv-b07/crate/src/m32.rs` — 00545380
- `step2-scratch-wv-b07/crate/src/m42.rs` — 0054d590
- `step2-scratch-wv-b07/crate/src/m45.rs` — 00555360 (return type now `Option<u32>`)
- `step2-scratch-wv-b07/crate/src/m49.rs` — 00545660 (`NoteChunk::TypeByte(i8)`, `note_type: &mut i8`), 00556050
- `step2-scratch-wv-b07/crate/src/tests.rs` — existing `read_script_token` call at (formerly) line 323 updated to the new seam (entry `Some((true, None))`, `initial_ref=None` inserted); 18 new discriminating tests `vv75_*` appended.

### Per-row disposition (all APPLIED as designed)
| VA | Fix | Test | Kind |
|---|---|---|---|
| 00544390 | `part_present: bool` param; `part-update` only when present | vv75_00544390_part_gate | C |
| 00554c90 | `callee_result: Option<usize>` param returned verbatim; no fabricated `Some(1)` | vv75_00554c90_forward_result | C |
| 005422c0 | `fallback: Option<Option<bool>>` param used for null-item slots | vv75_005422c0_fallback_broadcast (44 events, incl. `flag-call:100:1`) | C |
| 00546070 | `data: u32, flag0c: u8` params returned as `Some((data, flag0c))` | vv75_00546070_clone_quest_values (0x1234, 9) | C |
| 00559c90 | both in-place branches now real insertion via `splice(at..at, repeat(value).take(count))`; branch selection/growth policy untouched | vv75_00559c90_vector_insert_inplace (RA-82 counterexamples: [0,1,2,3]→[0,1,9,9,9,2,3]; long-tail [0..5]→[0,9,9,1,2,3,4,5]) | R |
| 005400f0 | entry seam `(has_ref, form_cast: Option<Option<u32>>)`, `initial_ref` param, `TokenRead.ref_value`; non-0x1C zeroes ref, conditional write, error on `!skip && ref none && !has_ref` (canon nuance incl.) | vv75_005400f0_ref_out_param (form_cast 42 / non-0x1C None / no-form keeps incoming 9, no error) | C |
| 00541a00 | counter decrements for EVERY node, copy only on data node at 0; returns `(bool, Option<String>)` | vv75_00541a00_search_counter ([None,Some(a),Some(b)] draw%2=0 → (true,None); control → (true,Some(a))) | C (signature change; behaviour R) |
| 0055e560 | `restore-tls-error` before log event; `counter: &mut i32` inc→clamp→dec→clamp with `clamp-counter` events | vv75_0055e560_guarded_apply_order_clamp (-5 → 0, 2 clamps) | C |
| 00543df0 | same shape as 0055e560 around member init | vv75_00543df0_guarded_init_order_clamp (-3 → 0) | C |
| 00552d40 | `next_exists: bool` gates successor fix-up + clear-own-prev; `clear-parent` unconditional | vv75_00552d40_unlink_successor_gate | C |
| 005535e0 | `orig_parent/orig_previous` params; mapped `Some(Some(m))` wins, else original | vv75_005535e0_clone_idle_fallback (miss→77, mapped-null→77, hit→5) | C |
| 00541e80 | `resolved: &[Option<u32>; 6]` seam; write-back for nonzero fields in canon order | vv75_00541e80_resolve_writeback (Some(5)→None, Some(7)→Some(99)) | C |
| 00547010 | counts compared before pairwise walk, differ → 1 | vv75_00547010_perk_count_equality (2 vs 3 → 1) | C |
| 00545380 | type 1/2 arms use flattened inner Option (`payload.first().copied().flatten().is_some()`) | vv75_00545380_save_note_payload_level ([None] → no TNAM/XNAM; [Some(3)] control emits) | R |
| 0054d590 | `endian-fix-data` moved inside Data arm: 24-byte shapes emit it after read, before `scatter-data24`; full-size shapes keep it after read | vv75_0054d590_endian_before_scatter | R |
| 00555360 | `v094_result: Option<u32>`, `node_id: u32` params; returns `Option<u32>` | vv75_00555360_fetch_actor_node_result (fast None→None, Some(11)→Some(11), slow actor→Some(node), none→None) | C |
| 00545660 | `TypeByte(i8)` carries byte, stored into `*note_type: &mut i8`; dispatch on current type | vv75_00545660_note_type_mutates (TypeByte(3)+Sound → store-id:70; TypeByte(0)+Text from 3 → no store-id:6c) | C |
| 00556050 | create path returns `true` | vv75_00556050_get_or_create_returns_true (has_anim=false → true) | R |

### Test run (single run, per brief)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR=~/workspace/openfallout3/vv-75/target`, PATH pinned to rustup toolchain 1.99.1 bin, `cargo test` in `step2-scratch-wv-b07/crate` (crate `wv_b07_540000`).
- First invocation failed before compilation (`cargo: No such file or directory`, exit 127 — cargo not on default PATH); rerun with the toolchain PATH above is the one counted run. Log: `~/workspace/openfallout3/vv-75/test.log`.
- Result read from that log: **41 passed / 0 failed** (unit) + 0 doc-tests; exit 0. The 41 = 23 pre-existing tests + 18 new `vv75_*` tests, all 18 named `vv75_*` tests listed `ok` in the log.
- Private target dir `vv-75/target` deleted after the run. `vv-75/` now contains only `test.log`.
- Verdict/flips: none (independent re-audit lane's job).
