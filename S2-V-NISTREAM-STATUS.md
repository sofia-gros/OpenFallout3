# S2-V-NISTREAM verification — NOT PASS (rows NOT flipped)

Lane: S2-V-NISTREAM (verification only, no code fixed).
Target: worktree A:\Project\openfo3-s2-w13 (branch port/s2-w13), stacked
HEAD **fc147f6** (FIX1) on **f95e88b** (implementation), base 2413b32.
Canon file: nistream.cpp — ledger-G069, 79 rows (4 divergent, 70 missing,
5 modernization). Files audited at the PC HEAD, SHA-256 verified VM-side
after scp (stream.rs DEEA177D…, header.rs 54A1DB89…, lib.rs 4754435A… —
identical to the PC Get-FileHash values).

## Verdict: NOT PASS — two independent blockers

1. **Scoped build FAIL** (see below): `cargo check -p fo3_nif` does not
   compile — 6 errors. Tests never ran.
2. **Re-audit divergences in 2 of the 74 in-scope rows** (0082cb10 load
   pipeline, 0082d5d0 save pipeline), detailed below. All other audited
   elements match canon.

Rows stay in their current ledger state (4 divergent stay 中身が違う;
the 70 missing stay unflipped) pending a fix lane + S2-V-NISTREAM re-run.
The 5 modernization rows were not touched and stay skipped.

## Re-audit — PASS elements

### 1. Header semantics (0082c470) — PASS in both readers
Checked element-by-element against the ledger-G069 trace and the
f3_decomp body (nistream.cpp:4701) for both `header.rs NifHeader::read`
and `stream.rs NifStream::read_nif_header`; the two agree on every
observable element:
- 0x80 line buffer + "File Format" substring check; failure = code 2,
  "Not a NIF file" ✓
- version < MIN → code 3 "NIF version is too old."; version > MAX →
  code 4 "Unknown NIF version." ✓
- endian byte read only ≥ 0x14000003, default 1; != 1 → code 6
  "Endian mismatch." (stream.rs gates on a little-endian host exactly
  as canon's host check; header.rs errors unconditionally, equivalent
  on the little-endian hosts this port targets) ✓
- user version read only ≥ 0x0A000108, 0x0A000165 → forced to 1;
  < MIN (0, inert) / > MAX (11) → codes 3 / 4 with the canon
  "NIF user defined version …" messages (header.rs omits the inert
  MIN check only) ✓
- object count then sizes the object array at stream offset +0x1EC —
  the decomp namespace names it "TopLevelObjects" but the types header
  (nistream_types_NiStream.h, offsetof 492) identifies +0x1EC as the
  loaded-object array; the port's `loaded_objects` target is correct ✓
- BS branch: version > 0x0A000100 && (version ≤ 0x0A000108 ||
  user != 0); BS version read only > 0x0A000101; 0x0A000102 →
  0x0A000101 rewrite; three length-prefixed export strings; BS < 0x15
  → code 3 "NIF BSversion is too old" (check inside the branch, after
  the strings, as canon) ✓
- final SetEndianSwap(endian != 1) ✓
- Note (seam, not a divergence): canon's SetSize sets capacity only;
  the port also sets `loaded_objects.size = count` in the header and
  `top_level_objects.size = count` in LoadTopLevelObjects. Canon
  reaches the same sizes via SetAt during RTTI creation / top-level
  fill, so the post-load state is identical.

### 2. Constants (FIX1) — PASS
stream.rs: MIN_NIF_VERSION = 0x04020100, MIN_USER_VERSION = 0,
MAX_NIF_VERSION = 0x14020007, MAX_USER_VERSION = 11, MIN_BS_VERSION =
0x15. header.rs: literal minimum check 0x04020100, maximum 0x14020007,
user maximum 11. Both files agree; values match the RDATA lane's
binary evidence (S2-W2-NISTREAM-RDATA-STATUS.md). ✓

### 3. LoadFixedStrings / LoadGroups elements — PASS
- 0082b770: one scratch buffer of max_len + 1, per-string length+bytes
  read into it, NUL-terminated at [len], interned via set_at — in both
  header.rs (steps 11–13) and stream.rs `load_fixed_strings` ✓
- 0082b8d0: count + 1 sizing, slot 0 set empty, one ObjectGroup per
  remaining slot with its read size (stream.rs `load_groups`);
  header.rs stores the per-group sizes ✓

### 4. Spot-checks of the 70 implemented rows (10+ across families) — PASS
- BinaryStream/MemoryStream entry points: Load(memory) builds a memory
  stream and dispatches; Load(binary) good-check first (unusable →
  underlying slot cleared, false); Save(memory) returns buffer +
  logical size; OpenFile (0082a9e0) path copy/standardize + load-path
  copy, 0x8000 read buffer concept, failure = code 1
  "Cannot open file."; LoadFromFile (0082aec0) same path handling, no
  error recorded on open failure ✓
