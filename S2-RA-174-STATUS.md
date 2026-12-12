# S2-RA-174 状態 — f3blk_00620000_o2.cpp VV-161修正11行 独立再照合
- 開始: 2026-12-08 12:09 JST
- バイナリ md5: cca1519163124089e768cfe336c416a5 (自分で確認済)
- 差分範囲: vv-159→vv-161 は x87.rs/w1.rs(テスト追加のみ)/w2.rs/w4.rs/w5.rs/w6.rs/w7.rs/w11.rs の8件のみ (diff -rq 自分で確認)。w3/w8/w9/w10/lib.rs/Cargo.toml 無変更
- バイナリ実読: 00620be0 fdivrp 0x620c98→fmull 960.0(0xe033d8) 途中fstpsなし/fstps 0x620cae単一。006218a0 fdivrp 0x621b59→fmull 960→fstps 0x621b6d(base)→fmull 0.5(0xdb7de8)→fstpl→sin呼出後fstps→fdivrl 0x621b92→fstps、cos fstps後 fmuls。0063f510 fmull 0.5→fadds。0063f530 flds→fmull 1280(0xe03440)→fidivl→fmuls→fstps単一。006358d0 GetValue先行 fild→becf40→faddl→fstps単一
- 定数再デコード (自分でPE変換+LE): 0xe033d8 off 0xa01dd8 =960.0 / 0xe03440 off 0xa01e40 =1280.0 / 0xdb7de8 off 0x9b67e8 =0.5 / 0xe038d8 off 0xa022d8 =0.6544984579086304
- 正典実読済: 00620590/00620be0 (float)(w/h*960.0) / 006218a0 glyph式+Sin6218=(float)sin, m_a8=(float)cos*glyph / 00629280 PoolDelete(m13c),PoolDelete(pool_c)無条件・DAT_01075d18分はif内 / 0062cd50 0x402は if(b)内・bk無条件で FUN_006354e0 / 00633290 case18 if(!selected) v10(check?1:0) 後 selected使用 / 0063ab60 case15 v10(16,0)/v10(17,0) 後 selected使用 / 00638b80 GetFont 2回 (unk44 0xfb9→lineHeight, unk60 0xfb9→layout)
- 進行中: X87 独立有理数モデル突合
## X87 独立突合 (自分の有理数モデル, Python Fraction 厳密演算 + p=64 RNE, 実装者のモデル不使用)
- add/div: 72,336 状態ベクトル (ランダム 30,000組 + 構造的 仮数9種×9種×指数差19種[0,1,2,63,64,65,66,100,127,128,129,190,191,192,193,194,195,260,400]×符号4 + subnormal f32入力 + RA反例) → 不一致 0
- mul: 20,064件 → 0 / sub: 5,000件 → 0
- add 境界: 指数差 192 は 320bit窓で厳密処理, 193以上は早期return. 自モデルで 190-195/260/400 全て一致し早期return の正しさも裏付け (差が半ulp境界へ届かない範囲)
- div tie について: (m1<<64)/m2 の剰余比が厳密に 1/2 になるケースは 2進付値の理由で存在しないことを自分で確認 (shift0: 2r=d は v2 矛盾, shift1: r=0 なら q は偶数). 新実装の tie 分岐は到達不能だが > / < 判定は正確で, 反例探索 (200,000試行) でも tie 自体が構成不能だった
- RA反例の自モデル再現: 3+3.0=6, 1.5+1.5=3, div状態例 m=11130505372349818956 (e=-17), f530 chain -> 0x4d80ac9e, f510 chain -> trunc 3
## テスト実測 (裏付けとしてのみ, 自分で実行し実読)
- VM, flock, CARGO_BUILD_JOBS=2, 専用 target (実行後削除済): 46 passed / 0 failed (vv-161 の主張と一致)
## 判定
- 11/11 PASS (MISMATCH 0, HOLD 0). 詳細は ra-174/verdicts.tsv
- 台帳フリップなし・PC未接触・鍵素材接触なし・コード編集なし (作業コピーは ra-174/work/ 内のみ)
- 完了: 2026-12-08 12:17 JST
