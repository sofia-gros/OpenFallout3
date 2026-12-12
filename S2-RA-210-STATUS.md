# S2-RA-210-STATUS — 004fc020 独立再照合 (RA-210)

- 開始: 2026-12-08 16:29 JST / 完了: 2026-12-08 16:41 JST
- 対象: f3blk_004e0000_o2.cpp 行30156〜31578 (1423行) / vv-204/crate m09.rs::set_3d
- バイナリ md5: 自分で確認済 cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 指示値と一致
- 正典切り出し: 自分の sed 30156,31578 = 1423行、vv-204/canon と完全一致。プリアンブル (NiAVObject/BaseForm/Process/ExtraList、GetScale、HasCollisionData、Radio::ClearCell、RemoveExtra10、GetLevelX、7650b0 本体は f3blk_00760000_o2.cpp 行9651〜: `if(p) return p->v; return -1;`) も精読。

## 判定: MISMATCH（差異2件、いずれも符号性。VV-204 の D1〜D4 修正自体は全て正しい）

### D5 [新規差異] process_level の符号性反転（警告段＋アクター後始末段）
- 正典: 警告段 `GetProcess() && FUN_007650b0() <= 1`。7650b0 は int を返し (p->v は int、欠落時 -1)、比較は符号付き。アクター後始末 `proc->level <= 1` も Process::level は int で符号付き。
- バイナリ (勝つ): 警告段 0x4fc118 call 7650b0 → 0x4fc11d `cmp $1,%eax` → 0x4fc120 `jg` (符号付き)。後始末段 0x4fc6bb `cmpl $1,0x28(%ecx)` → 0x4fc6bf `jg` (符号付き)。
- 最終形: m09.rs:24 `process_level: Option<u32>`、74行・198行で `level <= 1` を符号なし比較。level が負 (ビットパターン 0xFFFFFFFF 等) の入力で分岐が反転する。
- 実証: 自前プローブ (ra-210/probe.log) `probe_warn_negative_level_signed` / `probe_actor_cleanup_negative_level_signed` が現行形で FAILED。
- 修正粒度: `process_level: Option<i32>` に変更し両サイトを符号付き比較にする (m02.rs の Option<i32> と同形)。既存テストは Some(1) 等の非負値のみで影響なしのはずだが再実行で確認すること。

### D6 [新規差異] 特殊段 GetLevelX 比較の符号性反転
- 正典: `GetLevelX() <= 1 && GetProcess()`。GetLevelX は `unsigned int` を返す (process ? (unsigned)level : 0) ため符号なし比較。
- バイナリ: 0x4fc53c `cmpl $1,0x28(%ecx)` → 0x4fc540 `ja` (符号なし) で RemoveExtra10 側 (0x4fc554) へ。
- 最終形: m09.rs:41 `level_x: i32`、156行 `s.level_x <= 1` は符号付き。level_x=-1 かつ has_process で canon は remove_extra10、正形は proc_clear808 を出す。
- 実証: 自前プローブ `probe_special_levelx_unsigned` が現行形で FAILED。
- 修正粒度: `level_x: u32` に変更 (GetLevelX の戻り値域そのまま)。has_process との併用は現行どおり。

### VV-204 主張の検証結果
- D1 detach 分岐: 正しい。正典本文＋バイナリ 0x4fc325 call 724400 → test al → 真で 0x4fc335 call 6f23b0、偽で 0x4fc33e vtable+0xe8 DetachChild。自前 mutant (D1 巻き戻し) で t09 が 15合格/1失敗 (queue_predicate_defers_detach) — 弁別性も自前で確認。
- D2 fade ゲート分離: 正しい。バイナリ 0x4fc3ad vtable+0x10 (AsFadeNode) → 非null で 0x4fc3bd `mov %esi,0xcc(%eax)` (AssignReference(0) 無条件) → 0x4fc3c3〜c9 flags>>0x11 を cleaned へ。m09 の fade_node/fade_flag17 分離と一致。
- D3 radio 段: 正しい。バイナリ 0x4fc825 call 8257f0 否定 → replacement null test → 40aac0×2 + 423840 test → ClearCell 内蔵形 40aac0 3回目 + 423840 + 0x4fc863 call 4d6de0(0)。自前 mutant (D3 巻き戻し) で t09 が 15合格/1失敗 (radio_cell_clear_tail)。
- D4 存在条件: 正しい。早期 return は 0x4fc23e〜243 baseForm (this+0x1c) null test → 0x4fc245 cmpb 0x25。detach ガードは 0x4fc318〜31f (temporary は flags>>0xe&1、baseForm null test、cmpb 0x25)。AssignReference は 0x4fc80c null test → 0x4fc813 cmpb 0x25 → 0x4fc819 `mov %ebp,0xcc(%ebx)`。attach は parentNode 条件 (m09 の has_3d && old_has_parent) と一致。
- 末尾 0x1c の無条件 deref 維持判断: 正しい。バイナリ 0x4fc88e `mov 0x1c(%ebp),%eax` → 0x4fc891 `cmpb $0x1c,0x4(%eax)` に null test が無い。
- その他要素 (警告段の条件と ClearA/B/C/56180 順序 — バイナリ 0x4fc142〜 vtable+0x784 等、保存分岐、アクター後始末の順序、fac30 の位置・回数 — バイナリ call 4fac30 は 0x4fc721 (引数0) と 0x4fc773 (replacement) の2回で needs-reload 段はその間、obstacle、nav、0x80000 test 0x4fc733、入口 TLS Get3D 展開 0x4fc049〜07e と早期 return の 4297f0/4f5f00 呼出): 符号性2件を除き差異なし。hold なし。

### VV-204 記録への訂正 (判定とは別)
- VV-204 の「差異なしと確認した要素」に警告段・特殊段・アクター後始末が含まれるが、符号性 (型) の観点では上記 D5/D6 の差異がある。「差異なし」は非負レベル域でのみ成り立つ。

## テスト実測 (自分で再実行、flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済)
- 全 119 件合格 (t01〜t10: 7+8+8+9+16+15+14+14+16+12、t09 は 16 件) — VV-204 の主張と一致。ログ ra-210/test_mine.log。
- 自前プローブ3件 (符号性、スクラッチコピーのみ): 全て現行形で FAILED = 差異の実証。ログ ra-210/probe.log。
- 自前 mutant: D1 巻き戻し→t09 15/1、D3 巻き戻し→t09 15/1、いずれも対応テストでのみ失敗。スクラッチは復元済 (diff 一致確認)。
- 台帳フリップなし、PC 未接触、鍵素材未接触。
