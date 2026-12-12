# S2-VV-208 STATUS — 004e3dc0 (f3blk_004e0000_o2.cpp) 修正レーン (VV-201 後継)

- 開始: 2026-12-08 16:10 JST / 完了: 2026-12-08 16:36 JST
- 手法: 下書きツリーは丸ごとコピーしなかった。下書き (m06.rs::add_to_cell とテスト) は読み取りのみ。後継クレート ~/workspace/openfallout3/vv-208/crate のファイルは全て自分で書き起こした。実行リスクによる停止は発生しなかった。
- 事前承認: プロジェクト自身のコードの編集・ビルド・テストはオーナー 2026-11-26 事前承認済み (レーン指示に明記)。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。
- 段階: [x] バイナリmd5確認 [x] 正典読解 [x] 下書き読解 [x] 差異の個別裏付け [x] 修正書き起こし [x] テスト+mutant [x] target削除

## 自分で実施した裏付け
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe を md5sum)
- 正典本文: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行 26381–27296 (916行、プリアンブル含む) を直接読解。VV-201 の差異 D1–D4 は全て本文で再確認できた。
- 書式文字列: .rdata fileoff 0x9cc448 の実バイト列が正典文字列と完全一致 ✓ (自分でデコード)
- "Portal Shared Geometry": .rdata fileoff 0x9cc42c ✓
- フェード開始値: .data fileoff 0xb4dc44 = LE 9a99993f = f32 1.2 ✓
- 割当サイズ: 正典構造体レイアウト末尾から導出 — ClassEC 0xEC / SmallRef 0x10 / ObjC4 0xC4 / ClassFC 0xFC ✓

## 修正内容 (後継クレート: src/types.rs, src/host.rs, src/logic.rs)
- D1 (snapshot 化の解消): 全ての宣言のみ/仮想/外部呼出を Host seam として正典位置で呼ぶ形に復元。Get3D (TLS 判定込み)、IsFlag40 相手のサブオブジェクト取得、GetWorld、IsInterior/IsFlag2 (inline 定義は実体計算)、v100/v224/v1f4、portal/prim/plane 取得群、player 取得、fade 判定群など。inline 定義済みの計算 (IsFlag40、IsFlag4000、CountsMatch、AddValueToHead、リスト挿入、フェードパラメータ適用) は types.rs に実体実装し、呼出回数の概念自体が無い形にした。
- D2 (呼出回数の復元): サブオブジェクト取得=2回 (通知用と flag28 格納用を別々に取得し順序も固定) / G54 の portal 再取得で計2回・v1f4 2回 (multi 用と shape 用) / check_a (24ee0 相当) は 0x1e 分岐で落ちると次分岐で再評価 (最大2回) / ジオメトリノード取得=2回 / player 取得は index0=3回・index1=2回 / GetWorld と別呼出の再取得は別 seam で分離。
- D3 (無ガード再現): G54 作成経路の prim、G54 の portal→shape チェーン、G58 の prim、G58 フォールバックの他参照取得、非player のシーンオブジェクト取得は expect で無ガード化 (None = 正典の null クラッシュに対応する panic)。テストで should_panic を確認。
- D4 (値・引数・格納の復元): water 警告に実引数 (refID, cellID, セル名) と実書式文字列を保持 / フェード格納群 (fade_start=1.2, unkCE=0, unkCF=0, unkD0=1) と ノード側 (flags30|=0x4000, unkB4=unkB8=1.0, fade適用 1.0f) / else 側 fade 初期化に (unkAC 値, fade) 引数 / ノード格納 (flags30|=0x8000, unkC4=6) / G58 の dest 格納を添字別 (0→unkFC相当, 1→unk100相当) に分離し、リストは head 挿入+count++ の実体で実装 / G50 の Pt2 = (center.x, center.z) / 割当サイズ 0xEC・0x10・0xC4・0xFC を alloc seam の引数として保持。
- D5: 分岐チェーン順序・短絡順序は正典どおりに保存 (変更なし)。

## テスト実測 (flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、終了後削除)
- 修正形: cargo test = 20 passed / 0 failed (実ログ確認)
- mutant (自クレート内の小規模書換→対象テスト失敗→復元):
  - M1 フェード開始値 1.2→1.0: fade_branch_stores_values FAILED ✓
  - M2 Pt2 第2成分 z→y: g50_size_uses_center_z_and_alloc_fc FAILED ✓
  - M3 サブオブジェクト2回目取得を再利用に変更: flag40_sub_obj_fetched_twice_in_order FAILED ✓
  - M4 リスト挿入を head→tail に変更: g58_link_stores_dest_and_head_inserts FAILED ✓
  - 復元後の全件再実行: 20 passed / 0 failed ✓

## hold (正直に一致させられない部分)
- ジオメトリノードの名前引きに使う名前グローバル (正典の DAT_0116d6e0) は .data の未初期化領域で実行時初期化のため、静的デコード不能 (VV-201 の記録と同じ)。seam 側が名前を担う形にし、文字列値そのものは hold とする。
- seam の向こう側 (実関数の内部) は本関数の範囲外のため未照合。再照合は別 RA レーンの担当。
