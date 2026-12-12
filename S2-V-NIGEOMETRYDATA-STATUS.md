# S2-V-NIGEOMETRYDATA verification — NOT flipped (re-audit divergences + build FAIL)

Lane: S2-V-NIGEOMETRYDATA (verification, Step C protocol). Target:
commit 353ce70 on A:\Project\openfo3-s2-w28 (branch port/s2-w28),
crates/fo3_gamebryo_core/src/geometry_data.rs +
texturing_property.rs (+2 module lines in lib.rs). Local scratch copies
in step2-scratch-nigeometrydata/ verified SHA-256-identical to the PC
commit files before auditing. Disk pre-check: A: 114.6 GB / C: 32.65 GB
free (both ≥ 30 GB floor).

## Independent element re-audit

Sources: ledger-G067 (nigeometrydata.cpp, 29 missing rows),
ledger-G069 (nitexturingproperty.cpp, 35 missing rows), ledger-G345
trace 008315d0 (MedianOfThree), and the f3_decomp canon bodies
(nigeometrydata.cpp / nitexturingproperty.cpp + staging
blk_00a60000_o2.cpp for FUN_00a69b40).

### nitexturingproperty.cpp — 35/35 rows element-exact
Map default ctor (flags (f & ~0x0eff) | 0x3100), Map value-ctor flag
packing formula verbatim, IsEquivalent, bump equality (six floats at
pointA[4..9] = luma scale/offset + bump matrix), shader equality
(+ id), parallax MatchesValue (+ offset), ParallaxMap ctor offset 0.5,
property ctor with base map (9 slots, flags &= 0xf00f scan, apply mode
forced to modulate 2<<1), SetDecalMap (slot = index+8, count bits 4-11
inc/dec in both the in-array and grow branches; tail call FUN_00a69b40
verified in decomp staging as the multitexture-bit update — set when
the new map is non-null or any slot ≥1 is occupied, which the port's
update_multi_texture() reproduces exactly because the decal slot is
≥8), CreateTexturingProperty, LinkObject (base step, flags &= 0xf00f,
i≥8 count increments, pre-0x14020005 slot 6/7 → 8/9 remap with the
added-shift loop and the added==2 empty-slot-9 case, ≥0x05000011
shader link), ApplyTextures (base gate, maps then shader maps),
property Equals (base name model, flags, counts, slot 5 bump /
slot 7 parallax dispatch, shader maps via shader equality),
InitializePoint3 names in canon order + default property, both
scalar-destroy rows as destroy functions, property LoadBinary (all
version gates: <0x14010002 apply-mode read, flags & ~0xff0,
<0x14020005 size+2 when count>6, SetLinkIDCount count+1 below
0x0303000d, presence read u32 below 0x04010000 / bool above,
<0x0303000d index++ from i≥5, slot 5 bump / slot 7 parallax from
0x14020005, ≥0x05000011 shader maps, UpdateMultiTexture at the end),
property + Map + ShaderMap SaveBinary (link id, flags, has-transform,
transform; shader id tail), BumpMap load (base + 6 floats), ParallaxMap
load (base + 4-byte offset read), Map LoadBinary (all gates incl.
<0x0a030004 two unused reads, <0x04010010 one unused read,
≥0x0a00010a transform), triple-array equality (008366e0), fixed
value 3 (00860780), empty stream result 0 (00e7cd40), skin-graph link
gate (008bac60), RTTI name, global accessor (modelled as the default
property), clamp/filter string builders (all cases + UNKNOWN!!!),
name lookup over the 10 names, CloneTo.

