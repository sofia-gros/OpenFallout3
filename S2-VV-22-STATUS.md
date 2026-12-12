# S2-VV-22 STATUS — nipsysmeshupdatemodifier.cpp verification — COMPLETE

Lane: VV-22 (verification, fresh). File: src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp
Ledger: audit/chunks/ledger-G072.tsv lines 155–170, 529, 530 (18 rows, all 関数がない未実装).
Clone: ~/workspace/openfallout3/vm-drafts/vv-22 (git clone --local from wv-m46 @ b8e073f,
origin re-pointed to GitHub, identity sofia-gros). Commit: **6d17f34** (local only, never pushed).
Working tree clean. Private target .vv22-target deleted after tests.

## Evidence chain
- Canon: f3_decomp/src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp (read in full).
- Census: step2-scratch-nextwave-b058/rows.json (18 rows; traces agree with ledger-G072).
- Drafts FOUND as real code (not status text): step2-scratch-nextwave-b058/crate/src/
  b058_mesh_update.rs + b058_mesh_update2.rs, deps b058_point3_interp.rs (SharedRef) and
  b058_point3_extra.rs (StrList). Per PLACEMENT.md they belong in fo3_gamebryo_core;
  placed there in my clone + registered in lib.rs (all files ≤400 lines per repo AGENTS.md).
- SharedRef semantics verified: inc_ref = +1; dec_ref = −1 and deleted=true at 0
  (models InterlockedIncrement / InterlockedDecrement==0 → DeleteThis).

## Test record (VM, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
## private CARGO_TARGET_DIR=.vv22-target, toolchain 1.99.1)
- cargo test -p fo3_gamebryo_core --test b058_mesh_update_tests → **9 passed, 0 failed**
  (axis_angle_identity, destroy_flagged_sizes, pop_back_empty_and_value,
  pop_back_null_keeps_count, set_mesh_at_out_of_range,
  write_mesh_update_registers_all_slots, particle_update_scale_is_abs,
  attach_mesh_target_set_after_attach, get_mesh_handle_guards).
- First attempt failed only because rustc was not on PATH (env issue, rerun fixed).
- Bonus `cargo test -p fo3_gamebryo_core --lib` was abandoned after ~15 min queued
  behind 24 flock waiters from other lanes; the lib itself compiled clean (only
  pre-existing warnings) during the scoped test build, and the placed modules carry
  no #[cfg(test)] blocks. Not counted as a test result.

## Per-row verdicts (element-v1, canon trace vs draft trace)

### (a) Matched as drafted — flip-ready (15 rows)
- L155 00ac0100 ProcessClone → process_clone: CALL base first; FOR ui<mesh count;
  ASN mesh=meshes[ui]; IF(mesh) CALL mesh ProcessClone. Draft: base() then per-Some
  process_clone_calls+=1, same order. MATCH.
- L156 00ac0140 RegisterStreamables → register_streamables: IF(!base) RET false;
  FOR/IF(mesh) RegisterStreamables; RET true. Draft identical shape/order. MATCH.
- L157 00ac0190 RefArray::PopBack → RefArray::pop_back: IF(!size) RET null;
  object=entries[--size]; IF(object) Inc; old=*slot; IF(old){Dec→delete at 0};
  *slot=0; IF(object) --count; RET handle(object). Draft: size-=1; clone slot;
  inc(object); take slot (→None); dec(old); IF(object.is_some()) count-=1; RET object.
  Same order incl. inc-before-dec on the aliased slot object. MATCH.
- L158 00ac0240 particle update → update_meshes_from_particles: cache angles/axes;
  FOR i(u16)<active: info=&infos[i]; mesh=system meshes[i]; translate=vertex[i];
  IF(angles&&axes) rotate=axis-angle(angle[i],axis.x,axis.y,axis.z);
  scale=fabs(radii[i]*sizes[i]); update{fTime=info.x, enabled=true, mt=false,
  byte06=false, geomorph=false, shadow=false}; CALL UpdateDownwardPass(update,0).
  Draft same order/values; downward_updates.push((x_value,true)) models the call.
  Note: canon dereferences meshes[i] unconditionally — a null mesh is UB in canon
  (outside the 100% target per RULES); draft `continue` on None differs only there. MATCH.
- L160 00ac03f0 IsEqual → is_equal: IF(!base) false; IF sizes differ false;
  FOR ui: IF (one null) or (both && !IsEqual) false; RET true. Draft: base seam,
  len compare, per-element Some/Some→id compare (IsEqual seam), null-mismatch→false. MATCH.
- L161 00ac0470 pool fill → fill_element_references: do-while i<elemCount:
  p=source get; IF(p) Inc; store(i,&p); IF(p && Dec==0) delete; ++i.
  Draft: elemCount==0 early-out (≡ canon pre-loop check), loop inc→store→dec, same
  count/order. The outer guard (index valid && item non-null) sits at the caller
  seam in both the canon caller (post-link) and the draft. MATCH.
