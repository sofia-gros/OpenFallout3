# S2-W3-S003-NEXT22-FIX — scoped fix: node-match predicate raw second-node comparison

Lane: S2-W3-S003-NEXT22-FIX (scoped fix, one row only)
Worktree: PC A:\Project\openfo3-s2-w01, branch port/s2-w01
Parent commit (stack base, read from PC git log at lane start):
63596b7562b1560bda2b55211482bdf65ab64eef
("S003 NEXT21 fix: sequence timing interpolation in extended precision, unsigned clock conversion")
— stacked on top of 54f6e93 (NEXT22). No NEXT23 commit was on the chain at lane start.
STACKING UPDATE (during the lane): NEXT23 landed on w01 as 96e656f156dae3e2d8d3db99bc2051fad693c582
("S003 NEXT23: type tag byte, column matrix fill, lazy child, counted item table, cast field
copies, one-based byte write notify, name list copy, name chain drain") on top of 63596b7.
Per the brief, this fix stacks on the latest chain HEAD: the actual commit parent is
96e656f. NEXT23 touched only crates/fo3_esm/src/cast_components.rs (new) and lib.rs —
animation_dispatch.rs is unchanged by it, so the verified fix file applies unchanged.
Revised counts for the new base (from NEXT23's own post-commit verification of 96e656f):
lib 231 passed / 0 failed, integration 37, doc-tests 0, total 268.
Expected after this fix on the new base: lib 232 (+1 new test), integration 37, total 269.
The 63596b7-based verification below (lib 223 = 222+1) stands as the fix's own delta proof;
a full re-verification on the 96e656f-based tree follows before committing.
Commit hash: f18ad6550f981760394deb7c8aa174eed9d287ed (local commit on port/s2-w01, parent 96e656f; recorded immediately after committing, per Improvement #19)
Fixed element: the node-match predicate's second-node comparison in
crates/fo3_esm/src/animation_dispatch.rs — changed from the Option comparison
`Some(self.node) == (env.player_node)(1)` to the raw-token comparison
`self.node == (env.player_node)(1).unwrap_or(0)`, so an own node token of 0 matches a
missing (null) second player node and defers to the input query, exactly as the binary's
raw dword comparison does. Plus one new test
(match_zero_node_equals_missing_second_node) covering that corner. Diff: 1 file,
37 insertions / 1 deletion.

## PC process check at lane start
- No cargo/rustc processes running on the PC at lane start. Re-checked immediately before committing (see below).

## Own binary verification (not taken on faith)
- VM exe ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — matches brief.
- Own objdump (GNU objdump, intel syntax) of the predicate body starting at the row address:
  - Own node token is loaded from [esi+8] into edi/eax for every comparison.
  - First-node call (arg 0): result tested for null first (null -> return false) BEFORE the
    second-global gate; then the same call is repeated and `cmp edi,eax / je` takes the
    input-query branch on raw equality. Because a null first-node result already returned
    false, the first-node comparison can never observe the 0-vs-null corner.
  - Second-node call (arg 1): `cmp edi,eax / je` — a RAW dword comparison with no null gate.
    Own node == 0 with the second-node call returning null (raw 0) IS equal, so the binary
    enters the input-query branch (query code 0x40c, arg 0) in that corner.
  - Selected-node comparison is likewise a raw dword comparison against the stored field.
- Conclusion: the defect is exactly as RA-NEXT22 recorded, and it is confined to the
  second-node comparison. The port's `Some(self.node) == player_node(1)` makes token 0 vs
  None a non-match (falls through); the binary treats it as a match.

## Fix (scope: only this row's function + its tests, in crates/fo3_esm/src/animation_dispatch.rs)
- Change the second-node comparison to a raw-value comparison:
  `self.node == (env.player_node)(1).unwrap_or(0)` (None encodes the raw null value 0).
- No other rows, no refactors. Naming: no decompiler identifiers / canon addresses in code or comments.

## Tests — parent count and expected delta (stated BEFORE running)
- Parent count measured at parent commit 63596b7: from NEXT21-FIX's post-commit verification
  of that exact commit (git archive SHA-256 4a52872b2a62b7a917024b293348924e700862660da7d593526ab4c0dcd156e4 —
  the same archive hash this lane fetched from the PC and verified on the VM):
  lib 222 passed / 0 failed, integration 37 passed / 0 failed, doc-tests 0. Total 259.
- This fix adds exactly ONE new test (zero node token vs missing second node defers to the
  input query; expected values derived from the binary: branch taken, query called with
  (0x40c, 0), result is the query's result). No existing test enshrines the old
  Option-comparison behaviour (checked: the three existing match tests use non-zero nodes /
  a present second node), so no existing test changes.
- Expected after fix: lib 223 passed / 0 failed (+1), integration 37, doc-tests 0. Total 260.

## Verification
- VM, git-archive route, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
  cargo/rustc 1.99.1, private target dirs:
  - On the 63596b7-based tree (parent archive SHA-256 4a52872b2a62b7a917024b293348924e700862660da7d593526ab4c0dcd156e4,
    verified identical PC<->VM) with the fixed file: `cargo test -p fo3_esm` PASS —
    lib 223 passed / 0 failed (222 + 1 new test), integration 37, doc-tests 0, total 260.
  - On the actual commit base 96e656f (archive SHA-256 238a71a39ed1c47ba561f5a6082272aa367e20b57b09c22fa6a2941733bc7807,
    verified identical PC<->VM; animation_dispatch.rs proven byte-identical between the two
    bases before overlaying the fixed file): `cargo test -p fo3_esm` PASS —
    lib 232 passed / 0 failed (231 + 1), integration 9+1+6+8+5+6+2 = 37, doc-tests 0,
    total 269 — exactly the expected delta stated before running.
  - New test match_zero_node_equals_missing_second_node: ok in both runs. It discriminates:
    under the old code the corner falls through and returns the negated manager query
    (true in the test setup) with no input-query call, failing both assertions.
  - Warnings: the same 2 pre-existing lib warnings (unused import / unused mut in untouched
    files); none in the changed file.
- Transfer: fixed file scp'd to the PC worktree (options inline/quoted, explicit project
  path only); SHA-256 on PC 76bcd2afcf692aecda961d319dcf8cd57bd08c3da3ff7f8950754f9c1cb6ff47
  matches the VM-verified copy. PC git diff --stat: animation_dispatch.rs only,
  37 insertions / 1 deletion.
- Pre-commit hardening: PC process check immediately before committing found NO
  cargo/rustc running; HEAD still 96e656f with only the one intended file modified.
  (One cargo.exe seen mid-lane belonged to another lane and had finished before transfer.)
- Commit: f18ad6550f981760394deb7c8aa174eed9d287ed on port/s2-w01, parent 96e656f,
  tree clean after commit. Local only — no push, no GitHub writes.
- Naming grep on the changed file: no decompiler identifiers / canon addresses. CLEAN.

## Ledger
- No ledger flips by this lane (scoped RA + CK + batch follow).
