# S2-WV-B17 STATUS — WV-B06 lane, wave-B-17 (canon f3blk_00740000_o2.cpp): COMPLETE

## 実測件数
- 候補: 273 行 (step2-scratch-recount/wave-B-17.tsv)
- 既着地: 127 行 — S2-NEXTWAVE-B112 (classification.json: IMPL 111 + PARTIAL 16、
  FIN 05f3b64/64ea2fb で vm-drafts/b112 に着地済み)。
  dx1 系レーンの MAPPING 言及はシーム参照であり着地ではないことを本文確認済み。
- 確定対象: 146 行 (B112 の HOLD 140 + HELD印 1 + B112対象外 5)
  → step2-scratch-wv-b17/targets.tsv
- 正典本文: 146件全件を namespace/定義ブロック単位で回収
  → step2-scratch-wv-b17/bodies2/<va>.cpp
  本体サイズ分布: ≤60行 45 / 61-120行 33 / 121-250行 19 / 251-600行 22 / >600行 27

## 下書き着地: 11 行 (テスト14件)
| VA | 下書き関数 (fo3_gamebryo_core::wv_b17) |
|---|---|
| 007561e0 | IndexedArray::value_at |
| 00754dc0 | ForwardingOwner::forward_refresh |
| 00756610 | SlotOwner::slot_value_or_zero |
| 0074a010 | NibblePacked::nibble_field ((flags>>9)&15) |
| 0074a020 | WidePacked::wide_field ((packed>>13)&0x3fff) |
| 00752230 | SelfReleasing::initialise_and_maybe_release (初期化→flags&1 で解放→自身を返す) |
| 00756470 | ActionOwner::reset_action (条件付き通知→index=127→ベクトル scale 0→active=0→大域ベクトル代入) |
| 007433b0 | GrowableArray::append_slot (空き無し時: 0→4確保 / >0x400 は +0x400 / 他は2倍) |
| 007522f0 | SaveEntry::save (form書き→参照解決 id→id/word/6バイト書き順) |
| 007523c0 | SaveEntry::load (form読み→id読み→-1でなければ解決→word/6バイト読み順) |
| 00751d00 | SweepOwner::remove_by_key (2スロット解放→リストA再走査除去→単体クリア→リストB除去) |

## named hold: 135 行
- 理由: 本体がアクタープロセス/パッケージ実行/セーブ直列化等の未モデル化
  サブシステムに跨る多シーム状態機械で、本波の範囲ではトレースを偽装なく
  再現できない。行別リスト (本体行数つき) は step2-scratch-wv-b17/holds.md。
  正典本文は bodies2/ に全件回収済みで後続レーンが直接着手可能。
  (B112 の保留理由だった「台帳トレースの喪失性要約」は、正典本文回収により
  本波で解消済み——残る障壁はサブシステムのモデル化規模のみ。)

## FIN配置
- クローン: vm-drafts/wv-b17 (branch wv-b17)
  - 36cb1b6 配置 (本体はスクラッチとバイト同一を cmp で確認、テストモジュール
    宣言行追加とテスト use 行調整のみ)
  - b4f4b99 調整 (save/load の E0502 借用エラー一括修正: シーム解決を
    ストリーム書き込みの前に移動——ストリーム上の書き順は正典どおり不変)

## スコープテスト
- 初回: コンパイルエラー 3件 (全て save/load の E0502) で 0 件実行——失敗として記録。
  一括修正後にまとめて1回だけ再実行。
- 再実行: `cargo test -p fo3_gamebryo_core` (flock 取得、CARGO_BUILD_JOBS=2、
  private target は scratch 配下) → **1027 passed / 0 failed**
  (うち本レーン 14 件)。private target 削除済み、クローン clean 確認済み。
- 命名 grep (逆コンパイル由来識別子): 配置先で 0 件。FULLTEST は回していない。
