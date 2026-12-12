# VV-242 修正 STATUS — 最終
対象: f3blk_004e0000_o2.cpp 行 004e5c20 (normalize_quat) の NaN 伝播差異1件のみ
土台: VV-210 最終形 (~/workspace/openfallout3/vv-210/crate、無編集を維持)
成果物: ~/workspace/openfallout3/vv-242/crate (全ファイル書き起こし、ツリー複写なし)

## 基礎確認 (自ら実施)
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe)
- 正典 004e5c20 を自ら読了: len = y*y + x*x + z*z + w*w、inv = (len != 0.0) ? (float)(1.0/sqrt(len)) : 0.0f、全成分へ乗算。C++ 意味論では len=NaN のとき len != 0.0 が真となり sqrt 経路へ進む。

## バイナリ裏付け (自ら objdump)
- (1) 分岐構造: 0x4e5c4b で len を再ロードし 0 と fucom (0x4e5c4f)、fnstsw → test ah,0x44 → jnp 0x4e5c6f。
  - len==0 (C3=1,C2=0): ah&0x44=0x40 (奇数パリティ→PF=0) → jnp 成立 → 0x4e5c6f の inv=0 経路。
  - len=NaN unordered (C3=1,C2=1): ah&0x44=0x44 (偶数パリティ→PF=1) → jnp 不成立 → sqrt 経路 (0x4e5c5a) へ落下。
  - len>0: ah&0x44=0 → PF=1 → sqrt 経路。
  - すなわち inv=0 は len==0 のときだけ。最終形の対応: quat_len_squared が NaN を返し、normalize_quat の `len != 0.0` は NaN に対して真 → sqrt 経路。分岐対応 ✓
- (2) sqrt 経路の trace: 呼出先 0xbff9a0 → ヘルパ 0xbff9bd 内 0xbff9dc の fsqrt が実体 (自ら確認)。sqrt(NaN)=NaN → fstps 0x4e5c61 で f32 格納 (NaN のまま) → 再ロード → fld1/fdivrp (0x4e5c69/6b) で 1/NaN=NaN → fstps 0x4e5c71 に inv=NaN を格納 → 各成分 fmul NaN = NaN。
  - 最終形: root=(NaN as f64).sqrt() as f32 = NaN、1.0f32/NaN = NaN、各成分 *= NaN = NaN (0 や Inf の成分でも NaN)。trace 等価 ✓ (NaN のビットパターン自体は assert 対象にせず is_nan で判定)

## 修正内容 (NaN 伝播の分岐のみ)
- `src/math.rs` の `quat_len_squared` 冒頭にガードを追加: 入力成分のいずれかが NaN なら `f32::NAN` を返す。それにより normalize_quat は sqrt 経路へ進み inv=NaN となり全成分 NaN でバイナリと一致する。
- RA-215 の修正指示どおりの方法を採用 (バイナリ裏付けで妥当と判断)。Inf 単独は変更なし (従来どおり飽和→inv=0 で一致済み)。
- 変更禁止の遵守: 004fe240 (m08.rs) は無変更、有限値計算 (x87.rs の mul/add/to_f32、sqrt・逆数の二重丸め処理) は無変更。土台との diff は math.rs のガード+説明コメントのみであることを diff で実測確認 (他ファイルは全てバイト同一、xcheck 転記時の1桁ミスは diff 照合で検出・修正済み)。

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み)
- 修正形 (vv-242/crate、ログ: vv-242/test-main.log): 全 10 件合格
  - nan_propagation 3 件 (新規): positive_nan / negative_nan / inf_and_nan_mix — 全て ok
  - t210 6 件: 全て ok (既存維持)
  - xcheck 1 件 (200 ケース): ok (既存維持)
  - lib 単体 0 件・doc 0 件
- 旧形での弁別 (vv-242/old-form-crate = 修正前 math.rs をスクラッチ側で再現、ログ: vv-242/test-old-form.log): NaN テスト 3 件全て FAILED (失敗点は「len must be NaN」で、旧形の len が Inf になることと整合)。弁別成立 ✓
- mutant はスクラッチ側 (old-form-crate) のみで実施し、成果物ツリーには適用していない。

## その他
- hold: なし。本差異1件で完結し、未確定事項は残っていない。
- 台帳フリップなし、PC 不使用、鍵素材不接触。再照合は別 RA レーンの担当。
