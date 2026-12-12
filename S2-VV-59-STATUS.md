# S2-VV-59 STATUS — implementation lane VV-59, hkclass.cpp row G111:23 parent-class recursion

Started: 2026-12-07 19:04 JST. Role: IMPLEMENTER (a separate re-audit lane judges row 23 afterwards; this lane never flips the ledger).
Owner pre-authorization: standing 2026-11-26 + 2026-12-07 (git/build/test on this project's own worktrees pre-authorized). No execution-risk notice encountered so far.

## Scope
- ONLY the held element of G111:23 (WriteToStream): canon obtains the member's class and loops — full recursive WriteToStream on that class, then that class's parent getter, repeating up the ancestor chain. Draft (0461700) instead iterates a precomputed `parent_chain` token list through an unimplemented `write_parent_class` seam.
- Rows 6/22/24/25 and the rest of row 23 are PASS on 0461700 — diff must be confined to the row-23 recursion path.

## Setup (done)
- Clone: ~/workspace/openfallout3/vv-59/clone via `git clone --local --branch nextwave-b020-draft` from ~/workspace/openfallout3/vv-45/clone @ 0461700 (no network). Origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git; git identity set (sofia-gros / sofiagros4@gmail.com).
- Canon read (f3_decomp/src/havok/common/base/reflection/hkclass.cpp, WriteToStream body):
  - Guard: `info.m_class && member.m_type != 0x14 && member.m_eSubtype != 0x14` (original member type/subtype).
  - Body: `parentClass = member class getter` (returns the member's m_class field); `while (parentClass) { parentClass->WriteToStream(stream); parentClass = parentClass->parent getter; }`.
  - Parent getter returns the class record's parent field (m_parent, offset 0x04 field — cf. the standalone parent-getter body returning the 0x04 field).
  - Each recursive WriteToStream runs the FULL body on the same stream: archive init (swap=false), interface count, per-enum writes, enum count, per-member processing (incl. its own recursion), member count, finish. Termination: parent getter returns null.
- Draft state read: b020_havok_class.rs `write_class_to_stream` iterates `member.parent_chain` calling `archive.write_parent_class(token)`; `ClassArchive::write_parent_class` is a seam with no recursive implementation (test double only records tokens).

## Implementation plan (module's established seam style: &dyn Fn accessors, cf. compute_class_signature's parent_of)
- Add two accessors as parameters to `write_class_to_stream`:
  - member-class getter: `&dyn Fn(&MemberRecord) -> Option<ClassRecord>` — called exactly once when the guard passes.
  - parent getter: `&dyn Fn(&ClassRecord) -> Option<ClassRecord>` — called exactly once per loop step, after the recursive write.
- Loop: `let mut current = member_class(member); while let Some(class) = current { write_class_to_stream(&class, ...same archive/lookup/accessors...); current = parent_class(&class); }` — genuine self-recursion, canon call order and termination (getter returns None).
- Remove the `parent_chain` field from MemberRecord and the `write_parent_class` seam from ClassArchive (both exist only for the replaced token-list path).
- Tests: pin the exact recursive output sequence for a 2-level chain (member's class, then its parent, then chain end), getter call counts (member-class 1, parent 2 incl. the final None), and the guard cases (type 0x14 / no class → getters never called).

## Progress
- [x] Prior records read (VV-45, RA-61). Clone made @ 0461700. Canon body + parent-getter path read.
- [x] Implementation: `write_class_to_stream` gained `member_class` / `parent_class` getter parameters (&dyn Fn, module style); the guard block now does `let mut current = member_class(member); while let Some(class) = current { write_class_to_stream(&class, …same archive/lookup/getters…); current = parent_class(&class); }`. Removed `MemberRecord::parent_chain` and `ClassArchive::write_parent_class` (only existed for the replaced path; no other crate code referenced them — verified by grep). New accessors recorded here per assignment: both getters are NEW (no accessor existed); they return owned `Option<ClassRecord>` so the recursion needs no registry slice. `ClassRecord::parent_token` remains the model state the parent getter resolves from.
- [x] Tests (scoped, run once): `cargo test -p fo3_physics --lib b020` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR ~/workspace/openfallout3/vv-59/target, deleted after the run) — **12 passed / 0 failed** (10 pre-existing + 2 new: write_class_recurses_member_class_then_parents, write_class_recursion_guard_skips_getters). 11 warnings, all pre-existing in untouched files (same count as VV-45/RA-61 records).
- [x] Local commit (no push): **dd6468b** on branch nextwave-b020-draft in ~/workspace/openfallout3/vv-59/clone, parent 0461700. Working tree clean.

## Diff confinement confirmation
- Source diff is confined to the row-23 recursion path in crates/fo3_physics/src/b020_havok_class.rs: the guard block of write_class_to_stream, its signature (2 new getter params), its doc comment, removal of MemberRecord::parent_chain and ClassArchive::write_parent_class. NO shared helper changed; the other rows' functions (init_bit_offset, variant_set_data, compute_class_signature, get_member_value) are byte-untouched. The only callers of write_class_to_stream in the tree are the b020 tests (grep-verified).
- Tests diff: RecordingArchive drops the removed seam method; write_class_alt_type updated for the new signature/field removal; 2 new tests added.

## Result for re-audit
Row 23's held element is now implemented as genuine recursion (see plan above for the canon mapping). This lane makes no PASS claim and no ledger flip — re-audit judges.
