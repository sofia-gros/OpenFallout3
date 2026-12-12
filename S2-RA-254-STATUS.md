# S2-RA-254 STATUS — 独立再照合: VV-194 新規実装 f3blk_004e0000_o2.cpp no-draft 24行

- Lane: RA-254（判定者≠実装者 VV-194）✓
- 対象24行: 004e0580, 004e1a70, 004e21f0, 004e5ce0, 004e5f40, 004e5ff0, 004e6010, 004e60b0, 004e6140, 004e61f0, 004e6300, 004e6390, 004e63f0, 004e69b0, 004e69c0, 004e6e00, 004e7210, 004e77d0, 004e78c0, 004e7b80, 004e7c70, 004e7d50, 004e7df0, 004e7f20
- 実装: ~/workspace/openfallout3/vv-194/crate/src/lib.rs（全文精読）
- 正典: ledger-S006.tsv の当該24行トレースを自分で抽出（ra-254/ledger_rows.txt、24/24件）+ 正典 C++ 本文（VV-194 の canon_extract.txt を原典として精読）
- バイナリ md5 自分で検証: cca1519163124089e768cfe336c416a5 ✓（playercam-work/Fallout3.exe、指定値と一致）
- バイナリ逆アセンブルは自分で取得: ra-254/dis_004e0580_mine.txt（VV-194 の dis0580.txt とバイト一致を確認）, dis_004e1a70.txt, dis_004e21f0.txt, dis_004e60b0.txt, dis_004e6390.txt, dis_004e63f0.txt, dis_rest.txt
- 逆コンパイル由来識別子: lib.rs に FUN_/DAT_/Cls_ 混入なし（grep 0件）✓

## テスト再実行（実測、申告の転記ではない）
- 自分で実行: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, 専用 CARGO_TARGET_DIR=ra-254/target, cargo は rustup toolchain 1.99.1 のバイナリを明示使用（初回 `cargo` が PATH になく env エラー→toolchain パスで再実行、実コンパイル 4.98s 発生を確認）
- 結果: **14 passed / 0 failed**（VV-194 申告と一致を実測で裏付け）。実行後 target は削除済み。

## 注意点3件のバイナリ検証（鵜呑みにせず自己検証）
1. **004e0580（基底/メンバ構築は本体外）— 検証済み・正しい。** バイナリでは本体格納列の前に基底呼出 0x456190、メンバ構築呼出 0x40eda0 / 0x45bca0、メンバ初期化ゼロ格納（+0x80, +0x84, +0xac, +0xb0, +0xb4, +0xb8, +0xbc, +0xd4）が並ぶが、ledger-S006 の当該行トレースは本体文の格納・呼出のみを要素として列挙しており、VV の実装範囲は台帳と正確に一致する。
2. **004e60b0 第4成分（w）は未初期化で対象外 — 検証済み・正しい。** 16バイト整列テンポラリへの格納は +0/+4/+8 の3回のみで +0xc への格納は存在しない。w の読みは不定値（未定義）であり一致対象外とする原典側証拠あり。
3. **004e21f0 先頭2ワードは未初期化で未モデル化 — 検証済み・正しい。** バイナリは alloc(0x14) 後、格納は +8=0, +0xc=0, +0x10(byte)=1 のみ。+0/+4 への格納なし（生ヒープ確保でコンストラクタも初期化しない）。当該ワードの読みは未定義動作で対象外、原典側証拠あり。

## 行ごと判定（全24行 PASS / MISMATCH 0行）

