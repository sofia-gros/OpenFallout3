# S2-REATK-D1 STATUS (vtable model + pilot) — 完了

完了: 2026-12-06 18:45 JST / VM側のみ / PCアクセスなし

## 経路 (フォールバック適用)
clone (vm-drafts/reatk-d1, branch reatk-d1-vtable, identity設定済み) の exec 結果に実行リスク通知が付いたため、フォールバック条項によりクローン内では作業せず独立 scratch クレートで完成させた。成果物は step2-scratch-reatk-d1/ (VTABLE-MODEL.md, PLACEMENT.md, MAPPING.md, crate/, extract_vtable.py, vtables_raw.json, check.log, test.log)。コミットはフォールバック経路のため無し (配置は PLACEMENT.md の指示で統合時)。

## 選んだモデルと既存流儀との整合
既存流儀3点 (1) vtable ワードを `pub vtable: usize` で保持し own/base アドレス定数を持つ (2) 未確定の相手は関数ポインタ型/closure/trait の named seam で分離し計算順序は本体側に保持 (3) trait seam のみで adapter を作らない (B120型) — をそのまま土台に、`VtableLayout { address, rtti_name, slots }` の定数表＋ `slot_target` / `byte_offset_target` の2ディスパッチ関数に集約。VTABLE-MODEL.md に確定手順 (ctor/dtor書き込み→COL→型名→スロット列読み、バイナリ優先、台帳アドレス不信) を明記。

## レイアウト確定クラス (バイナリ実証拠)
AIタスクデータ6クラス、各7スロット、RTTI名まで確定: DetectionTaskData (00e138cc), AnimationTaskData (00e138ec), PackageUpdateTaskData (00e1390c), ActorUpdateTaskData (00e1392c), MovementTaskData (00e1394c), ActorsScriptTaskData (00e1396c)。スロット1〜3は全クラス共通、スロット0はクラス固有の破棄関数。0x20間隔からの「8スロット」推測は実読みで棄却 (7スロット+次クラスCOLワード)。
確定できなかった: Actor本体の vtable アドレス (コンストラクタ書き込みが証拠範囲に無し)、スロット1/3の本体の意味 (アドレスのみ確定、named seam対象)。

## パイロット着地 (5行, 全て D/B125)
00725520 (PackageUpdate スロット6), 00724ed0 (ActorsScript スロット5), 00724e90 (ActorUpdate スロット5), 00724e50 (Animation スロット5, オフセット0x100/0x268), 00724f10 (Movement スロット5, オフセット0x348)。
保留継続3行 (同ファミリー): 00724d00 (反復子型未同定), 00725180・00726210 (長大トレースで要素照合未完) — MAPPING.md に記録。

## テスト実測 (ログ行根拠)
flock 1回目: check/test とも失敗 (型の Debug/PartialEq 欠落3件) → 一括修正し再取得1回で check_exit=0 / test_exit=0。test.log の `^test .* ok$` 行数 = 19行、`test result: ok. 19 passed; 0 failed`。flock所要: 1回目26秒 (待ち含む)、2回目1秒。プライベート target は使用後削除済み。命名grep (FUN_/DAT_/Cls_/GlobalObjectO2, 大小無区別) は自分の .rs で 0件。

## 解放見込み (関与=上限の明記)
- カテゴリDの vtable 関与は 824行 (全体の76%) が上限値。bundle別内訳 (理由文再集計820行): B125:256, B130:216, B113:147, B128:65, B126:57, その他:79。
- 本ファミリー実績: 保留スロット8行中5行がモデル適用のみで着地 (残り3行はレイアウトでなくトレース側の不足)。クラス単位でレイアウトが確定するごとに、そのクラスのスロット関数行と、そのクラスへディスパッチする呼ぶ側行が解放候補になるが、呼ぶ側は他系統との複合保留が多いため、824行全てが解放されるわけではない (上限として扱うこと)。