- GetLoadedObject (0082a280): post-incrementing sequential cursor over
  the link table, 0xFFFFFFFF → none, else loaded[link_id] ✓
  DeserializeObject/read_object_link (0082b5d0) same by-read-id ✓
  next_link_id_block (0082a2b0) post-increment ✓
- SetLinkIDCount (0082a9a0): canon quirk preserved exactly — realloc
  keyed on element_count (double-or-1), store at the
  allocated_capacity index, capacity++ (element_count untouched) ✓
- LargeArray set_at (0082b0b0) / set_size (0082c0d0): element-exact vs
  the traces, including the shrink-below-effective clearing loop ✓
- FixedStringTable set_at (0082a580, empty handle = empty string) and
  add (0082c230: empty → u32::MAX, first-empty-slot reuse, append via
  SetSize(size + grow_by) then set_at) ✓; read_fixed_string (0082bee0,
  null ID → empty — canon yields the null handle, the port's empty
  string is the same observable value); find_index_in_table (0082a240,
  sentinel → −1 before scan) ✓; find_index_in_group_table (0082a340,
  miss → 0) ✓
- Registries: RegisterObjectLoader returns 0 (0082b9e0);
  remove-loader-by-name (0061a780); InvokeNamedFunction (0082a300,
  miss → none); lookup_named_index (0082a2d0, null/missing →
  u32::MAX); RegisterPostProcess / RemovePostProcess first-match +
  break (0082ba00 / 0082a390); initialize_stream_globals (0082ce80:
  map + list created, last-path flag raised); clear_global_strings
  (008bc490, two slots) ✓
- Ctor (0082cf30): grow steps groups 1 / loaded 1024 / sizes 1 /
  top-level 1 / fixed strings 128, map reserve 37, thread priority 2,
  both stream flags true, versions = the MAX globals, error code 0,
  last-path flag raised ✓
- WriteHeader (0082ba20): element-exact — swap off, header line, MAX
  NIF version, little-endian byte, MAX user version, object count,
  BS block only when MAX user != 0 (BS version + three strings with
  length = strlen + 1), swap restored to !little_endian ✓
  WriteRTTIHeader (0082d370): first-seen name→index map, count, names
  via the length-prefixed writer, per-object index with 0x8000 for
  cloned ✓
- SaveLinkIDs (0082ac60): seek back by (position − start), rewrite the
  staged IDs in order, return true ✓ SaveTopLevelObjects (0082ab80),
  write_object_link (0082b000), save_string (0082af70), save_fixed_
  strings (0082ace0, size + max-length + per-entry length/bytes) ✓
- Clear (0082bd90): loaded array RemoveAll + the 4 counters zeroed ✓
  ClearTopLevelObjects (0082b4a0) as a standalone function ✓
  (but see the pipeline divergence below — the pipeline calls the
  wrong one)
- String readers: read_length_prefixed_string (0082bdd0, len ≤ 0 →
  none), read_interned_string (0082bf90, 0x400 stack/heap split),
  read_counted_block, read_links (0082b6b0), skip_stream_records
  (0082abf0, returns the pre-skip position) ✓
- pack_version_string (0082a480): 16-byte buffer, '.' split, atol <<
  shift from 24, −8 per token ✓ (minor seam: canon strtok collapses
  empty tokens and has no negative-shift guard; the port parses empty
  tokens as 0 and skips negative shifts — no effect on well-formed
  dotted versions)
- Holder bodies: LinkedPairObject (008fbe70: next block + two
  GetLoadedObject + value copy with second-default-0, then base load)
  ✓; LinkedObjectArrayObject (00912f50: count via next_link_id_block,
  format < 2 resize + append-defaults quirk preserved, per-slot
  GetLoadedObject + free_buffer) ✓; create_or_release_program_ref
  (008c2000: ctor → OpenFile branch → release-or-load → drop) ✓;
  create_raw_stream_record (008c20e0: 24-byte zeroed record; the
  canon vtable word is a Rust-modeling seam) ✓
- Flag pass: set_flags_recursively (0082aab0: clear 0x10, set 0xE,
  recurse non-null children) ✓; apply_linked_object_flags (0082ab10:
  skipped ≥ 0x0401000C, sentinel-link chain walk, flag word == 0
  gate) ✓
- LoadObjectSizeTable (0082b620/0082b560): count appended to the
  0x264 set, per-size appends with the double-or-1 reserve ✓
- LoadTopLevelObjects (0082c790) and non-RTTI LoadObject (0082d260,
  error 5 "<name>: cannot find create function.") ✓
- Load pipeline gate order (0082cb10), apart from the clear step
  below: header → cursor reset → RTTI gate 0x05000001 → size-table
  gate 0x14020005 → fixed-strings gate 0x14010001 → groups gate
  0x05000006 → bodies (failed creations skip via the size table) →
  top-level → link loop → post-link loop → post-process over
  top-level → flag pass → cleanup; cancellation checkpoints and the
  pause transition (Pausing → Paused + hook, threading substrate)
  preserved ✓

