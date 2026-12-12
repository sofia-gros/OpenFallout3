# S2-VV-86 状態 (VV-77 不一致67行の修正)

開始: 2026-12-07 22:42 JST。仕様出典: vv-77/classification.tsv。正典確認: vv-77/canon_bodies.json (= f3_decomp/src/f3staging/f3blk_007e0000_o2.cpp 抽出) と f3_decomp 本体で自己確認する。

進捗: 67/67 完了

## 行別記録
(以下に追記)

## b117 群 (step2-scratch-nextwave-b117) — 10行完了
- 007e0180: extra 0x58→0x8c, enabled 0x5c→0x99。正典構造体定義 (f3blk_007e0000_o2.cpp 内 OwnerRequest: extra は unk88 の次=0x8c, enabled は unk98 の次=0x99) で自己確認済。
- 007e0fe0: 一致行 007e5400 の下書き (m3) と同一の初期化列を m4 の init_handler_base に追加 (zero_vec 引数追加, c8 条件は第3引数 c と第4引数 d)。
- 007e19c0: Clear 2件の後 c0/c1 の前に set_f32(0xc4, 0.0) 追加。
- 007e9640: Print 継ぎ目の引数を PrintArg 列挙型 (F32/U32) に変更し value/related 値を U32 のまま渡す。
- 007ee1f0: 最終フィールドの読みを通常バイト読みからフォーム参照解決継ぎ目 (resolve_ref -> u32 を 0x08 に格納) に置換。正典本文 FUN_006e06d0(&flag) と VV-77 の同定に基づく。
- 007ee280: register 継ぎ目 (arg, true) の登録呼び出しを追加。
- 007eed10: scale を f64 化し (t as f64 * scale) で計算。DAT_00e061d0 は units.json 修飾名 ...3NB (N=double) で裏取り (VV-77 記録)。
- 007f2650: count=0 化を data 存在条件の内側へ移動。
- 007f2770: swap_remove→remove (順序保持), 余分な destroy(id0) とその引数を除去。
- 007f3370: 先頭3フィールド m80/m84/m90 を write4→read4 格納に反転 (VV-77 仕様どおり。なお正典本文では version>=0x6c の m94/m98 も同じ読み取り関数名だが、VV-77 は先頭3件のみ逆転と同定しているため仕様に従い、相違点としてここに記録)。
テスト: tests/vv86_tests.rs 10件、全て合格 (10 passed; 0 failed)。判別ケース: eed10 は f32 では scale が 1.0 に丸まる値で f64 結果と分離。

## reatk 群 (step2-scratch-reatk-b1-7e0000) — 42行完了
対象テスト全緑: 既存 trace_expectations 19 + trace_expectations2 15 + vv87 7 + 新規 vv86 39 = 80件合格 (0 failed)。
RA-92 通知への切り分け: RA-92 が観測した m10.rs E0308 は本レーンの 007eaf40 修正の途中状態 (戻りタプルの型宣言と値の要素数不一致) が原因で、本レーンが型宣言を正して解消済。統合テスト側 E0061 も本レーンのシグネチャ変更に伴う旧呼び出しで、呼び出し側を新シグネチャへ更新済。既存破損として見つけたもの: Stream::write が size>8 でシフト溢れ panic する潜在不具合 (007e50d0 等の 12 バイト書込で発現) — 低位8バイト+ゼロ詰めに修正。
行別: 0ae0 Adopt/delete を log 継ぎ目化 (has_old 追加) / 1730 位置 Print 行を先頭に追加し detect を小数6桁化 / 2440 seam が scale*f を受け取る形に / 2fa0 point・unkb4 要素を正典順で追加 / 3220 状態に distance/lastTether 追加 / 41e0 value=0 と非fixup state=3 / 4ac0 case2/3 の endUpdate=(flags&4)==4 と mover index 代入 / 50d0 27→26 / 5cd0 current を &mut Option 化し status1 で None / 5df0 >=18 を 12,4 に / 6990 削除後も index を進める走査 / 92d0 position 出力へ actor 位置代入 / 9750 fdelta 3分岐を関数内に実装 / 9f80 報告継ぎ目 (tag 0xf5) 追加 / ea3c0 base 呼び出し追加 / ea4f0 classify を (flag, value) 2引数化 / ab40 unk0c/unk24 相当の追加参照も解決 / eaf40 全フィールド初期化を正典順タプルで補完 / eb0e0 報告ブロック (tag 0x1cf) 追加 / eb1b0 は reatk-a 側 (後段) / eb3f0 version<0x20 で生値を保持 / eb9c0 base save 継ぎ目を先頭に / ebbd0 読み列を21バイト列に / ed0d0 base 接合・unka9 を読み値化・報告 (tag 0x26a) / ed2d0 base 継ぎ目 / ed640 fa4/fa0・フィールドブロック読み追加と AddHead 無条件化 / ed950 base 継ぎ目 / edc30・edd50 base ログを先頭に / ee690 RemoveFast (swap_remove) 化と unk18 遅延初期化 / eeb40 ノード毎 register ログ / efa30 参照解決を実経路化・位置時刻の2状態区別・乗算 f64 化 / eff10 startDay を出力引数へ格納 / f0470 セル由来位置を実経路で使用 / f1830 sqrt を f64 経由 (数値的には f32 sqrt と一致し得るため式の形で担保。sqrt の二重丸め差は探索範囲で存在しないことを確認) / f24d0 base save を実呼び出し化 / f26b0 swap_remove 化 / f2960 count=0 かつ shrink 時に capacity=0 / f32b0 base 継ぎ目 / f93f0 バイト数基準の切り詰め (上限 0x7f バイト) / fa220 ヘッダ代入列とタイル生成ループを実要素化し next/row を保持 / fa6c0 失敗経路で state=0 / fb3a0 シグナル条件を関数内管理フラグ基準に。

