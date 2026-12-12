# S2-RA-193 独立再照合ステータス (f3blk_004c0000_o2.cpp / VV-179 match 前半153行)

## 開始 (2026-12-08 14:03 JST)
- 判定者: RA-193 (VV-179 一次監査者・下書き実装者とは別人)。VV-179 の記録は全て主張として扱う。
- バイナリ確認: ~/workspace/openfallout3/work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (自分で md5sum 実行、brief と一致)。
- 対象抽出: vv-179/verdicts.tsv から classification=match を VA 昇順に並べ前半153行を自分で抽出 → ~/workspace/openfallout3/ra-193/target153.tsv。範囲 VA 004c0000 ～ 004d37b0。match 総数 305 を自分で再計数済。
- **完了 (2026-12-08)**: 対象153行を全件、正典本文（波括弧でスコープ確認）＋必要箇所はバイナリ逆アセンブル／.rdata デコードで自分で裏付けて判定した。

## 最終結果
- **PASS 125 / MISMATCH 28**（VV-179 の match 305行のうち前半153行が対象。覆し率 28/153 = 18.3%）
- 判定記録: ~/workspace/openfallout3/ra-193/verdicts.tsv（153行、MISMATCH は修正レーンがそのまま直せる粒度で差異を列挙）
- テスト（自分で実行し実ログで計数、flock -w 1800 + CARGO_BUILD_JOBS=2 + クローン別専用 CARGO_TARGET_DIR、終了後 target 削除済）: 6クローン（b127 / reatk-b1-4c0000 / a / b / c / d）の fo3_gamebryo_core が全緑。test result 18行、合計 6,318 passed / 0 failed（内訳: 共通 lib 1,013×6 + トレーステスト b127=3, base=62, a=24, b=89, c=17, d=45 = 240）。テスト全緑は一致の証拠ではない——判定根拠は要素トレースに置いた。
- バイナリ md5 = cca1519163124089e768cfe336c416a5（自分で確認、brief と一致）。台帳フリップなし。PC 未接触。鍵素材未接触。

## MISMATCH 28件の主類型
- 大域再読／getter の入口時 snapshot 化: 004c0210 (DAT_01090bb0), 004c0fe0 (flag60/DAT_0106fdcc), 004c2170 (DAT_01070bfc 2回読取), 004c2910 (AsForm 2回), 004c3500・004c6700 (DAT_0106dd0e 2回読取), 004c3920 (GetA/GetB 110回)
- 呼出の bool／値入力への畳み込み（VV-179 自身の線引き＝値入力は mismatch、に反する match 判定）: 004c0260, 004c0420, 004c3050, 004c3240, 004cb000（_fill_seam 未使用）, 004cc450, 004cd700, 004cdb00, 004ce270, 004ce2c0, 004c92e0 (GetType 仮想呼出)
- 無条件呼出／書込への Option ガード追加: 004c9630, 004cae90（count==0 は正典に無い追加ガード）, 004ce0d0 (free)
- 範囲・幅・要素の欠落: 004c0180 (memset 44B vs 4B), 004c3190 ([u8;8] vs 6B), 004c0b00 (unk0C 欠落), 004c8ad0 (type=0x54 格納がコードに無い), 004d3340 (&=0xdf のマスク幅), 004c1a50 (TaskPtr 破棄の decref 欠落), 004c90a0 (内部確定値 *f-2 の外部入力化)

## 根拠記述の訂正（判定不変のもの）
- 004c0a60（PASS）: VV-179 の根拠・下書き doc の「member は3フィールド」は誤り。member は6フィールドで、ctor FUN_0047cb70 が +0/+4/+8 を、本体が +0x0C/+0x10/+0x14(byte) を零化する（バイナリ 0x4c0a60 と f3twins の FUN_0047cb70 本体で確認）。最終状態は全零で一致するため PASS は不変。
- 004c0180（MISMATCH）: VV-179 の根拠は「memset(&data,0,sizeof(data))」で一致としたが、sizeof(Data4c0180) は 0x2c=44 バイトであり、下書きの [u8;4] とは範囲が違う（根拠側がサイズを未検証だった）。
- 004c0260（MISMATCH）: VV-179 の根拠「述語/呼出は bool・event seam」は、VV-179 自身が他行で用いた線引き（値入力へ畳み込まれた行は mismatch）と矛盾する。なお根拠中のバケット等価性（0x28/0x29 のみ）は正典 GetFieldByType で自分で確認し正しい。

## 進捗 (chunk1-3 / 60行判定済)
- MISMATCH 暫定: 004c0180 (memset範囲44B vs 下書き4B、type 1バイト書込 vs u32、基底ctor/ vtable未モデル、バイナリ裏付済), 004c0210 (DAT_01090bb0 読取の stamp 入力 snapshot 化), 004c0260 (FUN_00452690/FUN_0040a4c0/FUN_004e74a0 の呼出が bool 入力へ畳込み、短絡呼出回数喪失。なお GetFieldByType は正典で 0x28/0x29 のみ非null と自分で確認しバケット対応は正しい), 004c0420 (同型: FUN_00452690/FUN_004e74a0), 004c0b00 (HashState に基底 unk0C=0 のフィールド欠落), 004c0fe0 (DAT_0107a0d8->flag60 / DAT_0106fdcc の大域読取が入力 snapshot 化、!e 早期 return 欠落), 004c1a50 (TaskPtr の反復ごと破棄=decref 未モデル、task null 時も正典は FUN_004c1230 を呼ぶ), 004c2170 (DAT_01070bfc の2回読取が単一 global 入力へ畳込み), 004c2910 (AsForm() 2回呼出が forms 入力へ snapshot 化), 004c3050 (sun/stars の IsDifferent 呼出が bool 入力化、短絡喪失), 004c3190 (timeSettings 6B vs 下書き [u8;8]、kind u8 vs u32), 004c3240 (FUN_00455190(0x15e)+FUN_00c0050a が cast_ok bool 入力化), 004c3500 (DAT_0106dd0e の2回読取が単一 global_on 入力化)。
- バイナリ裏付: DAT_00db9568 = FLT_MAX (offset 0x9b7f68, LE ffff7f7f), DAT_00dcbe78 = -10001.0f (offset 0x9ca878, LE 00441cc6)。004c2110 blend_construct は逆アセンブルで全フィールド一致を確認し PASS。
- 根拠記述の訂正候補: 004c0a60 (member は3フィールドではなく ctor が +0/+4/+8 を零化し本体が +0x0C/+0x10/+0x14(byte) を零化する6フィールド。最終全零状態は一致するため判定は PASS)。
