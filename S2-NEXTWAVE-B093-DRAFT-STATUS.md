# S2-NEXTWAVE-B093-DRAFT — STATUS (DONE)

Lane: S2-NEXTWAVE-B093-DRAFT (VM-only, owner gaming — PC banned, no PC connection made).
Bundle B093: **88 rows**, all ledger-G345.tsv, all canon_file src/staging/blk_00a60000_o2.cpp
(source: step2-scratch-typefamily-census/typefamily.tsv bundle=B093 set, extracted directly;
rows.json + traces.txt + bodies/ in scratch ~/workspace/openfallout3/step2-scratch-nextwave-b093/).
GEN-CLEAR rows: none in set (family: 87 HAND + 1 ACC-LOADRET). HELD rows: 3.
Canon binding note: ledger VA != canon @fnv VA in this staging unit; bodies were bound by
symbol via build/units.json and extracted by symbol-name/@fnv match (all 88 found).

## Environment
- Clone: ~/workspace/openfallout3/vm-drafts/b093 (local clone of vm-drafts/BASE @ da77641,
  branch nextwave-b093-draft created locally, origin removed, no push)
- git identity sofia-gros / sofiagros4@gmail.com
- Cargo: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR in scratch (deleted after the run).
- No execution-risk notice appeared on the clone exec result, so the normal
  in-clone path was used (no scratch fallback needed).

## Result: implemented 68 / held 20 (of 88)
All implemented rows are in fo3_gamebryo_core (GameBryo/Ni layer), 12 new files,
each <= 400 lines, Japanese doc comments, no decompiler identifiers (grep: 0 hits).

### IMPLEMENTED (68)
| module | rows |
|---|---|
| ni_pixel_format.rs | 00827b40 byte-quad swap; 00827b80 component mask; 00827c70 pending-table release (refcount seam in-model); 00827cc0 apply settings; 00849200 free global alias (free seam) |
| ni_name_hash.rs | 004589e0 remainder; 00828c90 name compare ('.' rule); 00828cf0 name hash %713; 00828d50 clear-and-reset (0xb24 memset model in ni_hash_map? see note) |
| ni_hash_map.rs / ni_ref_map.rs | 00828d80 clear all buckets; 00828dd0 hash insert (key>>4)%1001; 00828e30 remove by key; 00828ea0 table get-first (7 buckets reverse); 00829050 name-table remove node (hash/prefix seams); 008290e0 find shader by hash (predicate seam); 00829170 map get-next iterator; 00829220 get by key; 00829640 find node by object (find seam); 008296a0 clear all slots |
| ni_geom_b093.rs | 00828f10 texture size level; 00830cb0 compare float arrays; 008315d0 median of three (compare seam); 00832fb0 plane from 3 points; 0083ecb0 frustum planes (Plane(normal,point) modeled as d = -(n.p), flagged for RA); 0083f930 clamp three to 1.0; 00849550 add scaled points; 0084aa40 transform point |
| ni_color.rs | 00836cd0 color set; 00836cf0 color add; 00836d20 color subtract; 00836d50 negate; 0083bf60 six-float init; 0083d0f0 color-state write (writer seam) |
| ni_stream_b093.rs | 0082ae20 write data; 008479c0 struct serialize; 0083d1f0 binary save x7; 0082fdc0 controller save (saver seam); 0082ff30 get file strings (string seams); 0083fbe0 copy culling data (base-copy seam) |
| ni_registry_b093.rs / ni_pool_b093.rs | 00833b70 bounds ctor (2 global-sourced fields as seam params, rest literal); 00833c80 nonzero scan flag; 00834ca0 release global strings; 0083c8f0 get item data; 0083ca40 stream entry update; 00471210 return node to pool (lock/CAS seams); 0082a010 global Test(1) x2 (seams); 0082a7f0 string field set (duplicate seam); 0082f8c0 dispatch if state four (dispatch seam); 00847f30 directional-light clone copy (base-copy seam) |
| ni_pixel_convert.rs / 2 / 3 | 00841490, 00841570, 00841630, 00841710, 008417e0, 008418c0, 00841950, 00841a00, 00841a90, 00841b60, 00841be0, 00841c90, 00841d20, 00841dc0, 00841e80, 00841f10, 00841fb0 (17 pixel converters + power-of-two; all pure byte math, traces followed field-by-field incl. index-3 blue field and 4-byte source stride quirks) |
| HELD but drafted (2, see below) | 00830ca0, 0083cb50 |

