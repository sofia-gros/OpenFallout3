# S2-VV-110 STATUS — f3blk_00640000_o2.cpp 一次照合

- 開始: 2026-12-08 03:53 JST
- 対象確定 (台帳 ledger-G012/G015 を自分で再集計): 全262行 / 合格64 / 現代化層9 (除外) / 対象189行 (未実装179 + 中身違い10)
- 下書き所在の検証方法: vm-drafts/BASE (最新・hacking.rs の md5 が全クローン中唯一) と p12hud-src (branch-p12-hud 相当) の全クレートを対象VAで grep。vm-drafts 全クローンの lockpick.rs は全て同一 md5、hacking.rs は BASE 以外全て同一 md5 (旧版) を確認。reatk-b1 系に 640000 ブロックの下書きクローンは存在しない。
- 結果: 一致 0 / 不一致 10 / 保留 0 / 下書きなし 179
- 出力: vv-110/classification.tsv (189行)、正典ブロック抽出 vv-110/canon/*.txt
- テスト: 分類根拠にしないため未実行 (未実測)
- 命名監査: 移植コードのコメント中に逆コンパイル由来識別子 FUN_006xxxxx の残存を確認。該当: vm-drafts/BASE/crates/fo3_ui/src/hacking.rs (FUN_00642440, FUN_00640d70, FUN_006404e0, FUN_0063f7b0 等、6,7,10,63,119,215,361,430行)、lockpick.rs (FUN_0065be50, FUN_0065b860, FUN_0065aef0, FUN_0065c280、5,7,8,50,193行)、lib.rs (11〜16行)、gamepad.rs (29行 FUN_0065c280)、conv.rs (FUN_00642440)、p12hud-src/crates/fo3_viewer/src/hud/state.rs (10,282行 FUN_0064bfd0)、markers.rs (20行 FUN_0064bfd0)。関数名自体は意味名で問題なし。コメント内の FUN_ 参照は命名規則上、除去または意味名への置換が望ましい旨を指摘する。
- 補足: 00642440 の DAT_00db8c48 (=1000.0 と下書きが仮定) と 00648500 の emotion 既定アイコン文字列、0065aef0 の double 定数群は本レーンではバイナリ値まで確定していない (不一致判定自体は他の要素で確定)。0065c280 の拘束ドレイン除数も同様に未確定として修正仕様に明記した。
