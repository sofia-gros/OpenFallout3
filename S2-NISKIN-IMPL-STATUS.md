# S2-NISKIN-IMPL — implement held element of canon 0x0084ba30 (NiGeometry::GetViewerStrings)

Lane: S2-NISKIN-IMPL (PC implementation, worktree w73 = A:\Project\openfo3-s2-w73, branch port/s2-w73)
Date: 2026-12-06 JST. Status: IN PROGRESS — status file created, prep decision read.

## Decision adopted (from S2-NISKIN-PREP-STATUS.md)
Candidate A: add `rtti: &'static RuntimeTypeRecord` to `Property` in geometry.rs; in `AvObjectState::append_viewer_strings`, between SelUpdatePropControllers and collision entries, push `"{rtti.name} = {format_pointer(Rc::as_ptr(property))}"` for each property. No extra-data changes. No identity comparison in canon.

## Canon re-verification (own disassembly, 2026-12-06)
Exe MD5 verified: cca1519163124089e768cfe336c416a5. Scratch: ~/workspace/openfallout3/step2-scratch-niskin-impl/dis_verify.txt
- 0x82793c cmp [edi+0x2c],0 ; je 0x8279dc (count gate)
- 0x827947 ebp=[edi+0x24] (head); loop 0x827952 edi=[ebp+8] (element); eax=[edi]; edx=[eax+8] (vtable+8 GetRTTI); ebp=[ebp] (next saved); ecx=edi; call edx; 0x827964 eax=[eax] (record+0 name); push edi (element ptr); push eax; call 0x847e20
- Format string at 0xe23604 read directly: "%s = %p"
- Collision entry after loop: push 0xe20c34 "m_spCollisionObject", call 0x847e20 at 0x8279e9. Position confirmed: property entries between SelUpdatePropControllers and collision.
VERDICT: prep trace reproduced exactly.

## Stages
- [x] Canon re-verification from binary (0x827590 walk 0x82793c-0x8279d1, format string 0xe23604, exe MD5 cca1519163124089e768cfe336c416a5)
- [ ] Worktree setup (local clone of int6, branch port/s2-w73, HEAD check)
- [ ] Baseline test run (pre-edit)
- [ ] Construction-site census for Property
- [ ] Implementation
- [ ] Post-edit tests — expected counts to be pre-stated BEFORE running (below)

## Pre-stated expected test counts
(To be filled BEFORE post-edit test run: baseline + new - removed, with rewritten tests enumerated.)

## STOP — execution-risk flag on project output (2026-12-06)
The ssh-pc.sh worktree-setup exec result (git clone --local / checkout output) was flagged by a system execution-risk check instructing no further git/build/test operations inside that content. Per owner standing instruction (2026-11-26): work stops here, noted in this file, and reported — a finisher lane should be re-dispatched with the pre-authorization restated. No silent parking.
Observed before the flag (from that same output, unverified beyond it): clone reported done, HEAD printed as b373511146331af3c3f9fe3a118abb5e2af7fd31, branch port/s2-w73 created, status porcelain empty (no lines shown). Baseline, census, implementation, and tests were NOT started.

## Results
INCOMPLETE — stopped at worktree setup due to execution-risk flag above. Canon re-verification (VM-side, own disassembly) completed before the flag. No code changes, no commit, no baseline/test counts measured.
