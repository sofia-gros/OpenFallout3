# S2-VV-111 STATUS — f3blk_00640000_o2.cpp 不一致10行の修正

- 開始: 2026-12-08 04:00 JST / 完了: 2026-12-08 (同日)
- 仕様出典: vv-110/classification.tsv + S2-VV-110-STATUS.md
- 自己確認: 対象10行すべてを正典本文 (f3_decomp/src/f3staging/f3blk_00640000_o2.cpp) と vv-110/canon/*.txt で再読した。追加で部分行列生成 (0x00640000: dest[i][j]=src[order[i]][order[j]]) と角度関数 (0x00645870) の本文も確認。if の範囲と switch の fallthrough は文単位で確認 (00648500 の emotion switch は case 1,2,0,3 全て break、fallthrough なし)。
- 編集先: vm-drafts/BASE (hacking.rs / lockpick.rs / lib.rs / fo3_viewer/src/ui/lockpick.rs 呼び出し側) と p12hud-src (hud/state.rs / hud/markers.rs)。PC 側ツリー・凍結ペイロードには触っていない。
- コミット: BASE クローンに 4fc54a7 (push なし)。p12hud-src は git 管理外のためコミットなし。

## 仕様と正典の食い違い (正典を優先した点)
- 00642440 単語数の計算精度: VV-110 は「正典は float 計算」としたが、f32 では science=90,A=0 が 7 になり、従来の float10 前提 (conv の f64 丸め) と golden の境界行 (6) に反する。f64 (float10 相当) 演算 + (unsigned) ラップ + >20 クランプのみで、判別ケース science=150,A=0 → 20 と golden 全行の両方に一致することを確認して f64 を採用した。
- golden_formulas.tsv の word_count 行は旧モデル (0..20 クランプ、「埋まらなければ 0 へ退化」) で生成されていたため、正典形で再生成した (golden_gen.py も正典形へ更新)。ラップの結果として science=120,A=50 → 0 (ラップがちょうど 0 に着地)、science=120,A=75 → 20。

## 未確定値 (捏造せず seam 供給・未証明と記録)
- 00642440: divisor==0 の ratio (バイナリ double 定数) と入力間隔の基準値 (従来仮定 1000.0) → WordCountSeams (既定 0.5 / 1000.0、未証明)。
- 00648500: emotion 既定アイコン文字列 → EmotionIcons seam (供給側が渡す)。
- 0065aef0: double 定数群 (デッドゾーン/除数/冪/倍率、区間の基準・幅・倍率、外側倍率、区間幅係数) → PickMoveSeams (既定値は仮置き、未証明)。
- 0065b860: 設定値ペアと書式文字列は BandSetup / ラベル化で供給 (書式は "%d" 相当として数値文字列化、未確定)。
- 0065be50: 必要スキル表 (バイナリ値) → LockMenuTables seam (既定は従来対応付けのバンド最大レベル、未証明)。スキル名文字列・ゲート書式も seam。
- 0065c280: 拘束ドレイン除数 (float 設定への参照) は seam 供給 (set_break_divisor)。**未確定・未証明**。従来の fPickBreakSecs スナップショット (当て推量) は廃棄し、供給が無い間はドレインしない。
- 0064bfd0: heading 正規化の周期/位相、角度関数の定数群、フェード開始係数、目標上限の加算値 → seam (normalize_heading / BearingSeams / CompassStyle)。近距離フェード計算 (別行の手続き) は CompassAlpha::NearFade として委ね先を明示。

## 行単位の結果
- 006404e0: 修正済み。attempts_for_matrix (distinct-count 最小値、0xff/<=2 早期 return、distinct==lowest 行×全列の添字群→部分行列再帰、best=列最大/q=行最小、q<=2 早期 return)。max(4,·) は select_words (呼出側) へ移設。メモ化・予算打ち切りは廃棄。
- 006407d0: 修正済み。bracket_trick はダッド除去のみ (回復分岐を分離)。wordCount 全体から正解一致の間再抽選、位置→行/列換算 (12 減算・行4始まり)、20バイト行 text の pos+7 から '.' 上書き (pos>=12 打ち切り)、次行継続 (存在+継続フラグ+k<wordLength、text[7] から)、positions 左シフト+末尾 0x198、リスト除去・件数減。
- 00640d70: 修正済み。parse_dictionary は行単位 (先頭 0 バイト行を除外、候補は strlen==wordLength)。select_words は試行前3回・各試行1回・終了後4回のシャッフル (並べ替えアルゴリズム自体は未分解のため Fisher-Yates を seam と明記)、逐次代入の受入判定、最終枠 similarity>=8 規則 (hist 8要素)、100ms 時間窓リトライ (ahead/qty 進行、qty>count/2 打ち切り、強制埋め禁止)、パスワード一様抽選、likeness 行列 (対角 0xff)、dimension=max(4,再帰)、capacity=dimension を返す。
- 00642440: 修正済み。build_hacking_menu + HackingMenuHost trait で生成シーケンス全体 (旧メニュー破棄→色切替→種別/8タイル検査→不透明度条件 6006.0/102.0→ラベル→検査==2 特殊分岐→単語長上限12・入力バインド・スキル書換え seam・単語数・単語選択・ラベル対・入力間隔・初期化オブジェクト13個 (刻み {0,2,4,6,7,9,10,11,12,13,14,15,17}、フラグ {0,1,0,1,1,0,0,0,0,0,0,0,1})→refresh→仕上げ)。word_count は下限クランプなし。input_char_ms は rate>0 のみ Some、下限1。
- 00648500: 修正済み (p12hud state.rs)。MessageQueue::push_message: text なし=false、emotion switch (1,2,0,3)、sound 保持、0x104 バッファ切り詰め、空キュー時は即時表示+音再生を PushOutcome で返し、末尾同文は捨てても戻り値 true。従来の push は互換ラッパとして残置。
- 0064bfd0: 修正済み (p12hud state.rs / markers.rs)。linear_map による 0..2*width ピクセル写像、種別ごとのフェード/距離/可視分岐 (ランドマーク: mapped>fadeStart でフェード、距離<10000 で近距離委ね / 目標: 末尾順は呼び出し側、角度クランプ、mapped 上限 fadeStart+加算値 / カスタム: z 強制は呼び出し側、窓外非表示 / アクター: mapped+2.0)。heading 正規化は切り捨て癖ごと再現。発見判定は markers 側でマーカーごと radius 二乗・表示/発見の2フラグ・対象外フラグ (bit11)・範囲設定の int 二乗で実装。角度は bearing_angle (角度関数の形、定数は seam)。
- 0065aef0: 修正済み。pick_move: パッド (デッドゾーン→除算→冪→倍率) / 非パッド (カウント x フレーム倍率/除数) の delta、%100 巻き音条件 (クランプ前の剰余で判定)、NaN を含むクランプ順序、区間走査 (最小 range) と外側 ratio の2式、色コピー元も分岐どおり。LockpickSession::move_pick が停止角を保持。
- 0065b860: 修正済み。setup_sweet_spot: fraction と2ペア補間 (int 切り捨て)、ラベル化、centre=value_b+value_a/2、甘い位置=幅x(rand_u32 x 2^-32 の float 化) を [centre, 幅-centre] にクランプ、区間タイル6個 (range は value_b/-5 の int 除算進行、段 6→1、kind=i+16、色は初回純緑→赤へ i/5.0 補間 x255)。
- 0065be50: 修正済み。open_lock_menu + LockMenuHost trait: レベル出所の分離 (参照ありはバンド変換、なしは引数そのまま) と 0..4 クランプ、ゲートは参照ありの場合のみ、既存削除→XML 読込/種別確認→16タイル検査 (欠けたら破棄せず失敗)→不透明度条件→ラベル群 (スキルラベルは "%s [%d" + "%]" 合成)→タイル[1] 値→非 ENGLISH 差し替え→初期化2手続き→仕上げの順序。
- 0065c280: 修正済み。LockpickSession::update を tick 差分 (ms) 化し、状態番号を正典どおり 0..6 に再構成。アナログ軸 (8689.0 デッドゾーン、-軸/32767.0)、回転は min(角度+tick差分x90xアナログ/1000, 停止角)、位置調整時は 90度/秒減衰+0下限 (即リセット廃棄)、30/60 閾値音 (上下両方向)、解錠時は経験値授与・犯罪処理を unlock_side_effects フラグで返す。除数は seam (上記)。

## 命名監査
- 今回触った範囲 (hacking.rs / lockpick.rs / hud/state.rs / hud/markers.rs) のコメントから逆コンパイル由来識別子 (FUN_/DAT_) を全て除去した (grep で 0 件を確認)。lib.rs / gamepad.rs / conv.rs の残存は今回の対象範囲外のため未変更 (VV-110 の指摘どおり別途対応が望ましい)。

## テスト (実ログ裏付け)
- fo3_ui (BASE、flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、cargo test --offline): 単体 459 passed / 0 failed、golden_formulas 1 passed、golden_real_data 2 passed (実データ無しでスキップ含む)、doctest 等 0。判別テスト: word_count(150, 0)=20 (旧形では 0)、word_count(90, 0)=6 (f32 形では 7)、bracket_trick の再抽選/シフト/次行継続、select_words の強制埋めなし、open_menu_gate_only_with_ref (参照なしはゲートなし)、release_decays_cylinder_gradually (即リセットでないこと) 等を新規追加し全て通過。
- fo3_viewer (p12hud): p12hud-src はワークスペースルートを持たないスナップショットのため、vv-111/hudws に複製してルートを補い実行 (対象外ファイル app/init.rs と wait_menu.rs にスナップショット自体の既存不整合 E0382/E0609 があり、スクラッチ側でのみ最小補正して実行。p12hud-src 本体は無変更)。hud 絞り込み 19 passed / 0 failed (新規 push_message_canon_rules / compass_place_pixel_mapping / discovery_uses_per_marker_radius_and_skip を含む)、全体 64 passed / 0 failed。
- BASE 側 fo3_viewer は Cargo.lock の getrandom 0.4.4 がオフラインキャッシュに無く (0.4.3 まで) ビルド不可 = 既存の環境制約 (コード起因ではない)。ui/lockpick.rs の変更は rustfmt パース確認済みで、API は fo3_ui の実テストで検証済みの形に合わせた。**BASE fo3_viewer のコンパイルは未実測**。
- FULLTEST はオーナー停止指示のため未実行。専用 target dir と hudws スクラッチは終了後に削除済み。
