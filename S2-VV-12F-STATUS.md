# S2-VV-12F STATUS — FINISHER for VV-12 (owner approval 2026-12-07 14:57 JST)

File: src/f3staging/f3blk_00b80000_o2.cpp — 31 rows, ledger-G033.tsv
Clone: ~/workspace/openfallout3/vm-drafts/vv-12 (verified clean, HEAD cdb21ad, origin GitHub, identity sofia-gros) — usable, no vv-12f needed.
Drafts: crates/fo3_bsa/src/b069_zlib_{state,blocks,inflate,deflate,core}.rs (1352 lines)
Evidence: ledger canon traces (vv12f-scratch/ledger_traces.txt) + canon source bodies (vv12f-scratch/canon_bodies.txt, extracted from f3_decomp cpp @f3 sections; f6e0 pqdownheap and e140 tail read directly from the cpp).

## Element-v1 comparison results (canon trace/body vs draft), per row
- 00b9bc10 inflateResetKeep: canon zeroes state+0x18, stream +0x14/+0x08/+0x18, state +0x00,+0x04,+0x0c,+0x20,+0x24,+0x30,+0x34, sets state ptrs +0x64,+0x48,+0x44 = state+0x528, ret 0; either ptr null -> -2. Draft inflate_reset_keep: same guards, same zero sets (fields_zeroed[7]+mode+wrap), ptrs [p,p,p]. MATCHED (a).
- 00b9bc60 inflateInit2_: draft set wrap/wbits on the STREAM model, never cleared state.window, never ran the reset tail (canon returns FUN_bc10(strm)). DIFFERING -> fixed (state param, state fields, reset call).
- 00b9bd50 inflateInit_: forwards with windowBits 15. Draft inflate_init same. MATCHED (a).
- 00b9bd70 update_window (inflate window upkeep): NO draft counterpart. Canon body full in source. -> implemented (b).
- 00b9d280 putShortMSB: pending_buf[pending]=value>>8, pending++, then value&0xff, pending++. Draft PendingBuffer::put_short identical order. MATCHED (a).
- 00b9d2b0 flush_pending: len=min(pending,avail_out); 0->ret; copy; next_out/pending_out/total_out/avail_out/pending updated; pending==0 -> pending_out=pending_buf. Draft flush_pending identical (pending_out reset to 0 = buf start). MATCHED (a).
- 00b9d300 deflate(): draft had only precheck/header/finish fragments; header bytes discarded, adler putShort pair missing, block dispatch + bstate handling + trailer flush missing. DIFFERING -> implemented deflate_run full trace (b).
- 00b9d7d0 lm_init: NO draft counterpart (seam name only). Canon body full. -> implemented (b).
- 00b9d850 longest_match (main): NO draft implementation (seam only). Canon body full. -> implemented (b).
- 00b9d9d0 longest_match RLE variant: 2-byte gate -> 2; 8-wide pre-increment compare to strstart+258; len=258-(strend-scan); len<3 -> 2; match_start set; min(len, lookahead). Draft longest_match_checked identical. MATCHED (a).
- 00b9daa0 fill_window: draft matched slide/rebase/copy/hash-seed, but never updated total_in (canon: total_in += len). DIFFERING -> fixed (b).
- 00b9dbf0 deflate_stored: ledger trace = flush tail only; draft deflate_stored_tail matches tail exactly. Canon source has the full loop too -> implemented deflate_stored_full using the same tail (b).
- 00b9ddd0 deflate_fast: draft matched loop/insert/tally/advance/emit structure, but tally omitted the dyn_ltree/dyn_dtree frequency increments present in the canon trace. DIFFERING -> fixed (freq counters via length/dist code ranges) (b).
- 00b9e140 deflate_slow: NO draft counterpart. Canon trace + body full (staged `(0) ? finish_started : need_more` in the bflush branch reads as need_more). -> implemented (b).
- 00b9e5c0 deflateReset: draft had only the tail (adler reseed + 2 seams). Canon body: null checks -> -2, total_in=total_out=0, msg=0, data_type=2, pending_out=pending_buf, pending=0, wrap=-wrap if <0, status = wrap?42:113, adler reseed, last_flush=0, clear seam, lm_init seam, ret 0. DIFFERING -> implemented deflate_reset_full (b).
- 00b9e650 deflateInit2_: draft validation/adjust order matched, but returned lit_bufsize = 1<<(memLevel+7) (canon: that value is hash_size f44; lit_bufsize f1694 = 1<<(memLevel+6)). DIFFERING -> fixed (b).
- 00b9e870 deflateInit_: forwards (level, 8, 15, 8, 0). Draft deflate_init_default same. MATCHED (a).
- 00b9e8a0 zcalloc: returns malloc(count*size). Draft default_alloc returns count*size (byte count for the seam). MATCHED (a).
- 00b9e8c0 zcfree: forwards the pointer/size argument to free. Draft default_free forwards its argument. MATCHED (a).
- 00b9e8d0 inflate_fast: draft matched dolen/dodist structure and exits, but the second-level distance entry was re-decoded as a direct distance (canon: goto dodist — full reprocess incl. base+extra pull). DIFFERING -> fixed with a dodist loop (b). (Call-boundary margins last=end-5/-257 and hold/bits writeback are stream-model seams, same as the draft's slice model.)
- 00b9ed90 inflate_table: draft matches canon trace element-for-element (counts, root/min/max clamping, over-subscription, offs/work ordering, base/extra/end per type, fill order, second-level creation with used>=1286 -> 1 for type 1, incomplete-code fill op=64, *table += used, *bits = root). MATCHED (a).
- 00b9f270 adler32: null -> 1; s1/s2 split; 5552 blocks; 16-unrolled; remainder loop; mod 65521 per block; (s2<<16)|s1. Draft identical. MATCHED (a).
- 00b9f3b0 crc32 table impl: canon body = slicing-by-8 over 8 tables with c = ~crc at entry and return ~c. Draft crc32_update had NO inversion (its own test compensated externally) -> returned value differed from canon. DIFFERING -> fixed (inversion in crc32_update; single-table byte loop is the canon tail path, value-equivalent to the unrolled path) (b).
- 00b9f650 crc32 wrapper: null buf -> 0, else forwards to f3b0 impl. Draft crc32_entry same. MATCHED (a) (after f3b0 fix the forwarded value is canon's).
- 00b9f670 init_block (freq clear): NO draft counterpart. Canon body: zero dyn_ltree freq x286, dyn_dtree x30, bl_tree x19, opt_len/static_len/last_lit/matches = 0, dyn_ltree[256].freq = 1. -> implemented (b).
- 00b9f6e0 pqdownheap: NO draft counterpart. Canon body full. -> implemented (b).
- 00b9f7b0 gen_bitlen: NO draft counterpart. Canon body full. -> implemented (b).
- 00b9f9d0 scan_tree: draft scan_tree_runs returns send-style run tuples, but canon scan_tree only increments bl_tree freq (curlen repeat: +=count; new len: bl[curlen]++ and bl[16]++; zero runs: bl[17]++ / bl[18]++) and sets tree[max_code+1].len = 0xffff. DIFFERING -> implemented scan_tree_bl_freq (b). (The run-tuple function is the fac0 send_tree model, kept for that row.)
- 00b9fac0 send_tree: canon trace run limits 7/4, 6/3, 138/3 and REP/REPZ encodings match draft scan_tree_runs tuples (sequential x count; first-of-run + REP_3_6 with count-4 after the single send; REPZ_3_10 count-3; REPZ_11_138 count-11). MATCHED (a).
- 00b9ffd0 send_all_trees: canon body full in source (send_bits lcodes-257/5, dcodes-1/5, blcodes-4/4, bl_order lens/3, then send_tree ltree lcodes-1, dtree dcodes-1). NO draft counterpart. -> implemented with a bit-writer model (b).
- 00c017c0 FloatBits: returns the float's bit pattern as unsigned int. Draft float_bits = f32::to_bits. MATCHED (a).

## Class summary (JUDGE != IMPLEMENTER: class (b) rows need independent re-audit)
(a) matched as drafted (flip-ready): 00b9bc10, 00b9bd50, 00b9d280, 00b9d2b0, 00b9d9d0, 00b9e870, 00b9e8a0, 00b9e8c0, 00b9ed90, 00b9f270, 00b9f650, 00b9fac0, 00c017c0 = 13 rows
(b) fixed/implemented by me (needs independent re-audit): 00b9bc60, 00b9bd70, 00b9d300, 00b9d7d0, 00b9d850, 00b9daa0, 00b9dbf0, 00b9ddd0, 00b9e140, 00b9e5c0, 00b9e650, 00b9e8d0, 00b9f3b0, 00b9f670, 00b9f6e0, 00b9f7b0, 00b9f9d0, 00b9ffd0 = 18 rows
(c) named holds: none — every row's canon trace/body was decidable from the ledger + canon source.

Tests: cargo test -p fo3_bsa under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR inside the clone (deleted afterwards). Final run: 46 passed, 0 failed (lib) + 0 doc/other. Two earlier runs caught real defects in my fixes (missing `mut` on the new state parameter; send_bits `len - 16` subtraction overflow — fixed in the implementation, canon formula bi_valid = bi_valid + len - 16), then green.
Commit: aabe6eb (local only, never pushed), working tree clean. Files changed: the 5 b069_zlib_*.rs files (+985/-58).
No decompiler identifiers in the port files (grep verified). No holds: class (c) is empty.
