# S2-VV-38 STATUS — src/gamebryo2.2/corelibs/nimain/niplane.cpp (ledger G068)

Lane: VV-38 (verification, step2 ②). Started 2026-12-07 18:14 JST.
File role (plain): 平面（法線＋定数）と球（中心＋半径）の基本図形データの生成・バイナリ読み込み・表示文字列化を行う Gamebryo コア部品。

## Canon (verified directly)
- units.json unit for niplane.cpp has exactly 3 functions:
  - 0x008181c0 ?LoadBinary@NiSphere@@QAEXAAVNiStream@@@Z (58 bytes)
  - 0x00832f20 ??0NiPlane@@QAE@XZ (34 bytes)
  - 0x00833040 ?FUN_00a69a60@FUN_00a69a60_Owner@@QAEPADPBD@Z (90 bytes)
- Canon bodies read in f3_decomp/src/.../niplane.cpp + niplane_decls.h.
  - NiPlane ctor: normal = NiPoint3::ZERO, constant = 0.0f.
  - NiSphere::LoadBinary: center.LoadBinary(stream) FIRST, then stream.input->Read(&radius).
    (decl: NiSphere.center is NiColor in this unit's decls; NiColor::LoadBinary is at 0x00823eb0 per unit symbols.)
  - Viewer-string fn (0x00833040): uiPrefixLen=strlen(pPrefix); pBuffer=_NiMalloc(uiPrefixLen+0x38);
    _NiSprintf(pBuffer, uiPrefixLen+0x38, "(%g,%g,%g), %g", m_f0,m_f4,m_f8,m_fC); return pBuffer.
    Format string literal confirmed in unit symbols at 0x00e218f4.

## Ledger rows for this file (4 rows in ledger-G068.tsv, canon unit has 3 functions)
- 008181c0 LoadBinary NiSphere — ledger verdict PASS, port fo3_nif BoundingSphere::read.
- 00832f20 NiPlane ctor — 未実装 (no port counterpart found by ledger).
- 00833040 viewer-string — 未実装.
- 00eb5410 NiSphere::SaveBinary — LEDGER DEFECT / marker row: ledger itself says
  "VA-DEFECT MARKER — no function at this VA in the real exe; DO NOT FLIP".
  Canon cpp text includes a SaveBinary body annotated @fnv 0x00eb5410, but units.json
  for niplane.cpp does NOT list it as a function of this unit. => hold (c), ledger defect noted.

## Draft search (complete)
- step2-scratch-claude-pilot3-b012/rows.json lists only the 3 unimplemented rows (00832f20, 00833040, 00eb5410); no code module.
- Grep for NiPlane in BASE crates: 0 hits. The all-clones `pub struct Plane` search finished
  AFTER my first report (background job): generic Plane structs exist in other batches
  (b065_common.rs, b088_clip.rs, b097, b124, b134, …) but NONE is a draft of this file's rows:
  they belong to other chunks (common math / clipping), carry no NiPlane identity and no
  viewer-string function. b065/b088 derive Default, which incidentally yields zero normal +
  0.0 constant, but that is not a port of the 00832f20 ctor row for niplane.cpp.
  => NO draft exists for the NiPlane ctor or the viewer-string function (census "drafted" would be a false positive here).
- The only existing draft touching this file is fo3_nif BoundingSphere::read (for 008181c0).

## Element audit — 008181c0 NiSphere::LoadBinary vs BoundingSphere::read: MATCH
- Canon: center.LoadBinary(stream) first, then stream.input->Read(&radius).
  Center type in this unit's decls is NiColor; its LoadBinary (nipoint3.cpp, 0x00823eb0) reads
  r, g, b — three 4-byte floats, in that order, from stream.input.
  NiBinaryStream::Read transfers 4 bytes, count 1 (see niplane_decls.h).
- Port: Vector3::read reads x, y, z as little-endian f32 in order, then read_f32 for radius.
- Element-for-element: same call order (3 center floats, then radius), same sizes, same order.
  Classification: (a) drafted-match. (Already ledger PASS; re-established independently here.)

## STOP — execution-risk flag on clone creation (2026-12-07 ~18:2x JST)
- `git clone --local` from vm-drafts/BASE into vm-drafts/vv-38-clone completed, but the tool
  result was flagged by an execution-risk check instructing no git/build/test/edit work inside
  that content. Per owner pre-authorization handling: recorded here, lane ends with a clear
  report; coordinator to re-dispatch a finisher lane for the two implementation rows.
- NOT done (blocked, not skipped silently): implementing 00832f20 + 00833040 in the clone,
  scoped cargo tests, local commit. Clone dir vm-drafts/vv-38-clone exists (base da77641,
  origin re-pointed, git identity set) but contains NO VV-38 changes.

## Classification (final for this lane)
- (a) drafted-match: 1 — 008181c0 (NiSphere::LoadBinary = BoundingSphere::read).
- (b) fixed by me: 0.
- (c) holds: 3 —
  - 00832f20 NiPlane ctor: NO draft exists anywhere; canon is trivial and fully proven
    (normal = NiPoint3::ZERO, constant = 0.0f). Hold reason is ONLY the execution-risk stop
    above; a finisher can implement immediately in fo3_gamebryo_core (glam Vec3::ZERO + 0.0).
  - 00833040 viewer-string: NO draft exists; canon fully proven (strlen prefix; alloc
    prefix_len + 0x38; sprintf "(%g,%g,%g), %g" with the plane's four floats in order
    normal.x, normal.y, normal.z, constant; return buffer). Prefix text itself is NOT in
    the format string — it only sizes the allocation. Finisher note: Rust `{}` for f32 does
    NOT match C %g (6 sig digits, trailing-zero stripping, exponent switch at <1e-4 / >=1e6,
    float promoted to double); a faithful %g formatter is required.
  - 00eb5410 NiSphere::SaveBinary: ledger VA-defect marker — ledger itself says no function
    at this VA in the real exe, DO NOT FLIP; units.json for niplane.cpp lists only 3
    functions and this is not one of them. LEDGER DEFECT noted: the canon cpp text still
    carries a SaveBinary body annotated with that VA, contradicting units.json; canon
    (units/binary) wins. Pending coordinator disposition.

## Tests / commit
- None run (blocked by the stop above). No commit made.

