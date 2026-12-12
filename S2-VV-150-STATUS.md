# S2-VV-150 状態（修正レーン: f3blk_00600000_o2.cpp RA-158 MISMATCH 8行）

- 開始: 2026-12-08 09:38 JST
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓
- 証拠採取済み: vv-150/evidence/ に逆アセンブル6件＋.rdata LE 照合
  - 00600070: 0x600103 movw $0xec,0x18(ctor) / 0x60012f orw $1,0x18(対象オブジェクト) ✓
  - 00601de0: 0x601def push $0xb8=184 → call 0x89ec10 ✓ / 00603740: 0x60374f push $0xbc=188 ✓
  - 00603c60: standalone Virt98 は 0x603cdb（GetObj/size前）と 0x603d5f（Virt60後）の2箇所。0x603ce7/0x603d38 は GetObj 内包分（object_of seam 側）✓
  - 00605ed0: 0x605f68-72: or $-1 → [ebx+0x18]=-1, [ebx+0x1c]=-1, byte [ebx+0x40]=0 の順 ✓
  - 00606bc0: 0x606ca7 fldl 0xe026f8 (double -2.0) で endPoint の double 演算、0x606c8d fsts で parameter 格納 ✓
  - 0061bd10 .rdata LE: 0xe035c0 off 0xa01fc0 "%.0f" / 0xdc0cd0 off 0x9bf6d0 "%.1f" / 0xdc0ccc off 0x9bf6cc "%d" / 0xe035c8 off 0xa01fc8 "--" / 0xe035cc off 0xa01fcc "%s (%i/%i)" ✓
- 修正済み: 0 / 8（これから後継コピーで実施）
- 修正済み: 8 / 8（後継コピー vv-150/work/ の5クレートに適用、弁別テスト追加済み。これから実行）
- テスト実測（裏付けのみ）: 5クレート合計 375 passed / 0 failed
  - reatk-b1-600000b: 53 / wv-a: 229 / reatk-b1-600000a: 45 / reatk-b1-600000: 19 / reatk-b1-600000c: 29
  - ログ: vv-150/test-logs/*.log、専用 target は実行後削除済み
- 差分: vv-150/full.diff（対象ファイル＋テスト＋lib.rs 登録のみ、他行不変を diff -rq で確認）
- 台帳フリップなし、PC 接触なし、鍵素材接触なし
- 完了: 修正済み 8 / 8
