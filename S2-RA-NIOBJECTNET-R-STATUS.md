# S2-RA-NIOBJECTNET-R status — scoped re-audit of S2-W2-NIOBJECTNET-FIX1 (w17) @ a9b429e

- Lane: S2-RA-NIOBJECTNET-R (VM re-audit only, NEW PROTOCOL: no
  builds/tests in this lane; the row flip rests on this element PASS
  plus the coordinator's batch build, per the S2-RA-MOPP-R precedent).
- Target: commit a9b429e on A:\Project\openfo3-s2-w17 (branch
  port/s2-w17), stacked on b109fdc, tree clean, HEAD verified via
  read-only PC git. Scope: ONLY the FIX1 changes (the 2 rows named by
  S2-V-NIOBJECTNET: 00824d10 LoadBinary, 0085f7b0 switch SaveBinary).
- Canon: f3_decomp PRIMARY (niobjectnet.cpp, niswitchstringextradata.cpp,
  nistream.cpp bodies read directly), ledger-G068 row 00824d10 and
  ledger-G069 row 0085f7b0 traces as check; no binary arbitration was
  needed (decomp and ledgers agree on every checked element).

## VERDICT: PASS — all 3 FIX1 changes element-exact; nothing else changed

### (1) 00824d10 NiObjectNET::LoadBinary trailing ResetStreamState — PASS
Canon (f3_decomp niobjectnet.cpp @fnv 0x00a5c080; ledger-G068 trace
identical): name gate <0x14010001 ReadFixedString / else
ReadStringTableEntry; IF version <0x0500000B: ResetStreamState TWICE,
no count read; ELSE: ReadUnsignedInteger THEN ResetStreamState.
Port NiObjectNet::load_binary (extra_data.rs, post-fix): name gate
unchanged; old path = 2× reset_stream_state, no count read; modern
path = `stream.link_id_count = stream.read_u32();` THEN
`stream.reset_stream_state();` — the FIX1-added call is the last
element of the branch, exactly canon's position and order.
Note on the reset helper: in this worktree the NiStream model in
extra_data.rs represents ResetStreamState by the stream_state_resets
counter (extra_data.rs:160, pre-existing, NOT touched by FIX1); that
modelled representation is the same one the first verification
accepted for the old-path resets. The brief's "seek 0 + both
stream-state fields zeroed" describes the real NiStream substrate
body, which this model does not implement and FIX1 did not change —
recorded here so the flip is understood as call-level element
exactness under the port's disclosed stream model, same standard as
the first audit.

### (2) 00824d10 port-only `num_extra > 4096` guard removed — PASS
The FIX1 diff deletes exactly the 6-line guard from fo3_nif
NiObjectNET::read_with_version (blocks/node.rs). Verified post-fix:
`git grep 4096` over node.rs returns only the two unrelated guards
(num_properties line 116, num_effects line 170 — different functions,
untouched, as assigned). Canon has no such guard (ledger-G068
difference note lists it as a port addition).

### (3) 0085f7b0 NiSwitchStringExtraData SaveBinary — PASS
Canon (f3_decomp niswitchstringextradata.cpp @fnv 0x00a939d0;
ledger-G069 trace identical): base save (FUN_00a7b2c0) + entry-count
field + one per-entry stream call (FUN_00a64160) + trailing +0x14
field. The per-entry callee was re-read in nistream.cpp
@fnv 0x00a64160: len = strlen(string) (0 for null), write len as u32,
then write len bytes ONLY when len > 0.
Port ExtraData::switch_save_binary (new in FIX1, placed directly
after switch_load_binary): self.save_binary(stream) [base] +
write_u32(count) + per entry (Some -> serialize_string = write_u32(
text.len()) + raw bytes; None -> write_u32(0) only) +
write_u32(index as u32) [trailing +0x14 field]. Element-for-element
the canon order and encodings, including the null entry (u32 0, no
bytes) and the empty-string case (len 0 -> u32 0 only). It is also
the exact mirror of the port's switch_load_binary (count + per-entry
read_stream_string + index), which the first audit verified.
BRIEF-WORDING FLAG: the assignment described the per-string write as
"length-including-NUL + bytes". Canon does NOT include the NUL:
@0x00a64160 uses strlen and writes exactly len bytes, and the port
matches canon exactly. The code is right; the brief's phrase is not.

### Nothing else changed / naming
- `git show a9b429e`: exactly 2 files, 3 hunks, 20 insertions /
  6 deletions (extra_data.rs +19/+1 in the two hunks, node.rs −6);
  full diff read line-by-line in this lane — no other change.
- Naming check on the fix diff: zero FUN_/DAT_/Cls_/param_/unk_/
  GlobalObject tokens in any added line (grep clean). Added names
  (switch_save_binary, serialize_string reuse) are descriptive.
- No builds/tests run in this lane (new protocol).

## Outcome
Rows 00824d10 (関数あるが中身が違う) and 0085f7b0 (関数がない未実装)
are element-PASS at a9b429e and flip subject to the coordinator's
batch build/test on the stacked w17 HEAD (the first verification's
scoped build/test PASS 7/7 was on the parent b109fdc). With this
PASS, the 2 substrate spot-checks recorded in S2-V-NIOBJECTNET-STATUS.md
(007289e0 RTTI Check forwarding thunk; 00557f30 deleting-destructor
shell — both HOLD) are eligible to flip to modernization-confirmed
per that lane's flip rule. S2-RA-NIOBJECTNET-R done.
