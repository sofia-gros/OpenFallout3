# S2-RA-ANIMCTL-PEND — independent element re-audit, ANIMCTL RR-held pending rows (VM, read-only)

Lane: S2-RA-ANIMCTL-PEND. Started 2026-12-05 ~20:05 JST. VM only.
No commits, no ledger edits, no builds/tests in this lane.
Binary: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (to verify this lane).
Port under audit: w21 lineage, current HEAD 1aedccf (FIX2; BATCH-16 flipped the 7 FIX2 rows at this HEAD).
VM copies: step2-scratch-ra-animctl-fix2/files/ (geom_morpher.rs + controller_manager.rs @ 1aedccf),
step2-scratch-ck-animctl-fix2/ (full w21 tree @ 1aedccf). Landed/integration trees also searched for
later implementations of the dependencies named by the original holds.

## Scope — exact set identified BEFORE auditing (2026-12-05)

Source of the set: S2-RR-ANIMCTL-STATUS.md §(b) B1 — the 5 rows individually audited by
S2-V-ANIMCTL but held pending by the re-review for a named unproven/modelled element.
(The other 56 RR-pending rows were the B2 never-audited set; those were since resolved by
S2-RA-ANIMCTL-FULL (49 PASS, flipped) + FIX2 (7 MISMATCH → fixed → flipped by BATCH-16).
These 5 B1 rows were NOT in the FULL scope and remain pending.)

| # | Ledger | Line | VA | Canon file | Row | RR hold reason (named unproven element) |
|---|--------|------|----|-----------|-----|------------------------------------------|
| 1 | ledger-G061.tsv | 90 | 008a94d0 | nicontrollermanager.cpp | GetTempBlendSequence | final blend element = temp blend sequence blend body FUN_00a32fa0 (sequence canon file), not element-proven |
| 2 | ledger-G061.tsv | 184 | 008b4dd0 | nigeommorphercontroller.cpp | GetTargetIndex | port compares MODELLED fixed-string names |
| 3 | ledger-G061.tsv | 188 | 008b5000 | nigeommorphercontroller.cpp | GetMorphVertices | vertex stream build body FUN_00a66bb0 (geometry data canon file) in its build path, not element-proven |
| 4 | ledger-G061.tsv | 229 | 008b73a0 | nigeommorphercontroller.cpp | NiColorInterpolator::GetColorKeyContent | VA/description mismatch in the V record (family text described count/type/SIZE); not unambiguously element-proven |
| 5 | ledger-G061.tsv | 230 | 008b73b0 | nigeommorphercontroller.cpp | NiColorInterpolator::IsColorConstant | deciding element `value == default`; default colour value MODELLED (0,0,0,0) |

All 5 ledger verdicts currently: 関数がない未実装 (pending).

