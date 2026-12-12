# S2-VV-16 STATUS — hkawaveletcompressedanimation.cpp (ledger-G078, 21 queue rows)

Lane: VV-16 (verification, fresh). Clone: ~/workspace/openfallout3/vm-drafts/vv-16 (git clone --local from vm-drafts/b063 @ d7bd97b, origin re-pointed to GitHub, user sofia-gros <sofiagros4@gmail.com>, never push).
Evidence chain: ledger-G078.tsv (canon traces) + canon source f3_decomp/.../hkawaveletcompressedanimation.cpp (1464 lines, read in full) vs draft code crates/fo3_physics/src/b063_wavelet.rs + b063_wavelet_decode.rs (landed by B063, census step2-scratch-nextwave-b063: G078 21 rows -> b063_wavelet.rs). Draft code EXISTS for most rows (not status-only claims).

## Per-row verdicts (classes: a=matched as drafted flip-ready, b=fixed by me — needs independent re-audit, c=named hold)

- 0050d260 SolverSettings ctor — (a) PENDING final: canon ASN order 08=8.0, flag1C=4, index20=-1, 0C=32, 04=32, 00=8, 18=1, 10=32, 14=4 exactly reproduced in SolverSettings::default() same order/values. Note: draft flag1c is u32 vs canon view u8 — value/assignment identical, port-owned layout.
- 00584760 process wrapper — (a): draft call(target,time,0,second,fourth,fifth), inserted constant 0 in 3rd slot, order identical.
- 00934fd0 quantization_block_size — (a): x=bytes[1], y=bytes[0]; ((v-x)*y+7)/8 + x*4, i32 trunc division = C int division.
- 00e2f7c0 frame_index_and_fraction — (a): last=count-1; x=time/duration*last; index=(u32)x; if index>last-1 -> (last-1,1.0) else (index,x-index). Draft adds last>=1 guard: for last=0 canon unsigned condition (0 > u32::MAX) is false and draft takes same branch with same result; equivalent.
- 00e2f8c0 track_block_kind — (a): (value%divisor+1==divisor)?4:3 identical (divisor=0 is canon UB, out of scope).
- 00e2f910 write_track_block — FIXING (b): draft omitted canon first call r1=anim->vf40(arg1) (element data obtained via vfunc before size calc). Will add get-element seam called first.
- 00e2f950 zero_fill_i32 — FIXING (b): draft iterated whole slice, canon is count-driven (if count>0, for i<count p[i]=0). Will make count explicit.
- 00e2f9d0 swap_u16_bytes — (a): b0=hi byte, b1=lo byte, recombine (b1<<8)|b0 = canon union byte-swap on LE.
- 00e2f9f0 block_index_offset — (a): a/divisor(+0x2c) + base(+0x64, signed->unsigned wrapping add) identical.
- 00e2fa00 write_all_blocks — (a): numBlocks=(n-1)/dof+1, blockBytes=elemIndex*dof*4, per-block write at m_data+i (BYTE offset i, canon quirk preserved: draft passes offset=i, not i*blockBytes).
- 00e2fa60 chunk_range — FIXING (b): draft omitted canon setStart/finish: start must align down to 16 with misalignment retained, size must finish as (size+misalignment+15)&~15. Draft returned raw start/raw size. Draft test expectations were wrong per canon.
- 00e2fac0 build_dma_descriptors — FIXING (b): desc[0]/desc[1] match (0x70, (size+15)&~15, ptr&15 offsets, slot=offset/slotSize, mode==4 next slot (slot+1)%numSlots) but desc[2]/desc[3] must carry the chunk's misalignment as offset (draft wrote 0) — fixed via chunk_range fix.
- 00e2fb30 max_block_size — FIXING (b): canon decrements uiLastIndex ONCE before the do-while; draft decremented every iteration, changing the i<last check for i>=1 (draft test assert 158 encodes the bug; canon trace gives 178 for its own fixture).
- 00e2fbc0 fill_default_transforms — (a): per count iteration writes 4x0.0, 4x fixed quad (canon DAT_010c71b0 __m128, passed as param), 4x uniform (canon _mm_set1_ps(DAT_01012068), passed as param); p advance 12 floats/iter; count>0 gate identical.
- 00e2fc10 swap_compressed_header — FIXING (b): draft matched masks swap + analyze + statics swap but delegated offsets/scales swap loop and indices swap loop to an unimplemented rest_seam. Will implement both loops in-function.
- 00e300b0 decode_block_loop — FIXING (b): TWO divergences. (1) Descriptor byte order swapped: canon desc memory is [bits, preserved] so FUN_00e51da0 sees y=bits, x=preserved; draft passed [preserved, bits]. (2) Canon restores the stack slot to base after the loop; draft left it advanced (its test asserting slot==128 encodes the bug). Per-track quant formula (-off*(1<<bits)/scale, --if ==lv) and trackBytes recomputation otherwise match.
- 00e30200 sample_wave_chunk — FIXING (b): NO draft function existed for the body (only the count-resolution fragment resolve_dynamic_dofs). Will implement full body (decode seam + chunkCount==3/else interpolation + recompose seam) in a new module b063_wavelet_sample.rs.
- 00e306d0 build_decode_args — FIXING (b): args field trace itself matches (f00=value, b08=m_b31, b09=m_b30, f0c/f10/f14=off+base, q=index/divisor, f04=divisor, f18=table[(off54+q*4)/4]+off5c+base) but draft never performed the surrounding call sequence. Will add wrapper performing timer-seam -> build args -> decode seam -> timer-seam in canon order (hk monitor timers are profiling instrumentation, seamed).
- 00e307b0 acquire_block_data — (a): size=dof*numPoses*4; lock; isLocked->{unlock,0}; retrieve; allocate fail->{unlock,0}; markRead+markWrite, unlock, decode seam, lock, unmarkWrite, unlock; else markRead+unlock; return data. Order identical (hkTimer instrumentation omitted).
- 00e30980 wavelet sampler — FIXING (b): NO draft function existed for the body. Will implement in b063_wavelet_sample.rs with cache/decode/release/recompose seams, reusing frame_index_and_fraction and the resolve pattern.
- 00e51660 decode_quantized_block — (a) per ledger trace: preserved loop copies 4-byte LE floats in order; init gate (if !flag { init; if !flag return }); rest delegated with (remaining input, total-preserved). Note: Decode_e51660 bit-unpack body is a separate static helper not in this row's ledger trace elements beyond the call.

