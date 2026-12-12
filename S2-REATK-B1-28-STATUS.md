# S2-REATK-B1-28 STATUS (coding lane, VM only)
Updated: 2026-12-07 04:40 JST
## Targets (file∩holds, measured)
| file | cluster prior | measured | VAs |
|---|---|---|---|
| f3iso_00a7e7f0_od.cpp | 1 | 1 | 00a7e7f0 |
| f3blk_00b80000_o2_2.cpp | 1 | 1 | 00b9be60 |
| staging/blk_00b80000_od_o2_nood_variant.cpp | 1 | 1 | 00b1e2f0 |
| f3blk_004c0000_o2_2.cpp | 1 | 1 | 004db3e0 |
Total 4, no discrepancy. All 4 in FUNCTION-INVENTORY (no inventory-missing).
Note: 00b1e2f0's body in its file is the frustum-overlap function (internal name differs); definition location matches inventory canon_file.
## Bodies recovered: 4 files to bodies/, brace balance 0 each (whole-file extracts; 004db3e0 segment 292 lines bal 0). trace_check.tsv in scratch.
## Landed check: in progress (grep over vm-drafts/seam ledger/status files).
## Plan: single group (canon ~2137 lines total incl. headers). Modules: gjk, frustum, inflate, localmap. Independent scratch crate (fallback standard route).
## Landed check (Window 125): seam_ledger.tsv hits 0; BASE crates grep hits 0; no prior S2 status names these VAs as landed. Overlap = 0 full / 0 partial. All 4 drafted fresh.
## Drafting: DONE. Modules all <=400 lines (vec4 125, gjk 310, frustum 189, fixed_tables 73, inflate 205, inflate_run 388, inflate_modes 223, inflate_modes2 333, localmap ~190).
## Tests: cargo check --offline --tests PASS (check2.log, after 1 batched fix round: ORDER visibility + triangle_weights arity — both type errors). cargo test --offline: 16 passed / 0 failed (test2.log, counts from log lines).
## Re-acquisitions: check+test combined flock acquisitions: request3 (check fail), request4 (check pass + test 13/16), request5 (test 16/16). Breakdown of test-round fixes: expectation errors 2 (header-check derivation, gzip inf_leave ret), real bug 1 (fast-path seam fallthrough infinite loop — fixed by falling through to slow path), type errors 2 (pre-test check round), boundary errors 0.
## flock waits: all acquisitions immediate (0s wait, see flock.log).
## Byte-order enumeration: applied in MAPPING (gzip hbuf LE sequences, DICTID byte swap, zlib header) — caught the NAME/COMMENT 0x2000-vs-0x0200 canon quirk, transcribed as-is.
## Seams handed to FIN: GJK support callees A/B/C/D + 2 globals; frustum plane builder; inflate table builder + crc32 + adler32 + fast-path; localmap renderer/texture/scene callees (data-modelled).
## UB: none reproduced; no undefined canon behaviour encountered in these 4 bodies.
## Naming grep: 0 hits for decompilation identifiers in own .rs (src + tests).
## named_holds: 0.