### 5. Unproven items / modernization — PASS (honesty check)
- bhkWorldCinfo ctor (00c681c0): NOT present in the port (grep: no
  bhkWorldCinfo) — not claimed implemented ✓
- standardize_file_path: port is separator normalization only, lane
  named it unproven; not claimed canon-proven here ✓
- write_object_link null word: port writes NULL_LINK_ID (0xFFFFFFFF);
  the lane named the canon global word unrecorded — still an assumed
  value, not claimed proven ✓
- Pause hook: port transitions Pausing → Paused and invokes an
  optional hook instead of the canon semaphore wait — named by the
  lane, threading substrate ✓
- The 5 ledger modernization rows (0082bc60, 008980f0, 0089ff70,
  008d39d0, 008d5000) stay skipped; the lane's extra modernization
  reclassifications (deleting-dtor shells, RegisterThread pair,
  stream dtor body) are consistent with the ledger's own dtor ruling ✓

### 6. Naming — PASS
grep for FUN_ / DAT_ / Cls_ / fnv_ / g_ui and decompiler-style holder
names over stream.rs + header.rs + lib.rs (code and comments):
**zero hits**. ✓

## Re-audit — DIVERGENCES (rows stay 中身が違う)

### D1. 0082cb10 load pipeline — wrong clear at the pipeline head
Canon (ledger trace + decomp FUN_00a65c60 body): after LoadHeader and
the 3 cursor resets, the pipeline calls **FUN_00a644f0 =
ClearTopLevelObjects** (0082b4a0: top-level list RemoveAll + fixed
string table RemoveAll + object-size entries zeroed with size and
effective size reset to 0).
Port `load_pipeline` instead calls `clear_loaded_objects()` — the
0082bd90 Clear() body (loaded array RemoveAll + 4 counters). The
port's own `clear_top_level_objects` exists and is element-correct
but is never called by the pipeline. Observable difference on a
reused stream: canon clears stale top-level objects, fixed strings
and the object-size counters before the gates; the port leaves them
(and clears the loaded array early, which canon only does in the
final/abort cleanup).

### D2. 0082d5d0 save pipeline — WriteData omitted; final RemoveAll target wrong
Canon (ledger trace + decomp FUN_00a66850 body): … SaveFixedStrings →
UpdateTextureSwapList → **WriteData()** → per-object SaveBinary/size
loop → SaveTopLevelObjects → BackPatch(starting offset) →
RemoveAll on the array at **+0x1EC** → map RemoveAll → true.
+0x1EC is the stream's object array (types header offsetof 492; in
the save shell its base at +0x1F0 / count at +0x1F8 are the save
objects) — i.e. the object array, NOT the top-level list at +0x21C.
Port `save_pipeline`: (a) no WriteData step at all — the lane report
never mentions it; whatever bytes/state WriteData produces are
absent from the port's save path; (b) the final cleanup calls
`top_level_objects.remove_all()` instead of clearing the save-object
array (`save_objects` is left populated), alongside the (correct)
object-to-index map clear.

## Scoped build+test (PC, windowless) — FAIL
Disk first (floor 30 GB): **A: 111.85 GB free, C: 32.66 GB free** —
build proceeded. Worktree A:\Project\openfo3-s2-w13 @ fc147f6, clean
status. cargo = C:\Users\metal\.cargo\bin\cargo.exe,
CARGO_TARGET_DIR=A:\tmp\s2t-w13 (private), CARGO_BUILD_JOBS=6.

- `cargo check -p fo3_nif` → **exit 101, 6 errors**:
  2× E0606 (casting `*const RefCell<dyn StreamObject>` as `usize`
  invalid — the identity key in add_object / write_object_link),
  1× E0308 (mismatched types), 1× E0502 (cannot borrow `*out` as
  immutable while mutably borrowed — read_counted_block),
  2× E0503 (cannot use self.bs_version / self.little_endian while
  mutably borrowed — write_header). 0 crates compiled.
- `cargo test -p fo3_nif` → **exit 101** (same compile failure);
  **0 tests ran** (no pass count).

## What a fix lane must do
1. Fix the 6 compile errors in stream.rs (identity key for
   Rc<RefCell<dyn StreamObject>> — e.g. key on the Rc data pointer
   via Rc::as_ptr on the inner value or a *const () cast path;
   borrow splits in write_header and read_counted_block; the E0308).
2. 0082cb10: call the ClearTopLevelObjects body at the pipeline head
   (after the cursor resets), keeping the final/abort cleanup as-is.
3. 0082d5d0: identify and implement canon's WriteData step in the
   save pipeline (its body is a vtable callee outside this canon
   file — extract what it writes before claiming the row), and make
   the final RemoveAll clear the save-object array, not the
   top-level list.
Then S2-V-NISTREAM re-run (scoped to D1/D2 + build/test; the rest of
this audit stands).
