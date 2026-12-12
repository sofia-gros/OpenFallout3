# S2-RA-LOADSAVE-T2-3 — independent re-audit status

Lane: RA (VM element re-audit) of Load/SaveBinary Tier-2 slice 3, commit `afdd65c9ef14ae5535dee71e635083c8e32b882f` on PC worktree A:\Project\openfo3-s2-w13 (branch port/s2-w13, parent b893cd4). Implementation record: S2-W-LOADSAVE-T2-3-STATUS.md.
Date: 2026-12-05 JST. No ledger edits, no code edits, no PC builds/tests by this lane.

## Method / evidence basis (independent)
- Code obtained via PC `git archive` of afdd65c → single tar → scp (options inline+quoted) to ~/workspace/openfallout3/step2-scratch-ra-loadsave-t2-3/ra-t2-3.tar. SHA-256 verified both sides: deeaa21bd2c89c69203a6b19ff331546343ece4e84819273bf54487c31b0a131; size 10,209,280 bytes both sides. Extraction via Python tarfile.next()+extractfile() with per-member length asserts (378 files). PC `git show --stat` confirms the commit touches exactly 1 file (crates/fo3_nif/src/stream_load_save.rs, +155/-7) and adds exactly the 3 claimed spec entries.
- Real exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 re-verified by this lane. All bodies below disassembled independently by this lane from the real exe (capstone, VA-space = real exe). Ledger traces read directly from audit/chunks/ledger-G068/G072/G073/G074/G347/G348.tsv.
- Owner ruling 2026-12-05 09:35 applied: syntactic form may differ where the computation trace is identical.
- Naming gate: grep of the audited file for FUN_ / DAT_ / Cls_ / GlobalObjectO2 and for canon VA literals (0x…… / the four implemented-row VAs) — zero hits. (The word "canon" appears in two doc comments; that is not a forbidden identifier or address.)

## Verdicts BY LEDGER

### Ledger G068
- 00eb5410 NiSphere::SaveBinary (ledger verdict 関数がない未実装) — **DO NOT FLIP — VA-DEFECT CANDIDATE.** The VA lies in .rdata (section 0xd9b000–0xf45800, read-only data); the bytes there decode as float-data garbage (add [eax],al patterns), no function prologue or code. The ledger row itself states the VA is a coverage-gaps marker: the symbol carries no FUN_ address and the name is not in canon-index. There is no function at this VA in the real exe, so neither the ledger trace body (center.SaveBinary + radius write) nor any port counterpart can be element-matched at this VA. Implementation lane's deferral is correct. Route to coordinator's VA-repair pass.

### Ledger G072
- 00ad20a0 NiPSysCollider::LoadBinary (ledger verdict 関数あるが中身が違う; ledger counterpart blocks/particles.rs NiPSysCollider::read is a different representation — the audited counterpart is the new stream-level body in stream_load_save.rs, per brief) — **PASS.**
  Element-by-element (exe vs ledger trace vs port `load_psys_collider` + spec ops [BaseCall, bounce_factor, spawn_on_collision, die_on_collision, StreamCall×3]):
  1. CALL 0x825ad0 = NiObject base load — matches ledger `CALL NiObject::LoadBinary(stream)`; port: `base_load(stream)` callback first. Base-class body passed as callback is NON-BLOCKING per RA-T2-2 precedent; call order matches.
  2. Underlying-stream read via [stream+0x24c] vtable slot +8, size 4, count 1, dest this+0x08 — bounce factor f32. Port: `read_float` second. Match.
  3. Read size 1 into stack temp; `cmp byte,0 / setne` → stored at this+0x0c — and in the exe this conversion happens BEFORE the die-byte read is issued. Port: `let spawn_on_collision = stream.read_u8() != 0;` evaluated before the die read. Same computation order.
  4. Read size 1; `setne` → this+0x0d (die bool), after the read returns. Port: `let die_on_collision = stream.read_u8() != 0;`. Match.
  5. THREE consecutive CALL 0x82b560 (ResetStreamState) close the body, `ret 4`. Port: three `stream_epilogue(stream)` calls after the fields, in the same position. Match.
  No extra or missing stream operations on either side.
- 00c2cf90 NiPSysColorModifier::LoadBinary (ledger verdict 関数がない未実装) — **DO NOT FLIP — VA-DEFECT CANDIDATE.** The VA is mid-function in the real exe: the preceding function ends with `ret` at 00c2cf8b, the next function begins at 00c2cf8c (a security-cookie epilogue helper), and 00c2cf90 falls 4 bytes inside it; disassembly starting at the VA is garbage (inc edx / hlt …). The ledger row itself states this is a coverage-gaps marker VA whose symbol carries no FUN_ address. No NiPSysColorModifier LoadBinary body exists at this VA to match the ledger trace (NiPSysModifier base + one ResetStreamState) against. Implementation lane's deferral is correct. Route to coordinator's VA-repair pass.

