# S2-W3-S003-NEXT27 lane status

- Lane started 2026-12-05 11:08 JST. Slice NEXT27 of S003 chain (fo3_esm, PC worktree A:\Project\openfo3-s2-w01, branch port/s2-w01).
- Baseline to verify: PC HEAD = 125d77d35c1b14f9706995abf136de45f8eb9f8e (NEXT26), tree clean. Exe MD5 cca1519163124089e768cfe336c416a5 per brief.
- OWNER PRE-AUTHORIZATION noted: git/build/test on project PC worktrees pre-authorized; local commits only, NO pushes. Key material off-limits; scp inline+quoted; scratch under ~/workspace/openfallout3/step2-scratch-next27/ only.
- Scope: ~10 ledger-S003 rows, same module neighbourhood as NEXT26 (tagged_holders.rs / file_state.rs record-stream area), adjacent to NEXT26's set, self-contained. Standing exclusions per brief apply.
- Baseline tests: lib 257, integration 37/0 (NEXT26 record).

## Stages
- [x] Verify HEAD/clean, exe MD5, archive transfer + extraction — PC HEAD = 125d77d35c1b14f9706995abf136de45f8eb9f8e, branch port/s2-w01, tree clean (empty porcelain). Exe MD5 cca1519163124089e768cfe336c416a5 verified. Base tree = NEXT26 lane's extracted 125d77d tree (tagged_holders.rs 1072 lines), copied to this lane's scratch.
- [x] Candidate table (verdicts + tree grep) before coding — below
- [x] Per-row binary disassembly (scratch dis_*.txt, own objdump of the VM exe copy)
- [x] Implement in tagged_holders.rs (+10 tests expected: lib 257 -> 267, integration 37/0)
- [x] VM test of finished tree — EXPECTATIONS RECORDED BEFORE THE RUN: lib 267 passed / 0 failed, integration 37 passed / 0 failed, doc-tests 0
- [x] PC transfer, SHA-256 verify, process check, local commit, record hash at once

## COMMIT (recorded immediately after committing, per Improvement #19)
- **Commit: 6b0d64a334861782648036fd7aa4102465e2b92f** on port/s2-w01 (parent 125d77d35c1b14f9706995abf136de45f8eb9f8e, local only, no push). 1 file changed, 699 insertions, 0 deletions: crates/fo3_esm/src/tagged_holders.rs. PC tree clean after commit.
- Rows in this commit (10): 00449ac0, 00449d80, 00450980, 00450b40, 00450b70, 00450ba0, 00450d00, 00450d70, 00450de0, 00450e10.
- Transferred file SHA-256 3e87339e11a42dd6063a3b5a78570b917e42e805ddcd5c40217df292a18873fa — PC copy identical to the VM-tested file.
- Process check immediately before committing: no cargo.exe/rustc.exe processes on the PC at all — no conflict.

## Test results (VM, finished tree = the 125d77d base + the one edited file)
Expectations recorded BEFORE the run (above): lib 267 passed / 0 failed, integration 37 passed / 0 failed.
Run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in this lane's scratch, cargo/rustc 1.99.1, full cargo test -p fo3_esm:
- lib: **267 passed / 0 failed** (257 baseline + 10 new, all in tagged_holders.rs) — matches.
- integration: 9+1+6+8+5+6+2 = **37 passed / 0 failed** — matches.
- doc-tests: 0. Total 304 passed / 0 failed.
- One test-expectation fix during the run: the short-field test's expected final bytes were recomputed from the binary trace (five overlapping two-byte windows at offsets 4..8 leave [0xab x5, 0xcd], not an alternating pattern) — the implementation was unchanged; the corrected expectation derives from the trace, not from port output preference.
- Naming check: grep of the changed file for decompiler identifiers and canon addresses = zero matches.