## Stage log
- 20:05 scope identified from STEP2-STATUS.md + S2-RR-ANIMCTL-STATUS.md B1 + ledger-G061.tsv lines above.
- Binary MD5 verified this lane: cca1519163124089e768cfe336c416a5 ✓. Capstone disassembly in scratch (disas.py).
- Rows 4/5 audited: 008b73a0 binary = `mov eax,3; ret 4` → port returns ColorKey=3 → PASS.
  008b73b0 binary: colour-data ptr [this+0x1c] != 0 → false; else IEEE 4-component compare (fn 0x7ff810)
  of value @ [this+0xc] against constant @ 0x00f79348 = 0xFF7FFFFF ×4 = **−f32::MAX ×4** (NOT (0,0,0,0);
  the ledger trace's DAT_011a9430 naming is superseded by the machine code), and `test al,al; sete al`
  INVERTS it: canon returns **value ≠ sentinel** (the −FLT_MAX invalid-colour sentinel: constant iff a
  real value has been set). Port returns `!not_equal(&DEFAULT_VALUE)` = value == (0,0,0,0) — wrong
  constant AND inverted polarity → MISMATCH (fix: return `color_value.not_equal(&INVALID)` with
  INVALID = −f32::MAX ×4; DEFAULT_VALUE's only use is this row's compare).
- Row 2 audited: 008b4dd0 is the **const char\*** overload (ledger line 184; the NiFixedString overload
  008b4ed0 is the separate already-合格 row). Binary: null → word [0xe2cc44] = 0xFFFF; loop over
  GetNumTargets (0x728c30: data ? [data+8] : 0); per-target name via 0xbd8090; compare via thunk
  0x89eb00 → 0xc009eb → fallback 0xc008e3 folds A–Z on both sides = **_stricmp (case-insensitive)**;
  first equal → index; else 0xFFFF. Port `get_target_index_by_c_name`: None → u16::MAX, first
  eq_ignore_ascii_case match, else u16::MAX → every element matches → PASS (the RR 'modelled names'
  hold is resolved: canon itself compares the name C-strings, case-insensitively).
- Row 3 audited: 008b5000 binary: no target → 0; cached [data+0x20] → return it; else alloc
  count(u16 [data+8])×12 via 0x86b930 (malloc-family 0xc063f5, no zeroing), then call 0x830ee0 —
  the ledger's FUN_00a66bb0 — whose body is a **setter**: stores count→[data+8], buffer→[data+0x20]
  (the cache slot), stream ptrs [data+0x24/0x28/0x2c]→themselves, flags := (old & 0xFFE)|(arg&1)|argHigh
  (identity for this call's args). It reads NO stream contents and computes NO vertex values.
  Port `build_vertices` computes dest[i] = stream_a[i]+stream_b[i]+stream_c[i] — a computation with
  no canon counterpart; and port `get_morph_vertices` never installs the built array into
  cached_vertices (canon installs it at [data+0x20]) → MISMATCH (2 elements).
- Row 1 done: 008a94d0 body fully disassembled (scan/create/recycle elements match the trace;
  name string @0xdbe180 = "__TempBlendSequence__" ✓). Final element = call 0x8acf70 (FUN_00a32fa0):
  body disassembled — if reused, releases dest's per-block items; copies state (conditional on
  source state ∈ {0,2}) + 3 time fields; per source controlled block, builds blend interpolators
  (ctor 0x8ab230 with global name 0x108f3fc) and registers them into dest (0x8acb90) with block-data
  copies. Port `prepare_temp_blend` only records (block_count, option, reused) in a field.
  Landed-tree search DONE: grep over every .rs tree on the VM — `prepare_temp_blend` /
  `temp_blend_preparation` occur ONLY in w21-lineage copies (ck-animctl-fix2, ra-animctl-fix2,
  step2-scratch-animctl, ck-batch-c); no landed/integration tree implements the FUN_00a32fa0 body
  and nothing anywhere consumes the recorded triple. Dependency still missing.

## Verdicts (5 rows)

- **PASS: 2** — 008b4dd0, 008b73a0. Every element proven from the binary this lane (see stage log).
  Port code for both rows is unchanged since f5705c0; standing build/test evidence: S2-BATCH-4 PC
  PASS at f5705c0 and S2-BATCH-16 PC PASS at 1aedccf (cargo check -p fo3_render exit 0; cargo test
  -p fo3_render 42 passed / 0 failed / 1 ignored). Flip-eligible for the coordinator.
- **MISMATCH: 2** —
  - 008b73b0: port `is_color_constant` returns value == (0,0,0,0); canon returns value ≠
    (−f32::MAX ×4 sentinel @0x00f79348) via IEEE 4-component compare fn 0x7ff810 + `sete` inversion,
    with the colour-data-present → false element matching. Fix: sentinel constant −f32::MAX ×4 and
    return the inequality (`color_value.not_equal(&INVALID)`).
  - 008b5000: port `build_vertices` computes dest[i] = stream_a[i]+stream_b[i]+stream_c[i]; canon
    build body 0x830ee0 (ledger FUN_00a66bb0) is a pure setter (count/buffer/stream-ptrs/flags
    stores, identity for this call's args) that reads no stream contents; and port
    `get_morph_vertices` omits canon's cache-install store ([data+0x20] := new buffer). Fix:
    build path must install a fresh zero-length-content array of vertex_count Vec3 into
    cached_vertices without stream summation (canon buffer contents are the allocator's —
    uninitialised in canon; the port's representable equivalent is a default-filled array,
    installed in the cache), and return it.
- **PENDING (dependency still missing): 1** —
  - 008a94d0: all manager-side elements proven equal (scan for first state-0 set entry; fresh
    creation with "__TempBlendSequence__" / arraySize / 12, set add, owner adoption, accumulation
    root = target name, stream-name rename, sequences + object-map registration; recycle path with
    ReleaseItems 0x8aa830, owner adoption, root-name assign, reused=1; final call issued with
    (arraySize, option, reused) in canon order). The final element's BODY — FUN_00a32fa0
    (VA 008acf70, ledger-G061 line 149, itself still 関数がない未実装) — has no implementation in
    any tree on the VM: the port only records the call in `ControllerSequence::temp_blend_preparation`,
    which nothing consumes. Canon body (binary-proven this lane): reused → per-block item release
    loop (0x8ab740 + refcount delete); state copy gated on source state ∈ {0,2}; time fields
    +0x28/+0x2c/+0x30 copied; per controlled block: interpolator vtable +0xc0/+0xd4 queries,
    blend-interpolator construction (0x8ab230), registration into dest (0x8acb90), 16-byte
    block-entry copies. Row stays pending until that body is implemented (its own ledger row
    008acf70 is the blocking dependency).

## Naming grep
grep -E "FUN_|DAT_|Cls_|param_|unk_|GlobalObject" over the audited port functions in
geom_morpher.rs / controller_manager.rs @ 1aedccf: the port uses canon-derived names only in
doc-free identifiers (get_target_index_by_c_name, get_color_key_content, is_color_constant,
get_morph_vertices, build_vertices, get_temp_blend_sequence, prepare_temp_blend) — zero hits.

S2-RA-ANIMCTL-PEND done. No flips made by this lane.
