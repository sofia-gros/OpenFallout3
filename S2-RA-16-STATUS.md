# S2-RA-16 STATUS — independent re-audit of VV-22 class-(b) rows — COMPLETE

Lane: RA-16 (independent re-audit; did NOT implement the code judged).
File: src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp (ledger-G072).
Scope: ONLY the 3 class-(b) rows fixed by VV-22 (L159, L162, L163). The 15 class-(a)
rows were not re-judged here; VV-22's record for them stands as its own.
Target: clone vm-drafts/vv-22 @ commit 6d17f34b316d18789734e6609d449e5ab65a6910
(working tree clean, verified). Port code read READ-ONLY in that clone:
crates/fo3_gamebryo_core/src/b058_mesh_update.rs, b058_mesh_update2.rs,
tests/b058_mesh_update_tests.rs.
Canon: f3_decomp/src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp
(read in full). Ledger traces for all 3 rows cross-checked against the canon
bodies — ledger and body agree in every element below.
Decompiler-identifier scan of the 3 port files (FUN_/DAT_/Cls_ patterns): no hits.

## Test record (RA-16's own run)
Fresh LOCAL clone vm-drafts/ra-16 from vv-22 @ 6d17f34 (git clone --local).
VM discipline: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=.ra16-target, toolchain rustc 1.99.1 (rustup toolchain
bin prepended to PATH; rustc not on default PATH — same env issue VV-22 hit).
Command: cargo test -p fo3_gamebryo_core --test b058_mesh_update_tests
Result: **9 passed, 0 failed, 0 ignored** (build 47.11s after lock wait;
test binary finished in 0.00s). The 3 rows' tests all green:
write_mesh_update_registers_all_slots, get_mesh_handle_guards,
attach_mesh_target_set_after_attach (plus the other 6 file tests).
.ra16-target deleted and the ra-16 clone removed after the run. Nothing pushed.

## Per-row verdicts (element-v1; canon trace derived by RA-16 from the canon body)

### L159 00ac0380 WriteMeshUpdate (canon @fnv 0x00c211c0) — PASS
Canon elements:
1. CALL base stream handler (FUN_00c31950(stream)).
2. ASN meshCount = m_usNumMeshes.
3. binary = stream->GetBinaryStream().
4. binary->offset += binary->WriteData(&meshCount, 4) — 4-byte write, offset
   advances by the write's return value.
5. FOR i = 0..meshCount: CALL stream->RegisterObject(m_ppkMeshes[i]) —
   NO null check; every slot is registered, nulls included.
Port (write_mesh_update, b058_mesh_update2.rs):
1. base() seam first. ✓
2. mesh_count = modifier.meshes.len() as u32. ✓
3–4. sink.offset += sink.write_data(&mesh_count.to_le_bytes()) — 4 LE bytes,
   offset advances by bytes written. ✓
5. for m in &modifier.meshes { registered.push(m.map(id)) } — exactly one
   registration record per slot, in slot order, None recorded for a null slot
   (the RegisterObject call happens for it). ✓ No slot is skipped.
Test write_mesh_update_registers_all_slots pins this: meshes [Some(4), None] →
registered == [Some(4), None], offset == 4, bytes == [2,0,0,0]. PASS.

### L162 00ac0500 GetMeshHandle (canon @fnv 0x00c21340) — PASS
Canon elements:
1. IF(index >= meshCount) { result->Clear(); RET } — empty handle out.
2. IF(meshes[index] == 0) { result->Clear(); RET } — empty handle out.
3. result := meshes[index]->PopBack() (handle assignment from PopBack).
Port (get_mesh_handle, b058_mesh_update.rs):
1. if index >= pools.len() { return None } — guard 1, same position/order. ✓
2. pools[index].as_mut()? — a None slot returns None before any PopBack —
   guard 2. ✓
3. Fall-through only: pool.pop_back() — the verified PopBack counterpart
   (row L157, class (a)). ✓
Note: canon's Clear() also decrefs a pre-existing result handle; the port
returns the handle by value (Option), so no pre-existing handle exists in
this seam model — the observable result (empty handle) is identical. Not a
trace difference.
Test get_mesh_handle_guards pins all three branches (out-of-range → None;
None slot → None; present pool → popped element id 11). PASS.

### L163 00ac05c0 AttachMesh (canon @fnv 0x00c21400) — PASS
Canon elements, in order:
1. usMesh = entries[usIndex].m_usIndex.
2. IF(usMesh >= m_usElementCount) usMesh = m_usElementCount - 1.
3. pkOut = 0; CALL GetMeshHandle(usMesh, &pkOut).
4. IF(!pkOut) { pkClone = sources[usMesh]->get(); IF(pkClone) { pkOut = pkClone;
   Inc(pkClone refcount) } }.
5. pkMesh = pkOut; pkMesh->m_uiValue1 |= 1.
6. CALL StartControllersRecursive(pkMesh, 0.0f).
7. CALL sink->Attach(usIndex, pkMesh).
8. CALL pkMesh->SetTarget(base + 0x9c).
9. IF(Dec(pkMesh refcount) == 0) CALL pkMesh->Destroy().
Port (attach_mesh, b058_mesh_update.rs):
1. us_mesh = lookup_indices[us_index]. ✓
2. if us_mesh >= element_count { us_mesh = element_count - 1 }. ✓
3. handle parameter = the GetMeshHandle result seam (get_mesh_handle above). ✓
4. None handle → clone_source seam on source_meshes[us_mesh]; None source →
   None. ✓ (Inc on the clone is inside the handle-creation seam, as in the
   other refcount rows of this file.)
5. flags |= 1. ✓
6. start_calls += 1 (StartControllersRecursive seam). ✓ — steps 5–6 both
   precede the sink call, in canon order.
7. sink_attach(us_index, &mesh). ✓
8. target_offset = Some(target_base_offset + 0x9c) assigned AFTER sink_attach —
   the Attach → SetTarget order is now canon's. ✓ Constant 0x9c matches.
9. if release_ref(&mesh) == 0 { destroyed = true }. ✓
Difference note: canon dereferences pkMesh unconditionally after step 4 —
when both the handle and the clone yield null that is a null dereference
(undefined behaviour in canon, outside the 100% target per RULES.md). The
port's Some-guard differs only on that UB path. Not a mismatch.
Test attach_mesh_target_set_after_attach pins the order: the sink closure
observes target_offset == None at attach time; after return it is
Some(0x100 + 0x9c); flags & 1 == 1; start_calls == 1. PASS.

## Summary
L159 PASS · L162 PASS · L163 PASS — 3/3 class-(b) rows confirmed at element
level by an independent lane, with RA-16's own scoped test run 9/9 green.
Combined with VV-22's 15 class-(a) rows, the file
nipsysmeshupdatemodifier.cpp (18/18 rows) is fully flip-ready; routing to
merge is the coordinator's step.
