# S2-WV-B35 STATUS — wave-B-35 / f3blk_00a40000_o2.cpp

Lane: WV-F4A (drafting only, fourth wave). Clone: vm-drafts/wv-b35 (HEAD da77641, branch wv-b35, clean, identity set — coordinator-created).
Scratch: step2-scratch-wv-b35/. Module convention: scratch modules live under the `wv_b35` namespace from the start (`crate::wv_b35::...`).

## Landed check (step 1, done 2026-12-07 09:5x JST)
- Candidates (wave-B-35.tsv): **122 rows** = 121 VA rows, no VA-less rows.
- Already landed (excluded): **4** — all verified in placed clone sources:
  - 00a45ff0 → WV-A wave 3, vm-drafts/wv-a, fo3_gamebryo_core wave3_genheld.rs (nested field load +0x1c → +0x14; commits 4e69112 + 19e66fc).
  - 00a523f0 → WV-A, vm-drafts/wv-a, fo3_gamebryo_core held_accessors.rs (`held_byte_offset_ptr_20`, pointer + 0x20).
  - 00a58170 → WV-A, vm-drafts/wv-a, fo3_gamebryo_core held_misc.rs (noop body).
  - 00a4c6e0 → ident146-rel, vm-drafts/ident146-rel, fo3_physics ident146_rel_havok.rs (identity function).
  - landed_va_from_scratch_tsv.tsv NOT used as evidence. GEN-ACC / IDENT146-RECHECK status tables mention many candidate VAs but record identification analysis, not landings; the drafted.tsv union (7k+ VAs) intersects candidates in exactly the 4 above.
- **Targets: 117** (targets-u.txt). Canon bodies extracted for all 121 candidates (bodies/, 6,702 lines).
- Placement crate: **fo3_physics** (block is Havok hkSerialize / hkContainer / packfile utilities; ident146-rel landed this file's Havok row in fo3_physics).
- Extractor completeness: a definition scan found 4 declaration-only extractions; 00a47e60 and 00a48890 definitions (outside the per-VA namespace) were recovered from canon; 00a45d00 / 00a460c0 definitions were inside their namespaces (detector false positives). All 117 targets now have full bodies.
- Background grep for other bundles' row records (classid scans, recount tables only): no additional landings; landed set stands at 4.

## Progress
- Drafted: **117 / 117** (modules m1–m18 under `wv_b35`; scratch tests 83 green)
- Named holds: **0**
- FIN placement: commit **7b48c7e** in vm-drafts/wv-b35 — `crates/fo3_physics/src/wv_b35/` (37 files, cmp 37/37 byte-identical) + `pub mod wv_b35;` in fo3_physics lib.rs. No adjustment commit needed (Window 137 namespace convention). Forbidden-identifier grep (bare prefixes, code and comments): 0.
- Scope test: `cargo test -p fo3_physics` — **126 passed / 0 failed** (includes pre-existing tests). Private target dirs deleted; clone clean at 7b48c7e.
- Count audit: 候補 122 ＝ 既着地 4 ＋ 対象 117 ✓ / 対象 117 ＝ 下書き 117 ＋ named hold 0 ✓
- Canon quirks preserved and documented in code: 00a546b0 skips the 4th vector component on copy; 00a4c480 returns the inverted stream-ok result; 00a46b50 compares the types-section index against the per-section word index; 00a476e0's conversion lookup is keyed by collected objects but searched by class pointer; 00a49730's outer routing uses the raw compare result; 00a5d5d0 remaps only triangle first indices; 00a5d9c0's stitch pass seeds "previous" with the first record.