### nigeometrydata.cpp — 26/29 rows element-exact; 3 divergences
Exact: RTTI name, GetVertexCount, EnsureNormals (multiplier by
0xf000, alloc-if-null, memset-if-zero over count×multiplier),
NBT-method realloc (copy first vertex-count entries, zero the single
slot at vertex count when expanding), Create (bound over actual
count, flags under mask 0x0ffe) and its raw shell variant, AGD
HasSlot (all 15 cases incl. 13/14 = slot3 && high bits),
CompareVertices (flag bits 1/2/4/8, texture stride = vertex count),
RegisterStreamables, GetBound, SetDataConsistency / SetDirtyFlags
(packed-AGD early-out, masks 28672 / 0xfff), pending-unpack flush
(008316f0), GetBounds / StreamOut / KeyAndMode stream-binding
resolutions (mode formulas (flags&1)*2|1, bit-1 gate + mode 4/2 +
bit 0x20 propagation, key mode+bit1; fallbacks 0xc / default+0x10 /
own key+8 — the entry query's output-channel collapse is the lane's
disclosed DataStreamEntry model), LinkObject (gate 0x0a030007),
IsEqual (incl. the asymmetric color/texture presence guard verbatim,
bound after normals, texture count by texture-set mask), both stream
writers (00831dd0 flat float array; 00831e10 count doubled three
times with component size 4), default ctor (dirty &= 0x8fff,
vertices-dirty true), index quicksort (do-while scans, j==hi tail
case, recursion shape) with MedianOfThree matching the G345 trace
branch-for-branch, SaveBinary (full element order: group, vertex
count, keep, compress, has-vertex bool, vertices, texture-mask clear,
data flags, normal count ×3 by NBT, bound, colors, texture via the
×8 writer, dirty flags & 0x7000, AddExtraData), BuildIndexMappings,
GetViewerStrings (field order), AGD indexed release (0083c970).

DIVERGENCES (rows back to 中身が違う):
1. **GetSizeInBytes (008312c0)** — canon/decomp: the vertex term is
   conditional: `if (m_pkVertex != 0) total = vertices*3, doubled
   twice; else total = 0`. Port get_size_in_bytes adds
   vertex_count×12 unconditionally, even when the vertex array is
   absent.
2. **IsGeometryDataStreamable (00831680)** — canon/decomp: after the
   packed-AGD branch, `m_bBoundDirty = bWrite; m_bIsDynamic = true;
   return true` executes for every non-dynamic object. Port sets
   bound_dirty / is_dynamic only inside the packed branch; the
   non-packed path returns true without either assignment.
3. **Value ctor (00831e50)** — canon init list ends
   locked(false), writeLocked(false), saveVertices(true); at the
   same field offsets the default ctor names these
   isDynamic/boundDirty/verticesDirty, so a value-constructed object
   carries vertices-dirty = true (its SaveBinary therefore writes the
   arrays). Port from_arrays leaves vertices_dirty at the Default
   value false.

### NiBinaryStream seam (judged as a seam)
Save-side call order and widths match the canon bodies'
SerializeValue / WriteBinaryArray sequence in both SaveBinary
implementations (group → counts/flags → presence bools → arrays →
bound → dirty flags → AddExtraData; Map: link id → flags →
has-transform → transform; ShaderMap adds the 4-byte id). Load-side
read order in texturing LoadBinary / Map::LoadBinary matches the
canon ReadBinaryValue sequence and every version gate. Nothing is
invented behind the seam that changes element order. Two minor seam
observations (no byte-stream effect): Map::LoadBinary's canon first
step stream.ResetStreamState() has no counterpart call in the port's
map load (the property load sets the link-id count around it), and
the geometry LinkObject / IsEqual base steps are modelled fields
rather than calls. The real NiStream (fo3_nif stream.rs, NISTREAM
lane f95e88b) exists but this commit's in-module model does not
reference it — integration is a later lane's work, as the impl lane
disclosed.

### Naming
Clean: zero FUN_ / DAT_ / Cls_ / address-form identifiers in the two
new files (code and comments); the lib.rs diff is exactly the two
module declarations.

## Scoped build + test (PC, windowless)
CARGO_TARGET_DIR=A:\tmp\s2t-w28 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, crate fo3_gamebryo_core.
- cargo check -p fo3_gamebryo_core: **FAIL, exit 101** — 2× E0277:
  `Rc<RefCell<TextureSource>>` cannot be shared/sent between threads,
  required by the `static DEFAULT_PROPERTY: OnceLock<NiTexturingProperty>`
  at texturing_property.rs:43 (TextureMap.texture at line 214, maps
  field at line 511).
- cargo test -p fo3_gamebryo_core: **FAIL, exit 101** — same compile
  errors; 0 tests ran.

## Verdict
**NOT flipped.** Rows stay at their current classification pending:
(a) a fix lane for the 3 geometry divergences above, (b) a fix for
the E0277 (e.g. the default property must not sit in a Sync static
over Rc-carrying maps, or the shared texture handle must become a
Send/Sync form), then an S2-V-NIGEOMETRYDATA re-run (re-audit scoped
to the changed functions + check/test). S2-V-NIGEOMETRYDATA done;
slot released.
