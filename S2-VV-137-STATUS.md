# S2-VV-137 状態 — f3blk_006e0000_o2.cpp mismatch 5行 修正

- 対象: 006f2050 / 006e0670 / 006e06d0 / 006e0750 / 006e18e0 (VV-136 一次監査の mismatch)
- 作業コピー: vv-137/crate/ (B1-5b 下書きクレート複製), vv-137/base/ (BASE fo3_save+依存クレート複製、最小 workspace 化)
- 元ツリーは直接編集しない。台帳フリップなし。PC 未接触。

## 自分で確定した正典/バイナリ証拠 (Fallout3.exe md5 cca1519163124089e768cfe336c416a5 一致を確認)
- 正典テキスト: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp (006e0670=L7212, 006e06d0=L10303, 006e0750=L19018, 006e18e0=L30635, 006f2050=L74753, 書込原関数 006e15f0=L80090), 復号 006d6cd0 は f3blk_006c0000_o2.cpp L22421
- バイナリ逆アセンブル (objdump) で全5行を正典と照合し一致を確認:
  - 006e0670: 境界検査なし 3B 読取→pos+=3→data[pos] と 0x7c 比較→不一致時 0x6cd570 へ文字列 0xe0e500 を渡し呼出→pos+=1→復号 0x6d6cd0 の戻り値を返す
  - 006e06d0: 同上＋復号後に *output=復号値 を書いてから、(3バイトのいずれか非零 && 復号値==0) なら 1、他は 0 を返す
  - 006e0750: memcpy(out, data+offset, size)→offset+=size→0x7c 比較→ログ→++offset、戻り値なし
  - 006e18e0: 閾値 0x40/0x4000/0x40000000 (符号なし)、(v<<2) / (v<<2)|1 を 2B / (v<<2)|2 を 4B で書込原関数 0x6e15f0 (長さ 1/2/4、位置=Writer+0xc、区切りあり) へ。溢れ時は書込なしで書式文字列 0xe0e4bc へ値を渡しログのみ
  - 006f2050: msg.type=0x1f、ref は非 null なら [ref+0xc] (refID)、null なら 0。case 2 は fldl/fstps = double を float へ変換してビット列格納。case 1/8 は int 引数そのまま。case 4/6 はポインタ引数を読み null なら 0、非 null なら [ptr+0xc]
- 文字列実読 (バイナリ .rdata): 0xe0e500 = "SAVELOAD: Invalid spacer hit while loading data from the buffer"、0xe0e4bc = "SAVELOAD: Variable-sized value %08X is too large to be stored."
- 復号 006d6cd0: value=(a<<16)|(b<<8)|c、0x800000 ビット時は (value&0x7fffff)|0xff000000、それ以外はプラグイン表引き (BASE の decode_ref_id は表引きを呼び出し側責務として分離済みで、その分離は本修正でも維持)

## 進捗 (完了)
- [x] 監査・正典・バイナリ実読で差異確定
- [x] 006f2050 修正 + テスト: vv-137/crate/src/m05.rs — 引数型 CmdArg (Double/Int/Ref(Option)) を導入。型2は (double as f32) のビット列格納、型1/8は int そのまま、型4/6は Ref の refID / null 時 0。差分 vv-137/diff-b15b-m05.patch
- [x] BASE 4件 修正 + テスト: vv-137/base/crates/fo3_save/src/buffer.rs — LoadBuffer::read_ref_id (006e0670)、read_ref_id_flag + ref_id_signal (006e06d0、復号値を出力へ書いてから信号判定)、read_into (006e0750) を追加。いずれも境界検査なし・spacer 不一致は INVALID_SPACER_MESSAGE をログへ積むだけで継続し Err を返さない。SaveBuffer::write_tagged_count_logged_at (006e18e0) は位置付き書き込み経路 (write_bytes_at = 本体+spacer、末尾一致時のみレコード増) へ 1/2/4 バイト符号化を送り、範囲外は値入りメッセージをログするだけで何も書かない。差分 vv-137/diff-base-buffer.patch
- [x] VM 実測 (flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 target、テスト後削除済み):
  - B1-5b クレート: 全緑 (新規 pack_command テスト 5 件含む)。ログ vv-137/logs/b15b-test.log
  - BASE fo3_save: 全緑 25+5 件 (新規 buffer テスト 7 件含む、既存テスト無変更で通過)。ログ vv-137/logs/base-test.log

## 残存・引き継ぎ事項
- 006e06d0 の信号 1 は、正典ではプラグイン表引き (復号関数の後段) が 0 を返した場合に立つ。BASE の decode_ref_id は表引きを呼び出し側責務として分離済みのため、read_ref_id_flag 単体では非零バイト列→0 の経路は表引き seam 側に残る。信号の判定機構そのものは実装し真理値表テストで検証済み。
- 末尾を越えた読み取り (原典は境界検査なし=未定義領域読み) は 0 埋めでモデル化。末尾内の観測可能な挙動には影響しない。
- BASE buffer.rs / record.rs の既存コメントに逆コンパイラ由来識別子が残存 (VV-136 指摘の 14 件) — 今回の範囲外として記録のみ。
- 台帳フリップなし (MG レーンの仕事)。PC 未接触。
