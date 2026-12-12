# 本体配線レーン第2期（wiring-main2）STATUS

開始: 2026-12-11 17:02 JST 頃。前任 wiring-main の WIRING-MAIN-REPORT.md §4 が出発点。
オーナー前提（2026-12-11 指示）: 実装したコードも含めて全てを配線し、「未検証だが
全ての機能が揃っているであろう、100%移植だと思われる」という前提で exe 化する。
証明済みかどうかで配線範囲を絞らない。追加指示（17:02）: viewer には紐付けない。
組み立てる exe は fo3_main／fo3_spine の系統だけで構成する。

## 実測した前提

- viewer 依存監査（実測）: fo3_main の依存は fo3_spine のみ。fo3_spine・
  fo3_generated は依存なし。ツリー全クレートで fo3_viewer に依存するものは
  存在せず、fo3_viewer への参照は fo3_viewer 自身の src 内のみ。本体配線で
  viewer 依存は持ち込まない。
- 作業ツリー: wiring-main/tree の複製を wiring-main2/tree とした。
  fo3_generated は codegen-mass レーンの成果（work/full-crate、全生成
  モジュール 2,851 件梱包済み）に差し替えて取り込んだ。背骨の生成済み
  9 スロットのモジュールもここに含まれる。
- 配線マップ: wiring-main/wiring-map-v2.tsv（121 行）。内訳: main モデル 23／
  下書きモデル 2／生成済み(Env形) 9／言及のみ 2（同一 VA）／対応競合 1／
  部品待ち 86 行（相異なる VA 82＋競合 1＝83 件が本レーンの主対象）。

## 進行

- 17:02 作業域とツリーを構築。viewer 監査完了。
- fo3_generated の取り込み先を訂正: codegen-mass の work/full-crate（全 2,851
  モジュール・未選別）はコンパイル不能（2,786 エラー実測）。同レーンが選別し
  クレート単体 check OK とした tree/crates/fo3_generated（2,691 モジュール）を
  取り込んだ。生成表（gentable）は 340 VA 分を再生成。
- 背骨の実働基盤を実装し、fo3_spine の cargo check が通過（実測）:
  state（実状態・INI 実読み取り・オブジェクトアリーナ・メモリ文脈）、
  platform（Win32 FFI＋非 Windows 代替、文字列定数は実 exe から実測:
  既起動文・リモート拒否文・"Error"）、backends（AudioSeams／InitSeam／
  ウィンドウ手続き）、seams（モデル seam 列の実行器＋正典順アンカー割り込み表
  INIT_FILL 21 件／SHUT_FILL 6 件）、entry（実ドライバ: 実問い合わせ→
  起動モデル→実メッセージループ→終了モデル）、dispatch/call_va（112 件の
  VA 呼出表を機械生成）。
- 下書き全数センサスは vm-drafts 9.5GB に対して約25分/VA と遅く、対象を
  2 VA 確認（どちらも下書きなし）した時点で停止。代替として各バッチが
  担当 VA についてツリー内を対象検索する方式に切り替えた。
- スロット実働化を5レーンへ委任（wired_init／wired_rest／正典バッチ1〜3）。
- 5レーン全て完了: wired_init 20/20、wired_rest 12/12、正典バッチ1 26/26、
  バッチ2 25/25、バッチ3 29/29。各レーンとも自ファイル起因エラー0で
  cargo check 通過。dispatch/call_va を配線済みモジュール優先で再生成し、
  **背骨スロット 112/112 が実本体に到達する**ことを確認（統合後 check 通過）。
- 004792a0 は生成モジュールが codegen-mass の選別（型不一致）で落ちていた
  ため、正典 FUN_004792a0（アトム大域52セルの delete 列）を直接実装した。
- wiring_status.rs の全121行を実働化先へ更新（canon-impl 区分を新設）。
- ワークスペース全体の cargo check がエラー0（実測）。fo3_main の
  リリースビルド成功（6分30秒、1,183,880 バイト）。同 exe を VM で実行し
  起動列→ループ→終了列を完走・終了コード0（実測）。target は削除済み。
- CI push: Git Data API で対象 2,726 件中 2,546 件の blob を検証付きで
  アップロードした時点で HTTP 403（レート制限系の遮断）となり、この
  試行では再試行せず停止。コミット/ref は未実施。再開は
  `python3 push_wiring.py` の再実行（キャッシュで残り約180件＋
  tree/commit/ref のみ）。build-windows の確認が残作業。
