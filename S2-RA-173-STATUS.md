# S2-RA-173 状態 — f3blk_00620000_o2.cpp 4行 独立再照合 (VV-160 全転写の検証)
- 開始: 2026-12-08 12:01 JST
- 対象: 00622520 / 00626070 / 0062b620 / 006275f0 (正典 f3blk_00620000_o2.cpp)
- バイナリ: work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (自分で md5sum 確認済、タスク指定値と一致)
- 作業場所: vv-160/crate は被検証物 (編集しない)。判定は正典テキスト+バイナリで独立に裏付ける。トレースメモは主張として扱う。
- 台帳フリップなし・PC未接触・鍵素材接触なし

## 進捗
- [x] 資料確認: VV-160 STATUS / RA-169 verdicts (対象4行は全て MISMATCH=旧下書きの削減指摘) / クレート構成 (f22520 349行, f26070 423行, f2b620 753行, f275f0 1150行) / 正典抽出 (1457/744/827/1934行)
- [x] 00622520 照合済 → PASS (バイナリ: 状態@+0x4bc 0x622548、状態jt 5件、modeバイト表で case7 のみ default、0x121/0xa7/0xb2 push、文字列 off 0xa022e0/0xa022f4 バイト列一致、ftime=flds[seq+0x48]+fchs+fadds 54bb40(1)、DAT_01071b0c movb 1@0x622864/0@0x622899、weaponType movsbl +0xf4→表0xf4eb6c×4、GetWeaponEntry 二重評価 call*edx×2、76cce0 追加3回評価も一致)。注記: weaponType 負値時の添字モデル差 (正典も符号付き添字; 実値域では発生しない)
- [x] 00626070 照合済 → PASS (正典全経路実読一致: 子走査/360ゲート GetMenu 二重評価/frontmost up-event 分岐/方向 successor 歩行 (TileSimpleList AddHead・IsInList 本体も正典 inline と一致)/非方向親チェーン/-2→9 書換は探索後/console pick wrap の unsigned 比較。HandleSelection(int) への float→int 切捨て一致、Has360Controller=DAT_01075b28&&!DAT_01075cac 一致、"UIMenuCancel" off 0xa02194 バイト列一致。バイナリ: cmp -2 @0x62643a、6213f0 呼出 0x626346/511/518/5f2、62b5d0/6301b0/6211b0/620de0/623d70 呼出、0xfcb/0xfe8 push を確認)
- [x] 0062b620 照合済 → MISMATCH (1件: "use workbook" 経路。正典は menu≠0 なら tile cast 失敗時も無音 (echo は menu==0 の else のみ) だが、実装の book_menu_open シームは「635360 が走ったか」で bool 化され menu≠0/tile==0 で echo を出してしまう。他は全て一致: DAT文字列62件を .rdata オフセット+バイト列で機械照合 (dof %f/usz %i %i/clr/cls/tag 書式 "\"%s\" (%08x)" off 0x9d7aac/reload 群/front/stack/visible/exit menus/emergency/set trait/depth/fonts/iso/restore/workbook/dump/bat/rbat 記録系、DAT_00e03fdc="|" off 0xa029dc、DAT_00db38b8=-1.0f LE 000080bf、DAT_00dbab78="%s")、Enter '|' 右送り・'\n'/'-' 処理・2046切詰・PageUp/Down の a910/a950・0062a910 本体 (二重クランプ含む)・History::Add 先頭挿入・後段の先頭入替 b090/b030)
- [x] 006275f0 照合済 → MISMATCH 見込み (短絡喪失3件: (A) FUN_00719ae0 ブロックで正典は be97a0(2,0)/(3,0)/(0,0)/(1,0) を !&& で短絡するが実装は4件無条件評価 (B) bremappedPipboyKeyUsed で正典は FUN_0061eb20() が偽なら be97a0 を一切呼ばないが実装は (0xe,2) を無条件評価し結果次第で be8410(0xf,0) まで呼ぶ (C) 正典は FUN_006301b0(true) を be97a0(0x1c,1) の短絡内でのみ呼ぶが実装は条件前に巻き上げて無条件呼出。副次: prefTile の GetTile() 二重評価→単一化。定数は一致: DAT_00e03b58=0.0f off 0xa02558 LE 00000000、書式 "%s%c" off 0xa02540・"_PCButton_" off 0xa02548、"UIMenuMode" off 0xa021dc、アイコンパス off 0x9bf638、DAT_00e03784=960.0f。mode変化チェーン/mode1 HUD/mode2・5 hover・drag・wheel/排出・コンソールループ/itype表/tab/末尾622520ゲートは一致)
- [x] テスト実行済: 自分で実行し実読 — 28 passed / 0 failed (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target ~/workspace/openfallout3/ra-173/target、使用後削除済)。VV-160 の主張と同数だが判定根拠にはしていない
- [x] 判定一覧ファイル作成: ~/workspace/openfallout3/ra-173/verdicts.tsv

## 最終判定
- 00622520: PASS
- 00626070: PASS
- 0062b620: MISMATCH (use workbook の menu≠0/tile==0 経路で余分な echo、1件)
- 006275f0: MISMATCH (短絡評価の喪失3件: be97a0 4件一括評価 / bremapped の eb20 偽経路での余分な呼出 / 6301b0 の条件前巻き上げ)
- 台帳フリップなし・PC未接触・鍵素材接触なし
