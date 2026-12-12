# S2-BATCH-F3BLK-CA-37 — PC batch build/test + ledger flip, slice 37 (25 rows)

- Lane: S2-BATCH-F3BLK-CA-37, started 2026-12-05 12:01 JST.
- Implementation: slice 37 @ b990c1dcdd669f57a750fd88da660be5f5894580, PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Rows: ledger-S026.tsv lines 903–927 (25 rows).

## Stage log
- [x] GATE GREP: NO HITS in S2-RA-F3BLK-CA-37-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. RA verdict PASS 25/25. Ledger FUN-VA -0x20 offset on lines 903-927 confirmed NON-BLOCKING (identity by object VA + thunk + name + bits). No row stopped.
- [x] Serialization (b) ledger pre-edit count: exactly 900 (verdict-field count) — matches coordinator baseline. Lines 903-927 verified: 8 fields each, verdict = unimplemented.
- [ ] Serialization (a) snapshot dir check, snapshot build/test, ledger flip — running.
- 12:03-12:15 JST: PC SSH via ssh-pc.sh failing repeatedly ("proxy closed connection / Connection closed by UNKNOWN port 65535") on 12+ attempts over ~15 min incl. trivial echo, spaced retries up to 110 s. The Tailscale tunnel proxy closes the CONNECT before SSH starts — PC unreachable from the VM. No build started, no ledger edit made.
- Batch script PREPARED (VM side, ready to scp to A:\Project\openfo3-re\staging once PC returns): ~/workspace/openfallout3/s2batch-ca37.ps1, SHA-256 514e6e31025e1944ee1f94f39abc35f6319de1989c2f715582d05554e7ffe88e — git archive of b990c1d -> A:\tmp\s2snap-w05 fresh, all mtimes reset to now, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3, cargo check + test -p fo3_ui, telemetry pre/post, logs A:\tmp\s2batch-ca37-*.
- Ledger RE-VERIFIED untouched at end of lane: pass count still exactly 900, lines 903-927 all still unimplemented verdict. NO FLIP performed.
- RESULT: BLOCKED on PC connectivity. Remaining steps when PC returns: (a) check no cargo/rustc against A:\tmp\s2snap-w05, (b) scp + run s2batch-ca37.ps1 windowless, (c) expect check exit 0 and test 115 passed / 0 failed (113/0 = stale-binary STOP), confirm thirty_seventh_block_settings_* tests ok, (d) flip lines 903-927 to pass, post-count must read 925.
