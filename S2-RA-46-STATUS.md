# S2-RA-46 STATUS — Independent re-audit of VV-13F2's 28 (b) rows, ledger chunk S003

Lane: RA-46 (judge ≠ implementer; no code written or fixed by this lane, no
ledger rows flipped, nothing pushed, the 37 hold rows were not judged).
Target: commit 9daa48a in ~/workspace/openfallout3/vm-drafts/vv-13f
(crate fo3_esm; chunk_scan.rs, slot_save.rs, spell_list.rs, scratch_text.rs,
singletons.rs), file src/f3staging/f3blk_00440000_o2.cpp.
Method: owner's 100% rule — for each row the canon trace was re-derived from
f3_decomp/src/f3staging/f3blk_00440000_o2.cpp (canon body read directly) and
cross-checked against the ledger-S003.tsv canon_trace, then compared
element-by-element (condition evaluation + order, iteration counts/order,
assignment/computation/call order, side effects, constants) against the port.

## TEST LEG (own run, fresh local clone ra-46 of vv-13f @ 9daa48a)

Command: PATH prepended with the 1.99.1 toolchain bin;
`flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR=target-ra46 (deleted after the run),
`cargo test -p fo3_esm --lib -- chunk_scan:: slot_save:: spell_list:: scratch_text:: singletons::`
Result: **25 passed; 0 failed; 358 filtered out** — baseline 25/25 confirmed
independently. (A green test does not override any element verdict below.)

## VERDICT TABLE — 26 PASS / 2 MISMATCH of 28

| VA | Port | Verdict |
|---|---|---|
| 00448b50 | chunk_scan.rs `advance_chunk` | PASS |
| 00448da0 | chunk_scan.rs `skip_group` | PASS |
| 00448f60 | chunk_scan.rs `FullFileSeek::seek_to` | **MISMATCH** (see §A) |
| 004490f0 | chunk_scan.rs `find_form_in_chunks` | PASS |
| 0044a2d0 | singletons.rs `random_source` | PASS |
| 0044f4b0 | singletons.rs `manager_singleton` | PASS |
| 00453590 | scratch_text.rs `write_description` | PASS |
| 00453630 | scratch_text.rs `description_differs` | PASS |
| 00453760 | scratch_text.rs `clear_scratch` | PASS |
| 004537a0 | scratch_text.rs `write_own_description` | PASS |
| 004537b0 | scratch_text.rs `load_text_from` | PASS |
| 00453800 | scratch_text.rs `fetch_description` | PASS |
| 00453960 | scratch_text.rs `get_description` | PASS |
| 0045aa10 | spell_list.rs `report_unflagged` | PASS |
| 0045aab0 | spell_list.rs `saved_size` | PASS |
| 0045ab80 | spell_list.rs `save` | PASS |
| 0045ad10 | spell_list.rs `write_lists` | PASS |
| 0045add0 | spell_list.rs `add_spell` | PASS |
| 0045ae40 | spell_list.rs `add_leveled_to` / `add_leveled` | PASS |
| 0045ae90 | spell_list.rs `add_form` | **MISMATCH** (see §B) |
| 0045af20 | spell_list.rs `differs_from` | PASS |
| 0045afe0 | spell_list.rs `load` | PASS |
| 0045b310 | spell_list.rs `load_from_stream` | PASS |
| 0045b430 | spell_list.rs `drain_list` / `clear_both` | PASS |
| 0045b4b0 | spell_list.rs `resolve_spells` | PASS |
| 0045b6e0 | spell_list.rs `copy_from` | PASS (representation note §C) |
| 0045e890 | slot_save.rs `save_block` | PASS |
| 0045edf0 | slot_save.rs `save_bookmark` | PASS |

## §A — 00448f60 MISMATCH: the report format-string element is unproven

Canon body (f3blk line 20432): on seek position == -1 the row calls the
report with the literal format
"MASTERFILE: SetFilePointer() in SetOffset failed with error:\n%s" and the
OS message. The ledger trace renders a different string
("MASTERFILE:() in SetOffset failed with error:\n%s"). VV-13F2 baked in
neither: the port's seam is `ChunkErrorSink::report_seek_failed(&message)`,
which carries only the OS message — the format string, an argument element
of this row's own trace, is not carried at all, so neither candidate string
is proven by the port. The same seam method is also used by 00448b50, whose
report call carries a different format (global DAT_00dbaf1c), so a future
sink cannot distinguish the two call sites from what the seam passes it.
All other elements of 00448f60 match exactly (cache free + size clear first;
chunk_position = offset; offset >= data_end → header zeroed, false; inner
seek; position = primary (+0x38) unless it is 0xFFFFFFFF, else fallback
(+0x150); -1 → report + false; reset pair zeroed; header zeroed; tail call
to the chunk-reset row; true). Verdict MISMATCH on the unproven
format-string element alone, per the no-conditional-pass rule. (For
00448b50 no ledger-vs-canon discrepancy exists — its format is an opaque
global in both — and its second report is a distinct seam method carrying
both of its arguments, so that row passes; the shared-seam conflation is
recorded here as the mechanism of the 00448f60 gap.)

## §B — 0045ae90 MISMATCH: blocked branch stores a stripped item

Canon body (line 2013): when the manager block flag (flag5A6) is set, the
row calls the add-spell row (0045add0) with the form itself reinterpreted
as a spell item — `(SpellItem*)form` — discards that call's result, and
returns true. The stored list entry is therefore the form object itself:
later rows read its real form id and its flags dword at +0x08 (e.g.
0045aa10 reports on `flags08 >> 5` and `formId`).
Port `add_form`: in the blocked branch it builds
`SpellItem::from_token(form.token())` — an item whose form_id and flags are
zeroed — and adds that. For a form whose spell/leveled cast succeeded, the
full item value was available in the seam (`SpellFormKind::Spell(item)` /
`Leveled(item)`) and is discarded. Concrete divergence: a blocked-added
spell whose flags bit 5 is set would be skipped by canon's 0045aa10 but
reported by the port (flags read as 0) with form id 0 instead of the real
id. All other elements match (non-blocked path: spell cast → add-spell
result, leveled cast → add-leveled result, neither → false, in that order;
the two casts both run before either branch, as in canon). Verdict
MISMATCH on the stored-item fidelity element of the blocked branch.

## §C — Representation note on 0045b6e0 (PASS)

Canon drains the destination's two lists with the 0045b430 row (leaving
each list's embedded head node present but empty), then walks the source
lists from their head nodes, AddHead-ing every non-null item (net effect:
reversed order). The port clones the source node vectors first, clears its
own lists to empty vectors, and AddHeads in the same order — same item
sequence, same reversal; the self-copy case likewise ends with no items.
The only residue is representation: canon lists retain a trailing empty
head node where the port's vectors end. Every consumer row in this batch
treats a trailing empty node and end-of-vector identically (walks stop or
skip at an empty node; counts count items only), so no element of any
judged row diverges. PASS, with the representation difference recorded.

## Per-row element evidence (PASS rows, condensed)

- 00448b50: group types (either) → +0x18, else +size+0x18 (wrapping);
  >= data_end → header zeroed, false; stream position != chunk position →
  seek(chunk_position, origin), chunk_position = stream position; == -1 →
  OS message report, false; reset pair [0,0]; header zeroed; header-type==0
  → read-header call, on success position pair [0,0] then finish call;
  still 0 → no-record report (file name, chunk position), false; else true.
  All in canon order.
- 00448da0: result 0; only state == group type: state=0, count-=24,
  result = advance call (bool→int conversion is the caller's seam). Order
  and constants exact.
- 004490f0: gate form && hasGroups && thread && thread->active (thread
  presence+active supplied as one seam bool); check_file → true at once;
  step(true); while header type == group-leader type step(true);
  record_type = type_table[form_type] (table entry's formID field
  pre-extracted by the seam), form_id read after; main loop while
  type != 0 && keep_looking: group header → check_group(header, true,
  false) ? step(true) : skip_group; type+id match → keep_looking=false,
  result=true, NO step call; else step(true). Exact.
- 0044a2d0 / 0044f4b0: body is exactly "return the one static instance's
  reference"; port returns the same &'static instance on every call
  (ptr::eq test in the leg). The canon structs' full field layout is not
  an element of these getter rows.
- 00453590: no object → nothing; shared length != 0 → write_chunk(tag,
  object.get(0, 0x43534544) bytes counted to length+1, NUL-padded/
  truncated to exactly that count); else write_chunk(tag, &[0]). Exact.
- 00453630: missing record → true; measured length (stored length, or
  byte length when stored == 0xffff) == 0 → false; else find(0,
  0x43534544 'CSED'): both present → strcmp(text, found); both absent →
  0; found only → -1; text only → 1; nonzero → true. Canon's
  length-inequality recheck compares the same global length to itself
  and can never fire; the port omits it as a branch, which is
  trace-faithful (no observable element). Lookup itself is a caller seam.
- 00453760: free data if present; then data, capacity, length, buffer
  count, owner count zeroed in exactly canon's order.
- 004537a0: whole body is the single delegation write_description(this,
  0x43534544); port is exactly that call.
- 004537b0: cast seam; on success shared text = source's
  Read(0, 0x43534544, 0) result and owner count = source count04, in
  that order; failed cast changes nothing.
- 00453800: !form → return; current-owner && shared length != 0 →
  return; owner becomes current; shared text cleared; source missing or
  owner file_offset == 0 → return (canon checks !source || !file04 after
  fetching the source — same net order, no side effects between); seek
  (the 00448f60 row) to file_offset else return; header type must equal
  type_table[form_type]; do-while scan: id match → read data_size bytes,
  shared text = buffer as a NUL-terminated string, return; advance
  false ends. (Modelling notes: the source-file token is a precomputed
  field seam, and a null file from the source — a canon null dereference
  — returns early in the port; both are outside defined canon behaviour
  / seam convention, not trace elements.)
- 00453960: blocked → no fetch; else form, or owner cast to a form when
  absent (a failed cast still calls the fetch row with no form, which
  returns at once — port equivalent), fetch with flags as the wanted id;
  result is the shared text, or the empty string when null.
- 0045aa10: both lists walked head-first, stopping at the first node
  without an item; report(0x4f4c5053 'SPLO', form_id) iff
  ((flags >> 5) & 1) == 0. First list fully before the second.
- 0045aab0: flags & 0x10 gate; base = 6 if block mode, +2; +4 per item
  in list 1, +4 per item in list 2 (item-holding nodes counted over the
  whole chain, head included); debug log (debug-enabled && stream info
  present) carries (result as u16, info form id, editor id via lookup,
  info flags dword at +5, line 0x51b); return base as i16 (result stored
  back into base first). Exact.
- 0045ab80: flags & 0x10 gate; start = position (read twice under debug
  in canon, same value); block mode: write 'BLOK' (0x424c4f4b), patch =
  position, write header word 0; count word written at count_patch =
  position with count starting from flags reset to 0; each list's item
  form ids in order via the form-id writer, count incremented per item;
  count backpatched as u16 at count_patch; debug log (end - start, line
  0x54f) when debug info present; block-mode backpatch
  *(u16)patch = position - patch (span includes the header word itself,
  patch taken before it was written). Exact.
- 0045ad10: flags word read at stream +0x17, bit 4 gate; per list in
  order: bookmark, write_reference(item token) + count per item-holding
  node, backpatch(count, bookmark). Exact.
- 0045add0: !item → false; any node with data == item → false; append;
  if this == player list && !blocked → player-add call(item); true.
- 0045ae40: !spell → false; player list computed first; this == player
  list → false (checked BEFORE the duplicate walk, as in canon);
  duplicate → false; append; true. (Shared core with the resolve row's
  leveled add, same order.)
- 0045af20: failed cast (other None) → true; per list pair: every item
  of mine must be found in other's corresponding list (miss → true),
  matched counted; other's item count != matched → differs. Canon's
  second-list count goes through the list-count call where the first
  uses an open loop; both are item counts and the port's uniform
  item_count matches both. Return value is the diff flag itself.
- 0045afe0: flags & 16 gate; block mode: read tag, != 0x424c4f4b →
  report against current record only when one exists (form id, editor
  id via lookup, version, flags, line 1371); header_at = position after
  the tag, header word read; both lists cleared; count word read; per
  id: spell → add_head to spells; leveled → append to leveled unless
  version < 71 && already in leveled list; else unknown-form report.
  Canon performs the form lookup twice (once per cast); the port's
  single lookup + kind is the same branch outcome. Final block check:
  end vs header_at + header, overrun/underrun reports with or without a
  current record (line 1407) — port's Option-carrying report variants
  preserve all four canon cases.
- 0045b310: !selected → return; clear spells, clear leveled (in that
  order); spell count > 0 → do-while exactly count reads, spell-cast
  successes add_head; leveled count likewise. Exact.
- 0045b430: per list (first, then second): while head holds an item —
  next node exists: head takes next's item/link, next node retired
  (its clear, then its free, through the seam, after the head mutation);
  no next: head item cleared. Head node survives emptied (port leaves
  exactly [None]).
- 0045b4b0: owner file fetched first (no owner → no file); walk while
  current node holds an item: id remapped through (id, file), looked
  up. Missing form: removal (head-removal when a next node exists or
  no previous; previous-relative removal otherwise, continuing at
  previous's next) THEN report (named: id + owner editor id; unnamed:
  id + owner form id; no owner: id alone) — removal before report, as
  in canon. Spell: node item replaced, player-add call iff this owner
  is an actor base and is the player base form, previous = current,
  advance. Any other form: same removal, then leveled forms go through
  the 0045ae40 row on this owner. Exact.
- 0045e890: block mode: 'BLOK' tag, header_position = position, header
  word 0 written; fixed fields value_10c(4), value_110(4), point(12),
  value_48(4), flag_cc(1) in order; mask from keys != 0xff && != 0xffff
  over 8 slots; mask byte; per active slot: key(2), values_5c(4),
  values_7c(4), values_9c(2), values_ac(4), descriptor index (0xff
  default, table IndexOf on hit, report + 0xfe when the slot object is
  missing — report emitted before the index byte is written, with
  form name/id, slot, group=key, action=values_5c in canon's format),
  index byte, object save(scale) when present; actor = form iff its
  actor test passes; sequence save(actor, override record else base
  record, scale); flag_114(1); actor chain (the port's closure carries
  the whole process-gate → model → holder → count>0 → entry → node →
  kind-of → find chain): on found, found=1 set before the
  version >= 0x40 write of the found byte, object save, actor float
  (0.0 without the +0x84 sub-object) written; version >= 0x40 && !found
  → found byte (0) written after the chain; debug log (end - start,
  line 0x15cf) when enabled with stream info; block mode: over-length
  report when end > header_position + 0xffff (the port's baked report
  text renders canon's format + arguments, file Animation.cpp line
  0x15cf = 5599) and header backpatch (end - header_position) as u16.
  The unconditional actor dereference after the chain gate is
  reproduced as an expect/panic on a missing actor (VV-13F2's noted
  precedent; canon dereferences unconditionally, so no guard was
  invented). Exact.
- 0045edf0: owner read first; fixed fields value_10c, value_110,
  point, value_48, flag_cc, value_d4(4), value_116(2) in order (the two
  fields the block writer omits, present here as in canon); reference
  list under a count bookmark (write_reference(reference), value(4),
  count++ per item node); active package reference written
  (package ? form : 0); package && its form: size bookmark over
  value_08, value_0c, value_14; excluded = base record's object only
  when both override and base records are present; mask over slots
  passing (!excluded || object != excluded) && key active; current
  key/object and package object read after the mask write, as in
  canon; per active non-excluded slot: key(2), values_5c(4),
  values_9c(2), values_7c(4), values_ac(4) — the 9c-before-7c order
  that differs from 0045e890, correctly kept distinct — descriptor
  index (0xfe on missing object, NO report in this row), object
  save(stream, scale), current/package index updates by object
  equality (None == None can set an index on an active empty slot,
  matching canon's pointer equality); closing writes flag_114(1),
  current_key(2), current_index(1), package_index(1). Exact.

## Scope compliance

Only the 28 (b) rows judged. The 37 holds (1 owner-decided UB, 9
diagnostics sink-family rows pending an owner-level decision, 27 other
named holds) were not judged and not decided. No ledger rows flipped,
no code fixed, nothing pushed. The ra-46 test clone remains at
~/workspace/openfallout3/vm-drafts/ra-46 with its target dir deleted.