Note: 00828d50 ClearAndReset is implemented in ni_name_hash.rs as the fixed-size
zeroing model (0xb24 bytes + trailing int, returns self) — see file.

### HELD rows included in the draft (2) — reason
00830ca0 and 0083cb50 are HELD-marked but their bodies are trivial getters
(return field +0x2c; return u16 at +0x26). Following the precedent noted in the
brief (prior lanes included trivial getters), both are drafted in
ni_registry_b093.rs with the reason recorded here.

### HOLD (20) — named reasons
| VA | reason |
|---|---|
| 008491f0 (HELD) | assigns a global from BuildSqrtLut() — LUT-building callee unmodelled, global state |
| 00827d20 | NiPixelData construction + layout unmodelled (colors packing depends on it) |
| 00829790 | global lock + stream texture lookup callee + refcounted smart pointer teardown; globals unmodelled |
| 00829820 | global singleton teardown dispatch over unmodelled globals |
| 00829880 | global array teardown (2856-byte stride entries) + delete of unmodelled globals |
| 0082b340 | body is a single call into the unmodelled binary-stream load core |
| 0082f850 | owner-manager / file-open callees unmodelled throughout |
| 0082f940 | NiSourceTexture stream load: dozens of unmodelled stream callees, version branches |
| 008317d0 | output values come from unmodelled vtable + geometry callee |
| 00831850 | same unmodelled geometry callee decides all output fields |
| 00839090 | factory: body is only `new` of an unmodelled class |
| 0083c930 | vtable-slot call on the element decides side effects before the return read; callee unmodelled |
| 0083c9a0 | Prepare/Detach/array-remove callees unmodelled |
| 0083f470 | single unmodelled callee (with offset args) decides the return value |
| 0083f7c0 | factory: operator new(196) + Initialize + vtable address assignment (address value not in canon data) |
| 00845e90 | factory: operator new(0x58) + init callee + vtable address assignment |
| 00847f00 | ctor: base callee + vtable address assignment (address value not in canon data) |
| 00847f70 | factory twin of 00847f00 |
| 008496f0 | ctor: vtable/global address values not in canon data |
| 0084a510 | ctor: two vtable address assignments + two unmodelled base/setup callees |

## Tests (measured, VM)
- cargo check --tests first: passed after fixing 5 compile errors (lifetime seam
  shape, one cross-module import, one test borrow, one u8-shift semantics bug —
  the last was a real implementation bug: canon promotes to int before shifting).
- cargo test -p fo3_gamebryo_core --lib ni_ : **249 passed / 0 failed** (output
  observed directly; the filter matched the crate's ni_* modules, including
  66 new B093 tests; 840 filtered out). A 67th new test (00828d50
  clear-and-reset, added in a final self-audit) was verified in a separate
  ni_name_hash run: 10 passed / 0 failed. Four initial test failures were
  hand-computed expectation errors in this lane's tests, corrected against the
  canon formulas (implementations matched canon in those cases, except the
  u8-shift item above which was an implementation fix).
- Warnings attributable to the 12 new files: 0 (cargo check output greped by
  file name). Pre-existing warnings elsewhere untouched.

## Commit
- 98ea8d4 — "B093 draft: GameBryo pixel conversion, name/hash tables, color,
  geometry, stream and registry models (68 rows)" on branch nextwave-b093-draft
  in ~/workspace/openfallout3/vm-drafts/b093 (not pushed).
- Scratch (rows.json, traces.txt, bodies/): ~/workspace/openfallout3/step2-scratch-nextwave-b093/
