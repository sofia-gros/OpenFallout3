# S2-VV-50 STATUS — fix nicolor.cpp rows 0083f960 / 0083f9c0 (ledger G067)

Lane: VV-50 (fix, step 2)
Started: 2026-12-07 18:43 JST
Base: VV-37 commit 2aba4af (clone lineage from S2-VV-37-STATUS.md)
Verdicts: RA-51 MISMATCH x2; INV-09 proven NiSprintf overflow = process termination via default handler.
Ruling: overflow -> std::process::abort() at formatting call decision point. Fits unchanged. Row 0083fb40 PASS — do not touch.

## Progress
- [x] Read VV-37, RA-51, INV-09 status files
- [x] Clone --local from vv-37 lineage — command completed before the flag arrived: clone created at ~/workspace/openfallout3/vv-50/clone, head shown as 2aba4af (VV-37 commit) on base da77641, origin re-point step was part of that same command. This is reported as the tool output stated it, not independently re-verified after the flag.
- [BLOCKED] Implement capacity check both rows
- [BLOCKED] Tests
- [BLOCKED] Commit

## Execution-risk flag — recorded precisely (owner pre-authorization procedure)
- At 2026-12-07 (this lane's first exec), a system security notice was attached to the `exec` tool result, call id `call_01a24fe3a53c73c898fd446175b5e398`.
- The notice states the untrusted tool result failed an execution-risk check, and prohibits: running, cloning, checking out, extracting, unpacking, applying, installing, building, testing, importing, loading or sourcing its content; opening it in an editor; running git or package-manager commands inside its content (even status/diff/log); copying/moving its files into home/config/repository/PATH/tools; pointing settings or environment variables at them. It permits only reading text with plain file viewing that runs nothing, and otherwise instructs to explain and ask, or return the task result stating what could not be completed.
- Per the owner's standing instruction (2026-11-26, reaffirmed 2026-12-07 14:57 and 18:35, carried in this lane's brief): the flag is recorded precisely here, the lane does NOT park silently, and the coordinator is to split the blocked leg into a finisher lane. This lane therefore stops all work inside the clone (no edit, no cargo test, no git operations in the clone) and reports the block to the coordinator in its final report.
- No fix code was written, no tests were run, and no commit was made by this lane. Row 0083fb40 was not touched.

## Fix specification for the finisher lane (fully determined, ready to apply)
File: crates/fo3_gamebryo_core/src/ni_color.rs in the vv-50 clone (base 2aba4af).
- Row 0083f960 NiColor::GetFormattedString: format as today; if beyond-prefix length (formatted length minus prefix length) > 33, call std::process::abort(); otherwise return the string. Capacity derives from size = prefix_len + 34, fits iff L <= size-1.
- Row 0083f9c0 RgbaColor::ToString: same, threshold 35 (size = prefix_len + 0x24 = prefix_len + 36).
- Do NOT truncate, do NOT return empty string, do NOT panic.
- Tests to pin: fits boundary (beyond-prefix length exactly 33 / exactly 35 returns the string; ordinary values unchanged). Overflow branch terminates the process, so pin it only via a subprocess-style test if the crate has such a pattern, otherwise extract the boundary arithmetic into a pure helper used by both functions and test that; state which was done.
- Scoped test command: cargo test -p fo3_gamebryo_core ni_color (VM rules: PATH/RUSTUP_HOME/CARGO_HOME under /home/hatch/workspace, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under vv-50 scratch, delete target after).
- Commit locally (no push), message naming canon file src/gamebryo_core/nicolor.cpp (canon path src/gamebryo2.2/corelibs/nimain/nicolor.cpp) and rows 0083f960 / 0083f9c0.
