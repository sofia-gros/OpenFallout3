# S2-RA-MOPP-FIX5 — VM scoped independent element re-audit (READ-ONLY)

Lane: S2-RA-MOPP-FIX5 (VM, read-only — no builds, no tests, no flips, no code changes).
Scope: exactly row 00a88610 at w26 @ **6748c18** (commit 6748c185006ac082bf38f3fb7af4b580c86876cc,
parent 4fd8970), fix by S2-W2-MOPP-FIX5. Spec: S2-RA-MOPP-FIX4-STATUS.md 00a88610 entry
(collapse constant 5 in the port vs 3 in canon). Canon: ledger/decomp twin as recorded by
FIX4; binary `playercam-work/Fallout3.exe` arbitrating — **all constants re-decoded from the
binary by this lane** (capstone disassembly of the collapse loop 0xa880ae–0xa881e2, saved in
`step2-scratch-ra-mopp-fix5/bin/collapse-loop-disasm.txt`). Diff obtained read-only via PC git
(w26 HEAD = 6748c18, tree clean; diff +10/−10, 1 file assembler.rs only). No tool result was
flagged during this lane.

## Verdict: 00a88610 — PASS

The one MISMATCH element named by FIX4 is fixed exactly as prescribed, and every other
collapse-loop element (FIX4-verified) is unchanged in shape and now carries the canon constant:

| Element | Canon (this lane's binary decode) | Port @ 6748c18 | ✓ |
|---|---|---|---|
| Loop condition | total ≥ limit − base: `cmp [esp+0x20], [eax]−[eax+0x20]`, `jge` loop @0xa880b3–c3 / 0xa881d1–d8 | `while total >= settings.limit - settings.base` | ✓ |
| Selection | high chosen only when highCost > lowCost (`cmp edi,ecx; jle` → low branch @0xa88108–11) | `if max_cost > min_cost` → high, else low | ✓ |
| Cost replacement (high) | `mov dword ptr [esp+0x18], 3` @0xa8811f | `max_cost = 3` | ✓ |
| Cost replacement (low) | `mov dword ptr [esp+0x14], 3` @0xa8814f | `min_cost = 3` | ✓ |
| Total, other side already removed | split + 6 (`add ecx,6` @0xa88132; `add edx,6` @0xa88162; [esp+0x1c] = split size) | `split_size + 6` (both branches) | ✓ |
| Total, other side present | split + otherCost + 3 (`lea ecx,[edx+ecx+3]` @0xa8813b; `lea ecx,[ecx+edx+3]` @0xa88173) | `split_size + min_cost + 3` / `split_size + max_cost + 3` | ✓ |
| Pair entry (separate +5, NOT collapse) | `lea edx,[ecx+edi+5]` @0xa88181 → stored at pair+4 (second field); pair count pre-incremented, selected child's field = pair index | `settings.pairs.push((0, settings.base + cost + 5))`, `nodes[selected].terminal_key = index` (index = pairs.len() before push) — **line byte-identical at 4fd8970 and 6748c18** | ✓ |
| Stream position delta | `mov edx,3; sub edx,eax` (eax = old size), `add [ecx+0xc],edx` @0xa88196–9d | `self.code.pos += 3 - old_size` | ✓ |
| Low child offset delta | conditional on lowRemoved flag (`test [esp+0x12]; je` skip @0xa881a0–a6): `add [esi+0x5c], 3−eax` @0xa881ab–b2 | low child's `chunk_offset += 3 - old_size` only `if min_removed` | ✓ |
| High child offset delta | unconditional `add [ecx+0x5c], 3−eax` @0xa881b8–bf | high child's `chunk_offset += 3 - old_size` unconditional | ✓ |
| Node offset delta | unconditional `add [ebx+0x5c], 3−eax` @0xa881c2–c9 | `nodes[node_index].chunk_offset += 3 - old_size` unconditional | ✓ |

Unchanged-and-still-exact (FIX4 PASS elements, not touched by this diff): merged list
low-then-high; initial total = per-child costs + split size + merged metric cost; output
cleared then rebuilt low-then-high from the non-collapsed sides; settings taken from the
assembler's own member. The diff's 10 changed lines are exactly the 10 constant sites FIX4
named (2 cost replacements, 4 total terms [2× `+10`→`+6`, 2× `+5`→`+3`], 1 stream-pos
delta, 3 chunk-offset deltas) — no other line of `calc_chunk_points` changed.

## Scope guard — independently CONFIRMED

Commit touches **only** `crates/fo3_physics/src/mopp/assembler.rs` (+10/−10, one hunk inside
`calc_chunk_points`); mod.rs / splitter.rs are not in the commit. Function-level SHA-256
(brace-balanced bodies extracted from `git show` of both commits, this lane):

- **Twin collapse loop of flipped row 00e084f0 — BYTE-UNTOUCHED**: `size_subtree_for_chunks`
  hash `2cbbd5d73499f24a` identical at 4fd8970 and 6748c18. Its own pair entry
  (`settings.pairs.push((0, settings.base + cost + 5))`, line 1570) also identical.
- **00a86c10 — BYTE-UNTOUCHED**: `pre_calc_scale` `ff3be08ad560a3b7` and
  `pre_calc_scale_recurse` `52b38af4a186ee77`, identical at both commits.
- **00a88a60 — BYTE-UNTOUCHED**: both `build_scaled_ranges` incarnations
  `788aca19770e713d` / `a6073d66286c7137`, identical at both commits.
- **00a86eb0 — BYTE-UNTOUCHED**: `compute_node_bounds` `0d6271eee4ad6436`, identical at
  both commits.
- In fact `calc_chunk_points` is the **only** function in assembler.rs whose body differs
  between the two commits (full function-hash sweep, this lane).

The coordinator's combined PC batch at 6748c18 flipping all four rows (00a88610 + 00a86c10 +
00a88a60 + 00a86eb0) is sound on this record: 00a88610 now PASSes on the current code shape,
and the other three rows' code is byte-identical to the shapes already certified PASS
(00a86c10 at 2b48305 by S2-RA-MOPP-FIX4; 00a88a60 / 00a86eb0 at 4fd8970 by
S2-RA-MOPP-ROUNDING-FIX).

## Naming grep

Pattern `\bFUN_|\bDAT_|\bCls_|GlobalObjectO2|param_|\bunk_` over the full fix diff
(4fd8970..6748c18, 55 lines): **zero matches**. The change is numeric-literal-only.

## Exact PASS list (coordinator flip scope — this lane's certification)

- G308: **00a88610** — PASS (pending the coordinator PC batch at w26 @ 6748c18 completing
  the build/test half of the chain; this lane ran no builds/tests by brief).

Method note: the row was audited element-by-element against the FIX4 record's canon trace;
every constant in that record (3, +6, +3, 3−oldSize, and the pair entry's separate +5) was
independently re-decoded from the binary by this lane at the cited addresses — no expected
value was taken from the fix lane's record or from port output. Scratch lives in
`~/workspace/openfallout3/step2-scratch-ra-mopp-fix5/` (diff, both assembler.rs versions,
collapse-loop disassembly).
