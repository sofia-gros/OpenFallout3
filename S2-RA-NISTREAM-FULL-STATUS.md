# S2-RA-NISTREAM-FULL — VM FULL per-item re-audit of remaining NISTREAM rows (READ-ONLY) — DONE

Lane: S2-RA-NISTREAM-FULL (VM, read-only; no code changes, no builds/tests, no flips).
HEAD audited: w13 @ **34c58c4bddb7555cea53701938673dfd9641294c** (re-verified by this
lane via ssh-pc.sh at audit start: HEAD matches, `git status --porcelain` empty).
Port code read from the S2-CK-NISTREAM-R git-archive extraction of the same HEAD
(stream.rs SHA-256 40efcb65d378f3a08da7475a092d8903d2072d3a6c582edb5728abc14bed8a02,
header.rs 54a1db89f7b7ff773a7cd04fd0607304a67101fbb5eef49f9aa240bc5967d902).
Evidence sources: ledger-G069.tsv canon traces, f3_decomp nistream.cpp / nipath.cpp
bodies, and Fallout3.exe disassembly (objdump) as arbiter.

## Scope and totals

All rows S2-BATCH-7-STATUS.md held back: the 14 implemented-pending rows plus the
8 unimplemented rows it lists (22 total; the 5 ledger modernization rows untouched).

**Verdicts: PASS 5 / MISMATCH 7 / UNPROVEN 2 / NOT-IMPLEMENTED 8.**
Implemented-pending subset (14): PASS 5, MISMATCH 7, UNPROVEN 2.

## PASS (5) — element-by-element, binary-arbitrated where the traces left elements open

- **0082b000 WriteObjectLink** — the held element is now proven from the binary.
  Body @0x82b000: if the object's pointer equals the null-object singleton stored
  at global 0x00e207a8, write the 4-byte word at global 0x00e21060; else write
  GetObjectLinkId(object). This lane read both globals from Fallout3.exe:
  **0x00e21060 = 0xFFFFFFFF** (the BATCH-7 record's assumed value, now recorded,
  not assumed) and GetObjectLinkId @0x82a240 returns 0xFFFFFFFF for the singleton
  and for any object absent from the stream's pointer array (linear search,
  index on hit). Port `write_object_link`: None → NULL_LINK_ID (0xFFFF_FFFF);
  Some → object_to_index index, absent → 0xFFFF_FFFF. Every element matches
  (singleton modelled as None, the same representation the flipped 0082a240 row
  uses). Write goes through the backing stream's 4-byte write with position
  accumulation in both.
- **0082a500 GetLastLoadedFilePath** — canon: if global flag DAT_011f4780, copy
  m_acFilePathBuffer → caller buffer via CopyFilePath(0x104 dest, 0x103 count),
  flag = false, return true; else return false. Port `get_last_loaded_file_path`:
  registry last_path_available flag → copy of `stream_path` (the same buffer
  set_stream_path writes) truncated by copy_file_path at MAX_PATH_BYTES = 0x103,
  flag lowered, Some; else None. All elements match.
- **0082b500 ChangeObject** — binary @0x82b500 settles the trace's unnamed field:
  InterlockedIncrement(object+4); SetAt (callee 0x82b0b0, flipped row) on the array
  at **this+0x1EC** with index = dword at **this+0x294**; InterlockedDecrement with
  destructor call on zero. Port `change_object`: loaded_objects.set_at(
  load_object_cursor, object) — the +0x1EC array and the load-cursor field under
  the port's Rc model (temporary inc/dec is the canon spelling of the clone/drop
  the port performs). All elements match.
- **0082d150 InsertObject** — binary @0x82d150: index = array size (+0x0c), if
  index ≥ max size grow by grow_by (+0x14) via callee 0x82c0d0, SetAt via
  0x82b0b0, refcount inc/dec around it. Port `insert_object` is element-identical
  (top_level_objects.size / max_size / grow_by / set_size(index+grow) / set_at).
