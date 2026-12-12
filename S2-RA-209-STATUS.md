# S2-RA-209 STATUS — 004fb3f0 (f3blk_004e0000_o2.cpp) 独立再照合

- 開始: 2026-12-08 16:27 JST / 完了: 2026-12-08
- 対象: 正典本文 004fb3f0（1654行、本ファイル最大）。判定対象は VV-205 最終形 ~/workspace/openfallout3/vv-205/crate の load_3d。
- 判定者≠実装者: VV-205 の記録は全て主張として扱い、正典＋バイナリで自ら裏付けた。
- 段階: [x] md5確認 [x] 正典切り出し・行数検証・プリアンブル精読 [x] 最終形精読 [x] 要素照合 [x] faultモデル化検証 [x] テスト再実行＋自作mutant [x] 判定

## 判定: PASS

## 自分で確認した裏付け
- バイナリ md5: work/p3/Fallout3.exe = cca1519163124089e768cfe336c416a5（申告一致、自分で md5sum）。
- 正典切り出し: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp 行38712 (@f3 0x004fb3f0) 〜 行40365（次マーカー 004eb390 は40366）= 1654行。自分の切り出し (ra-209/canon_mine.cpp) と VV-205 の canon_004fb3f0.cpp は diff 一致。
- units.json: units[161]/functions[418] が address 0x004fb3f0 / symbol ?FUN_004fb3f0@Reference@Sol4fb3@@... / size 3105 で束縛（自分で読んだ）。
- バイナリ実証（自分の objdump / バイト読み）:
  - プロローグ 0x4fb42d–0x4fb44e: flags(0x8(%ebp))>>0xb (Disabled) と 0x1079858+0x244>>1 (IsLoading) を stack へ snapshot し、その後 Deleted (>>5) 判定。snapshot が早期 return より前という主張は正しい。
  - water: call 0x4371b0 が 0x4fb47f と 0x4fb48d の2回（連鎖2回評価 ✓）。
  - Reset: 0x4fb620 `orl $0x4000,0x30(%edi)` — NeedsReset 判定 (0x4fb613–61e) からここまで scene (%edi) の null テストなし＝無条件呼出 ✓。
  - Random: 0x4fb77a call 0x456900 → xor edx / mov $0x3e8 / div (unsigned) → fild → 0x4fb79a fdivl 0xDBA730 → fstps f32。double@VA 0xDBA730 は自分で LE 復号し 100.0 を確認。
  - bounds 尾部: 0x4fbf60 call 0x4f01b0 の直後 null テストなしで `mov (%esi),%edx; mov 0xbc(%edx),%eax; call *%eax` (UpdateBounds) ✓。書式文字列 VA 0xDCF3D8 = "WATER: Trying to load water object '%s' (%08X) without multibound data..."、VA 0xDBAB78 = "%s" を自分で読んだ。
  - 回転: 被呼出 0x468d80 を自分で逆アセンブル — flds→fsincos→ [m00=cos, m01=sin, m02=0; m10=-sin, m11=cos, m12=0; m22=1] を構築。0x4752c0 は result[i]=Σ row_i·v（x 成分は m00*vx+m01*vy+m02*vz から確認）。よって方向 (0,1,0) → (sin z, cos z, 0)。最終形の push_direction=[sin, cos, 0] と一致。hold なしの主張は正しい。
  - ゲート短絡: 0x4fb4e7 scene null なら 0x40cdd0 呼出をスキップ、非null なら呼んで null でブロック退出 — 最終形の gate 形と一致。

