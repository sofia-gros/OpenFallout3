# S2-RA-184-STATUS — 00438510 独立再照合（RA-184、判定のみ・コード編集なし）

開始: 2026-12-08 13:11 JST / 完了: 同日
バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓
正典: f3blk_00420000_o2.cpp 行32977–34029（1,053行）。本体コンストラクタ行33936–34029 を全読、
型宣言群 行32982–33932 も精査（SPr 行33709–33721、QObj/RObj、DerB0/FUN_0082ea60、TagGuard 等）。
バイナリ照合: objdump 0x438510–0x438ad6（ra-184/objdump_438510.txt に保存）。

## 判定: MISMATCH（差異3点、うち実質2点＋順序1点）

### 差異1（実質）: unk00 の最終値 — memset が vtable を上書きする
- 正典 行33937–33940: 初期化子 `unk00(DAT_00db8d18)` の後に本体で `memset(this, 0, 0xc4)`。
  unk00 への最後の書込は memset であり、最終値は 0。
- バイナリ: 0x43853f `movl $0xdb8d18,(%esi)` → 0x4385b2 push $0xc4 / 0x4385be memset 呼出。
  以後 +0 への書込は範囲内に存在しない。最終値 0 を裏付け。
- 実装 (vv-171/crate/src/lib.rs): 「vtable と unk6c を除く全フィールドのゼロ化」として
  vt を退避・復元し unk00 = VTABLE_TOKEN (0x00db8d18) を返す。テスト field_initial_values も
  VTABLE_TOKEN を期待値として固定しており、差異を検出できない。
- VV-171 の主張「memset 0xc4 相当の全ゼロ化を復元」は unk00 については不正確。

### 差異2（実質）: コピー列 DAT_0106cc2c の書込先
- 正典: `DAT_01067b2c = DAT_0106cc2c;`（2c28 への関数ポインタ格納と 2c24 の間）。
- バイナリ: 0x43870a `flds 0x106cc2c` → 0x43871a `fstps 0x1067b2c` で裏付け。
- 実装: Globals に d_7b2c フィールドが無く、`g.d_2c2c = g.s_cc2c;` と別アドレス相当の
  フィールドへ書く（正典 extern 一覧に 010f2c2c への書込は本行に無い）。
  TRACE.md 自身の一覧（01067b2c←0106cc2c）とも実装が食い違う。
  テスト global_copies_and_constants はこのコピーを検証していない。

### 差異3（順序）: guard2 復元と cd30 条件評価の順序
- 正典: `if (DAT_0106cd30 <= 1) goto skipSmall;` は guard2 ブロック内 — 条件評価は tag=0x12 の間に行われ、復元はスコープ退出時。
- バイナリ: cmp は 0x4387c8（tag はまだ 0x12）、tag 復元は 0x4387d9、分岐 jle は 0x4387df。
  すなわち復元は「条件評価の後・分岐実行の前」。VV-171 の主張「スコープ終了は small 判定の前（0x4387d9 で確認）」は不正確（0x4387d9 は cmp の後）。
- 実装: tls.tag を復元してから `g.cd30 <= 1` を評価しており、TLS 書込と条件読取の評価順序が正典・バイナリと逆。最終値と「復元が small 確保より前」という関係は一致するが、条件評価の順序は一致しない。

## 独立に裏付けた一致項目（PASS 部分）
- p4->unk20 本体呼出: バイナリ 0x4389c4 `mov 0x20(%eax)` → null 検査 → 0x4389cd `call 0xaa2d00`。
  実装は本体で getter をちょうど1回評価（p4 null / sub20 null 時は 0、二段条件）。VV-163 の MISMATCH 本体（snapshot 化）は VV-171 で解消されていることを確認。
- memset サイズ 0xc4（0x4385b2）、guard1 tag=10 設定 0x4385a8・復元は unk5c=0（0x438ab8）の後 0x438abb。
- 大域コピー列: 差異2の1件を除き正典順序と一致。barrier は 67b28 格納の後・67b24 格納の前（正典どおり）。
  二乗 FUN_00f79ae4 は 0x438650 `fmul %st,%st`、one の5格納＋0.0f、コピー元 -1.0 は 0x00db38b8。
- 割当サイズ（バイナリ push 即値で全件確認）: 0047bab0=0x28, 00aa5000=0x5c, 00432800=0x30,
  00aa9df0=0x10, 00444db0=0x5b8, 006dda40=0x1c8, DerB0=0xb0（Gヒープ 0x89eb90）, 0056d7f0=0x44（Gヒープ）。
  型宣言のフィールド数とも整合（47bab0=vptr+int×9、aa5000=int×23、432800=int×12、aa9df0=int×4、
  0082ea60/DerB0=vptr+int×43、56d7f0=vptr+refs(+4)+int×15、this=0xc4 で unkc0 は +0xc0、QObj の unk20=+0x20 / unk28=+0x28）。
- cd30<=1 での small skip（jle 0x4387df）、(int)p1 を FUN_00442330 へ、呼出列 56c210 / 4c1cf0 / 6cfe80 / 6d4660 の回数と順序。
- cb70 下限 (e9cc+2)*e9cc+1（lea/imul、unsigned jae 0x43889b）、cnt 下限1（unsigned）、
  PSlot ループは ccd0/cb70 を毎回再読（0x438900 / 0x438915、実装も再読）。
- 0x7fffffff×6（24,28,2c,30,48,4c）、unk44=unk40=0、unk0c=p2、DerB0 基底 FUN_0082ea60(0)
  （0x438968 push 0 → 0x43896b call）、DerB0 vtable 0x00db88f4（0x438970）、v55 は vtable +0xdc=slot55・引数1。
- unk1c の二段条件（+0x28 → +0x1c、0x4389af–b9）、sq による caf0 下限、DAT_0116d708=0x00434100（0x438a1c）。
- SPr 代入: 正典 SPr::operator=（行33709–33721）とバイナリ 0x438a72–0x438aaa が一致
  （old!=new 検査、old があれば InterlockedDecrement(&old->refs@+4)、0 なら v01、格納、new があれば Increment）。実装 ref_assign も同形。
- 定数の自己再デコード（.rdata fileoff = VA − 0xd9b000 + 0x999a00、LE）:
  20.0 @0x9b770c (00 00 a0 41)、600.0 @0x9b7710 (00 00 16 44)、1000.0 @0x9b36d4 (00 00 7a 44)、
  0.3=0x3e99999a @0x9b754c (9a 99 99 3e)、−1.0 @0x9b22b8 (00 00 80 bf)、
  vtable 0x00db8d18 @0x9b7718 の先頭ワード 0x00433bc0。全て TRACE の主張と一致。
  0056d7f0 の引数順もバイナリの flds 逆順プッシュで (20.0, 600.0, 1000.0, 0.3) と確認。

## テスト自己実行（証拠ではなく参考記録）
flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 target (ra-184/target、使用後削除) で
cargo test を自分で実行: 11件全合格を実ログで確認。ただし差異1はテストが誤った期待値を固定し、
差異2はテスト未検証のため、全緑は上記 MISMATCH を覆さない。

## 記録
- verdict: ~/workspace/openfallout3/ra-184/verdicts.tsv に MISMATCH を記録済み。
- 台帳フリップなし。PC 未接触。コード編集なし。