## Progress — COMPLETE
- [x] Rules/VERIFICATION/ledger/canon/drafts read; clone vv-16 set up @ d7bd97b
- [x] Fixes applied (all class-(b) rows): write_track_block vf40 seam-first; zero_fill_i32 count-explicit; chunk_range setStart/finish alignment (start &~15, size (raw+mis+15)&~15, offset=misalignment); build_dma_descriptors desc[2]/[3] offset=chunk misalignment; max_block_size decrement-once (draft test corrected 158->178 per canon trace); swap_compressed_header offsets/scales + indices swap loops implemented in-function (rest_seam removed, swap_u32_bytes added); decode_block_loop descriptor byte order [bits, preserved] fixed + slot restored to base at end (draft test corrected); decode_block_for_index wrapper added (timer seam -> build args -> decode seam -> timer seam); NEW module b063_wavelet_sample.rs implementing sample_wave_chunk (00e30200) and wavelet_sample_pose (00e30980) bodies with decode/cache/release/recompose seams; DecodeArgs/QuantDescriptor/build_decode_args moved b063_wavelet.rs -> b063_wavelet_decode.rs to keep every file <=400 lines (365/233/338).
- [x] Scoped tests: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.vv16-target, `cargo test -p fo3_physics b063` -> 21 passed, 0 failed (includes all wavelet/decode/sample tests). Private target deleted afterwards.
- [x] Commit (local only, never pushed): 0ba9fed on top of d7bd97b. Working tree clean.

## Final class counts (21 queue rows)
- (a) matched as drafted, flip-ready: 11 — 0050d260, 00584760, 00934fd0, 00e2f7c0, 00e2f8c0, 00e2f9d0, 00e2f9f0, 00e2fa00, 00e2fbc0, 00e307b0, 00e51660.
- (b) fixed/implemented by me, needs independent re-audit: 10 — 00e2f910, 00e2f950, 00e2fa60, 00e2fac0, 00e2fb30, 00e2fc10, 00e300b0, 00e30200, 00e306d0, 00e30980.
- (c) named holds: 0.
Total 11 + 10 = 21. ✓