- **0082d1c0 StreamMatch::AddObject** — binary @0x82d1c0: map at this+0x274 lookup
  (callee 0xbea7b0) → present means return false; InsertOrUpdate (callee 0x880f70)
  with value = count field at this+0x1f8; append to the +0x1EC array at that count
  index, growing via 0x82c0d0 when index ≥ array max; refcount inc/dec around.
  Port `add_object`: identity-keyed object_to_index contains_key → false; insert
  (key, save_objects.len()); push. All elements match.

## MISMATCH (7) — exact corrections the binary/traces prove

- **0082a9e0 OpenFile** and **0082aec0 NiStreamLoadStandIn load** and
  **0082a540 SetStreamPath** — all three call the path standardizer, and the port's
  `standardize_file_path` is the inverse of canon. Binary arbitration: the actual
  standardize callee @0x8a0290 (called from OpenFile @0x82aa25 / @0x82aa25-area
  sites; the nipath.cpp decomp body @fnv 0x00aa2a00 agrees) converts **'/' (0x2f)
  → '\\' (0x5c)**, **drops a separator when the previous character was a separator
  and the index is > 1**, NUL-terminates at the output length, and returns whether
  anything changed. The port replaces '\\' with '/' and never collapses repeats.
  Correction: rewrite standardize_file_path to convert '/' → '\\' and collapse
  repeated separators after the first two characters. (Overlap check: the helper
  is called ONLY from these three rows' port bodies — lines 902/905, 926/929, 973 —
  so no already-flipped row is affected.)
- **0082a9e0 OpenFile — second element**: on open failure canon sets
  m_uiNativeThreadId = 1 and strcpy_s "Cannot open file." into
  m_acSecondPathBuffer; it does NOT touch an error code/message pair. The port
  instead calls set_error(CANNOT_OPEN_FILE=1, "Cannot open file.") and has no
  native-thread-id / second-path-buffer state. Correction: on the failure branch,
  set the thread-id state to 1 and store the message in the second path buffer
  (add that state to NifStream); do not set the error code/message pair here.
  (Remaining elements PASS: path copy at the 0x103 cap, last-path copy/clear,
  GetFile READ_ONLY 0x8000 + IsGood gate modelled by fs::read, LoadFile result
  propagation.)
- **0082a0e0 Save** — canon: m_pBackingStream = stream; virtual-table slot 16
  call; **m_pBackingStream = 0**; return result. Port `save_to_binary_stream`
  installs the backing stream and runs save_pipeline but never clears the slot
  (its own doc comment contradicts itself on this point; save_to_memory relies on
  taking the stream afterwards). Correction: clear the backing slot after the
  pipeline returns, restructuring save_to_memory to capture the written stream
  before the clear.
- **0082a330 GetObjectGroup** — canon returns m_kObjectGroups.m_pBase[groupID]
  with an unchecked index. Port `get_object_group` returns Option via .get(),
  yielding None out of range where canon reads unconditionally — the null/bounds
  guard difference of the 00826550 / 008f9cf0 adjudications. Correction: index
  the group array directly (panic-equivalent on out-of-range), no Option guard.
- **0082a400 RegisterObjects** — canon iterates m_kTopLevelObjects size and calls
  RegisterStreamables on every slot's object unconditionally. Port
  `register_objects` skips None slots (`if let Some`). Same adjudicated
  guard-difference class. Correction: invoke register_streamables on every slot
  in 0..size with no presence guard (slots must be non-optional in this loop).
- **0082c410 add-name (S_00a66480::FUN_00a66480)** — canon body: if Find(str) ==
  −1, names.add(str) (callee FUN_00a65f80); **return true unconditionally**. The
  lane record's claimed port counterpart, FixedStringTable::add, is the callee's
  model only: it has no Find dedup (a duplicate string is appended again) and
  returns the slot index / u32::MAX for the empty string instead of true.
  Correction: add the wrapper — look the string up in the table first, add only
  when absent, return true in all cases.

## UNPROVEN (2) — exactly what evidence is missing

