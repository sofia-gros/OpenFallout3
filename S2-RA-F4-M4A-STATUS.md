# S2-RA-F4-M4A — STATUS: DONE — ALL THREE ROWS PASS

Lane: S2-RA-F4-M4A (VM re-audit, READ-ONLY; no code/ledger edits made). Subject: commit **8fc42e2ed37652622c3410f8fd068c1ae815b135** on port/s2-w78 (PC worktree A:\Project\openfo3-s2-w78), base e72a558, file crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs.
Rows: ledger-G348 line 185 (canon 0x0041ca00), ledger-S020 line 33 (canon 0x007a1b90), ledger-S021 line 169 (canon 0x00aa8280) — family #4 slice M4a.

## Verdicts
- **G348:185 — PASS**
- **S020:33 — PASS**
- **S021:169 — PASS** (implementer disclosure on the reset order judged accurate — see below)

## Provenance / append-only verification
- Exe MD5 verified by me: **cca1519163124089e768cfe336c416a5** (p12-3-scratch/Fallout3.exe) ✓ matches required value.
- PC `git show --stat`/`--numstat` at 8fc42e2: one file, **576 insertions / 0 deletions** ✓.
- Blob identity: PC `git ls-tree 8fc42e2` gives blob **0710502891ef637111e6f67c5bf461a045a8dc88**; the copy I audited (scp'd from the PC worktree's `git show` output) hashes to exactly that git blob SHA-1 ✓. Base file hashes to 8547e6a18428c14f06ccac12d2896380a1108b64.
- Append-only proven byte-wise: the new file's first 33,969 bytes are **identical** to the base file; the diff is a single hunk `@@ -902,3 +902,579 @@` with zero deleted lines. destroy_buffer (both impls) and every flipped function/test are byte-identical ✓.

## My own disassembly (objdump, verified exe) — canon facts
- **0x0041ca00 (G348)**: `eax=[this+4]; test; [this]=0xdb5c04` at 0x41ca08 — the table store executes BEFORE the `je` at 0x41ca0e, i.e. **unconditional**; null buffer → return with ONLY the table word written. Non-null: `ecx=[this+8]` (count), push count, push buffer, `ecx=this`, `call 0x415f50` (release-items pass, ret 8). Then `edx=[this]` (table RE-READ), `eax=[this+4]` (buffer RE-READ), `edx=[edx+8]`, push buffer, `ecx=this`, `call edx`. Then zeros in order `[+4]=0, [+0xc]=0, [+8]=0` — all inside the branch.
- **0x007a1b90 (S020:33)**: SEH frame only around two identical blocks. Header @+0x28 FIRST: `eax=[this+0x2c]`, `[hdr]=0xe1a6b0` unconditional, if buffer≠0 `call *[0xe1a6b8]` with (hdr, buffer), zeros hdr-rel +4/+0xc/+8 (abs +0x2c/+0x34/+0x30). Header @+0x18 SECOND, identical (same table 0xe1a6b0, same absolute entry [0xe1a6b8]). No store to the object's own +0x00 — no own vtable reset. Exactly destroy_buffer semantics ×2.
- **0x00aa8280 (S021)**: +0x00 never written. A=hdr@+0x04: `eax=[obj+8]`; if ≠0: entry = A CURRENT table [+8] (`edx=[edi]; eax=[edx+8]`), call (A, buffer); zeros abs +0x08/+0x10/+0x0c. B=hdr@+0x14: same shape, buffer @+0x18, zeros +0x18/+0x20/+0x1c. Then B reset: `eax=[B+4]` re-read (0 in every path — either it was null or the release block just zeroed it), `[B]=0xe89ebc`, conditional `call *[0xe89ec4]` never taken. Then A reset: `eax=[A+4]` (0), `[A]=0xe89ed0`, conditional `call *[0xe89ed8]` never taken. Interleave = release A, release B, reset B, reset A — confirmed.