### Ledger G073
- 00abfb50 NiPSysSphereEmitter::LoadBinary (ledger verdict 関数あるが中身が違う; ledger counterpart blocks/particles.rs NiPSysSphereEmitter::read is a different representation — audited counterpart is the stream-level body) — **PASS.**
  Element-by-element:
  1. CALL 0xac6210 — this lane disassembled that target: it is the volume-emitter chain body = CALL 0xac1e10 (emitter base load) then CALL 0x82b560 (one ResetStreamState epilogue), `ret 4`. Matches ledger `CALL NiPSysVolumeEmitter::LoadBinary [NiPSysEmitter::LoadBinary + ResetStreamState]`. Port: `load_psys_sphere_emitter` chains `load_psys_volume_emitter(stream, emitter_base_load, stream_epilogue)`, whose body is exactly base-callback then one epilogue callback (same shape as the already-passed Cylinder/Box emitter precedent). Match.
  2. Underlying read size 4, count 1, dest this+0x58 — bound radius f32; nothing else in the body. Port: `read_float` for `bound_radius` immediately after the chain; spec ops [BaseCall, Field("bound_radius")]. Match. Crucially the stream-level body does NOT read the inline emitter-object i32 that made the old particles.rs representation diverge in the ledger — that divergence is absent here.

### Ledger G074
- 008a39f0 BooleanKey::LoadBinary (ledger verdict 関数あるが中身が違う; ledger counterpart types.rs KeyGroup<bool>::read is a different representation — audited counterpart is the stream-level body) — **PASS.**
  Element-by-element:
  1. NO base call in the exe body (first operation is the underlying-stream read). Port `load_boolean_key` likewise takes no base callback; spec ops are [Field("time"), Field("value")] with no BaseCall, and the spec-table invariant test explicitly exempts BooleanKey from the starts-with-BaseCall rule. Match.
  2. Underlying read via [stream+0x24c] slot +8, size 4, count 1, dest this+0x00 — time f32. Port: `read_float` first. Match.
  3. Underlying read size 1; `cmp byte,0 / setne` → this+0x04 (value bool). Port: `stream.read_u8() != 0` second. Match. No count/interpolation header, no loop — the KeyGroup divergence recorded in the ledger is absent from this body.

### Ledger G347
- 00c430d0 FUN_00c430d0::LoadBinary (ledger verdict 関数がない未実装) — **DO NOT FLIP — VA-DEFECT CANDIDATE.** The VA is mid-instruction in the real exe: a `jmp` opcode sits at 00c430cf and 00c430d0 is its operand byte; the surrounding region is a CRT thunk table (mov ecx,imm / jmp patterns with int3 padding), not a LoadBinary body. The ledger row itself records: marker VA from coverage-gaps col1 (@fnv), VA not in canon-index, and not contained in any bound canon function range. The ledger trace body (NiIntegerExtraData::LoadBinary base call) cannot be matched at this VA. Implementation lane's deferral is correct. Route to coordinator's VA-repair pass.

### Ledger G348
- 008f7ea0 FUN_00c87650_t::LoadBinary (ledger verdict 関数がない未実装) — **FAIL / DO NOT FLIP — not a VA defect; class-identity defect.** Unlike the three marker rows, the VA and trace are CORRECT: this lane's disassembly shows CALL 0x825ad0 (NiObject base load) followed by dispatch through vtable slot at [this]+0xac (= slot 43) with the stream argument, `ret 4` — exactly the ledger trace (NiObjLB base + ((vtable)[43])(this, stream)). The row is nevertheless not implemented in afdd65c (no spec entry; confirmed by the commit's diff adding only the 3 entries above), and a PASS would be unproven: this lane independently corroborated the identity problem by scanning the real exe for the body address 0x008f7ea0 as a vtable entry — it occurs at FOUR distinct .rdata vtable locations (VA 0xdc0490, 0xdc0558, 0xe326a0, 0xe35088), so the body is shared by at least four class vtables and no unique class key can be recovered from the exe. The implementation lane's stop (real body, unrecoverable class identity, no guessed key) is the correct disposition. Needs a coordinator/ledger-repair decision on the row's identity — do NOT route as a VA-defect (VA/trace verified good).

## Summary for the batch lane (flips per ledger)
- FLIP TO PASS: G072 — 00ad20a0 NiPSysCollider LoadBinary (1 row); G073 — 00abfb50 NiPSysSphereEmitter LoadBinary (1 row); G074 — 008a39f0 BooleanKey LoadBinary (1 row). Total 3 rows.
- DO NOT FLIP: G068 — 00eb5410, G072 — 00c2cf90, G347 — 00c430d0 (VA-defect candidates for the coordinator's repair pass); G348 — 008f7ea0 (identity defect; VA/trace verified correct, class key unrecoverable).
- Implementation lane's record (3 implemented / 3 deferred markers / 1 stopped) is confirmed accurate in every particular this lane checked. Spec table 46→49 and the +3 tests are consistent with the commit diff; this lane ran no builds/tests (per brief) and relies on the diff/spec inspection, not the lane's test claim, for its verdicts.
