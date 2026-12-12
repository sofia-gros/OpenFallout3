# S2-RA-64 — Re-audit G111:23 hkclass.cpp WriteToStream parent-class recursion

Lane: RA-64 (judge, independent of VV-59 implementer)
Target: ledger G111:23, canon src/havok/common/base/reflection/hkclass.cpp, WriteToStream — parent-class recursion element only.
Implementation under audit: ~/workspace/openfallout3/vv-59/clone, branch nextwave-b020-draft, commit dd6468b (parent 0461700), file crates/fo3_physics/src/b020_havok_class.rs, fn write_class_to_stream.
Constraints observed: no port code modified, ledger not flipped.

## Progress
- [x] Canon WriteToStream read in full (fnv 0x00d47490 in f3_decomp hkclass.cpp).
- [x] Port diff 0461700..dd6468b read in full (2 files: b020_havok_class.rs, b020_havok_tests.rs).
- [x] Scoped tests run independently in ra-64/clone (local clone of vv-59 clone @ dd6468b): `cargo test -p fo3_physics --lib b020`, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/ra-64/target (deleted after the run). Result: **12 passed / 0 failed** — VV-59's 12/12 CONFIRMED (10 pre-existing + 2 new: write_class_recurses_member_class_then_parents, write_class_recursion_guard_skips_getters). 11 warnings, pre-existing in untouched files. (Note: first attempt failed on a rustup PATH/toolchain env issue in this shell — flock could not exec cargo; resolved by putting the 1.99.1 toolchain bin on PATH with RUSTUP_HOME/CARGO_HOME under ~/workspace. No project output was flagged; nothing parked.)
- [x] Final verdict below. vv-59 clone working tree verified clean, HEAD still dd6468b; no port code modified by this lane.

## VERDICT: PASS — G111:23 WriteToStream parent-class recursion element

Every element of the canon computation trace matches (details in the trace section above):
guard (3 conditions, order, original member fields), member-class getter exactly once,
full recursive serialization per ancestor on the same archive in canon order,
parent getter once per step including the final None-returning call, termination on
null/None with no extra or missing iteration, and the parent getter's contract faithful
to canon's m_parent (offset 0x04) read.

**hkclass.cpp now completes 5/5 (rows 6/22/23/24/25) and is ready for the coordinator's merge lane.**
Rows 6/22/24/25 functions are byte-untouched vs 0461700, so their RA-61 PASSes stand.
Non-blocking observation for the coordinator (not a divergence, no fix required for PASS):
the guard test exercises type==0x14 and no-class, but not subtype==0x14 in isolation;
the implementation branch is present and trace-identical.

## Element-by-element trace (interim)
1. Guard: canon `info.m_class && member.m_type != 0x14 && member.m_eSubtype != 0x14` (original member fields, not the transformed copy `info`). Port: `member.class_token.is_some() && member.member_type != 0x14 && member.subtype != 0x14` — same three conditions, same left-to-right short-circuit order, original member fields. MATCH.
2. Recursion: canon calls full `WriteToStream(stream)` per class in chain. Port self-recurses `write_class_to_stream(&class, archive, lookup_type, member_class, parent_class)` — same archive, same lookup/getter seams, full body per ancestor (init(false), interface count, enums, enum count, members with their own nested recursion, member count, finish). MATCH.
3. Getter counts: member-class getter exactly once before the loop (both). Parent getter once per iteration, evaluated after that class's full serialization, including the final call that yields null/None (both). Canon parent getter (fnv 0x00d46d50) returns the field at offset 0x04 = m_parent of the class record; port `parent_class: &dyn Fn(&ClassRecord) -> Option<ClassRecord>` is the seam for exactly that read (ClassRecord carries parent_token as its parent link). MATCH.
4. Termination: canon while(pointer != null); port while let Some(..). Member-class getter returning null/None => zero iterations and zero parent-getter calls in both. No extra/missing iteration. MATCH.
5. Diff confinement: diff 0461700..dd6468b touches only b020_havok_class.rs (MemberRecord::parent_chain field removal, ClassArchive::write_parent_class removal, write_class_to_stream doc/signature/body) and b020_havok_tests.rs. Function bodies of the other hkclass rows — init_bit_offset, variant_set_data, compute_class_signature, get_member_value — verified BYTE-IDENTICAL between 0461700 and dd6468b (brace-matched extraction). Tree grep at dd6468b: no `write_parent_class` anywhere; `parent_chain` remains only as unrelated pre-existing test names in fo3_esm/fo3_gamebryo_core. Only callers of write_class_to_stream are itself (recursion) and the updated tests. Removal breaks nothing else.
6. New tests read: (a) write_class_recurses_member_class_then_parents pins the exact full output sequence for a 2-class chain (outer init/enums, child full body incl. its member, root full body, then outer member fields, member count, finish) and asserts member-class calls == 1, parent calls == 2 (incl. final None). (b) write_class_recursion_guard_skips_getters covers type==0x14-with-class and no-class members, asserting zero getter calls and a single init. Note: subtype==0x14 guard branch is not separately exercised by a test (code branch is textually identical in form); noted as a test-coverage observation, not a trace divergence.

## Canon trace (element under audit, inside per-member processing)
Guard: `if (info.m_class && member.m_type != 0x14 && member.m_eSubtype != 0x14)`
Body:
```
ClassRec* parentClass = member.FUN_00d86920();   // member's class getter, once
while (parentClass) {
    parentClass->WriteToStream(stream);          // full body, same stream
    parentClass = parentClass->FUN_00d46d50();   // parent getter: returns field at offset 0x04 (m_parent)
}
```
