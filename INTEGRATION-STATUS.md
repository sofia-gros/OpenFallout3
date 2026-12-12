# Integration — Phases 1–3 into port/main + script-event seam rewire — STATUS

Lane started 2026-12-04 (JST). Owner pre-authorization in force (proceed without stopping; git/cargo/edits in this project's own worktrees pre-authorized).

## Inputs
- Base: f2ad34e (port/staged-changeset in A:\Project\OpenFallout3)
- port/p1-load-order @ a20e1fd (clone A:\Project\openfo3-p1) — 932,168/932,168 records, 16/16 BSAs, tests 105
- port/p2-scda-vm @ 2818057 (clone A:\Project\openfo3-p2) — 9,992/9,992 blobs, SCDA PASS, tests 107
- port/p3-ctda @ c9a27ac (clone A:\Project\openfo3-p3) — CTDA 130/130, 65,688/65,688, tests 109

## Log
- Read PLAN.md + PHASE1/2/3-STATUS.md. Expected overlap: fo3_script (p2 scda/vm vs p3 conditions/opcodes), viewer (p1 init.rs vs p3 literal adaptations). Seam rewire: event.rs SCPT dispatch SCTX execute_block -> SCDA execute_scpt_block (recorded by Phase 2).
- All 4 trees verified clean at expected tips (f2ad34e / a20e1fd / 2818057 / c9a27ac).
- Clone A:\Project\openfo3-int created (git clone --local), origin = https://github.com/sofia-gros/OpenFallout3.git, identity set, branch port/main from f2ad34e; remotes p1/p2/p3 fetched (tips match full hashes).
- Overlap map: fo3_script/src/lib.rs touched by P2+P3 (only real overlap); viewer split disjoint (P1 init.rs; P3 interact/ai/audio.rs).
- MERGES (all conflict-free): P1 -> 0947f81; P2 -> e7fa559; P3 -> 04a9f52 (port/main tip). lib.rs auto-merge verified as the true union (P2 scda/scda_table mods + quarantine doc; P3 extended conditions exports) by diffing merged vs each branch.
- SEAM REWIRE DONE (commit 320abc3): event.rs dispatch fully on SCDA.
  All GameEvent arms call ScriptVm::execute_scpt_block (self = script owner
  instance key, action = the event's other party). Additive-only support:
  scda::execute_block_where (gated block entry) + ScriptVm::scda_program /
  execute_scpt_block_where — verified scda.rs/vm.rs entry points untouched.
  OnActivate honours the Begin ref-param gate (activator must match);
  MenuMode honours the Begin numeric menu-type gate; dispatch_activate
  detects the `activate` seam call in ExecReport to drive suppression
  exactly like the SCTX bool did. Variables persist in VM SCDA instances;
  name-keyed local_vars kept as the app-layer compat sink (documented).
  OnAnimationEnd = documented no-op (no such SCDA block type in FO3);
  Custom names map to real block types (SayToDone etc.). Tests: SCTX
  suppression test ported to a hand-assembled real SCDA blob (var-gated
  Return vs Activate), + actor-gate test, + GameMode SetStage test.
- VERIFICATION (integrated tree, all numbers = phase-verified, zero regressions):
  - cargo test --workspace: 125 passed / 0 failed (= 99 base + 6 P1 + 8 P2
    + 10 P3 + 2 net-new event tests; fo3_script suite 41).
  - loadorder: 932,168 walked / 930,306 unique / 1,862 overrides / 62 deleted.
  - vfs: 16/16 archives, 159,155 checked, 0 unresolved.
  - context: identical to p1 log (model 8823->14177, script 1257->2303,
    quest 192->294, info 22327->28516, light 368->467; navm 0/0 pre-existing).
  - esm spots: GMST 561/0, LIGH 467/914, SOUN 2036/4624, QUST 298/9477,
    INFO 28607/167635, PACK 4567/44209, SCPT 2320/0 (ok/dropped), 0 parse errors.
  - scda: decode 9,992 ok / 0 err; opcode + call-fn mismatches 0;
    38,703 statements; 9,216 modelled; 6,491 seam; UNKNOWN 0;
    SCDA DIFFERENTIAL: PASS.
  - ctda-eval: 65,688 evaluated Ok, 0 parse failures, 0 UnsupportedFunction,
    0 InvalidComparison, 130/130 indices, 0 census mismatches,
    1,139 spot checks 0 failures.
  Harness copies: openfo3-re\tools\diff-harness-int1/2/3 (path deps -> openfo3-int);
  logs in openfo3-re\staging\int-*.log.
- PUBLISHED LOCALLY: A:\Project\OpenFallout3 fetched from openfo3-int;
  local branch port/main = 320abc3228a8b41772beb223495ecaba75a2939a.
  Canonical tree NOT checked out (still port/staged-changeset @ f2ad34e, clean).
  NO push anywhere.
- INTEGRATION COMPLETE.
