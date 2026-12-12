# S2-W3-S003-NEXT25-FIX lane status (scoped dedup fix)

- Lane started 2026-12-05 10:16 JST. Fix for NEXT25 duplication: remove 6 duplicated rows from crates/fo3_esm/src/file_state.rs in worktree A:\Project\openfo3-s2-w01 (branch port/s2-w01), stacking on 1579cee.
- OWNER PRE-AUTHORIZATION: git, builds and tests on this project's own worktrees via PC SSH helper pre-authorized, including reading project git/build/test output. Local commits only — NO pushes, no GitHub writes. Key material off-limits; scp options inline and quoted.
- Duplicates to remove (already in cast_components.rs, NEXT23, RA-PASSed): 00451330, 0044a0b0, 0044a130, 0044a0c0, 00451640, 004516e0.
- Rows to KEEP in file_state.rs (7 genuinely new): 00448af0, 00448d10, 004479f0, 00447a50, 0045be20, 0045a840, 00458a30.
- Do NOT touch cast_components.rs. Do NOT change behaviour of kept rows. NO ledger flips.
- Stages: [x] PC HEAD/process check [x] fetch both files [x] per-duplicate diff table [x] removal list + expected count stated [x] VM verification [x] PC transfer SHA-256 + commit [x] post-commit verification

