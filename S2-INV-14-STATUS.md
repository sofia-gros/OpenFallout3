# S2-INV-14 STATUS — INV-14 (EditorIDMap::GetAt / RA-89観察2件) — 完了

開始: 2026-12-07 22:33 JST / 完了: 同日。調査専任、コード編集・テストなし、PC不使用。
バイナリ: VMコピー md5 `cca1519163124089e768cfe336c416a5`（原典同一性確認済み）。
成果物: `~/workspace/openfallout3/inv-14/findings.md` ＋ asm 証拠13点（同フォルダ）。

## 結論（3件とも正典本文＋機械語で確定、不足証拠なし）
- **調査1（0054c5c0 Sound名引き）: 一致 → RA-89保留はPASS解消可能。**
  鎖はバイナリで全段確認: 0043bcc0（型0x0dフィルタ付き）→ 004551c0（null/空ガード）→
  GetAt 実体 0x00bea7b0。map は生成時 (4001,1) で作られ vtable 0x00dbd304:
  hash=+4 0x007fadb0、equals=+8 0x005544e0。
  ハッシュ: h=0; 各バイトを _tolower (0x00c00b52) 化し h=h*33+c'、最後に %4001。
  比較: _stricmp (0x00c009eb、Cロケール worker 0x00c008e3 が両側 A-Z→+0x20) ＝大小文字無視。
  挿入側も同一 vtable のため自己整合し、下書き g1j.rs:516 の eq_ignore_ascii_case と
  全モデル化入力で一致。
- **調査2a（0054f830 creature essential）: 実在する不一致。**
  正典 (本文:47984-47989 / 機械語 0x54fba1-0x54fbae) の第2選言は
  `player->FUN_0045c200() && !teammate`（c200 = flags&0x400 && !(flags&0x800)、実ゲート）。
  下書き g1k.rs:246-250 は `!teammate` のみ。フィールド player_c200 は既存 (g1k.rs:86、
  NPC側 :492 では正用)。修正仕様: 第2選言を `(inp.player_c200 && !inp.teammate)` へ。
- **調査2b（00558640 生成分岐）: 実在する不一致。**
  正典 (本文:45457-45462 / 機械語 0x558aa6-0x558b04) は `!unk1a4 && !unk1a8 && unk110`
  （unk110 = owner+0x110 の race ポインタ）が条件。下書き g1h.rs:237-245 には対応入力が無く無条件生成。
  修正仕様: 入力追加（race_present）＋条件追加、あわせて生成結果 root の有無も
  無条件 true でなく入力でモデル化すること。

台帳フリップ・コード修正は担当外（再照合／修正レーンへ申し送り）。
