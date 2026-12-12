# S2-RA-154 STATUS — f3blk_006e0000_o2 31行 独立再照合 (VV-143修正後)

開始: 2026-12-08 08:49 JST / 完了: 2026-12-08 / レーン: RA-154 (独立検証、実装者ではない)
対象: RA-148 MISMATCH 31行 (VV-143: 30行修正+006f8530無修正)
正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp / バイナリ md5 cca1519163124089e768cfe336c416a5 自分で確認済
成果物: ra-154/verdicts.tsv (全31行) / ra-154/canon_*.txt, dis_*.txt (抽出証拠) / ra-154/test-*.log (自前テスト実行)

## 最終結果: PASS 29 / MISMATCH 2
- MISMATCH 006fa160: VV-143 追加ステップは全て正典順序で正しいが、末尾呼出が1件欠落 (child->v449(this), バイナリ vtable+0x704)。下書きイベントは ChildCall(10)/ChildCall(189)/FinalCall の3件、正典・バイナリは v10/v449/v189/0x76dc50 の4呼出。原下書きからの既存欠落で RA-148 の「v10/v449/v189部は一致」は数え違い。
- MISMATCH 006fdb80: RA-148 の4点は response 有り経路では修正済み。残存: バイナリでは 0x765ee0 と 0x4e9050(topic) は response の null 判定「前」に無条件で呼ばれる (6fdbc8-6fdbe6) が、下書きは Some(response) 内でのみイベント化し None 経路で両呼出が消える。副次: flag78 の初期値が下書き内で true 固定 (フィールド入力でない)。

## 006f8530 裁定 (最重要): PASS — VV-143 の無修正が正しく、RA-148 は false MISMATCH
- バイナリ実測 (6f8530-6f8593, 自分で逆アセンブル): form=[esi+0x1c] キャッシュ → call 0x4130d0 (list) → vtable+0x48 を 0x80000000 で呼出 (actor_mark 実在) → call 0x40e350 (entry) → owner=[entry+0xc] → *outOwner 書込 → call 0x4a7c60 ×2 (2回目結果を採用) → [this+0x60] vtable+0x12c 呼出 (container_dispatch 実在) → return。
- 現行正典テキスト (f3m_006f8530) 自体も vf48(0x80000000) と container vf12C を同順序で含む。RA-148 の前提「正典に無い」は現行正典・バイナリ双方に否定される (RA-148 は古い/別抽出を見た可能性)。
- 下書き settle_owner (a-crate m06) は VV-143 で無変更 (原ツリーとの diff で確認) のまま全トレース一致。

## 自分で裏付けた検証点
1. 符号性: 006f43c0 cmpl $0,[+0x6c]+jbe=符号なし / 006f7540 cmpl $2,[+0x28]+jge=符号付き (push 0x1b=27, orl $4 も確認) — 両修正とも正しい。
2. empty_body 実体化3行 (006f5d00/006f5d80/006f6bc0): バイナリ命令列と要素一致 (getter 回数・順序、fsub 方向 first-second、scale 乗算、条件付き書込 +0x8/+0xc、フラグ 4/0x8000、006f6bc0 は getter(0x0D)→FUN_00543420(0x16,this,&value))。
3. 定数: 自分で LE デコード — 0xe010d8 fileoff 0x9ffad8 = 00 00 40 3f = 0.75f / 0xf5e2f0 fileoff 0xb5c4f0 = 00 00 a0 40 = 5.0f。
4. 006fe810 被呼出 0x477b20: 自分で逆アセンブル — fld x / fdiv y → call 0xc03350 (atan) → 象限補正 (+π: 0xdc0770 の double = 3.1415927410125732 を自分でデコード; y=0 時は π/2・3π/2 定数)。長さ計算 (sqrt) は皆無 → heading_angle への seam 訂正は正しい。
5. 006fa6a0: バイナリ真=orl 0x40000@+0x294・偽=andl 0xfffbffff。.bak 修正は set/clear で一致、テストも訂正済み。当該関数+テストは work 版とバイト同一 (ファイル全体の同一ではない: 対象外差分あり)。原ツリーとの diff は当該6行のみ。
6. その他修正行: 引数追加 (006f4800/006f5120/006f5330)、解決値捕捉 (006f8a70/006f8af0)、TLS 書換/復元 (006f3bc0: fs:0x2c, [edi+0x298]=13→復元をバイナリで確認)、呼出順序等は正典トレースと一致 (詳細は verdicts.tsv)。
7. 差分範囲: 全作業コピーを原ツリー (step2-scratch-*) と実 diff — 変更は対象31行の関数/テスト内のみ。PASS 行の関数本体に変更なし。006f8530 の settle_owner を含む a-crate m06.rs は無変更。

## テスト実測 (自分で実行; flock 直列化, CARGO_BUILD_JOBS=2, 専用 target, 実行後削除済)
- b140: ok 29 passed (ra-154/test-b140.log)
- wv-f6e: ok 12 passed (ra-154/test-wv-f6e.log)
- a-crate: ok 33+29 passed (ra-154/test-a-crate.log)
- c-crate: ok 16 passed (ra-154/test-c-crate.log)
- b-crate: ok 19 passed (ra-154/test-b-crate.log)
- d2-crate: ok 9+15+12 passed (ra-154/test-d2-crate.log)
- short4: .bak を fo3_gamebryo_core へ差し替えて t_short4_006fa6a0 のみ実行 ok 1 passed (ra-154/test-short4.log)
※ テストの緑は判定根拠にしていない (判定は正典+バイナリ照合のみ)。

台帳フリップなし。PC 未接触。元ツリー無編集 (作業は ra-154/ 配下のみ)。
