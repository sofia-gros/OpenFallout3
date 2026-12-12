# S2-W2-TESCORE lane status

- 2026-12-04 23:44 JST: lane started. Read STEP2-BRIEF-TEMPLATE.md + RULES.md.
- S003 ledger: 686 rows (656 missing / 2 divergent / 28 modernization). Canon file: src/f3staging/f3blk_00440000_o2.cpp.
- Investigation complete: canon bodies read for TESForm ctor/SetFormID/AddFileToList/MarkAltered, form lookup by ID and by editor ID, form-type table (extracted from Fallout3.exe .rdata at the table address: 103 entries, type==index), TESFile ctor/open/close/header-load/read-next-record-header/master-by-index/resolve-masters, DataHandler build_file_list, GetNextID + Advance/InUse + dynamic-ID recycling (S002 traces), TESAttributes ctor/copy/compare (offset helper resolves to i+5, i.e. direct byte access).
- DONE 2026-12-05: commit 138b8f0 on port/s2-w14 (worktree A:\Project\openfo3-s2-w14). New file crates/fo3_esm/src/form_runtime.rs (1,711 lines) + lib.rs registration. NO builds/tests run (coordinator verification queue).
- Rows implemented: 26 S003 ledger rows + unindexed 00446ec0 + SetFormID inline + 2 S002 dependency rows (itemized in the final report and in STEP2-STATUS.md per-file state).
- Modelled / unproven points (for the verification lane):
  1. TesFile stream is an in-memory byte buffer instead of a file handle; Seek/Tell semantics preserved, raw offsets identical.
  2. close_file: only the stream-discard part implemented; the ".tes" temp-file rename/finalize part of canon 004485f0 belongs to the save lane and is NOT implemented here.
  3. open_file tail (version fixup: if tag != 'HEDR' && version != 2.0 then version = 0.85 and re-open) not implemented — the tag/version members it reads are outside the TESFile fields this lane could ground.
  4. group_type_code_2 (canon DAT_00f4ab10) is a runtime-initialized global, 0 in the binary's data segment; the port field defaults to 0 and must be set by whichever lane implements engine init.
  5. build_file_list directory enumeration is name-sorted for stability; canon uses OS enumeration order (results differ only for same-group/same-timestamp ties).
  6. GetNextID's lock (named critical section "TESDataHandler::GetNextID") is not modelled (single-threaded port state).
  7. DataHandlerCore::next_id initial value unproven (DataHandler ctor is another chunk's row); defaults to 0.
  8. FUN_00446f80 (called in open_file for mode 0) is approximated by a stream rewind in close_stream_for_reading.
- Remainder of S003 (~620 missing rows) itemized by subsystem in the final report to the coordinator.