## Rows implemented (10 ledger-S003, canon file src/f3staging/f3blk_00440000_o2.cpp)
| row | port item |
|---|---|
| 00449ac0 | FileOpener::open_file (open-file seam with (directory, filename, first, second); the callee's result returned untouched) |
| 00449d80 | Link::resolve (unset field: nothing; id remap seam with the reference's file context; lookup seam; kind 0x29/0x55 kept, any other kind or a miss clears the field; then exactly one report — WithName / WithField / Bare — via the report seam, with the editor-name-length seam deciding the first two) |
| 00450980 | AiSettingsBlock::reset + ScaleTableState (byte+5 = 4, all other fields zeroed in field order; one-time scale init: first value loaded, flag set, then the five values stored in order; values are the landed scale-table constant, image-verified 1000.0/2.0/1.0/0.5/0.0) |
| 00450b40 | MemberForwarder::forward (global flag as an explicit bool: set → nothing; clear → member seam call with the argument unchanged) |
| 00450b70 | dispatch_query (absent object/base/wrap-to-zero → 0 with no call; else dispatch seam (receiver = base+0x90+0x18, identity), result returned) |
| 00450ba0 | dispatch_notify (same three gates; dispatch seam with (receiver, identity, key, first float, second float)) |
| 00450d00 | IntFieldBlock::load_int_fields (flags & 8 only; five int-read seam calls in order on the four-byte windows at offsets +4..+8, count one each) |
| 00450d70 | ShortFieldBlock::load_short_fields (flags & 8 only; five short-read seam calls in order on the two-byte windows at offsets +4..+8, count one each) |
| 00450de0 | ContextBlockOwner::save_to_context (context flag as an explicit bool; set → write seam with the 20-byte block and the extra argument 0) |
| 00450e10 | ContextBlockOwner::load_from_context (context flag set → read seam fills the 20-byte block) |

## STOPPED/SKIPPED this slice
- 00448970 — destructor whose body calls the stopped row 004483d0 mid-teardown, plus extensive further field teardown beyond it; not clean as a slice row.
- 00447650 — zlib decompression chain with reader calls and diagnostics report calls; not self-contained.
- 00449210 — large open-file body with OS file search; carried only as the seam of 00449ac0.
- 00449ae0 — cache construction with SEH frame and allocator chain.
- 00449f30 — RTTI cast plus condition-list walk plus report calls.
- Plus all standing exclusions from the brief (0045ba90, 004483d0, 00448200 as a body, sink bodies + dependents, spell-list family, global scratch family, TESFile stream bodies 00448b50/00448f60/004490f0, 00448da0, 00442b60, 00449c50, 00449cb0 as a body).

## Binding notes for the RA lane
1. 00449ac0 returns the seam's result: at the binary's return the callee's eax is untouched, so the wrapper returns it even though the ledger signature says void.
2. 00449d80's report seam is ONE closure with a three-variant payload (LinkReport::WithName/WithField/Bare) for the binary's three calls to the same diagnostics callee — caller-side report seam, precedented NON-BLOCKING; no sink body invented. The editor-name-length call (a standing-exclusion body) is carried only as a call seam on the argument object. With the field set and no reference, the binary dereferences the absent reference (UB, out of match scope per the owner's ruling); the port passes file context 0 there.
3. 00450980 reuses the landed read-side scale-table constant for the global slots; the flag is compared before any field store in the binary and the port reads it first (the field stores do not touch the state, so the traces agree), and the flag store sits between loading value 0 and storing it, as in the binary.
4. 00450b70/00450ba0 model the based sub-object by its raw base value: the only elements the rows read are the base's null test, the +0x90 wrap-to-zero test, and the +0x18 receiver offset — all in-row; the dispatch callees are seam closures.
5. 00450d00/00450d70 pass the seam a mutable byte window of the object's own bytes at each offset, so the binary's overlapping int/short pointers are modelled exactly; the two rows keep distinct seams for the binary's two distinct callees.
6. 00450de0/00450e10 follow the landed context-block precedent (explicit flag parameter + seam closure); the flag's bit computation on the context object stays with the caller, as in that precedent. The save seam also carries the binary's extra argument 0.
7. No ledger flips by this lane (RA + CK + batch follow).

## Candidate table (BEFORE coding; ledger verdict + tree grep at 125d77d)
All 10 candidates: ledger verdict 関数がない未実装 (never 合格/現代化層). Tree grep over the extracted 125d77d tree (crates/fo3_esm/src): no existing implementation of any candidate (searched by port-name/concept; canon addresses never appear in port code by the naming rule).
- 00449ac0 — file neighbourhood (TESFile open wrapper). Grep: no `open_file` anywhere. Absent.
- 00449d80 — file neighbourhood (link resolution). Grep: no LinkTarget / link-resolve items. Absent.
- 00450980 — fill (AI settings reset + one-time scale-table init). Grep: no AiSettings/settings items. The scale VALUES exist only as the landed read-side table (actor_flags' karma scale table + reader, a different row); this row is the init/write side. Not a duplicate.
- 00450b40 — fill (member forward under a global flag). Grep: no matching forward item (unrelated forwards in idle_collection/keyed_maps are other rows). Absent.
- 00450b70 — fill (dispatch query through a based sub-object). Grep: no matching dispatch item (animation_dispatch items are other rows). Absent.
- 00450ba0 — fill (dispatch notify, same family). Absent.
- 00450d00 — fill (int field stream load, five fields). Grep: no stream_int/IntFieldBlock. Absent.
- 00450d70 — fill (short field stream load, five fields). Grep: no stream_short/ShortFieldBlock. Absent.
- 00450de0 — fill (20-byte block save to context). Grep: no save_to_context; load_from_context items in actor_flags/actor_base_accessors are different rows (24-byte and 7-byte blocks). Absent.
- 00450e10 — fill (20-byte block load from context). Same grep note as above. Absent.
STOPPED pre-code: 00448970 (destructor whose body calls the stopped row 004483d0 mid-teardown plus extensive further field teardown — not clean), 00447650 (zlib decompression with diagnostics report calls and a reader chain — not self-contained), 00449210 (large open-file body with OS file search — not self-contained; carried only as the seam of 00449ac0), 00449ae0 (cache construction with SEH frame and allocator chain), 00449f30 (RTTI cast + condition-list walk + report calls), plus all standing exclusions in the brief (0045ba90, 004483d0, 00448200 as a body, sink bodies + dependents, spell-list family, global scratch family, TESFile stream bodies 00448b50/00448f60/004490f0, 00448da0, 00442b60, 00449c50, 00449cb0 as a body — it appears only as a call on the argument object in 00449d80, carried as a seam).

## Binary evidence (own objdump of the VM exe copy, this lane)
- 00449ac0: thiscall wrapper, ret 8. Pushes (in order) second arg, first arg, lea(this+0x20), lea(this+0x124), then calls the open-file row: callee arguments are (path = this+0x124, filename = this+0x20, first, second). The callee's return value in eax is returned untouched (the ledger's void signature notwithstanding — the binary returns it).
- 00449d80: field at +4 zero → return at once (argument untouched). Else: id = field value; call the argument's file-context getter with -1; call the id-remap row with (&id, that result); call the form-lookup row with id; store its result into the field; when present, read its type byte at +4: neither 0x29 nor 0x55 → field = 0. When the field is then zero: argument present → call the argument's editor-name-length row; non-zero → report (format A, id, argument's name via its name slot); zero → report (format B, id, argument dword at +0xc); argument absent → report (format C, id). All three reports go to the same diagnostics callee — carried as ONE caller-side report seam with a three-variant argument, per the standing caller-side precedent (sink BODIES remain unimplemented and untouched).
- 00450980: the global initialized byte is compared FIRST. Then stores in order: byte+4=0, byte+5=4, byte+6=0, byte+7=0, byte+8=0, dword+0xc=0, bytes+0x10..+0x13=0, dword+0x14=0 (bytes +9..+0xb untouched). Only when the flag was clear: load table value 0 (image f32 at the first table slot), set the flag byte, store value 0 into global slot 0; then values 1..4 stored in order. Image table values read from the exe this lane: 1000.0, 2.0, 1.0, 0.5, 0.0 — identical to the landed read-side scale table constant, which the port reuses.
- 00450b40: global flag byte non-zero → return (stack arg still consumed, ret 4). Zero → tail-jump to the member callee with this+0x18 as its this and the argument unchanged.
- 00450b70: result = 0. Argument null → 0. Its dword at +0x1c null → 0. That value + 0x90 == 0 (wrapping) → 0. Else call the dispatch callee with this = value+0x90+0x18 and the argument; the callee's return replaces the result.
- 00450ba0: owner null → return. Its dword at +0x1c null → return. That value + 0x90 == 0 → return. Else call the dispatch callee with this = value+0x90+0x18 and arguments (owner, key, first float, second float) — the two floats are pushed in reverse order so their argument order is preserved.
- 00450d00: argument byte & 8 clear → nothing. Set → the global stream object's int-read callee runs five times in order with count 1 and pointers this+4, this+5, this+6, this+7, this+8 (each an int pointer at a byte offset — overlapping windows into the object's bytes).
- 00450d70: same shape with the short-read callee and short pointers at the same five offsets.
- 00450de0: the context flag (bit 3 of the dword at context+0x17, read as (dword >> 3) & 1) clear → nothing. Set → the context's write callee runs with (this+4, 20, 0): the owner's 20-byte block at +4, length 20, extra 0.
- 00450e10: same flag check; set → the context's read callee runs with (this+4, 20).

## Seams / modelling notes (for RA)
1. 00449ac0's callee (the large open-file row) is a caller-side seam closure carrying (path, filename, first, second) and returning its result, which the wrapper returns. The path/filename are the owner's string fields at +0x124/+0x20, modelled as fields of a dedicated owner struct (the file class already has several owner models in this port, NEXT26 seam 1 precedent).
2. 00449d80: the id-remap call and the form lookup are seam closures carrying call+order+arguments; the looked-up target is modelled by its raw value and type byte (the only elements this row reads). The argument's editor-name-length call is a seam closure (that row's body is a standing exclusion — global one-shot flag; only the CALL is carried here). The three diagnostics reports are one report seam with a three-variant payload; no sink body invented. The argument is Option: with the field set and the argument absent the binary dereferences it for the file-context getter (undefined behaviour — out of the match scope per the owner's UB ruling); the port passes 0 as the file context in that case and notes it here.
3. 00450980's globals (initialized flag + five f32 slots) are one explicit state parameter (globals-as-parameters precedent); the table values are the landed scale-table constant, image-verified this lane. The flag-set is placed between loading value 0 and storing it, as in the binary.
4. 00450b40's global flag is an explicit bool parameter; the member callee is a seam closure carrying the argument (its this is the member at +0x18, fixed by the row).
5. 00450b70/00450ba0: the based sub-object is modelled by its raw base value (0 = absent) plus the owner's identity value (the only elements these rows read/pass); the +0x90 wrap-to-zero check and the +0x18 receiver offset are in-row; the dispatch callee is a seam closure receiving (receiver value, owner identity, ...).
6. 00450d00/00450d70: the global stream object's read callees are seam closures receiving the mutable byte window at each field offset (4 bytes / 2 bytes) and the count is fixed at 1 by the row; call order and offsets are in-row. The two rows use distinct closures because the binary calls two distinct callees.
7. 00450de0/00450e10: the context flag is an explicit bool parameter and the context callees are seam closures over the 20-byte block (the write seam also receives the extra argument 0), following the landed context-block precedent in actor_flags.
8. No ledger flips by this lane (RA + CK + batch follow).
