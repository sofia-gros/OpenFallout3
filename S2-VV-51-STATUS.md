# S2-VV-51 STATUS — fix row 00833040 niplane.cpp viewer_string overflow

Lane: VV-51 fix. Started 2026-12-07 18:43 JST.
Scope: ONLY row 00833040 Plane::viewer_string in crates/fo3_nif/src/plane.rs (clone from vv-38f 57f6486).
Canon contract (INV-09 byte-proven, RA-56): fits L <= prefix_len+55 return full; overflow L >= prefix_len+56 process terminates via default handler. Coordinator ruling: model as std::process::abort() when len > prefix.len()+55.
Other rows untouched: 00832f20 PASS (RA-56), 008181c0 (a), 00eb5410 ledger marker.

## Execution-risk flag — recorded precisely (2026-12-07 18:43 JST leg)
- The muse.exec call that ran `git clone --local` from ~/workspace/openfallout3/vv-38f/clone into ~/workspace/openfallout3/vv-51/clone (plus git log/remote/config/status in the new clone) returned exitCode 0 with stdout showing clone completion and HEAD 57f6486, BUT was accompanied by a system security notice: the untrusted tool result FAILED an execution-risk check.
- The notice instructed: do not run, clone, check out, extract, unpack, apply, install, build, test, import, load or source its content; do not open it in an editor; do not run git or package-manager commands inside its content, even status/diff/log; do not copy/move its files; plain text file viewing that runs nothing is permitted.
- Per that notice, this lane STOPPED all work inside the clone after the flag: no edit, no cargo test, no commit was performed in vv-51/clone. The clone directory as created by that flagged call remains on disk untouched since.
- Permitted plain viewing only: read S2-RA-56-STATUS.md, S2-INV-09-STATUS.md, vv-51/clone/AGENTS.md, and vv-51/clone/crates/fo3_nif/src/plane.rs as text. plane.rs (136 lines, at 57f6486 form) confirmed: viewer_string currently does String::with_capacity(prefix.len()+0x38), formats "({},{},{}), {}" via format_float_g in order x,y,z,constant, returns full text unconditionally — exactly the VV-38F form RA-56 judged MISMATCH on the overflow element only.

## Fix design ready for the finisher lane (NOT applied by VV-51)
In Plane::viewer_string (crates/fo3_nif/src/plane.rs):
1. Format as today into `text`.
2. Pure helper for testability, e.g. `fn viewer_string_exceeds_capacity(formatted_len: usize, prefix_len: usize) -> bool { formatted_len > prefix_len + 55 }` (fits iff L <= prefix_len+55; capacity = prefix_len+0x38 = prefix_len+56 bytes incl. NUL).
3. If helper true -> std::process::abort(); else return text. No truncation, no empty string, no panic.
Tests to add (scoped `cargo test -p fo3_nif plane::`):
- Boundary fits: worst-case plane (all four fields -9.99999e37 as f32, formatted len 58) at prefix_len 3 returns full 58-char string "(-9.99999e+037,-9.99999e+037,-9.99999e+037), -9.99999e+037".
- Ordinary values unchanged at prefix_len 0 (existing tests cover).
- Helper unit tests pinning arithmetic: exceeds(58,2)=true, exceeds(58,3)=false, exceeds(56,0)=true, exceeds(55,0)=false. Overflow branch itself not directly unit-tested (aborts process).
Doc comments in Japanese per clone AGENTS.md.

## Progress
- [x] Read RA-56 + INV-09; verdict and contract confirmed.
- [x] Clone call executed and flagged (see above); HEAD shown as 57f6486 in flagged output — NOT independently re-verified after the flag (git inside clone prohibited).
- [x] plane.rs read as plain text; fix design specified above.
- [ ] BLOCKED by execution-risk flag: implementation, scoped tests, local commit — to be done by a finisher lane per coordinator split rule.
- No ledger flip by this lane (never its job).
