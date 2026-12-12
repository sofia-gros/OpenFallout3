# S2-RA-190-STATUS — 00438510 独立再照合（VV-175 / RA-184差異3点修正形）

開始: 2026-12-08 13:21 JST / 完了: 同日
対象: f3blk_00420000_o2.cpp 行 00438510（1行）、vv-175/crate パッケージ vv175_438510
判定者≠実装者: VV-171/VV-175 とは別人。前任記録は主張として扱い、全て自分で裏付けた。

## 自分で確認した基礎事実
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓（work/p3/Fallout3.exe を自分で md5sum）
- 正典本体 行33936–34029 を自分で全読（ra-190/canon_body.txt に抽出保存）
- バイナリ 0x438510–0x438ad6 を自分で objdump（ra-190/objdump.txt、392行）
- 定数を自分で .rdata デコード（fileoff = VA − 0xd9b000 + 0x999a00、LE）:
  20.0 @0x9b770c、600.0 @0x9b7710、1000.0 @0x9b36d4、0.3=0x3e99999a @0x9b754c、
  −1.0 @0x9b22b8、vtable 0x00db8d18 の先頭ワード 0x00433bc0 @0x9b7718 — 全て一致。

## 判定: PASS

### 差異1（unk00 最終値0）— 修正一致
- 正典 行33937–33940: 初期化子 unk00(DAT_00db8d18) の後に本体 memset(this,0,0xc4)。
- バイナリ: 0x43853f `mov [esi],0xdb8d18` → guard1 tag=10 設定 0x4385a8 → 0x4385b2 push 0xc4 / push 0 / push esi → 0x4385be memset 呼出。
  関数範囲全体で `[esi]`（+0）への書込は 0x43853f の1件のみ（自分で grep 確認）＝ memset 以後 +0 書込なし。最終値 0。
- 実装: 退避・復元を廃し `m = Manager::default()` で全体ゼロ化。順序も guard:10 の後・memset ログの位置がバイナリと一致。

### 差異2（コピー先 0x1067b2c）— 修正一致
- 正典: `DAT_010f2c28 = FUN_004f31a0; DAT_01067b2c = DAT_0106cc2c; DAT_010f2c24 = FUN_004f5ac0;`
- バイナリ: 0x43870a `flds 0x106cc2c` → 0x438710 2c28 格納 → 0x43871a `fstps 0x1067b2c` → 0x438720 2c24 格納。
  格納順序は 2c28 → 7b2c → 2c24 で正典・実装と一致（cc2c のロードが 2c28 格納より前だが、
  2c28 と cc2c は別アドレスで干渉せず計算トレース上等価）。
- 実装: フィールドを d_7b2c へ置換し `g.d_7b2c = g.s_cc2c;` を同位置に配置。

### 差異3（guard2 評価→復元→分岐）— 修正一致
- バイナリ: tag=0x12 設定 0x438762 → 0x4387c8 `cmp dword [0x106cd30],1`（tag はまだ 0x12）→
  0x4387cf ca70 格納（条件・tag に干渉しない）→ 0x4387d9 tag 復元 `mov [edi+0x298],ebp` → 0x4387df `jle`（符号付き）。
- 実装: `let skip_small = g.cd30 <= 1;`（i32 符号付き）を tag=0x12 の間に評価し、
  評価時点の tag を `eval_cd30:tag={}` でログ記録（観測可能）→ tag 復元 → 評価済み条件で分岐。順序・符号性とも一致。

## diff 自分で実行（ra-190/diff_171_175.txt）
vv-171/crate → vv-175/crate の変更は、パッケージ名、差異3点の修正（lib.rs 3箇所）、
およびそのテスト（field_initial_values の unk00 期待値 0 への是正＋弁別テスト2件追加と
copy テストの改名・拡張）のみ。RA-184 が一致確認した項目（p4->unk20 本体呼出、割当サイズ、
コピー列順序・barrier 位置、SPr の Dec/Inc＋v01 形、定数群）は一切変更されていない。

## 全経路走査（未指摘差異の探索）
正典94行とバイナリ全命令を要素単位で再走査し、差異3点以外に新規差異なし:
ec80=1→56c210 順序（0x4385c6/d0）、コピー列全件（値・型・順序、79455/79478 のロード
インターリーブ含め最終トレース一致）、二乗 fmul st,st（0x438650）、one 5格納＋0.0f、
barrier 位置（7b28 後・7b24 前）、unk08 0x28＋v01（vtable+4 呼出 0x43874a-56）、
guard2 内 4c1cf0→aa5000(0x5c)→432800(0x30)、444db0(0x5b8)→442330((int)p1)、
6dda40(0x1c8)、6cfe80/6d4660 順序、cb70 下限 (e9cc+2)*e9cc+1 の unsigned jae（0x43889b）、
cnt 下限1 unsigned、PSlot ループの ccd0/cb70 毎回再読（0x438900/0x438915、実装も条件で再読）、
0x7fffffff×6 の順序、unk44/unk40=0、unk0c=p2 の格納が DerB0 確保呼出より前（0x43894e→0x438951）、
DerB0 G確保 0xb0・基底 82ea60(0)・vtable 0xdb88f4（0x438970）、v55 は vtable+0xdc・引数1、
unk1c 二段条件（0x4389af-b9）、unk20 本体呼出（0x4389c4-9cd、ちょうど1回）、
sq による caf0 下限 unsigned、d708=0x434100 の格納が 56d7f0 確保より前（0x438a1c→0x438a26）、
56d7f0 引数 (20.0,600.0,1000.0,0.3)、SPr 代入（0x438a72-aaa、old!=new・Dec→0でv01・格納・Inc）、
unk5c=0（0x438ab8）が guard1 復元（0x438abb）より前 — 全て実装と一致。

## テスト自分で実行（証拠ではなく弁別性の確認）
- 修正形: flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（ra-190/target、使用後削除）で
  cargo test を自分で実行: 13件全合格（ra-190/test_new.log で実ログ確認）。
- 自分で作った mutant（ra-190/mutant*、VV-175 の mutant は使っていない）:
  - 3点同時復元: 9合格・4失敗（ra-190/test_mutant.log）。失敗は差異1→field_initial_values＋
    unk00_final_value_is_zero、差異2→copy_destination_is_7b2c_field、差異3→cd30_evaluated_before_guard2_restore。
  - 単一点 mutant×3: 差異1のみ→2失敗（上記2件）、差異2のみ→1失敗（copy_destination_is_7b2c_field）、
    差異3のみ→1失敗（cd30_evaluated_before_guard2_restore）。各差異と弁別テストが1対1に対応。
  RA-184 時点で検出不能だった差異1・2 も、現テストでは検出可能になったことを確認。

## 記録
- 台帳フリップなし（コーディネーター経由）。PC 未接触。鍵素材未接触。
- 作業ファイル: ~/workspace/openfallout3/ra-190/（objdump.txt、canon_body.txt、diff_171_175.txt、
  test_new.log、test_mutant*.log、mutant/ mutant1-3/）。target 類は全て削除済み。
