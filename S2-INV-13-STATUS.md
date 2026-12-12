# S2-INV-13 STATUS — investigation lane INV-13

- Target: 6 HOLD rows in canon file `src/f3staging/f3blk_00540000_o2.cpp`
  (0054ecd0, 0055bc40, 00558640, 0054c5c0, 0054f830, 00556810)
- Started: 2026-12-07 22:10 JST. Investigation only: no code edits, no tests, no PC access.
- Deliverable: `~/workspace/openfallout3/inv-13/specs.md`

## Progress
- 22:10 Read PLACEMENT.md FIN disclosure + S2-VV-72-STATUS.md HOLD list; confirmed the 6 rows and their open points.
- Read draft bodies + draft Rust (g1c/g1d/g1h/g1j/g1k) and canon bodies in f3_decomp for all 6 rows.
- Chunk-reader semantics settled from canon bodies of FUN_004487d0 (peek current chunk id, no advance) / FUN_00447020 (advance by chunkLen+6) in f3blk_00440000_o2.cpp.
- Binary checks (Fallout3.exe md5 cca1519163124089e768cfe336c416a5, local copies identical):
  - 0054ecd0/0055bc40 CNTO/COED: globals are real addresses 0x01072130 / 0x010722a0; extra alloc = 12 bytes; FUN_00408e30 ctor = {0, 0, 1.0f}.
  - FUN_0044f130 disasm: bswap of FIRST dword only → SNAM swap is first-dword-only in both loaders.
  - 00558640 first-root clone decision reads SECOND model's +4 refcount (binary 0x55878c–0x5587a2) — canon text confirmed.
  - 0054c5c0: morph prefix = pointer var 0x00f781d0 → 0x00e2cfb4 = "m:"; enum name table 0x00f5c748 ×17 verified in disasm loop (cmp 0x11); group table stride 36 B, layout +0 name / +4 flag / +8 looping / +0x0c kind / +0x10 actions[5]; slot table 0x00f5c660 = [slot][kind] with kind-stride 10; FUN_00c0468a = atof returning f64; keyTime*30.0 const f64 = 30.0 at 0x00dbe1e8.
  - Full 183-entry group table + slot table dumped to inv-13/group_table.json, inv-13/slot_table.json.
- All 6 FIN items resolved from evidence; no residual holds (details in specs.md).
- DONE 22:5x: specs.md written (6 rows × ①切り分け ②証拠 ③完成仕様 ④下書きとの差分 + 残留保留=なしの明示 + 証拠ファイル一覧). Evidence files in inv-13/: dis_*.txt (4 disassemblies), group_table.json/.md, slot_table.json, tables1.json.