| VA | 判定 | 要素単位の根拠（正典トレース＋バイナリ） |
|---|---|---|
| 004e0580 | PASS | 格納順が台帳と完全一致: water=FLT_MAX（f32 @0xdb9568 を自己デコード = 3.4028234663852886e38 = f32::MAX）, valueC8=0, flag24=0, flag26=0, unkDC=0x9f, unkD8=0, unk44=0, unk48=0, unk60=0, type=0x39, unkC0=0, flag25=0, unkC4=0, unkA4=0, unkA0=0, unkA8=0, unkAA=0, flagCC=0, flagCD=0, flag50=0, flagCF=0, flagCE=0, flagD0=0, flagD1=0, flagD2=0 → set_flag(1) → scene=NULL代入（InterlockedDecrement(+4) が 0 の時のみ Destroy（vtable+4）、格納0は呼出後。old=0 時は呼出なし）→ texture.Initialize() 最後。 |
| 004e1a70 | PASS | interior=flags&1 を最初に評価し GetX/GetY は (!interior && coords!=NULL)? coord: 0（バイナリ: coords=+0x44, x=+0, y=+4、短絡順序保存）。pos は整数演算 (grid<<12)+0x800 の後に float 化（shl/add/fild）、z=0。rot は共有既定 triple のコピー（0x108ec68 から3dword）。条件!global(0x107153c) \|\| interior で load→place(pos,rot) の順に各1回。 |
| 004e21f0 | PASS | alloc(0x14)（呼出 0x86b930）、NULL なら構築格納なしで None 返し（バイナリ je→xor eax,ret）。非NULL時は +8=0, +0xc=0, +0x10=1 のみ。先頭2ワードは注意点3の通り対象外。 |
| 004e5ce0 | PASS | vtable+0x9c（=slot 39）へ引数を1回だけ tail-call 転送（バイナリ mov 0x9c(%eax), jmp）。 |
| 004e5f40 | PASS | (first, second, 1) で 0xaab440 を1回呼出、ret 8（__stdcall 2引数）。 |
| 004e5ff0 | PASS | prep 呼出 0x90b500 が先、その後 component（+0xd0）の vtable+0x40 へ velocity を tail-call。順序・回数一致。 |
| 004e6010 | PASS | 同上、vtable+0x44。 |
| 004e60b0 | PASS | 定数 f64 @0xdbe7c0 を自己デコード = 0.1428767293691635（VV の SCALE と一致）。x/y は fldl 倍精度乗算→fstps、z も同一の正典式（double リテラル式）で f32 格納、x→y→z 順。w は注意点2の通り対象外。vtable+0xd4 へ1回渡す。 |
| 004e6140 | PASS | this テスト→owner(+8) テストの順（&& 短絡一致）、真なら owner+0x1a0（settings、正典レイアウト105dword後と一致）、偽なら既定 0x1092a50。 |
| 004e61f0 | PASS | 同ガード順で ptr+0x1b0、偽なら既定 0x1092a50。 |
| 004e6300 | PASS | this && child(+8) の時のみ child+0x18c へ値で 0x90aba0 を1回呼出、それ以外は何もしない。 |
| 004e6390 | PASS | バイナリは +0x5ad を先に cmp し短絡、次に +0x5ab。VV の \|\| 評価順（5ad→5ab）と一致。 |
| 004e63f0 | PASS | バイナリ順を自己確認: 基底呼出 0x8f7c10 → unk0c(+0xc)=0 → unk10(+0x10)=0 → [0x10f31d8]+=1 → [0x10f324c]+=1 → init 呼出 0x90e2f0(source) → [0x10f3294]+=1 → flag(+0x14)=0。VV と完全一致（addl のラップ = wrapping_add、vtable 格納は構築機構として非モデル化、0580 と同扱い）。 |
| 004e69b0 | PASS | target(+0x1c) の vtable+0xa8（=42×4）を無条件（NULLチェックなし）tail-call。 |
| 004e69c0 | PASS | target(+0x1c) の vtable+0xb0 を無条件 tail-call。 |
| 004e6e00 | PASS | part(+0x40) 呼出 0x4131a0(value) が先、次に vtable+0x48 へ 0x80000000 で呼出。順序・定数一致。 |
| 004e7210 | PASS | target(+0x1c) の NULL テストが先、次に type バイト(+4)==0x27 の比較。短絡一致。 |
| 004e77d0 | PASS | sub（+0x40）へ引数 0 で 0x412290 を1回呼出。 |
| 004e78c0 | PASS | sub（+0x40）の 0x40cc20 を1回呼び、f32 @0xeaad58 を自己デコード = 0.0（bits 00000000）と fcomp、>0.0 の時のみ true。NaN は順序なし比較で両者とも false（VV テストでも確認）。 |
| 004e7b80 | PASS | partner(+0x1c) の vtable+0xa0（=40×4）を無条件 tail-call。 |
| 004e7c70 | PASS | 0x823590 を this=供給行列、引数 (&x:+0x20, &y:+0x24, &z:+0x28) で呼出。VV の seam は triple を受け x,y,z の順に書く（台帳要素は呼出1回のみ）。 |
| 004e7d50 | PASS | vtable+0xc4(1) → +0xc8(1) → +0x1cc(0,0) のバイナリ順・引数一致。 |
| 004e7df0 | PASS | vtable+0x100 を1回呼び、test al + sete = 否定を返す。 |
| 004e7f20 | PASS | movzbl でゼロ拡張し (type-61) unsigned <=3 ⇔ 61..=64。VV の u32 範囲判定は全256入力で等価。 |

## 結論
- **PASS 24行 / MISMATCH 0行**
- テスト実測: 14 passed / 0 failed（自前再実行）
- 確定在庫への加算: **可**。f3blk_004e0000 の確定在庫 403行 + 24行 = **427行**。このファイルの監査サイクルは理由付き保留2行を残して完了する水準に達する（最終的な在庫更新は統合側の手続きに従うこと）。