## Final report (2026-12-05)
- DONE: commit **51215374e14500931aee7cd994dd82bb55431542** stacked on 1579cee, file_state.rs only (+7/−154). cast_components.rs untouched; the seven kept rows' code untouched (diff is solely the removals + module doc phrases).
- Post-commit VM verification of the COMMITTED tree (git archive of 5121537, SHA-256 43639546...; archived file_state.rs byte-identical to the verified VM file modulo CR line endings; flock, CARGO_BUILD_JOBS=2, private target dir verify-target2): lib 247/0, integration 9+1+6+8+5+6+2 = 37/0, doc 0 — total 284/0, matching the pre-stated expectation. No PC build/test run by this lane (PC cargo seen was a batch lane's snapshot run).
- ⚠ Coordinator attention: the 00451330 divergence in the table above — the removed NEXT25 drain was a Vec-token abstraction returning the released tokens, while the surviving RA-PASSed NEXT23 NameChain::drain models the binary's linked-chain unlink/drop order and returns nothing. The other five duplicates were behaviourally identical to their NEXT23 counterparts.
- NO ledger flips by this lane.

## PC check
- HEAD verified: 1579cee75552c4a71ce75284fe6361072edf2e72 on port/s2-w01, tree clean. Only cargo PID 1496 running, its child test binary is from A:\tmp\s2t-snap-w01\ (snapshot tree, started 10:11) — NOT a live w01 build; not a blocker (same cargo NEXT25 noted).
- Files fetched by scp (SHA-256): file_state.rs 413f59f16705708fa56ab9fa85eb4c37ac874ecdeffb7e890325840535c06216 (matches NEXT25's recorded PC hash), cast_components.rs d6cfbcb58d5ee53a38df503301954364e4f669d925f0f367a792d476007ba127 (matches NEXT23's recorded hash).

## Per-duplicate identical/diverged table (file_state.rs younger copy vs cast_components.rs NEXT23 copy)
| row | file_state.rs (remove) | cast_components.rs (keep) | verdict |
|---|---|---|---|
| 0044a0b0 | ClipByteHolder::set_default — byte at +4 = 12 | TypeTaggedValue::set_type_tag_twelve — byte at +4 = 12 | IDENTICAL |
| 0044a130 | ClipByteHolder::new — byte starts 12 | TypeTaggedValue::new — type_tag starts 12 | IDENTICAL |
| 0044a0c0 | ClipByteHolder::copy_byte_from(Option<&ByteFieldTarget>) — Some: copy target byte at +4; None: untouched | ByteFieldOwner::copy_field_byte_from(Option<&ByteFieldSource>) — same branches/effect | IDENTICAL (only type/field names differ) |
| 00451640 | CastWordHolder::load_from_cast(Option<&mut dyn FnMut()->u16>) — Some: store slot result into word at +4; None: untouched | WordFieldOwner::store_slot_word_from(Option<&dyn SlotWordSource>) — same branches/effect | IDENTICAL in observable behaviour (seam shape differs: closure vs trait object; stored value/effect same) |
| 004516e0 | set_byte_at_index(bytes,index,value,notify: bool, Option<&mut dyn FnMut(u32)>) — store at index-1 FIRST unconditional; then if notify && cast Some, notify arg 4 | write_byte_one_based(bytes,index,value,notify_flag: u8, Option<&dyn ChangeNotifier>) — store first unconditional; then if flag != 0 && target Some, notify_changed(4) | IDENTICAL in observable behaviour (flag represented as bool vs u8 non-zero; arg 4 same) |
| 00451330 | EntryDrainOwner::drain_entries — entries modelled as Vec<u32> tokens; std::mem::take empties the vec and RETURNS the tokens in list order | NameChain::drain — entries modelled as a linked chain of nodes (text Option<String> at +0, next at +4/+8); loop while head has next or text: unlink next node into head, drop emptied node BEFORE old text, repeat; returns nothing | **DIVERGED in modelling/observable API** — see prominent note below |

### ⚠ DIVERGENCE REPORT (00451330)
The two copies of 00451330 are NOT behaviourally identical as ports: (a) element model differs (plain u32 tokens in a Vec vs a linked chain of text-bearing nodes matching the binary's embedded head at +4/+8); (b) observable result differs (NEXT25's drain RETURNS the released tokens in order; NEXT23's drain returns nothing and its release order — node before old text per iteration — is modelled explicitly); (c) end state agrees only at the coarse level (list empty afterwards, entries released in list order). The NEXT23 copy is the one that tracks the binary trace (unlink-and-release loop) and it is RA-PASSed; the younger NEXT25 copy is removed per the dedup rule regardless — NO winner-picking beyond that removal is done by this lane; the coordinator decides whether the NEXT25 abstraction hid a real defect (its tests passed, but they tested the Vec abstraction, not the chain semantics).

## Removal list (file_state.rs only)
- EntryDrainOwner struct + impl drain_entries (00451330)
- ByteFieldTarget struct (helper used exclusively by the duplicate copy_byte_from)
- ClipByteHolder struct + impl (new = 0044a130, set_default = 0044a0b0, copy_byte_from = 0044a0c0 — all three duplicates, whole type goes)
- CastWordHolder struct + impl load_from_cast (00451640)
- set_byte_at_index free function (004516e0)
- Dedicated tests (4): drain_releases_every_entry_in_order, clip_byte_defaults_to_twelve_and_copies_through_a_cast, cast_word_loads_only_on_success, indexed_byte_store_precedes_the_optional_notify
- Module doc-comment phrases describing the removed items (cosmetic coherence only; no kept code touched)
- NOT removed: DwordNotifyHolder/set_field (0045be20, kept — distinct row, only shares the notify pattern), RecordListOwner (004479f0/00447a50 kept; its pop is a different row from 00451330's drain), all other kept rows.
- Verified no kept code references any removed item (grep: each removed name occurs only in its own definition and its dedicated test).

## Expected post-fix count (stated BEFORE running)
- Baseline at 1579cee: lib 251/0, integration 37/0, total 288/0.
- Removed tests: exactly 4 lib tests (listed above). Expected post-fix: **lib 247/0, integration 37/0, total 284/0**.

## Commit
- **Commit: 51215374e14500931aee7cd994dd82bb55431542** on port/s2-w01 (parent 1579cee75552c4a71ce75284fe6361072edf2e72 NEXT25, local only, no push). 1 file changed (crates/fo3_esm/src/file_state.rs), 7 insertions, 154 deletions. PC tree clean after commit.
- Pre-commit VM verification (archive of 1579cee, SHA-256 c3a61179... matches NEXT25's recorded archive hash; fixed file copied in; flock, CARGO_BUILD_JOBS=2, private target dir verify-target): lib 247/0, integration 37/0, doc 0 — EXACTLY the expected count stated above (251 − 4 removed tests). Only the 2 pre-existing lib warnings.
- Transfer: fixed file SHA-256 1b3315f77009d1493379d46feedbbed9fcb9d204e1696b76ad58d05eb6b7995f — PC hash matched the VM file before committing. PC process re-check before editing: cargo PID 6748 with child test binary from A:\tmp\s2t-snap-w01\ (snapshot tree) — not a live w01 build, not a blocker.
- Naming grep on the changed file: clean (no decompiler identifiers / canon addresses); no removed name remains anywhere in the file.
