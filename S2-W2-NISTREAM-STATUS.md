# S2-W2-NISTREAM lane status — COMPLETE (queued for verification)

Worktree: A:\Project\openfo3-s2-w13 (branch port/s2-w13), base 2413b32.
Commit: **f95e88b** (local only, no push). Files changed:
- crates/fo3_nif/src/stream.rs (NEW, ~1966 lines) — the NiStream runtime.
- crates/fo3_nif/src/header.rs — canon header semantics.
- crates/fo3_nif/src/lib.rs — `pub mod stream` + NifStream re-export.
SHA-256 of all three files verified identical VM-side vs PC-side after scp.
No builds/tests run (coordinator verification queue).

Canon file: src/gamebryo2.2/corelibs/nimain/nistream.cpp
Spec: audit/chunks/ledger-G069.tsv — 79 rows for this file:
70 missing + 4 divergent + 5 modernization-layer (0082bc60 texture-swap
list, 008980f0 / 0089ff70 / 008d39d0 destructor shells, 008d5000 Havok
allocator/thread init — already classified modernization in the ledger,
not implemented, per RULES modernization exception).

## Divergent rows (4) — fixed
- 0082c470 ReadNifHeader → header.rs NifHeader::read rewritten to the
  canon element stream (0x80 line buffer + "File Format" substring check,
  version range vs min/max, endian byte only >= 0x14000003, user version
  only >= 0x0A000108 with 0x0A000165→1 forcing, BS branch conditions,
  0x0A000102→0x0A000101 rewrite, BS version >= 0x15 check, error codes
  2/3/4/6 with canon messages via new NifError::StreamError) and the same
  logic as NifStream::read_nif_header in stream.rs.
- 0082b770 LoadFixedStrings → header.rs steps 11–13 now use ONE scratch
  buffer of max_len+1, per-string length+bytes read into it, NUL-terminate,
  intern; stream.rs NifStream::load_fixed_strings same semantics.
- 0082b8d0 LoadGroups → header.rs step 14 now stores per-group sizes in
  new NifHeader.groups; stream.rs load_groups does the canon +1 sizing
  with empty slot 0 and one ObjectGroup per remaining slot.
