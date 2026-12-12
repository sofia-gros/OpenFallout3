# S2-VV-147 状態

対象: f3blk_00600000_o2.cpp の MISMATCH 3行（型・精度）
作業コピー: ~/workspace/openfallout3/vv-147/（wv-b09-crate = step2-scratch-wv-b09/crate のコピー、reatk-d-crate = step2-scratch-reatk-b1-600000d/crate のコピー）
バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（実測一致）
逆アセンブル証拠: ~/workspace/openfallout3/vv-147-evidence/disasm-*.txt

## 自分で確定した証拠（正典テキスト＋バイナリ命令幅・格納幅）

### 1. 00606fa0 release_owned_data（wv-b09 misc_small.rs）
- 正典 L14393-14401: `long count` への `InterlockedDecrement(volatile long*)`。long は 32bit。
- バイナリ 0x606fa6-0x606fae: data+0x14 の ref、先頭 vtable の次 +4 = count のアドレスを push し `call *0xd9b064`。IAT スロット 0xd9b064 は InterlockedDecrement（import 名テーブル 0xb444ba、ordinal 552）を指す。オペランドは 32bit long*。
- 格納点: InterlockedDecrement 内部の 32bit 減算のみ。戻り値 0 で Destroy。
- 結論: 下書き CountedRef.references: i64 は幅過大。i32 + wrapping_sub(1) が正（InterlockedDecrement は 2^32 剰余でラップ）。

### 2. 0061a9e0 cached_ratio（wv-b09 counters_aspect.rs）
- 正典 L7828-7833: `static float = (float)provider()/DAT_00f4cc50(int)`。同ファイル内 provider 宣言は double と書くが、provider 自身の正典（L14149-14156）は float 戻り。**バイナリが勝つ**（下記）。
- バイナリ: 0x61aa1c call provider → 0x61aa21 `fstps 0x4(%esp)`（**32bit 格納**＝戻り値は float）→ 0x61aa25 flds → 0x61aa29 `fidivl 0xf4cc50`（int32 ロード＋整数除算）→ 0x61aa2f `fstps 0x1075af8`（static へ 32bit 格納）。初期化ガードは 0x1075afc の bit0（static 一度だけ＝下書きの cache モデルと一致）。
- provider 本体 0x61e2a0 も全格納 fstps（float）で float 戻りを裏付け。定数: .rdata VA 0xe03440（fileoff 0xa01e40, LE 0000000000009440）= double 1280.0、VA 0xe03784（fileoff 0xa02184, LE 00007044）= float 960.0。
- 結論: provider 戻り値 f32、除算は f32 除算（除数は int→float 変換）。下書きの f64 provider＋f64 除算＋最後に cast は不一致。

### 3. 0061fef0 SceneMaker::create_graph（reatk-d big_b.rs）
- 正典 L35101-: NiFrustum は float×6＋bool。aspect は float フィールド。
- バイナリ格納点（全て 32bit 格納）:
  - aspect: 0x620040 fdivrp（width/height, fildl 由来）→ 0x620048 fstps（一時 float）→ 0x62004c flds → 0x620050 fdivl 0xdc13b8 → 0x620056 fstps [ebp+0x4d0]（aspect フィールド float）。除数定数: .rdata VA 0xdc13b8（fileoff 0x9bfdb8, LE 000000605555f53f）= double 1.3333333730697632 = (double)(4.0f/3.0f)。下書きの aspect 計算はこの形と一致（変更しない）。
  - frustum: right = 0x62006b flds aspect → 0x620076 fmull 0xe03440（double 1280.0）→ 0x62007d fstps（right は float 格納）。top: flds 0xe03784（float 960.0）→ fstps。far: flds 0xdc27f8（.rdata VA, fileoff 0x9c11f8, LE 00401c46 = float 10000.0）→ fstps。left/bottom/near は fldz の fsts/fstps。
  - translate: 0x6200a8 flds right → fchs → fldl 0xdb7de8（.rdata VA, fileoff 0x9b67e8, LE 000000000000e03f = double 0.5）→ fmul → 0x6200c6 fstps（x は float 格納）。z も top に対して同形で fstps。y は 0.0f。書込先は camera+0x58/0x5c/0x60（float×3）。
- 結論: Frustum 全フィールド f32、right は「f64 で乗算→f32 格納」、translate は (f32,f32,f32) で各成分「f64 で計算→f32 格納」。下書きの f64 保持は不一致。

## 進捗
- [x] 正典・バイナリで3行とも差異を確定
- [x] 修正実装（3件、下記）
- [x] 境界テスト追加＋VM 実測（全緑、target 削除済み）

## 修正内容
1. 00606fa0（wv-b09-crate/src/misc_small.rs）: CountedRef.references を i64→i32、release() を wrapping_sub(1) に（32bit ラップを再現）。release_record_objects（別行・PASS）も同じ CountedRef.release() を共有するが、その計算トレース（減算→0判定）は通常値域で不変。
2. 0061a9e0（wv-b09-crate/src/counters_aspect.rs）: cached_ratio の provider を FnMut() -> f32 に変更し、除算を provider() / frame_height as f32（float 除算）に変更。doc コメントも float 経路に修正。
3. 0061fef0（reatk-d-crate/src/big_b.rs）: Frustum 全フィールド f64→f32、right = (aspect as f64 * 1280.0) as f32（double 乗算→float 格納）、camera_translate を (f32,f32,f32) とし各成分 (… as f64 * 0.5) as f32。aspect 計算自体は正典・バイナリと一致済みのため不変。
差分範囲: 上記3ファイル＋テスト1ファイル（tests_b.rs）のみ（diff -rq で確認）。追加行に逆コンパイラ由来識別子なし（grep 0件）。

## 境界テスト（新規3件、いずれも実測 ok）
- misc_small::release_wraps_at_32_bits: i32::MIN→i32::MAX にラップし destroy なし、0→-1 で destroy なし。
- counters_aspect::cached_ratio_uses_float_path: provider の double 値 2955.971598289019 が float 格納で 2955.9716796875 になり、/100f32 の bits が 0x41ec7a4d（double 経路の 0x41ec7a4c と 1ulp 差）になることを assert。
- tests_b::scene_1920x1080_right_stored_as_float: right の bits 0x44d55554、double 積そのものとは不一致、translate x の bits 0xc4555554。

## テスト実測（VM、flock 直列化・CARGO_BUILD_JOBS=2・専用 target、削除済み）
- wv-b09-crate: 21 passed / 0 failed — ログ ~/workspace/openfallout3/vv-147/test-wvb09.log
- reatk-d-crate: 34 passed / 0 failed — ログ ~/workspace/openfallout3/vv-147/test-reatkd.log
- 台帳フリップなし、PC 未接触。
