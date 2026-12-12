# S2-RA-105 STATUS — VV-94 修正16行の独立再照合 (f3blk_00680000_o2)

実施: 2026-12-07 23:47〜 (JST)、VM 内のみ。判定者≠実装者: RA-101/VV-94 の記録は
主張として扱い、全行を正典本文＋バイナリで自分の要素トレースで再判定した。

## 結果: 15 PASS / 1 MISMATCH / 0 保留

### MISMATCH: 0069a010 (pick_screen_uv_69a010)
- RA-101 の根拠「(float)(uv*D+A) で丸め1回」が誤り。正典本文は中間に float 変数
  scaled を持ち、バイナリも fmull (0xe090d8) → **fstps (f32 丸め)** → faddl → fstps。
  正典形は「積を f32 へ丸めてから f64 加算し f32 格納」。
- VV-94 の単一丸め f64 形は実入力で正典と分かれる (uv.x=0.1603579968214035 で
  正典 0.4710255265235901 vs 下書き 0.4710255563259125)。VV-94 の判別テスト自体が
  誤値 1.049885869026184 を固定している (正典形は 1.0498857498168945)。
- 自分の独立テスト (ra-105/mytest) で下書きが正典形に一致せず落ちることを実行確認。
- 修正仕様: uv = ((uv * mul) as f64 + add as f64) as f32 ※ uv*mul は f32 演算。
  詳細は ra-105/verdicts.tsv。

## 自分で実施した裏取り (他レーン記録の転記ではない)
- バイナリ md5 を自分で確認: cca1519163124089e768cfe336c416a5 (指定値と一致)。
  対象: ~/workspace/openfallout3/playercam-work/Fallout3.exe (VM 解析コピー、読取のみ)。
- pe_read 実測 (ra-105/pe_read.py): 0xdcd110=f64 57.2957763671875、
  0xdb8c48=f64 1000.0、0xdbe1e8=f64 30.0、0xdc8050=f64 3.0、0xdb38a8=f64 1.0、
  0xdb7de8=f64 0.5、0xdba730=f64 100.0、0xdb5744=f32 4294967296.0 (符号なし変換補正)、
  UV 定数 0xe090d8/0xe01030/0xe090d0/0xe090c8 は f64 格納で値はいずれも f32 値の正確な拡大。
- objdump 自前逆アセンブル (ra-105/dis-*.txt): 00689260 (fild+2^32補正→fdivl→単一 fstps、
  value も f64 100.0 チェーン)、0068c4e0 (fild→fdivl 1000→fmull 30→fadds→単一 fstps:
  本文 float() 表記よりバイナリ優先が正しいことを独立確認)、0068d700 (fmull QWORD)、
  00689650 (fmull 0.5→fadds→_ftol、中間格納なし)、00689d00 (fstpl f64 保存→fdivrl→fstps)、
  0069a010 (上記 MISMATCH の fstps)、0069b3f0 (fmull QWORD 3.0→fmuls→fstps)、
  比較3件 0069b330/0069e230/0069e2a0 (flds→faddl f64 1.0→fcompp)、
  カウンタ2件 (movzwl→add→16bit 格納で u16 巻き戻り)。
- 0068d700 の根拠文言分離: 定数 57.2957763671875 は f32 ラウンドトリップで完全一致
  (=469367/8192) することを自分で計算確認し、RA-101 の「f32 表現不能」は誤りと記録。
  判定は演算型トレース (fmul QWORD / scale: f64) で行い PASS。文言の誤りは判定に無影響。
- 境界反例を自分の計算で確認: threshold=1-2^-24・value=2.0 で f64 比較のみ超過、
  time_ms=16777219 で 16777.21875 vs 16777.220703125、pain diff=2^24+1 で
  ≒0.04125 vs 0.03125、counter 65535→0。
- RemoveKey 本体 (hkbasesystem.cpp) を自分で読解: キー探索＋最初一致除去＋先頭コピー。
  隣接重複ケースは手トレースで下書きと一致。先頭の次要素が解放される sub-case は
  原典 use-after-free (定義済み動作なし) のため対象外として注記 (verdicts.tsv)。

## テスト (自分の手で実行、ログ実読)
- flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  専用 CARGO_TARGET_DIR=ra-105/test-target (終了後削除済み)、cargo test --offline。
- 対象7クレート全て exit=0、合計 **344 passed / 0 failed** (実ログ集計):
  680000=56、680000a=79、680000b=81、680000c=35、680000d=32、680000d2=18、b116=43。
  ログ: ra-105/logs/test-*.log、実行スクリプト ra-105/run-tests.sh。
- 追加の独立テスト ra-105/mytest (正典形を直接主張): 0069a010 が **1 failed**
  (期待どおり落下 = MISMATCH の実行証拠)。ログ: ra-105/logs/test-mytest.log。
- FULLTEST は実行していない (オーナー停止指示中)。

## 成果物
- 判定: ~/workspace/openfallout3/ra-105/verdicts.tsv (16行全行、要素単位の根拠付き)
- 正典本文の抜粋メモ: ra-105/canon-bodies.txt、逆アセンブル: ra-105/dis-689260.txt / dis-68c4e0.txt

完了: 2026-12-08