- **004abee0 GetTexture** — canon body is a single call to the extern
  fnv_NiStreamGetTexture(textureName, texture) filling a NiPointer<NiTexture>;
  that callee lives in another canon file (bsshader/texture-manager side) and
  its behaviour is not in the nistream traces. The port substitutes an optional
  registry texture_resolver hook returning Option<String> (a name, not a texture
  object), None when no resolver is registered. Missing evidence: the canon
  callee's element behaviour and a port equivalent that produces a texture
  object (or proof a resolver is always installed with equivalent behaviour —
  no such installation exists in fo3_nif).
- **0082a110 FUN_00a633b0 (registry hook row)** — binary @0x82a110: a concrete
  call to 0x829410 with (object, 0). That callee is TextureFileEntrySetter::
  SetTexture (bstexturepalette.cpp; ledger-G067 row 00829410: spin-locked
  texture-cache registration with size-level maps and a file-entry map) — it is
  NOT an optional hook slot, and that cache does not exist in the port. The
  port's process_object_with_hook does nothing unless a consumer registers a
  hook, and no equivalent registration exists in fo3_nif. Missing evidence: a
  port implementation of the texture-cache registration, or proof the hook is
  always installed with equivalent behaviour.

## NOT-IMPLEMENTED (8) — no port counterpart exists (grep-verified over the w13 tree)

- **00402670 / 00403060 / 004031f0 / 005074c0** — deleting-destructor shells
  (dtor body + conditional g_memoryManager.Deallocate on flags&1, return this).
  No counterpart in the port (Rust ownership has no deleting-destructor entry
  points). The S2-BATCH-7 record notes the lane reclassification of these as
  modernization; the classification is a ledger decision — as functions they
  are not implemented.
- **0082c310 NiStream destructor (FUN_00a65300)** — full teardown sequence
  (delete input/output/background streams, ClearTopLevelObjects, two map
  RemoveAll passes, array frees, two ReleaseObjectArray calls). No Drop impl
  exists anywhere in fo3_nif; field-by-field Rust drop does not perform the
  canon ClearTopLevelObjects / stream-delete sequence.
- **00c68050 + 00c681b0 RegisterThread pair** — Havok TaskManager thread
  registration (critical section, <16 threads, 0x5000 stack block, thread
  router init). No counterpart in the port. (BATCH-7 record: lane-reclassified
  modernization — threading substrate; ledger decision.)
- **00c681c0 bhkWorldCinfo ctor** — field defaults from the trace's named
  constants; no bhkWorldCinfo type or constructor exists in the port tree.

## Naming grep

Decompiler identifiers (FUN_ / DAT_ / Cls_ / GlobalObjectO2) over the audited
files (stream.rs, header.rs at 34c58c4): **ZERO hits**. No row is affected.

## Build/test evidence statement

**On record at the same HEAD — no new PC batch is needed for the PASS list.**
S2-BATCH-7 (S2-BATCH-7-STATUS.md) ran at w13 @ 34c58c4bddb7555cea53701938673dfd9641294c:
`cargo check -p fo3_nif` exit 0 and `cargo test -p fo3_nif` exit 0
(3 passed / 0 failed / 0 ignored). S2-CK-NISTREAM-R additionally records a VM
cargo-check CHECK-PASS at the same HEAD. The 5 PASS rows above are therefore
eligible for coordinator bookkeeping flips on this record alone.

## Exact PASS list (flip-eligible)

**0082b000, 0082a500, 0082b500, 0082d150, 0082d1c0** (5 rows).

Held: MISMATCH 0082a9e0, 0082aec0, 0082a540, 0082a0e0, 0082a330, 0082a400,
0082c410 → fix lane (standardize rewrite is shared by the first three);
UNPROVEN 004abee0, 0082a110 stay pending; NOT-IMPLEMENTED 00402670, 00403060,
004031f0, 005074c0, 0082c310, 00c68050, 00c681b0, 00c681c0 stay pending.
