# S2-W2-MOPP-FIX5 — implementation lane (1 row)

Lane: S2-W2-MOPP-FIX5 (implementation only; no PC build/test — verification is a separate queue)
Scope: exactly row 00a88610 (fo3_physics, canon G308 hkpmoppdefaultassembler assemble()/calc_chunk_points)
Worktree: A:\Project\openfo3-s2-w26, branch port/s2-w26
Prescribed correction (from S2-RA-MOPP-FIX4-STATUS.md, binary + decomp proven):
collapse constant 5 -> 3 in the cost replacement, the total recompute, and the
stream-pos / chunk-offset deltas (3 - oldSize). The pair.second's separate +5
KEEPS its value — it is not part of the collapse arithmetic.

## Milestones
- Started 2026-12-05 ~02:26 JST: read STEP2-STATUS.md, STEP2-BRIEF-TEMPLATE.md, S2-RA-MOPP-FIX4-STATUS.md. Defect and correction identified (see above).
- Next: verify live HEAD of port/s2-w26, locate the collapse code, apply the one-constant fix.
- Base verified live: port/s2-w26 @ 4fd89707b35af07839b8c48b8718a6e5e9e6530c (matches expected 4fd8970), tree clean, git identity sofia-gros <sofiagros4@gmail.com> already set.
- Scope check: the file contains a second, similar collapse loop in size_subtree_for_chunks — that is row 00e084f0 (already flipped PASS by S2-BATCH-20), a different row's code path. It was NOT touched. Only calc_chunk_points (row 00a88610) was edited.
- Edit applied via staged ASCII PowerShell script (A:\Project\openfo3-re\staging\fix5-collapse-constant.ps1, log fix5-collapse-constant-log.txt): all 6 replacement patterns hit their exact expected counts (1/1/2/1/1/4); the pair-entry line was asserted unchanged before and after.
- Diff verified: 1 file (crates/fo3_physics/src/mopp/assembler.rs), +10/-10, all inside calc_chunk_points' collapse loop; pair entry +5 untouched; no other row's code path touched; no decompiler identifiers in the diff.
- Committed locally: 6748c185006ac082bf38f3fb7af4b580c86876cc on port/s2-w26. No push. Tree clean after commit.
- VM cargo check (optional, done): PC git archive of 6748c18, tar SHA-256 eacdddca18231e3ee0c4e417653c5720c20c2ebf88ae8360aef92be653641e8f verified identical on PC and VM -> VM `flock cargo check -p fo3_physics` (rustc 1.99.1, CARGO_BUILD_JOBS=2, private target dir) exit 0, 0 errors, 5 warnings (all pre-existing unused_mut, same count as the S2-CK-MOPP-FIX4 record for this crate). No tests run (verification queue's job). Scratch build artifacts removed afterwards.

## Deliverable summary

- Base commit: 4fd89707b35af07839b8c48b8718a6e5e9e6530c (port/s2-w26)
- New commit: **6748c185006ac082bf38f3fb7af4b580c86876cc** (port/s2-w26, local only, NO push)
- Files changed: crates/fo3_physics/src/mopp/assembler.rs only, **+10 / -10 lines**, all inside `calc_chunk_points`' collapse loop.
- Exact change (row 00a88610 only): the collapse arithmetic constant 5 -> 3 in
  - the collapsed child's cost replacement (`max_cost = 3` / `min_cost = 3`),
  - the total recompute (`split_size + 6` when the other side is already removed; `split_size + min_cost + 3` / `split_size + max_cost + 3` otherwise),
  - the stream-position delta (`self.code.pos += 3 - old_size`),
  - all three chunk-offset deltas (low child, high child, node: `chunk_offset += 3 - old_size`).
  KEPT unchanged, per the record's distinction: the chunk-pair entry `settings.pairs.push((0, settings.base + cost + 5))` — the pair's second field keeps its separate +5.
  NOT touched: the similar collapse loop in `size_subtree_for_chunks` — that is row 00e084f0 (already flipped PASS), a different row's code path; the diff confirms no other row's code path changed.
- Binary evidence implemented (from S2-RA-MOPP-FIX4-STATUS.md, which re-decoded it): canon replaces the collapsed child's cost with 3 and adjusts stream position and all three chunk offsets by 3 - oldSize — binary `mov dword ptr [esp+0x18], 3` / `mov dword ptr [esp+0x14], 3` (0xa8811f / 0xa8814f), `mov edx, 3; sub edx, eax` feeding the stream-pos add (0xa88196-9d) and both child/node offset adds (0xa881b2 / 0xa881bf / 0xa881c9); decomp twin: `highCost = 3; size = lowRemoved ? splitSize + 6 : splitSize + lowCost + 3; writer->count += 3 - oldSize; ...->offset += 3 - oldSize`. The port had imported the pair.second's separate +5 into the collapse arithmetic.
- Naming: the diff introduces no decompiler identifiers (numeric-literal-only change).
- Row NOT flipped by this lane — pending the independent re-audit + PC batch verification chain at 6748c18.
- No tool result was flagged during this lane.