## G348 element record — PASS
Port: new distinct fn `destroy_simple_array_with_item_release_pass` (line 941), NOT destroy_buffer ✓.
- vtable store unconditional, first statement ✓ (null-buffer test asserts size 5 / capacity 9 PRESERVED and no events — exactly canon's table-only write).
- Release pass before release, args (header, buffer, size-as-count) ✓ — canon pushes count then buffer with ecx=this; test `item_release_pass_runs_before_new_table_release` pins event order [release_items, release_new_table] and PASS_ARGS (header, buffer, 3).
- Release entry re-read from the NEW table word: port re-reads `array.vtable` after the pass and takes the word at byte +8; sentinel proof in test — old table's entry (`recording_entry_old`) never runs, new table's does ✓.
- Buffer pointer re-read after the pass (`let buffer = array.buffer;` after the pass call) ✓ — both re-reads present in binary and port.
- Zeros after release in canon order buffer → capacity → size ✓; entry snapshot (3,7) proves the entry runs before the zero stores.
- Extra pin beyond the brief: live-buffer/zero-count test — branch is on the buffer pointer alone, pass runs with count 0 and the release still happens; matches canon (branch is `test eax,eax` on the buffer only).

## S020:33 element record — PASS
Port: new `TwoArrayObjectState` {reserved [u8;0x18], header_0x18, header_0x28} + separate fn `destroy_two_array_object` calling `header_0x28.destroy_buffer(...)` then `header_0x18.destroy_buffer(...)` with ONE shared vtable argument and the shared free entry ✓ order +0x28 first, shared table, no own vtable reset (state has no own table field; reserved bytes untouched).
- Flipped two-array destroy NOT overloaded and untouched: `destroy_member_then_base_simple_array` (line 690) takes two separate `&mut` headers with DISTINCT member/base vtable parameters, member-then-base — a different shape from the new single-state/shared-table fn, and it is byte-identical to base (append-only proof above) ✓ shapes differ as claimed.
- Tests (3): both-live order via released-block sequence [buffer_0x28, buffer_0x18]; second-header-null (table still reset, size/capacity preserved — canon destroy_buffer null path); both-null (tables only).

## S021 element record — PASS, disclosure accurate
Port: `CompoundFrustumState` {field_0x00: u32, header_a @+0x04, header_b @+0x14} + `destroy_compound_frustum` built on helper `release_header_buffer_through_table` (entry from the header's CURRENT table [+8]; if buffer non-null: call (header, buffer), then zero buffer/capacity/size; null → writes nothing).
- Sequence: release A → release B → B.vtable = new + helper(B) → A.vtable = new + helper(A) — the exact canon interleave; NOT two sequential destroy_buffer calls ✓. +0x00 never touched (destroy never references field_0x00; tests assert sentinel values 0xDEADBEEF / 0x12345678 / 0x0BADF00D survive) ✓.
- Every entry state checked against canon: both-live ✓; A-null/B-live (A table still restored at the last step, A size/capacity preserved — canon skips A's release block entirely and only the final reset touches A) ✓; both-null (both tables restored, all sizes preserved) ✓; B-null/A-live follows from the same helper symmetry (canon symmetric) — see coverage note below.
- **Disclosure judgement**: the claim that the B-reset/A-reset order has no callable event between them and is pinned only by code sequence + snapshots is ACCURATE. In canon, between the two reset stores the only intervening operations are a buffer re-read (provably 0 in all paths, since each header's buffer was either null on entry or zeroed by its own release block — and a release callee cannot resurrect it, because the zero stores follow the call) and a never-taken conditional call. In the port, the helper invoked after each reset store is a pure null check that calls nothing. Observable behaviour (call sequence, per-call arguments, snapshots visible to callees, final memory) is identical to canon for every entry state. This is the maximum observable pin, as disclosed.

## Width audit (Window 60) — PASS
All new code reaches header words ONLY through the existing `BsSimpleArrayHeader` fields — vtable: usize, buffer: *mut u8, size/capacity: u32 — the flipped code's exact widths; no raw-offset access to any header word, no widening/narrowing against a live neighbour (no F4-M1 shape). G348's adjacent canon dwords (buffer @+4 / size @+8 / capacity @+0xc) map to the model's established pointer/u32/u32 fields, and the count passed to the release pass is the u32 size field, matching canon's dword push. The only pointer arithmetic in the new code is `release_entry_from_table` reading the word at byte +8 of a TABLE word — canon's own [table+8] slot read, applied to the table, not to the object.

## Tests / naming / flipped census
- 9 new tests in `fam4_m4a_dtor_tests`, all trace-derived: G348 ×3 (order + new-table sentinel; zero-count live buffer; null-buffer table-only), S020:33 ×3 (order + shared table; one null; both null), S021 ×3 (interleave event log + per-release snapshots + +0x00 untouched; A-null; both-null). File test census: base 12 → new 21 = +9 exactly. (Test execution itself was the implementer's PC run, 446→455/0; my lane is read-only VM — I verified the tests' assertions against the binary element-by-element rather than re-running them.)
- Naming grep over all 576 added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? names — CLEAN.
- Flipped-row census for the file: destroy_buffer ×2 impls, scalar_deleting_destructor, destroy_member_then_base_simple_array, destroy_simple_array_with_element_destructor — all present and byte-identical; flipped destroy_buffer tests still present by name (`destroy_buffer_releases_buffer_then_zeroes_in_order`, `destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable`).
- Coverage observation (not a divergence): S021 has no dedicated B-null/A-live test; the both-null and A-null tests plus the symmetric helper cover the shape, and the code path is identical by construction.

## Method / limits
Binary governed throughout; the defective ledger traces (RP-5 empty S020 trace, RP-10 G348 header-word mislabel, RP-11 S021 interleave compression) were not used as evidence. Scratch copies (base/new file + diff) under ~/workspace/openfallout3/s2-ra-f4-m4a-scratch/. No code, ledger, or PC-tree changes (git show / scp reads only; one A:\tmp staging file set left by the fetch: m4a_new.rs / m4a_base.rs / m4a.diff).