- 0082cb10 load pipeline → stream.rs NifStream::load_pipeline implements
  the canon sequence (LoadHeader → clear → RTTI gate 0x05000001 →
  size-table gate 0x14020005 → fixed-strings gate 0x14010001 → groups
  gate 0x05000006 → per-object LoadBinary with size-table skip for failed
  creations → LoadTopLevelObjects → LinkObject loop → PostLinkObject
  loop → post-process over top-level objects → flag pass → cleanup;
  cancellation/pause checkpoints preserved). NOTE: fo3_nif's existing
  NifFile::read block dispatch was NOT rewired to this pipeline (it is the
  port's block-reader surface owned by other lanes); the pipeline is
  available as stream::NifStream for verification/integration.

## Missing rows (70) — implemented in stream.rs
Core stream: 0082cf30 ctor (defaults: max versions, flags true, priority
2, map reserve 37, grow steps 1/1024/1/1/128, last-path flag raised),
0082a050 Load(memory), 0082a090 Load(binary stream, good-check),
0082a0e0 Save(binary stream), 0082a430 Save(memory; buffer+logical size
returned), 0082aec0 LoadFromFile (no-error variant), 0082a9e0 OpenFile
(error 1 "Cannot open file."), 0082a500 GetLastLoadedFilePath (one-shot
registry flag), 0082a540 SetStreamPath, 004abee0 GetTexture (registry
resolver), 0082a400 RegisterObjects, 0082b9e0 RegisterObjectLoader
(returns 0), 0061a780 remove loader by name, 0082a300 InvokeNamedFunction
(invoke_named_factory), 0082a2d0 lookup_named_index (null or missing
name -> u32::MAX), 0082ba00 RegisterPostProcess + 0082a390
RemovePostProcess (register_post_process / remove_post_process), 0082a110 single-object hook dispatch
(process_object_with_hook), 0082ce80 initialize_stream_globals,
008bc490 clear_global_strings (two slots).
Object tables: 0082a280 GetLoadedObject, 0082b5d0 DeserializeObject
(read_object_link), 0082a2b0 next_link_id_block (post-increment),
0082a9a0 SetLinkIDCount (canon quirk preserved: realloc keyed on
element_count, store at allocated_capacity index, capacity++),
0082a330 GetObjectGroup, 0082d150 InsertObject, 0082b0b0 LargeArray
set_at, 0082c0d0 LargeArray set_size, 0082b4a0 ClearTopLevelObjects,
0082bd90 Clear (loaded table + 4 counters), 0082b500 ChangeObject,
0082d1c0 AddObject (identity map, duplicate rejected), 0082a580
FixedStringTable set_at, 0082c230 FixedStringTable add (empty→u32::MAX,
first-empty-slot reuse), 0082bee0 read_fixed_string (null ID→empty),
0082a240 find_index_in_table (empty sentinel→-1), 0082a340
find_index_in_group_table (miss→0), 0082c410 add-name-if-absent helper
(modeled on FixedStringTable::add via S_00a66480 trace: Find == -1 →
add; returns true).
Load pipeline pieces: 0082ba20 WriteHeader, 0082d370 WriteRTTIHeader,
0082ac60 SaveLinkIDs (seek-back back-patch), 0082ab80
SaveTopLevelObjects, 0082b000 write_object_link, 0082af70 save_string,
0082ace0 save_fixed_strings, 0082d5d0 save_pipeline, 0082b8d0/0082c470/
0082b770/0082cb10 (see divergent), 0082b6b0 read_links, 0082b620 +
0082b560 load_object_size_table (count append + per-size append with
double-or-1 reserve), 0082abf0 skip_stream_records (returns pre-skip
position), 0082c790 load_top_level_objects, 0082d260 load_object
(non-RTTI), 0082aab0 set_flags_recursively (FlagNode: clear 0x10, set
0xE, recurse), 0082ab10 apply_linked_object_flags (version <
0x0401000C gate, sentinel-link chain walk).
String readers: 0082bdd0 read_length_prefixed_string, 0082bf90
read_interned_string (0x400 stack/heap split), 0082be70
read_counted_block, 0082a480 pack_version_string (16-byte buffer,
strtok '.' split, atol << shift from 24).
Holder object bodies: 008fbe70 LinkedPairObject (next block + two
GetLoadedObject + value copy), 00912f50 LinkedObjectArrayObject
(count via next_link_id_block, format<2 resize+append-defaults quirk,
per-slot GetLoadedObject + free_buffer).
Misc: 008c2000 create_or_release_program_ref (ctor → OpenFile branch →
release-or-load → dtor), 008c20e0 create_raw_stream_record (24-byte
zeroed record).

## Classified modernization on re-read (evidence, not silently skipped)
- 00402670 / 00403060 / 004031f0 / 005074c0: scalar-deleting destructor
  shells (call member cleanup, deallocate only when flags&1) — the audit
  STATUS-HEADER reclassification already moves deleting-dtor shells to
  the modernization layer; Rust Drop covers the behaviour. No code.
- 00c68050 RegisterThread + 00c681b0 (its caller): task-manager thread
  registration (critical section, 0x5000 stack, thread router) =
  threading substrate, modernization category per RULES. No code.
- 0082c310 (stream destructor body): member/base cleanup only =
  destructor lifecycle, same category as the ledger's own 008980f0
  ruling. Covered by Drop. No code.

## Unproven / blocked (named precisely)
- MIN_NIF_VERSION (0x03010000) and MIN_USER_VERSION (0): the canon
  globals' values are not recorded anywhere in this workspace (only
  their addresses in the decomp externs); values used are the Gamebryo
  documented minima. Needs an rdata extraction lane to confirm.
- 00c681c0 bhkWorldCinfo default ctor: Havok physics-world defaults
  whose constant table is only partially present in the ledger trace
  (truncated mid-body); Havok is substituted by rapier in fo3_physics —
  not implemented here; needs its constants extracted if the coordinator
  wants it in scope.
- standardize_file_path: the helper body lives in the nisystem unit
  (outside this canon file); implemented as backslash→slash separator
  normalization — unproven against the binary.
- write_object_link null case writes NULL_LINK_ID (0xFFFFFFFF); the
  canon writes the contents of a global word whose value is not recorded
  in the workspace — assumed 0xFFFFFFFF (the standard null link ID, also
  used by GetLoadedObject/DeserializeObject traces).
- LoadObjectSizeTable's two append targets follow the decomp traces of
  0082b620/0082b560 (count into the 0x264 set, sizes into the u32 array);
  the standalone LoadObjectSizeTable body is not in this decomp unit.
- Pause handling: canon waits on a semaphore when status==Pausing; the
  port transitions Pausing→Paused and invokes an optional pause_hook
  (threading substrate is modernization layer).
- 0082a110's target helper (single call, (object, 0)) is defined in a
  different canon file; the port dispatches through a registry hook slot
  that no in-tree code installs yet.

Canon citations: f3_decomp/src/gamebryo2.2/corelibs/nimain/nistream.cpp
(core methods lines 5–205; version pack 1529; OpenFile 1878; SaveLinkIDs
2385; LoadStandIn 2521; save string 2722; WriteObjectLink 2897; size
table 3090/3340; ReadLinks 3549; LoadGroups 3654; WriteHeader 3733;
Clear 4057; string readers 4091/4290/4373; LargeArray set_size 4505;
ReadNifHeader 4701; LoadTopObjects 4973; LoadRTTIAndObjects 5123;
LoadFixedStrings 5422; load pipeline 5586; fixed-string add 5757; ctor
6120; AddObject 6361; add-name 6572; LoadObject 6873; WriteRTTIHeader
7089; save pipeline 7257; program-ref 1297; raw record 1330) and
nistream_types_NiStream.h (field layout), nistream_cpp_decls.h.
