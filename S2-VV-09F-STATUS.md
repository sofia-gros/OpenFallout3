# S2-VV-09F STATUS — finisher lane for src/f3staging/f3blk_00a60000_o2_2.cpp (ledger-G032, 53 queue rows)

## Authority
- Resumed under owner's explicit approval 2026-12-07 14:57 JST (git ops, edits, builds, tests inside project clones) after VV-09 was stopped by an execution-risk notice on the project's own git output. Standing pre-authorization 2026-11-26 applies. No stop recurred in this lane.

## Clone / commit
- ~/workspace/openfallout3/vm-drafts/vv-09 (branch nextwave-b080-draft, inherited from the b080 local clone), base aa5d83e.
- Fixes committed locally: **fd84471** "VV-09F verification fixes: f3blk_00a60000_o2_2 (G032, 53 rows)" — 6 files changed, 83 insertions, 51 deletions. Working tree clean. Never pushed.

## Scoped tests (VM)
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=clone/.vv09f-target, `cargo test -p fo3_physics` (rustup toolchain 1.99.1 bin dir on PATH).
- First run failed to compile: 2× E0716 in my new sweep_matrices init (temporary dropped) — fixed by binding the fallback value.
- Final run: **EXIT=0 — 65 passed + 1 passed + 2 passed, 0 failed** across the fo3_physics test targets. Log: ~/workspace/openfallout3/vv09f-scratch/test-run2.log.
- Private target deleted after the run.

## Verdicts — 53/53 rows classified (element records: ~/workspace/openfallout3/vv09f-scratch/element-records.md)
Canon side compared per row: ledger-G032 trace AND canon body in f3_decomp/src/f3staging/f3blk_00a60000_o2_2.cpp. Port side: b080_{core,render_cmd,display,drawers,constraints,curves,solver}.rs.

### (a) matched as drafted (flip-ready) — 40 rows
00a60250, 00a602b0, 00a60350, 00a61680, 00a61800, 00a61860, 00a619f0, 00a67e10, 00a687a0, 00a68b40, 00a6a7b0, 00a6ada0, 00a6b500, 00a6b600, 00a6ba40, 00a6c100, 00a6d020, 00a6d890, 00a6dbd0, 00a6ddd0, 00a6e460, 00a6e650, 00a6f090, 00a6f9f0, 00a705e0, 00a710b0, 00a72170, 00a72770, 00a72c90, 00a740c0, 00a74910, 00a75860, 00a75dd0, 00a75f80, 00a76d80, 00a77290, 00a7acf0, 00a7d5c0, 00a7da50, 00a7e6e0.
Notes on judgement calls inside (a):
- 00a74910: canon's post-assignment block is unconditional but dereferences the path pointer — null path is canon UB (out of scope); the port's Option guard differs only there.
- Seam-represented side effects (profiling monitors, lock enter/leave, array growth/free, renderer/stream sinks, global data constants passed as parameters) were compared as named seams; computation traces (conditions, order, counts, constants) match element-by-element. Details per row in the element records.

### (b) fixed/implemented by me — needs independent re-audit — 13 rows
- 00a61e50 (render_cmd): added the canon Prep() call on the lock object (LockSeam.prepared) at the head of emit_triangle_strip; draft had dropped it.
- 00a72710 (render_cmd): draft passed modeValue to the compute seam where canon passes the separate `value` param. Split the params.
- 00a6cc50 (drawers): swapped world-pivot computation order to canon's B-then-A (m50 before m40). (For non-100/101/102 types canon fires with uninitialized pivots = UB, out of scope; the port's skip stands.)
- 00a70cc0 (constraints): offsets were vo[i]−vo[0]; canon offsets are the velocity offsets themselves. Also restored dropped calls: event preprocess (kind 8) first, per-link setup call before each link emit, and finish now receives tau/damping/max_error.
- 00a72450 (constraints): pivots used the forward transform; canon uses the inverse-transform helper (same helper as 00a74910/00a74b00). Cross order reversed vs canon (VecA724::Cross(b,a) = a×b): now cols[n]×cols[i1].
- 00a74b00 (constraints): restored the leading event-record append (kind 8) via ConstraintEmitSink::event.
- 00a75380 (curves): removed the draft's depth==0 recursion guard — canon recurses directly (non-termination cases are canon UB). Wrap threshold 0.25 kept: the canon body comment identifies the first comparison's named data constant as value 0.25.
- 00a6bb60 (display): cone step angle now (6.2831854820251465f64 / n) as f32 — canon divides the double constant (definition found in f3blk_004a0000_o2.cpp:43660) in double precision; draft divided in f32.
- 00a798b0 (solver): build_matrix6 dropped canon's combine call (m0c0 = a, then combine with c) and fed the extracted matrix instead of *p5 into the first compose. Matrix6Seams restructured to the canon operand flow.
- 00a7c820 (solver): sweep_matrices dropped the first>0 initialization (state = prev element's s4, prev = its s2). Added init param; first==0 keeps zero state with prev = state.
- 00a7e0c0 (solver): result.second held the A-space transformed point; canon stores the local support point there (transformed copy is a separate local used for difference).
- 00a7e290 (solver): limit comparison was f32; canon is integer arithmetic. Made params i32; second predicate now receives pos as canon does.
- 00a7fe10 (solver): clip added the data constant in f32; canon adds in double, compares in double, narrows on store. Now f64 intermediate (constant value 1.0000000116860974e-07 corroborated as a literal in f3blk_005c0000_o2.cpp:13942 and niobbox.cpp:1191).

### (c) named holds — 0 rows
Every differing row was decidable from the canon body / ledger trace and fixed from the canon trace only.

## Caveats for the coordinator
- JUDGE ≠ IMPLEMENTER: the 13 class-(b) rows were implemented by this lane and must NOT be flipped on this lane's say-so; they need an independent re-audit lane. The 40 class-(a) rows are flip-ready subject to the UNPROVEN-MARKER GATE (this lane is not the drafter of the B080 bundle, so judge≠implementer holds for (a)).
- b080_solver.rs exceeds the repo 400-line guideline (was 401 lines at draft, ~430 after fixes); not restructured by this lane — flag for the integration lane.
- Ledger not touched, STEP2-STATUS.md not touched, PC not used, FULLTEST left stopped, per brief.
