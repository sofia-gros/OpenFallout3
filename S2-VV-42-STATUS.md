# S2-VV-42 — fix lane for niparticleinfo.cpp remaining 2 hold rows (ledger G072)

Started 2026-12-07 18:21 JST. Canon file: src/gamebryo2.2/corelibs/niparticle/niparticleinfo.cpp
Module: crates/fo3_gamebryo_core/src/particle_info.rs (created by VV-39, commit d3f1ff2).
Row G072:422 (Equals, VA 00ad16f0) already implemented + independently PASSed — NOT touched.

## Scope
- Row 1 — G072:421, VA 00ad16b0 ctor. Proof: INV-07 — global default point at 0x0108ec68 lies in .data
  virtual range beyond raw data (offset 0x148C68 ≥ SizeOfRawData 0x126800, < VirtualSize 0x23579C)
  → PE loader zero-fills → value provably (0.0f, 0.0f, 0.0f). Pre-check required: does anything in
  canon WRITE to that global? (in progress)
- Row 2 — G072:423, VA 00ad1770 LoadBinary. Proof: INV-07 — both point-load call sites call
  VA 0x00823eb0 (shared float×3 load, units.json nimain/nipoint3.cpp NiColor::LoadBinary):
  three 4-byte reads x/y/z in order via the stream-read primitive, each return added to the
  stream counter. Gate: file_version < 0x0a030005 for the rotation-axis local load.

## Write-check for the shared default point global (canon, read-only)
- Searched all of f3_decomp src/include for both canon names of the global (the niparticleinfo.cpp
  name and the raw-address name used in the staging blocks): 95 + 556 non-extern uses.
- Result: NO writes anywhere. No assignment to the global or its members, no bulk-copy with the
  global as destination (the memcpy hits copy FROM it), and several units declare it `extern const`.
  Every use is a read: value copies, comparisons, or passing it as a read-only fallback point input.
- Conclusion: model the ctor source as the proven constant (0.0f, 0.0f, 0.0f), not a shared
  mutable global.

## Stream model check (port)
- fo3_gamebryo_core convention: each module carries a minimal stream model recording the canon
  observable effects (cf. extra_data_net.rs NiStream counters, geometry_data.rs NiBinaryStream).
  The shared float×3 load's primitive is: one read call per element (element size, count 1),
  return value added to the stream's consumed counter after each call. The new module-local
  stream model in particle_info.rs represents exactly that, plus the file version for the gate.

## Implementation (crates/fo3_gamebryo_core/src/particle_info.rs, 296 lines)
- Row 1 (G072:421 ctor): `Point3ParameterData::new()` — value = proven constant default point
  (0.0, 0.0, 0.0), then x/y/z floats 0.0 and both counters 0, in trace order.
- Row 2 (G072:423 LoadBinary): `Point3ParameterData::load_binary` over a new module-local
  `ParticleInfoStream` model (file_version, input bytes, position, consumed counter, recorded
  read-size sequence). Point load = `ParticlePoint::load_binary`: three 4-byte element reads
  x/y/z, each return added to the consumed counter — the proven shared float×3 body behaviour.
  Gate `file_version < 0x0a030005` loads a local rotation-axis point and discards it; then
  x/y/z f32 and first/second u16 element loads in order.
- Equals row (G072:422) untouched. Naming grep over the file: zero decompiler identifiers.

## Tests (real run)
- `cargo test -p fo3_gamebryo_core particle_info` (flock, CARGO_BUILD_JOBS=2, private target,
  deleted after): **6 passed / 0 failed**, 1013 filtered out. New tests: ctor yields the zero
  default point + cleared fields; LoadBinary at gate version 0x0a030005 reads sizes
  [4,4,4,4,4,4,2,2], consumed 28; below gate (0x0a030004) reads [4×9,2,2], consumed 40, axis
  values discarded (later fields land correctly).

## Commit
- 718363b (local, no push), on top of d3f1ff2, branch vv-39-particle-info, 1 file +191/−4.

## Remaining holds
- None for this file. Both rows implemented on binary proofs (INV-07) + the canon write-check;
  verdict flip is for the separate re-audit lane.

## Progress
- 18:21 read VV-39 + INV-07 status files.
- Clone done: ~/workspace/openfallout3/vv-42/clone @ d3f1ff2, origin re-pointed, git identity set.
- Canon niparticleinfo.cpp read directly; ctor + LoadBinary bodies match the ledger traces.
- Write-check + stream-model check done (above). Implementing now.
- DONE 2026-12-07: implemented, tested (6/6), committed 718363b, target deleted.
