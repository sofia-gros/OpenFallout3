# diffext — 判定器（differ）の拡張 STATUS

開始 2026-12-11。VM のみ。`gen8/calib-tl/work/` には触れていない（資産は
proofmass/differ・ptrmodel/work からクリーンな作業域 diffext/ へ複製）。
公式台帳は変更しない。

## ベースライン再現（実測済み）

- 無改造 differ_tl.py を diffext/differ/ で実行し、公表校正値を完全再現:
  - results_base: PASS 141 / EXC-ONLY 39 / DIFF 43 / UNEXECUTED 45（268 行、
    verdict・diff_dims とも公表値と 268/268 一致）
  - results_hand（ptrmodel 手書き）: PASS 142 / EXC-ONLY 40 / DIFF 41 /
    UNEXECUTED 45（268/268 一致）

## 実測で確定した失敗クラスの構造

- RET-ptr stub 9 件は全て「stub 常駐グローバルのアドレス返し」。
  canon stub オフセットは 1024 バイトスロットの倍数（0x800〜0x5400）。
  スロット→シンボルの対応表は記録に存在しないため、既存記録では
  アドレス値からの同一性復元は不可能（規則は作らない。後述の前方対策）。
- RET-ptr img 6 件（5 行＋予備）: canon は 0xD＋ドライバリンク配置オフセット
  （0x3828〜0x387c、VA から導出不能）。行の globals が VA 名グローバル
  1 件のみの場合、手書き側の VA 返し（P2）と同一性を結べる。
- NULL＋オフセット（0091dd50 / 00dd13d0）: 両側とも数値 0x74 / 0x20 で
  一致しているのに canon=raw／rust=fix の分類非対称で不一致扱い。
- SETERR: 全 141 件が「次の CASE の直前」にシンボル名付きで出現する
  規則性を確認。対象 6 行は全て「ケースが SET する used_global の SET に
  失敗」しており、canon 側は指定入力で実行されていない。
  （00c04d60 は RET パターンから常駐値≠入力 0 が証明できる。
  00b8cad0 はこの条件で PASS している＝証明の根拠が弱い側の事例。）
- WR 自己ポインタ（00c43d60）: canon は raw アドレス（VirtualAlloc の
  arena ベース＋fixture オフセット）、rust は fixture オフセットを書く。
  ファイル単位で Vc−Vr の投票を取ると 1 値に完全一致する
  （blk_00c40000: 0x03550000 に 8/8 票、havok pointtopath: 0x3450000 に
  12/12 票）→ ファイル毎ベース推定＋最終状態比較で翻訳可能。
  書込ラン分割の差（canon 266/2 対 rust 264/4）も最終状態比較で解消。
- vptr 書込（007dab20 / 005aa060）: canon はドライバ自身の vtable
  アドレス（0x004xxxxx）を書き、rust は原典イメージ VA を書く。
  対応表は記録に無く、既存記録では翻訳不能（「何らかの vtable を書いた」
  への緩和は偽合格経路になるため採用しない）。前方対策は CI ドライバ
  テンプレートへの VTAB 対応表出力（設計を報告書に明記）。
- EV CALL: canon は全 stub 呼出を mangled 名付きで記録。rust 側は
  PRINT のみ記録し、生成コードは stub 呼出自体を脱落させている行がある
  （006a84c0 は本体が空）。Env に呼出記録経路が存在しないことが根本原因。
- ctor: 校正母集団の ctor 7 行は全て screen 段で
  「owner struct unresolved」（build_m_tl.py:125 / gen/build_m.py:155）
  により除外され、ケースもドライバも生成されていない。driver_m 自体は
  ctor 行を対象に設計されている（build_m_tl 冒頭の記述）。

## 作業計画（全件完了 2026-12-11、詳細は DIFFEXT-REPORT.md）

- [x] differ_ext.py: SETERR 有効性規則（E1）／NULL オフセット規則（E2）／
      img・stub↔VA 規則（E3）／確保イベント裏付け stub 規則（E4）／
      EV CALL キー比較（E5）／WR バイトマップ＋最終状態比較（E6）
- [x] 校正 268 行で拡張前後の全件比較（base: 141/39/43/45 →
      144/39/35/50、hand: 142/40/41/45 → 149/40/29/50）。
      **00b8cad0 の PASS は SETERR のため取り消し（UNEXECUTED）**。
      DIFF→PASS は 12 行、全件根拠を報告書 §2/§9 に明示
- [x] ハーネス: work/crate_call/ に Env 統一イベントストリーム＋
      env.call() を実装し 4 行に呼出記録 → 00637e80 / 008aa3d0 /
      00aab240 が PASS、006a84c0 が EXC-ONLY（正しい分類）。
      PRINT 経路は 0050fbe0 でバイト一致を回帰確認。
      校正最終形（hand＋CALL）: PASS 152 / EXC-ONLY 41 / DIFF 25 /
      UNEXECUTED 50（台帳未反映、本レーンは判定と証跡まで）
- [x] CI 第1バッチ（ci-records/verify、288 行メタ・記録あり 20 行）を
      differ_ext で再判定: 全行不変。対象 DIFF 4 行（00468cd0 /
      00468f10 / 00475740 / 00476720）は DIFF のまま（洗い流しなし）
- [x] ctor: 除外理由を確定（driver_data.struct が全 7 行 unresolved、
      typedb にも無い）。ただしレイアウトは正典ユニットのクラス宣言
      から抽出可能（20B×3 / 8B×2 / 実クラス×1 / 要個別確認×1）。
      differ 側は kind=ctor を method 系として受付済み（拡張メタで
      7 行 UNEXECUTED、既存 268 行不変を確認）
- [x] DIFFEXT-REPORT.md

## 残る前提（他レーン／記録生成側への引き継ぎ）

- STUBMAP 対応表のエクスポート、または移植側 RET の VA 正規化
  （stub ⇔ local/VA の残 2 行 00c1c2f0 / 00d1f110 用）
- CI ドライバテンプレートへの VTAB 対応表（007dab20 / 005aa060 用）
- ドライバ生成器の stubmap に used_globals 全件を含める（SETERR 根絶）
- regen の構造体抽出にユニット内クラス宣言の読解を追加（ctor 7 行用）
- E6 arena 変換の量産時ガード（ポインタ格納のある行への限定）
