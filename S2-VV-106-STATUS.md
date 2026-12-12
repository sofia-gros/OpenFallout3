# S2-VV-106 STATUS — RA-109 不一致3行修正 (f3blk_004a0000_o2.cpp)

開始: 2026-12-08 02:53 JST 指示
仕様出典: ra-109/verdicts.tsv / S2-RA-109-STATUS.md (MISMATCH 3行)
正典: f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp (読み取り専用、自己確認済み)
作業dir: ~/workspace/openfallout3/vv-106/

## 自己確認 (仕様 vs 正典本文・構造体オフセット算術)
- 004bbc10: 正典 PointBBC 版は `extern unsigned int* g_sqrtTableBBC` (要素数不定のポインタ) を `g_sqrtTableBBC[*bits >> 16]` で引く。*bits は `&=0x7FFFFF` 後、指数奇数時に `|=0x800000` されるため最大 0xFFFFFF、>>16 は最大 0xFF=255。下書きの `&[u32; 128]` は添字 128..=255 でパニックする定義済み経路あり → 仕様どおり [u32; 256] へ。単一文 if (`if (exponent & 1) *bits |= 0x800000;`、括弧なし1文) は下書きの単一文ブロックと対応確認。
- 004ac9e0: 正典 Owner4ac の宣言順を数えると flags (unsigned int) は unk00..unk14 の6ワードの次 = +0x18 (RA のバイナリ testb $0x10, 0x18(%edi) と一致)。Arg4ac の bound (Bound4ac*) は unk00..unk1c の8ワードの次 = +0x20 (RA のバイナリ mov 0x20(%edx) と一致)。Bound4ac.r は x,y,z の次 = +0x0c (下書き既存の f32_at(0x0c) は正しい)。`if(flags&16){r-=1;g-=1;b-=1;}` の3代入ブロックは下書きの [0x3c,0x40,0x44] ループと対応。
- 004a2160: 正典は `return (float)acos(x);` で x は float& (f32 格納済みの商)。C の acos は倍精度で、float 引数は倍精度へ昇格 → `(input.x as f64).acos() as f32` が正典形。下書きの f32::acos とは演算型が異なる → 仕様どおり変更。
- 仕様と正典の食い違い: なし (3件とも仕様が正典と一致)。

## 行単位進捗 (全3行 修正完了)
- 004bbc10 (b136 nw_b136_random.rs): 修正済: normalize_point の sqrt_table を &[u32; 256] へ (doc に添字最大 0xFF の根拠を追記)。判別テスト normalize_sqrt_table_high_index を追加: |p|²=2.0 (p=(1,1,0)) で添字 0x80=128 の経路を通り、ゼロテーブルで正典どおり点が不変で返る。旧形 [u32;128] の同添字パニックは scratch プローブで実測 (index out of bounds: len 128, index 128)。
- 004ac9e0 (wv-d wvd3_d.rs und_4ac9e0): 修正済: flags を owner.word(0x18) & 16 へ、bound 選択を arg.word(0x20) != 0 へ。doc コメントのオフセット記述も正典側へ修正。既存テスト colour_unpack_and_flag の誤モデル (word 0x00=16) を +0x18 へ直し、判別テスト colour_flag_offset_and_bound_selection を追加 (+0x00 の bit4 では発火しない / arg+0x00 では bound を選ばず既定 5.0*2、arg+0x20 で bound 3.0*2)。
- 004a2160 (wv-f4a wv_f4a_g3.rs angle_from_z): 修正済: 戻り値を (input.x as f64).acos() as f32 へ。判別テスト angle_body_double_precision_acos を追加: x=0.003999 で f32 acos (1.5667973) と倍精度→狭化 (1.5667974) が 1 ulp 異なることを実測で確認した上で正典値を assert。既存 angle_body の期待値も正典形 (f64 acos 狭化) へ更新。

## テスト結果 (全て flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (終了後削除済み)・cargo test --offline・ログ実読、cargo プロセス実行を確認)
- vm-drafts/b136 fo3_esm: exit 0, **421 passed / 0 failed** (10スイート合計、RA-109 実測 420 + 新規1)。normalize_sqrt_table_high_index ok。ログ: vv-106/logs/b136.log
- vm-drafts/wv-d fo3_gamebryo_core: exit 0, **1201 passed / 0 failed** (RA-109 実測 1200 + 新規1)。colour_flag_offset_and_bound_selection / colour_unpack_and_flag ok。ログ: vv-106/logs/wvd.log
- vm-drafts/wv-f4a fo3_esm: exit 0, **457 passed / 0 failed** (期待テストスイートは 61→62、新規1)。angle_body / angle_body_double_precision_acos ok。ログ: vv-106/logs/wvf4a.log
- FULLTEST は未実施 (オーナー停止指示)

## コミット (push なし、VV-100 の慣行に倣う)
- vm-drafts/b136: 266ed08
- vm-drafts/wv-d: 88d7267
- vm-drafts/wv-f4a: 9cdd117

## 備考
- 対象外の行・ファイルには触っていない (各クローンの diff は対象ファイル+その期待テストのみ、git status clean)。
- 仕様と正典の食い違いは無し。
