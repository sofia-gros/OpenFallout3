# S2-RA-186-STATUS — 004348e0 独立再照合レーン（判定のみ・コード編集なし）

開始/完了: 2026-12-08 13:11〜13:2x JST
対象: 正典 f3blk_00420000_o2.cpp の 004348e0 の1行のみ（VV-170 最終形の再照合）

## 判定: **PASS**

## 自己裏付けの方法
- バイナリ md5 を自分で確認: cca1519163124089e768cfe336c416a5（work/p3/Fallout3.exe）✓
- 正典範囲を自分で確認: セグメント行9977〜10827（namespace f3m_004348e0）、関数本体は
  行10729〜10815 の Mgr::FUN_004348e0（VV-170 の主張と一致）。本体全読＋構造定義部
  （Ref/Cell/Obj3/BaseForm/Tree/Node/Node18/Settings のフィールド・仮想スロット）を確認。
- バイナリ objdump 0x4348e0〜0x434c10 を全経路自分で走査（ra-186/objdump.txt）。
- 定数は PE セクション表から VA→ファイルオフセットを自分で換算し LE デコード。

## 要素照合結果（全て一致）
- 早期経路: ref null→return（0x4348ef je）。v224（slot +0x224, 0x4348f7）真→v308
  （+0x308, 0x434909）→return。v220（+0x220, 0x43491b）真→v304（+0x304, 0x434929）→return。
- FUN_00433340（0x434940）→ type 読取（base=+0x1c, type=+0x04, 0x434945-48）→
  flags bit5（shr 5, 0x434950）→return、bit11（shr 0xb, 0x43495c）→return の順。
- !skip→FUN_004333f0（0x434971）。ノード取得: obj3&&unk34（+0x34）で FUN_00424eb0
  （0x434987）が 0 のときだけ FUN_004fac30(node)、それ以外は v1c8(0)（slot +0x1c8,
  0x43499c）。obj3 有無で obj3->v40（slot +0x40, 0x4349b1）を無条件呼出。
- node 有り: type 0x2c/0x2d は owner=node->unk18 の**フィールド読取**（0x434ab1、
  呼出なし）→ owner->ve8（slot +0xe8, 0x434aba）。その他経路の呼出列:
  FUN_004e31d0 → FUN_00ae5eb0(node) → v100（+0x100, 0x4349eb）1回目→FUN_00ae33e0(node)
  → FUN_004e6ad0（0x434a07）真で cell->unkaa++ が **addw（0x434a10, +0xaa の u16
  ラップ）** → m_type **再読**（0x434a18）!=0x23 || !((unk48>>30)&1)（unk48 は
  +0x48 を shr 0x1e, 0x434a21-27）で FUN_004e3dc0(ref,0)→FUN_004ed420。
- 効果節: testb $1, 0xb(ref)（0x434a3d）= flags（+0x08）の最上位バイト bit0 =
  **flags bit24 と同一バイト**。&& FUN_004e9160（0x434a45）→FUN_004ef150(node)。
  else if は byte=0 でも FUN_004e9160 が偽でも到達し、FUN_00432e30(2)（push 2,
  0x434a56）&& (unk26==6 || unk26==5)（0x434a63, 6→5 の順）→FUN_004ef0a0(node)。
  短絡評価順も実装と一致。
- v100 2回目（0x434a77）→FUN_00c24b70。type==0x1e（保存済み bl と比較 0x434a8e）
  → base 再読の上で FUN_0078c030(&ref->unk20)（lea 0x20, 0x434a93）、他は
  FUN_00ae4250(node,0)。
- FUN_004eb9f0（0x434ac5）無条件。設定ゲート: DAT_01079858->unk244（+0x244,
  0x434ad0）を >>1&1、立たなければ FUN_005166a0(ref,&unk40)→FUN_00518df0
  (ref,&unk40,0x1000)（push 0x1000 は 0x434ae7、&unk40 は lea 0x40）。
- type 0x25 節: FUN_00c0050a の **5引数**はバイナリ push 列で確認 —
  0x434b02 push 0 / 0x434b04 push 0x00f493dc / 0x434b09 push 0x00f460fc /
  0x434b0e push 0 / base → (base, 0, &DAT_00f460fc, &DAT_00f493dc, 0)。
  型トークンは .data 内 RTTI 記述子のアドレス（fileoff 0xb442fc / 0xb475dc、
  先頭 7caaea00…）で実装の定数と一致。大域 bool FUN_00f65ef0 は byte 読取
  （cmpb 0, 0x434b23、fileoff 0xb640f0 の値 01）。
- 範囲判定: m_range は +0x8c(lo)/+0x90(hi) の float ペア（正典 Range は float/float）。
  比較は lo→hi の順で双方 >200.0。**200.0 は VA 0xdb8b00 → fileoff 0x9b7500 の
  LE double（0000000000006940）を自分でデコードし 200.0 を確認**（fldl 0x434b44）。
  float→double 昇格後の比較は、200.0 が f32 でも厳密表現可能なため実装の f32
  比較と全値で等価。
- 呼出順 **v1bc→v1f4→FUN_004e6d80**: v1bc（slot +0x1bc, 0x434b68, double を
  fstpl）→ v1f4（slot +0x1f4, 0x434b76）→ fld1（0x434b80, =1.0f 引数）→
  FUN_004e6d80（0x434b8a）→ **fmull（0x434b8f）= f32 返却を f64 へ昇格して乗算**
  → **fistpll（0x434bae, 制御ワード 0xc00 で切捨て）** → FUN_004d5980
  (*pos の12バイトコピー, size, 1.0f)。v1bc/v1f4/FUN_004e6d80 の snapshot 化なし、
  実装の呼出列と一致。
- 最終節: v100 3回目（0x434bd8、最大3回の独立呼出を確認）真→FUN_00722a10、
  ref != DAT_0107a104（0x434bed）のとき **unk0c 読取（0x434bf5）が FUN_00424eb0
  2回目呼出（0x434bfb）より先**に評価され、FUN_00478c40(結果, unk0c)（0x434c01）。
  FUN_00424eb0 は最大2回（ノード節＋最終節）で実装と一致。
- 仮想スロット列の全数確認: +0x224/+0x308/+0x220/+0x304/+0x1c8/+0x40/+0xe8/
  +0x100（経路内2回＋最終1回）/+0x1bc/+0x1f4 — 正典・バイナリ・実装で一致。
  主張リスト外の差異は全経路走査で検出されなかった。

## 備考（判定に影響しない）
- (unsigned)(f64) 変換: 実装の Rust `as u32` は定義域内（切捨て）で fistpll と
  一致。範囲外は正典 C++ でも未定義動作のため一致対象外（100%ルールの UB 除外）。
- テストは自分で実行した場合のみ裏付けとする規則に従い、flock 直列化・
  CARGO_BUILD_JOBS=2・専用 target（使用後削除）で cargo test を実行し
  16件全合格を実ログで確認した。ただし判定の根拠は上記の正典＋バイナリ照合であり、
  テスト全緑は根拠に含めていない。

## 記録
- verdict: ~/workspace/openfallout3/ra-186/verdicts.tsv（004348e0 = pass）
- objdump 証跡: ~/workspace/openfallout3/ra-186/objdump.txt
- 台帳フリップなし。PC 未接触。コード編集なし。
