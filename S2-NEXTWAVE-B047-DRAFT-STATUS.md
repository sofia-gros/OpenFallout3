# S2-NEXTWAVE-B047-DRAFT STATUS

- 完了: 2026-12-06 / VM のみ（PC 使用なし）
- バンドル B047: typefamily.tsv の bundle=B047 集合 = 78行（6ファイル×13行）
- GEN-CLEAR 行: なし
- HELD 行: ledger-G060.tsv:52（held=HELD）→ GEN レーン所有として保留記録、下書き対象外
- 下書き結果: 実装 74行 / 部分 3行 / 保留 1行（HELD）
  - 部分: G060:341（基底読み込み・リンク解決をシーム化）、G060:342（基底書き出しをシーム化）、
    G073:37（基底読み込みのバイト形式をシーム化）
  - 行別内訳は最終報告の表を参照
- コミット: d6f8bd5（branch nextwave-b047-draft、ローカルのみ・push なし）
- テスト: cargo test -p fo3_gamebryo_core b047 → 60 passed / 0 failed
  （flock + CARGO_BUILD_JOBS=2 + scratch 内プライベート target dir、終了後削除済み）
- 警告: 触ったファイル（b047_*）の警告 0 を check --tests で確認
- 定数の原典確認（work/p3/Fallout3.exe の .rdata／初期化子／呼出側逆アセンブルで実測）:
  - Slerp 重み係数: 0.8227968811988831 / 0.5854921936988831（倍精度）
  - 逆平方根近似: 切片 1.0214351415634155、傾き -0.5325155854225159、中心 0.9590659737586975
    （初期化子が sqrt から算出。台帳の extern 名とアドレスの対応は逆だった）
  - Squad 拡大率: -0.25（倍精度）、Exp の微小判定: 0.001f
  - Bool 無効センチネル: バイト値 2
  - 球コライダ許容差: 0.001f
  - Slerp 末尾呼出はこのバイナリ実体では近似正規化（台帳名 EnsureCanonicalSign と相違、バイナリ優先）
- 検証フェーズへの申し送り:
  - IsInvalid と IsMarkedInvalid の区別は下書きでは三点判定で同一視した
  - 単位化ヘルパーは長さ > 0 のときだけ割る形で実装（原典本体の直接確認は未了）
  - 表示文字列の整形書式（%g 相当）と viewer 文字列の文言は近似
  - BoolData の compute_position_at_time とキー段差補間は名前つきシーム