- L164 00ac0690 CopyReferencesFromSource → copy_references_from_source:
  CALL base(source); count=source count; resize(count); FOR index<count:
  object=source next; IF(object) Inc; set(index,object); IF(object && Dec==0) delete.
  Draft same order (base_copy→count→resize seam→inc→store→dec). MATCH.
- L165 00ac0720 post-link → post_link: CALL base; IF(fileVersion<=0x0A010000)
  { ResizeChildren(scene size); RET }; IF(fillPoolsOnLoad==0) RET;
  do{ IF(index<maxSize){ mesh=base[index]; IF(mesh) fill(index,mesh) } index++ }
  while(index<generationCount). Draft identical incl. do-while≡while with 0-check. MATCH.
- L166 00ac07a0 SetMeshAt → set_mesh_at: IF(index<size){ prev=GetAt; SetAt; RET prev }
  ELSE { SetAtGrow; RET null }. Draft: in-range returns cloned prev; out-of-range
  pads with None to index and returns None (SetAtGrow observable state). MATCH.
- L167 00ac0900 scalar deleting destructor → destroy_if_flagged: tmp=member b;
  vtable ptr := deleting-dtor global; CALL free(tmp); CALL base dtor;
  IF(flags&1) delete(this,0x28); RET this. Draft: free_temp(); base_destroy();
  IF(flags&1) (true,0x28) else (false,0). Order/constants match. Note: the
  vtable-pointer assignment (compiler dtor mechanics) is not modelled; the draft
  doc comment claims it is "recorded" but the code does not record it — doc
  inaccuracy only, no trace element lost. MATCH.
- L168 00ac0940 CloneInto → clone_into: CALL base-copy(dest); FOR ui<size:
  mesh=GetAt(ui); IF(mesh){ clone=MakeClone(mesh); dest SetMeshAt(ui,clone,old) }.
  Draft: base(dest); per-Some make_clone seam → dest.set_mesh_at (returned old
  dropped = released, as canon's OldSlot dtor does). MATCH.
- L169 00ac09c0 CreateModifier → create_mesh_update_modifier: RET new modifier.
  Draft returns default-constructed modifier. MATCH.
- L170 00ac0a60 node clone → clone_node: clone=new node; CopyMemberData(clone);
  RET clone. Draft: default + copy_member seam. MATCH.
- L529 00c21720 global getter → mesh_update_global: RET &global cell. Draft
  returns &'static GLOBAL_CELL. MATCH.
- L530 00c21840 AppendString → append_mesh_update_string + StrList::append:
  CALL base(pkStrings); str=transform(global); uiSize=size; IF(uiSize>=max)
  SetSize(uiSize+grow); SetAt(uiSize,str). Draft: base(list);
  s=transform_global(global()); append: IF(count>=cap) grow to count+grow_by
  (recorded); set at count. Same order/constants. MATCH.

### (b) Fixed by me — needs independent re-audit, NOT flip-ready (3 rows)
- L159 00ac0380 WriteMeshUpdate → write_mesh_update: canon calls
  stream->RegisterObject(meshes[i]) for EVERY i<meshCount, no null check; draft
  registered only Some slots (and the scratch test b058_tests_a.rs encoded the
  wrong expectation reg==[4]). FIX: registered is now Vec<Option<u32>>, one
  entry pushed per slot in order. New test write_mesh_update_registers_all_slots.
- L162 00ac0500 GetMeshHandle → was get_mesh_handle_from, which skipped both
  canon guard branches (IF(index>=meshCount) Clear/RET; IF(meshes[index]==0)
  Clear/RET) and went straight to PopBack. FIX: new get_mesh_handle(pools,index)
  implementing both guards (empty return) before pop_back. Test get_mesh_handle_guards.
- L163 00ac05c0 AttachMesh → attach_mesh: canon order is flags|=1 →
  StartControllersRecursive(mesh,0.0) → sink Attach(usIndex,mesh) →
  SetTarget(this+0x9c) → IF(Dec==0) Destroy. Draft set target_offset BEFORE
  sink_attach (Attach/SetTarget swapped). FIX: reordered to canon order; doc
  comment corrected. Test attach_mesh_target_set_after_attach asserts target is
  unset at attach time and base+0x9c afterwards. (Draft's Some-guard vs canon's
  unconditional deref differs only when the handle/clone chain yields null,
  which is UB in canon — outside target.)

### (c) Named holds
- None. All 18 rows decided from the canon trace.

## Summary
(a) 15 flip-ready · (b) 3 fixed by VV-22 (L159, L162, L163) — require independent
re-audit before flip · (c) 0 holds. Scoped tests 9/9 green. Commit 6d17f34.
Ready for next file assignment.
