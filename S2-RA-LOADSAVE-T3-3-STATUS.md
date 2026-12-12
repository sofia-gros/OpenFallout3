# S2-RA-LOADSAVE-T3-3 — status
Lane: independent element re-audit (VM, read-only) of commit a49578e43201b95019ff7e6eff5766e1c38c5037 (port/s2-w13, stacked on 8fe09ad). NO ledger edits, NO code edits, NO flips.
Stage: DONE. **All 3 rows PASS.**

## Identity / method
- PC git log confirms a49578e on top of 8fe09ad on A:\Project\openfo3-s2-w13; diff = 1 file, +388/-3; the only deletions are the spec-count test updates (67 -> 70).
- Committed file fetched via git show + scp; CRLF-expanded SHA-256 = 8a807182b5a5285c0ad00fe90a2caa2054d30071862c6692e86e63f9054ebb77, exactly the implementation lane's recorded hash (LF blob hash 985c01f2845f2e7fc27e8e935b79c2ffb928e9f66b15703feeebfc8b0c4dc5e4). Content identity verified.
- Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 confirmed. All three bodies + callees disassembled by me with capstone (scratch: step2-scratch-ra-loadsave-t3-3/disas.py, dis_rows.txt, dis_save_tail.txt). Ledger traces: audit/chunks/ledger-G060.tsv lines 175/361/363.

## Row 1 — 008bacf0 NiBlendTransformInterpolator LoadBinary (line 175): PASS
- Binary: call 0x8b19a0 (blend-interpolator base load); cmp [stream+0xd8], 0x0a01006e; jae return. Port: base load, then `if stream_version < 0x0a01_006e` — gate constant and direction exact.
- ARBITRATION (lane's "moot" claim): VERIFIED element-by-element. Binary pre-fill: translate = 3 dwords from .data 0xf78294, all 0xff7fffff (-FLT_MAX sentinel); scale = fld [.rdata 0xe2d108] = 0xff7fffff; rotation = 4 dwords from .data 0x1091f34 (on-disk bytes are NOT an identity quaternion — a runtime-initialized global; value immaterial, see below). The ledger trace's constants (zero translate DAT_011a8400 / identity rotation DAT_011f3704 / scale 1.0 DAT_01096b8c) point at unrelated data in this exe build — the binary references different addresses, and the binary arbitrates: the ledger's constant identification is wrong, the lane's sentinel reading is right for translate/scale.
- Why moot, verified: callee 0x8afe80 unconditionally overwrites all 8 floats from the stream (sub-load 0x823eb0 writes 3 floats at scratch+0; sub-load 0x83faa0 writes 4 floats at scratch+0xc; direct 4-byte read at scratch+0x1c = scale; neither sub-load reads its destination). Then, under the same <0x0a01006e regime (guaranteed by the caller's gate), it reads 3 validity bytes in order; a zero byte STORES the constant [0xe2d108]=0xff7fffff into scratch+0 (translation[0]), scratch+0x10 (rotation[1]), scratch+0x1c (scale) — replacement by constant, never a read of the pre-fill. After the call, 008bacf0 pops and returns (ret 4) with no access to the scratch. Pre-fill is write-only dead data for all 8 floats + 3 validity bytes.
- Port: load_quat_transform_binary reads 3+4+1 floats, then the 3 gated validity bytes, conditionally assigning UNSET_COMPONENT_VALUE (0xff7fffff — matches the binary constant exactly) to translation[0]/rotation[1]/scale in the same order; result bound to _legacy_value and dropped, no member written. Stream-visible trace identical. Trace-not-syntax ruling applied.

## Row 2 — 008ce720 NiBoneLODController SaveBinary (line 361): PASS
- Base call 0x838320; write i32 [this+0x34] (lod), write u32 [this+0x38] (lodCount). Port writes lod as u32 — bit-identical.
- Node-group count = movzx u16 [this+0x46] written as u32 (port: group Vec length). Per group: null -> write u32 0 (branch 0x8ce8e0); present -> write u32 element count [group+8], then SaveLink (stream vtbl +0x30) per element in index order. Port matches, including null-group zero counts.
- Skin-group count = movzx u16 [this+0x56]; null -> u32 0 (0x8ce90a); present -> count, then per pair SaveLink([pair+0] node) then SaveLink([pair+4] reference) — geometry/node first, reference second. Port: two save_link calls per pair in the same order.
- Default-node count = u32 [this+0x64]; SaveLink per element from [this+0x5c] in order. Port matches. Spec-table ops order matches the binary write order.

## Row 3 — 008ce9d0 NiBoneLODController LoadBinary (line 363): PASS
- Base call 0x8381d0; read i32 -> +0x34 (currentLOD), read u32 -> +0x38 (lodCount). Port matches.
- Node groups: per group, operator new 0xc zero-filled AND SetAt(i) (store at 0x8ceae6) BEFORE the child-count read (0x8ceaef) — presence-gate allocation order confirmed in the binary. Per child: placeholder-add, then one read-link call 0x82b560. Port: group Vec created before count read is not observable in the port model; stream order (count, then one resolve per child) matches.
- Skin groups: same alloc+SetAt before child-count read; per child: operator new 8 (skin info), add to group, then TWO consecutive read-link calls 0x82b560 (0x8ced0e, 0x8ced15) — geometry then instance. Port resolves geometry then instance per child, same order.
- Extra links: u32 count read; per extra: placeholder-add, then one read-link call. Port matches.

## Cross-cutting
- LOAD_SAVE_SPECS 67 -> 70; the in-file test asserts len 70 and unique keys.
- Naming grep over the committed file: FUN_/DAT_/Cls_/GlobalObjectO2/canon_va and canon addresses (008bacf0/008ce720/008ce9d0/0x8b19a0/0x838320/0x8381d0/0x82b560) — zero matches.
- New tests inspected (not re-run; read-only lane): gate-boundary pair (0x0a01006e vs 0x0a01006d, legacy test consumes exactly 8 floats + 3 validity bytes and asserts full-buffer consumption), BoneLOD load (empty group, pair order, extra links), save (null groups -> 0, present-empty group -> 0, pair = 2 link steps in order), round-trip. Lane-reported suite result: 76 passed / 0 failed.