## reatk-a 群 (step2-scratch-reatk-b1-7e0000a) — 11行完了
1510: step を f64 経由化 (判別ケース turn_speed=259, dt=0.008 で f32 連鎖と分離することを実測確認) / 25c0: 3リテラルの式を f64 経由化 / 2bb0: t.x 第1項を f64 積化 / 4e10: fMin と step 引数を f64 化 / 5680: A5680 に m1c/ma0 を追加し zero_vec 継ぎ目で正典順に代入 / 6340: limit の sqrt を両分岐とも f64 化 / eb1b0: listSize 書込を無条件化 (None 時は 0) / ef4a0: *t * -1000.0 を f64 化 (判別ケース text=-4000000.25 で f32 積と分離) / f0610: stamp (unk14) を float 時刻継ぎ目の値に変更 (型も f32 化) / f0c70: 空レコードでも再計算分岐を通し 300.0f の cell_query を明示要素化 / fbff0: フォールバック距離の sqrt を f64 化。
注記: 25c0・2bb0・4e10・6340・fbff0 の単一乗算/平方根は、f32→f64 昇格後の再丸め差を探索範囲 (最大200万件+全数探索の一部) で分離できなかったため、テストは f64 式との一致で担保 (数値判別ケースがあるのは 1510 と ef4a0)。

## reatk-b 群 (step2-scratch-reatk-b1-7e0000b) — 2行完了
1aa0: rotate_max のみ f64 経由化、閾値 DEG は f32 のまま (判別ケースは 1510 と同じ値で log の heading 文字列で分離) / 8950: angle 乗算と Cos 引数を f64 化。

## cparent 群 (vm-drafts/cparent, rest.rs) — 2行完了・ローカルコミット 469b826 (push なし)
ebf60: destroy_dialogue に globals 引数を追加し is_1c4/is_1e0 が真のとき対応グローバルを false にクリアする代入要素を追加 / efda0: make_sandbox の戻りに flags 配列 [0x80; 6] を追加。正典 (f3m_007efda0) で flags は unsigned char[6]、memset(flags, 0x80, sizeof(flags)) を自己確認 — VV-77 の記述どおり 0x80 はフィル値でサイズは 6 バイト。下書きコメントのサイズ記述も訂正。

## 最終テスト結果 (実ログ: ~/workspace/openfallout3/vv-86/cargo-test.log)
全クレートで cargo test 全緑 (0 failed):
- b117: 36件 (既存20+6, vv86 10)
- reatk: 80件 (既存19+15+7, vv86 39)
- reatk-a: 50件 (既存39, vv86 11)
- reatk-b: 60件 (既存58, vv86 2)
- cparent fo3_esm --lib: 419件 (vv86 2件含む)
合計 645件合格。専用 CARGO_TARGET_DIR は全て削除済。

## 完了サマリ
67/67 行すべて修正完了。内訳: b117 10 / reatk 42 / reatk-a 11 / reatk-b 2 / cparent 2。
仕様と異なる判断をした箇所: 007f3370 は正典本文で m94/m98 も同じ読み取り関数名だったが VV-77 の同定 (先頭3件のみ逆転) に従った (b117 節に記録)。007ee1f0 は VV-77 のフォーム参照解決の同定に従い解決継ぎ目化した。
変更ファイル一覧 (git 管理外スクラッチはその場編集):
- b117/crate: src/m1_small.rs, m2_small.rs, m3_mid.rs, m4_mid.rs, m5_large.rs, m6_more.rs, tests/vv86_tests.rs (新規)
- reatk/crate: src/lib.rs (Stream::write 溢れ修正), m01.rs〜m11.rs, tests/trace_expectations.rs, tests/trace_expectations2.rs (呼び出し側更新), tests/vv86_tests.rs (新規)
- reatk-a/crate: src/m01.rs, m02.rs, m03.rs, m05.rs, m08.rs, m09.rs, m10.rs, m11.rs, m12.rs, tests/vv86_tests.rs (新規)
- reatk-b/crate: src/b02.rs, b03.rs, tests/vv86_tests.rs (新規)
- vm-drafts/cparent: crates/fo3_esm/src/rest.rs (コミット 469b826)
注: 各スクラッチには vm-drafts 側のミラー複製も存在するが、classification.tsv の所在列 (スクラッチ側) が正のためそちらを編集した。ミラーへの反映は統合レーンの事項。
