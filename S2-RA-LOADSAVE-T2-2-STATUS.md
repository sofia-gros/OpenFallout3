# S2-RA-LOADSAVE-T2-2 — status (COMPLETE)

Independent element re-audit of commit b893cd4c025568a4791dc7001d549c131fe9fd92 (parent 268bfb6) on PC worktree A:\Project\openfo3-s2-w13. VM work only; no PC builds/tests; PC used read-only (git log/diff/show). Evidence: REAL Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 verified) disassembled by me with capstone (scratch: ~/workspace/openfallout3/s2-ra-loadsave-t2-2-scratch/dis_a.txt, dis_b.txt, dis_c.txt) + each row's own ledger TSV trace. Implementation's status file and tests NOT used as evidence.

## Scope / integrity checks
- git diff 268bfb6..b893cd4 on PC: ONLY crates/fo3_nif/src/stream_load_save.rs differs (+384/−3); worktree clean. File at b893cd4 SHA-256 07e4928b9cc2d8d679600fe639a43d9db2c4c9d5a45f243411376d7b64386a6d (certutil on PC) matches the VM copy audited.
- Spec table: exactly 46 entries, all (class_name, is_load) pairs unique (script-verified) — no double-claimed row.
- Naming grep over the committed file: FUN_ / DAT_ / Cls_ / GlobalObjectO2 / canon_va / hex canon addresses — ZERO matches (only pre-existing parent words "canon order" in module docs).

## Ledger assignment (established by grep of audit/chunks/)
- ledger-G060.tsv: 008cbc10, 008d0540, 008d1ca0, 008d1d80
- ledger-G067.tsv: 0083baa0, 00849c40, 00851810, 00851850

## Per-row verdicts (each body re-derived from the exe, element by element)

- 008cbc10 NiBSplineColorInterpolator LoadBinary (G060) — PASS. Exe: direct call to 008d1ca0 (the NiBSplineInterpolator Load body itself) FIRST → call 0083faa0 on this+0x1c, which I disassembled: 4 reads of 4 bytes at +0/+4/+8/+0xc = 16-byte colour sub-load → underlying-stream read (vtable+8) of 4 bytes at this+0x2c, component size 4, count 1. Port: BaseCall, SubObject("color_value") via read_float_array into [f32;4], Field("key_index") via read_i32 (4 bytes). Order, widths, offsets all match.
- 008d0540 NiBlendBoolInterpolator SaveBinary (G060) — PASS. Exe: base save call 008b1ee0 first → backing-stream write (stream+0x250, vtable+0xc) of exactly 1 byte at this+0x30. Port: BaseCall, Field("bool_value") via write_u8(bool as u8). Match. (Verified against its OWN exe body, not its Load mate.)
- 008d1ca0 NiBSplineInterpolator LoadBinary (G060) — PASS. Exe: base load call first → 4-byte reads at +0x0c and +0x10 (start/end) → two resolve calls (0082b5d0), each followed by release-old/addref-new assignment storing at +0x14 then +0x18. Port: BaseCall, Field start_time (read_float), Field end_time, Link("transform_data") and Link("spline_basis_data") as two caller resolve callbacks stored as resolved indices in that order. Match.
- 008d1d80 NiBSplineInterpolator SaveBinary (G060) — PASS. Exe: base save call 008cbd30 first → backing writes of 4 bytes at +0x0c, +0x10 → two stream vtable+0x30 link calls passing fields +0x14 then +0x18. Port: BaseCall, write_float x2, save_link callback x2. Match. (Verified against its OWN exe body, not #11's port code.)
- 0083baa0 NiCamera SaveBinary (G067) — PASS, every tasked constant verified in the exe: AV-object base save call 00826fe0 first → write of size 2 from a local initialised to 0 (u16 const-0 flags) → six size-4 writes at +0xdc/+0xe0/+0xe4/+0xe8/+0xec/+0xf0 (frustum L/R/T/B/near/far) → 1-byte write of the byte at +0xf4 (orthographic) → four size-4 writes at +0x100/+0x104/+0x108/+0x10c (port minU/maxU/minV/maxV) → size-4 write at +0x110 (trailing f32) → stream vtable+0x30 link call with literal push 0 (null scene link) → two size-4 writes of value 0 (u32 0 counts). Port save_camera reproduces this exact sequence: write_u16(0), 6 write_float, write_u8, 4 write_float, write_float trailing, save_scene_link callback once, write_u32(0) x2; spec ops match op-for-op (ConstAssign flags, Link scene, ConstAssign item_update_count x2). Match.
- 00849c40 BSPackedAdditionalGeometryData SaveBinary (G067) — PASS. Exe: base save call 0083d740 first → backing writes of 4 bytes at +0x2c then +0x30. Port: BaseCall, write_float(first_value), write_float(second_value). Match. (Own exe body, not its Load mate.)
- 00851810 BSResizableTriShape SaveBinary (G067) — PASS. Exe: tri-shape base save call 00863110 first → backing write of 4 bytes at +0xc4. Port: BaseCall, write_u32(extra_value). Match.
- 00851850 BSResizableTriShape LoadBinary (G067) — PASS. Exe: tri-shape base load call 00863100 (distinct from the Save mate's 00863110) first → underlying-stream read (stream+0x24c, vtable+8) of 4 bytes at +0xc4. Port: BaseCall, read_u32 into extra_value. Match. (#15/#16 each verified against its own exe body.)

## Explicit points
(a) #11/#12 base-as-callback: VERIFIED correct. In the exe, 008cbc10 (#9) calls 008d1ca0 (#11's body) directly as its first step; the port's #9 takes that base as a caller-supplied callback and claims NO spec entry for the base row — its spec entry is under NiBSplineColorInterpolator only. #11 and #12 each have exactly one spec entry (load/save) and their own functions whose base is the NiInterpolator-level callback. No row is double-claimed (46 unique pairs).
(b) Mirror claims: all verified against each row's OWN exe body (see per-row notes); no verdict rests on a mate's port code.

## Flip-ready list, GROUPED BY LEDGER
- ledger-G060.tsv: 008cbc10 PASS, 008d0540 PASS, 008d1ca0 PASS, 008d1d80 PASS — all 4 flip-ready.
- ledger-G067.tsv: 0083baa0 PASS, 00849c40 PASS, 00851810 PASS, 00851850 PASS — all 4 flip-ready.

No FAILs. No ledger edits, no code edits made by this lane.
