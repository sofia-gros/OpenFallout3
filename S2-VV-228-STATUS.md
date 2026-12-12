# VV-228 STATUS
- Target: f3blk_004e0000_o2.cpp row 004ecbe0 update_activate_lines
- Started: 2026-12-08 16:46 JST
- Binary md5: cca1519163124089e768cfe336c416a5 VERIFIED
- VV-189 verdict: mismatch - snapshot-ized calls (v1d0/v0c/v9c/FUN_0040caa0/v1f4/GetOrientation/Inverse)
- Stage: locating canon + draft
- Canon: f3blk_004e0000_o2.cpp lines 54818-55306 (489 lines segment incl. preamble); Owner body at canon lines 55263-
- Binary disasm 0x004ecbe0-0x004ed075 verified (vv-228/disasm.txt)
- Binary findings (binary wins over canon text):
  - v1f4 call order per iteration: this first (0x4ecd36), then other (0x4ecd45); delta = other - this
  - start global read per iteration BEFORE v1f4 calls, from VA 0x0108ec68 (canon name DAT_011f426c address differs; value is runtime global, .data beyond raw => file image zero)
  - FUN_004e6d80 (scale) called PER ITERATION at 0x4ece97, after inverse multiply; 1.0f/scale via fld1/fdivp
  - GetOrientation: v100 (+0x100) tested; flat => (0,0,rot.z) else (rot.x,rot.y,rot.z) via FUN_00823810 (0x823810); Inverse via FUN_00475380 (0x475380), fail => zero matrix
  - Loop: head from FUN_0040caa0 (this+0x40); node null => exit; sentinel check next(+4)==0 first, then item(+0)==0 => break; node=next loaded BEFORE body
  - Container create: operator new 0xac, ctor FUN_00a5ecb0(0), FUN_008245d0(NiFixedString("ActivateLine")), root->vdc(container,1) (+0xdc), then container->vdc(built,1)
  - "ActivateLine" string VA 0xdce5c8, .rdata file offset 0x9ccfc8, bytes "ActivateLine\0" verified
  - !enable detach: root->ve8 (+0xe8) then function exits (changed==false so equivalent to canon fallthrough)
  - vtable offsets: v1d0=+0x1d0, v0c=+0x0c, v9c=+0x9c, ve8=+0xe8, vdc=+0xdc, v1f4=+0x1f4, v100=+0x100
- Draft diffs (vs m05.rs::update_activate_lines):
  D1 v1d0/v0c(root)/v9c/obj->v0c snapshot booleans, no seam calls
  D2 links snapshot Vec<V3> + clone iteration; no FUN_0040caa0 head call, no sentinel (next==0&&item==0) break, no advance-before-body
  D3 v1f4 (this/other) snapshot (this_pos/links items); no per-iteration calls
  D4 start global never used: start_vec field dead, BuildLine carries only delta; canon built call takes &start, Params(1,1,1,1), &delta, Params(0,0,0,1), 1
  D5 GetOrientation snapshot: inv_mat/inv_ok inputs; v100 predicate (flat field dead) and FUN_00823810 build never performed; only Inverse zero-fallback reproduced
  D6 scale computed ONCE before loop; canon/binary call FUN_004e6d80 per iteration
  D7 FUN_004e6d80 form-null guard missing (draft switches on form_type unconditionally)
  D8 container creation incomplete: no FUN_008245d0 SetName event, no root->vdc(container,1) attach event; draft also emits BuildLine before CreateContainer (canon order same) but conflates name/attach into nothing
  D9 RootUpdate payload (0.0f,false,false) not carried (minor, event exists)
- Stage: writing successor crate
- Stage: successor written (vv-228/crate, m05.rs 307 lines), tests running
- Stage: DONE (successor + tests + mutants), targets deleted
- Fixed form test: cargo test 10 passed / 0 failed (vv-228/test_fixed.log; lib 0 + integration 10 + doc 0)
- Mutants (scratch copies only, each exit 101, exactly 1 discriminating failure):
  M1 scale hoisted before loop -> two_links_full_call_order_and_math FAILED
  M2 sentinel break removed -> sentinel_node_stops_traversal FAILED
  M3 ThisPos/OtherPos order swapped -> two_links_full_call_order_and_math FAILED
  M4 form-present guard removed -> form_absent_ignores_form_type_and_flat_zeroes_xy FAILED
  M5 SetContainerName/AttachContainerToRoot dropped -> two_links_full_call_order_and_math FAILED
- Successor: vv-228/crate/src/m05.rs (set_enabled_sound preserved verbatim; update_activate_lines rewritten as seam calls)
- No holds: all elements transcribed. Note: canon DAT_011f426c address disagrees with binary (0x0108ec68); binary wins, treated as runtime global read per iteration.
- Ledger not flipped; draft tree unedited; PC untouched.
