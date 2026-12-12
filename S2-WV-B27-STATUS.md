# S2-WV-B27 STATUS — wave-B-27 / f3blk_00aa0000_o2.cpp

Lane: WV-F4A (drafting only, third wave). Clone: vm-drafts/wv-b27 (HEAD da77641, branch wv-b27, clean, identity set — coordinator-created).
Scratch: step2-scratch-wv-b27/. Placement precedent for this canon file: crate **fo3_gamebryo_core** (B134 landed there).
Module convention (Window 137): scratch modules live under the `wv_b27` namespace from the start (`crate::wv_b27::...`), so FIN placement needs no path rewrites.

## Landed check (step 1, done 2026-12-07 09:2x JST)
- Candidates (wave-B-27.tsv): **177 rows** = 176 VA rows + 1 VA-less file-scope data row (ledger-S021 line 515, データ差異: file-scope globals referenced by this block's bodies — no function body exists; disposition: named hold, recorded below).
- Already landed (excluded): **117** — all by the B134 bundle for this same canon file: 113 "implemented" + 4 "partial" (00aa01c0, 00aa1680, 00aadb90, 00ab7ed0), per step2-scratch-nextwave-b134/row_status.json, landed at commits 73db88e → 8fd87f8 in vm-drafts/b134 (crates/fo3_gamebryo_core/src/b134_geo.rs / b134_misc.rs / b134_misc2.rs / b134_wrap.rs / b134_wrap2.rs + tests/b134_trace_expectations.rs; clone state verified directly). STEP2-STATUS rollup records +117 for B134.
  - The 4 candidate VAs also appearing in other lanes' drafted.tsv (00aaa330 wv-a/ident146-unk, 00ab3dc0 ident146-unk, 00ab6b20 ident146-rel, 00ab7a00 wv-a) are all inside B134's landed 117 — no additional landed set. No placed sources for them exist in the wv-a clone.
  - step2-scratch-recount/landed_va_from_scratch_tsv.tsv was NOT used as evidence (per brief).
  - All set operations ran on sorted-unique VA files (cand-u.txt / b134-landed.txt / targets-u.txt) — wave-B-15 lesson applied.
- **Targets: 59 VA rows** (targets-u.txt) + the 1 data row. Of the 59: 45 were B134 named holds ("unidentified global constants/objects dominate the body"), 5 were B134 named holds ("trace is segment summary/marker only": 004579e0, 00aaf1a0, 00ab4cd0, 00c39c80, 00c51df0), 10 have no B134 record. B134's hold reasons are reference only; each body is re-judged on its own trace under this lane's seam standard.

## Progress
- Drafted: **58 / 59** VA targets (scratch crate tests 38 passed / 0 failed)
- Named holds: 2 — (1) 00c39c80: the VA denotes a class (canon @fnv class marker; its methods carry their own VAs), no function body exists at this VA; (2) the VA-less file-scope data row (ledger-S021:515). Per-row reasons in step2-scratch-wv-b27/named_holds.tsv.
- FIN placement: **done** — placement commit **15de0c8** (wv_b27 namespace directory: mod.rs + m1..m9 + tests1..tests9 into crates/fo3_gamebryo_core/src/wv_b27/, byte-identical to scratch, cmp-verified 19/19; lib.rs registration in the same commit). No adjustment commit needed (Window 137 convention: paths were written as crate::wv_b27:: from the start). Forbidden-identifier grep (bare prefixes FUN_/DAT_/Cls_, code and comments): 0.
- Scope test: **1051 passed / 0 failed** (cargo test -p fo3_gamebryo_core, flock + rustup 1.99.1 + CARGO_BUILD_JOBS=2, private target in scratch; includes the crate's pre-existing tests). Private target dirs deleted; clone tree clean at HEAD 15de0c8.
- Count audit: candidates 177 = landed 117 + targets 60 (59 VA + 1 data row); targets 60 = drafted 58 + named holds 2. Both equations balance.
- Wave complete 2026-12-07.
