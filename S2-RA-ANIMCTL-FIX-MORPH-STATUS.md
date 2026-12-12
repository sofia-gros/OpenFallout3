# S2-RA-ANIMCTL-FIX-MORPH — Independent Re-Audit

- Lane: S2-RA-ANIMCTL-FIX-MORPH (VM-side, read-only). No code/ledger changes.
- Target: commit 3211843424c6b57bef740bb0ddb99f44c726b489 on branch port/s2-w21
  (parent 1aedccf per git log), 1 file crates/fo3_render/src/geom_morpher.rs, +174/-31.
- Blob identity verified this lane via git rev-parse on PC: new blob
  2907415668d8347ebd218d611d7be0f77ac0c30f, parent blob e356043e0cc10a19e13e58307f6a557bf7b8dfb2
  — matches the fetched diff's index line exactly. Diff fetched fresh via git show.
- Binary: Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 ✓ (verified this lane).
  Getter/setter/allocator re-derived this lane with capstone (scratch getter.txt/setter.txt).

## Verdict: PASS — row 008b5000 (ledger-G061)

### Getter (008b5000), re-derived
- [this+0x2c]==0 → xor eax,eax, return null. Port: target None → None ✓
- data=[target+0xb8]; eax=[data+0x20]; test/jne → return cached. Port: cached clone early-return ✓
- count=movzx u16 [data+8]; size=count*12 via mul/seto overflow-aware path (dead for u16 count:
  65535*12 < 2^32, overflow flag can never set). Alloc via 0x86b930 → calls malloc 0xc063f5 with
  size only — NO zeroing (verified this lane). Port: vec![Vec3::ZERO; count] (see judgement below) ✓
- Setter call args (stack order): (count, buffer, [data+0x24], [data+0x28], [data+0x2c],
  flags_word&1, flags_word&0xF000), flags_word=movzx u16 [data+0xc] read once.
  Port: passes vertex_count, new array, own streams (mem::take + store-back = identity),
  flags&1, flags&0xf000 — flags read twice with no intervening mutation, same value ✓
- Return edi (buffer). Port: returns cached_vertices.clone() = the installed array ✓

### Setter (0x830ee0), re-derived — pure stores, ret 0x1c (7 args)
- [data+8] (u16) := count word [esp+4] — port vertex_count: u16 store ✓
- [data+0x20] := buffer [esp+8] — port cached_vertices = Some(vertices) ✓
- [data+0x24]/[0x28]/[0x2c] := stream args [esp+0xc/0x10/0x14] — port stream_a/b/c stores ✓
- [data+0xc] (u16) := (old & 0xFFE) | (byte arg [esp+0x18] & 1) | word arg [esp+0x1c] —
  port: (flags & 0x0ffe) | ((flag_bit0 & 1) as u16) | (flag_high_nibble as u16); u32→u16 cast
  takes the low word exactly as canon's word load; bit-0 extraction identical ✓
- NO loads of stream contents, NO vertex arithmetic anywhere in the body. Port build_vertices
  computes nothing else: 6 stores only, old dest[i]=a[i]+b[i]+c[i] summation deleted ✓
- Store ORDER differs trivially (canon interleaves the +0x2c store after the old-flags load);
  stores target distinct fields with no intermediate reads — final state identical, order
  unobservable in the port's owned-field model. Not a divergence.
- Getter-call identity: with the getter's own args, streams/flags recompute to themselves
  ((f&0xFFE)|(f&1)|(f&0xF000) == f for all 16 bits); port test asserts flags 0xf001 and
  streams unchanged after the build ✓

### Cache behaviour
- Existing cache preferred (early return, no allocation) — test morph_vertices_prefers_an_existing_cache ✓
- Second call returns installed cache without re-allocating/rebuilding — test
  morph_vertices_returns_the_installed_cache_on_later_calls (mutates streams after first call,
  second result unchanged) ✓
- No target → None — test morph_vertices_without_target_is_none ✓

### Allocation-contents judgement (the trace-vs-model question)
Canon allocates count*12 bytes of UNINITIALIZED malloc memory; the setter writes only metadata
into the data struct and never touches the buffer; the getter returns the pointer. Therefore
canon defines NO vertex values for the returned buffer: the contents are indeterminate
allocator residue, and any later reader of them reads uninitialized memory — there is no
canon-defined value for the port to differ from. The defined, observable contract of this row
is: (a) length = u16 count, (b) the returned array IS the array installed at [data+0x20]
(pointer identity in canon; value identity via the cache slot in the port's owned model),
(c) second call returns the same installed array. The port satisfies (a)-(c) exactly.
A default-filled (zero) array is the only deterministic representable equivalent — precisely
the equivalent the prior RA record prescribed — and the fill is allocation, not a computation
over the streams, so it introduces no non-canon trace element. This element is PASS, on the
observability argument above, not waived.

### Naming grep (over the diff hunks)
grep -E "FUN_|DAT_|Cls_|GlobalObjectO2|param_|unk_" → zero hits. Canon VAs (008b5000 / 830ee0 /
0x-prefixed addresses) in code/comments/tests of the diff → zero hits. (The string 008b5000
appears only in the commit-message subject, outside the diff hunks.)

### Tripwire
Diff adds exactly 7 #[test] functions: build_installs_the_given_array_without_combining_streams,
build_stores_the_given_count_and_streams, build_rewrites_flags_keeping_middle_bits,
morph_vertices_without_target_is_none, morph_vertices_build_installs_default_array_in_cache,
morph_vertices_returns_the_installed_cache_on_later_calls, morph_vertices_prefers_an_existing_cache.
Impl record: scoped geom_morpher run 7 passed / 0 failed; full fo3_render 49 passed / 0 failed /
1 ignored = pre-stated baseline 42 + 7 new, no regressions — consistent with the diff. CONFIRMED
from diff + record (this read-only lane ran no builds).

S2-RA-ANIMCTL-FIX-MORPH done. PASS, flip-eligible for the coordinator.