## 要素照合（正典本文 vs 最終形、全項目）
プロローグ snapshot 順序 / water 連鎖2回 / Get3D の TLS 分岐と入口 IncRef / ゲート短絡＋ブロック内2回目の source getter / スマートポインタ代入（同値 no-op、変化時 dec旧→格納→inc新）・出口 DecRef / source 分岐の transform コピー・w=0・Flag(1) の !=0x107165c 述語 / create 分岐 / immediate の fac30 vs direct+AddRef / collision 取得と FUN_004e5f60(2,_) / Reset 無条件＋ClearReset / destructible 3段（modifier gate、DamagedFlag 短絡付き b6a0 probe→e060、2回目 lookup の b290→f3de0） / tex model query 無条件・apply のみ gate / Special 無条件呼出 / actor43 取得・後段 72a130 / havok 二分岐 / 位相値（下記） / type40 は baseFormSlot20 コピーで判定 / b2b280 へ Flag150 を実引数 / SetPosition→回転取得→SetRotation の順 / fixup（8d7880 off→Update×2→8d7880 on→diff=position−WorldPosition（null 時ゼロベクタ fallback）→position+=diff→SetPosition） / 8da3b0 / owner は root 非null かつ Child 非null / adbf90 / 第2述語 base==0x1071644||==0x107166c（第1述語と分離 ✓） / enable 連鎖（GetEnableData 3回・FUN_00423840 2回） / SetScale=|getter| / f9c50 / actor42（body 非null 時のみ SetFlag(IsDead(0),1)、FUN_0055ac50 は無条件） / 8268a0 / actor（701b40、GetProcess 3回評価で level0 のみ捕捉→731ad0→Update、actor43 cleanup） / 死体アニメ分岐（32e10→IsDead(1)→ComputePositionAtTime 3回評価→seq165→!menu snapshot、not-knocked: GetEnd 2回評価し SetCurrent/462020/45f3c0、knocked: 7d80 gate→timing 経由 462020/45f3c0→回転行列で方向→physics gate→9158c0→SetState(4)） / 56fdc0 条件付き eef20→ded0→4f2a30→4eed40 / Flag15C・FlagB8 tail / light30・light35 両ブロックのノード単位走行（終了条件・呼出回数・Find gate・manager 無条件） / linked（eca60 2回、LinkedScenePointer の IncRef→Find→スコープ終了 DecRef→Attach の順） / immediate の ClearTLS / bounds（f01b0→UpdateBounds 無条件→失敗時のみログ）。
- 相違ゼロ。D1〜D24 の修正は全て正典＋バイナリと一致する形で最終形に存在する。

## fault モデル化への見解: 妥当（PASS の範囲内）
最終形の fault は3箇所とも「event 記録＋即 return（finish() を経由しない）」:
1. Reset の null scene (fault_null_scene_reset)
2. tail type30 テストでの null base (fault_null_base_deref) — Flag15C/FlagB8 の後という正典の fault 位置も一致
3. bounds の null scene UpdateBounds (fault_null_scene_update_bounds) — f01b0 呼出の後という位置も一致
正典の crash ではプロセス終了により ScenePointer デストラクタ (DecRef) は走らず、後続呼出も一切走らない。最終形は3箇所とも finish() を bypass するので出口 DecRef event を出さず、fault 以後の event も出さない。fault までの呼出列・副作用・終了位置は全て保存されている。crash そのものではなく「記録して終了」である点は、呼出が戻らないという観測可能なトレースの範囲では正典と一致する（先例の無条件呼出再現と同等の扱い）。

## テスト再実行の実測（自分で実行、実ログ ra-209/test_main.log）
- 自分のコピー (ra-209/crate_mine) で flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR で実行: **27 passed / 0 failed**（VV-205 の主張と一致）。終了後 target 削除済み。
- 自作 mutant（自分のスクラッチコピーのみ、各1件ずつ弁別失敗を確認）:
  - water_once（連鎖を1回評価に）→ 26 passed / 1 failed（water_toggle_chain... が失敗）
  - bounds_guard2（UpdateBounds をガード化）→ 26 passed / 1 failed（bounds_update_is_unconditional... が失敗）
  - dir_swap（方向の sin/cos 入替）→ 26 passed / 1 failed（dead_actor_animation_knocked... が失敗）
- 判定根拠はテストではなく上記要素トレースに置く。テスト全緑は補助証拠に留める。

## VV-205 の根拠記述への訂正（判定とは別件）
- 「double 100.0 は .rdata fileoff 0x9B9D30 で LE 復号」— file offset が誤り。自分で PE セクション表から計算した正しい file offset は **0x9B9130**（VA 0xDBA730、.rdata RVA 0x99B000 / raw 0x999A00）。値 100.0 と VA の主張自体は正しい。0x9B9D30 のバイト列は 100.0 ではない。
- それ以外の VV-205 の根拠記述（アドレス・呼出回数・意味論）に誤りは見つからなかった。

- 台帳フリップなし / PC 不接触 / 鍵素材不接触 / /tmp 不使用 / 成果物ツリー (vv-205/crate) 無編集（作業は ra-209/ 内コピーのみ）
