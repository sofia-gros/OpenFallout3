# S2-RA-04 STATUS (独立再監査 / 判定者≠実装者) — 完了

- 開始: 2026-12-07 15:25 JST / 完了: 2026-12-07 15:4x JST / VM only / 読み取り専用監査 + スコープテストのみ（コード編集・コミットなし）
- 対象 canon file: src/f3staging/f3blk_00a20000_od.cpp（台帳 audit/chunks/ledger-G031.tsv、17行）
- 最終形: vm-drafts/vv-02i @ 6b81d85（VV-02 の 6d1d873 の上に VV-02I の 6b81d85）
- 監査方法: 台帳トレース + 正典本文（f3_decomp 原本および VV-02 の canon 抽出ファイルで本文を再読）から要素記録を自ら構築し、
  最終形の移植コード（b054_* 群）と要素単位（条件評価と順序・反復回数と順序・代入/計算/呼出順序・副作用・定数）で突き合わせた。
  VV-02 / VV-02I の記録は参照したが判定は独立に再導出した。

## 対象14行と verdict

### VV-02 が自ら修正した12行 — 全て PASS

| VA | 移植側 | verdict | 再監査で確認した要点 |
|---|---|---|---|
| 00a26440 | contact: process_contact_atom | PASS | 正典は left=count-1 の事前ガード付き do-while（count=0 では実行されない）→ for ループと等価。イベント→bodyA/bodyB コールバック順、restitution 復号、bound 分岐の params 構築（maxImpulse!=0 のときだけ表引き）、rejected 時の type=1 イベント、else 側の二重精度 inverse（1.000000013351432e-10）と impulse/projected の演算順、末尾の owner entity flags &= ~1（無条件）まで 1:1 |
| 00a26f20 | contact: solve_single_contact | PASS（呼出レベル） | basis/perpendicular を正典ローカル本文と照合（least/first/second の更新順、r(first)=v(second), r(second)=-v(first)）。identity 側は対角行列、非 identity 側は RotatedInverseDir + setDiagonalMul（列 j × 対角 j）→ 行列合成シーム → inverse。書戻し順（A線形→A所有者→B線形→B所有者→A角→B角、所有者は kind!=7 のみ）1:1 |
| 00a29960 | contact: ClassCopyOwner::copy_class | PASS（呼出レベル） | previous/required/capacity&0x3fffffff、grown=capacity*2（required>=grown なら required）の成長規則、親変換（親がある場合のみ）→名前選択→列挙複写→メンバ複写（引数順: メンバ列・元の列挙列・複写済み列挙列）→既定値複写の呼出順 1:1。増分 count の確定位置と record 配置はメモリ層モデル差として吸収（観測可能な呼出列・値は同一） |
| 00a2ea30 | gsk: triangle_plane_distance | PASS | e1=v[2]-v[1], e2=v[0]-v[2], cross、invLength の 0 ガード（sq!=0 ? 1/sqrt : 0）、q との内積<0 で反転、delta·out を x,y,z 順に加算 1:1 |
| 00a2f9e0 | gsk: gsk_closest_point_normal | PASS（呼出レベル） | switch (dimA<<3)\|dimB の全分岐を正典本文と照合。0x09: w は置換前の dot（lastNormal·(A0-B0)）で計算される点、dot*1000<lenSq の条件、else は len で正規化し w=len。0x12: 最近接線分シーム後に cross、成分二乗和 sum、lenSq*0.001>sum*sum の分岐、normalize3IfNotZero。default は出力不変（入ってきた現在値をそのまま返す）1:1 |
| 00a30fb0 | gsk: gsk_linear_cast | PASS（呼出レベル） | eps=0.001、radiusAB（shapeB 有無）、hitFraction=0/dist=1e7 初期値、while dist²>radiusEps²、支持点 dedup（xyz 等価で break）、dotVW>0 → dotVR>=0 で false / hitFraction-=dotVW/dotVR / >=1 で false、reduceDimension != OK で returnTrue 側へ、毎回 verticesA[0] を引く正典逐語の dist 更新、\|dV\|²<1e-10 が 3 回で break、上限 1024 の創作は無い 1:1 |
| 00a32da0 | gsk: gsk_get_closest_points | PASS（呼出レベル） | 正典本文を全読して照合: transformPoints 入口、loopCounter/epsSq*=2、featureChange は符号付き差分の OR、終了条件3項の OR 順、侵入時は handlePenetration 後に最終ブロックへ break（OK を返す）、doNotHandle 時は (3,1)/(1,3) に丸めて PENETRATING、supportState は 8/-8、奇数回 A 拡大→B 拡大（常時）→偶数回 A 拡大→break の構造、calcSupportDistSquared = d*\|d\| と switch 落下（case3→case2→default）1:1 |
| 00a35270 | manifold: extended_gsk_process | PASS（呼出レベル） | ReadCache の nibble 分解（maxDimA=flags&0xf, maxDimB=flags>>4, dimA=countA, dimB=countB）、頂点変換→GSK 本体→featureChange 時の書戻し→出力構築の順、normalInWorld の列結合（w=0）、dist=distance-radiusA-radiusB、dist<tolerance 時の pointA 補正と pointBinB の列内積（w=0.0f）、bool 戻り値 1:1 |
| 00a38200 | manifold: gsk_manifold_to_contact_points | PASS（注記付き） | 変換成功時のみ dist 計算（distA=radiusB-dist、dist-=radiusSum、dist<keepContact で commit して continue）、失敗時は id!=0xffff で removeContactPoint、末尾要素と入替えて i 再処理、oldNum>numPoints のときだけ garbageCollect。正典 GC（MAX_VERTICES=16 の範囲内）: used の立て方（verts[0],[1] 常時、dim>=3 で [2]、dim==4 で [3]）、oldToNewMap の d/d16 走査、numVertsA=map[numVertsA]>>4、numVertsB=d-numVertsA、全特徴の vert 再割当 1:1。moveVertexIds（頂点 ID 配列の物理的移動）は分離保持モデルで ID 値が同一に保たれることで吸収（VV-02 の注記に同意）。注記: 正典 GC は numVertsB=0 のとき未初期化の map[numVerts] を読むが、これは正典が定義された結果を持たない領域で一致対象外 |
| 00a3bc00 | boxbox: box_box_check_intersection | PASS | 面軸2組（Dir/Inverse の向きは正典通り）、辺軸3組の vWidth 全9成分を正典本文と1成分ずつ照合（aRb_(r,c)×半径の組合せ一致）、vXprodLengthInv の組 (C2+C1)/(C2+C0)/(C1+C0)、sub→rsqrtAll3(+1.192092896e-07)→mul→member tolerance 比較→selectIfGT3(>1000 で -1e17) の順、sepDist 格納先 [2],[3],[4] 1:1。シーム無し |
| 00a3d7c0 | boxbox: box_box_find_closest_point | PASS（呼出レベル） | 最大8回の棄却ループ、走査（5群×xyz、厳密 >）、sepFeature<=2 面A / <=6 面B（featureIndex=sepFeature-4）/ それ以外 辺-辺（fI=sepFeature-8, A=fI>>2, B=fI&3）の配送、findInManifold→1 / isValid→2、棄却時の該当レーンへ -3.40282e+38、尽きたら 0 1:1 |
| 00a3e820 | boxbox: box_box_calc_manifold | PASS（呼出レベル） | 正典本文と照合: initWork→refreshManifold→queryNormalConsistency、!requestNormal && isComplete で早期 return、minDist は全点の最小（min は順序非依存で正典の初期点選択と結果同一）から tolerance(0)*0.05 を引き setAll3、点無しでは tolerance4 全体、SUCCESS 時のみ findClosest、requestNormal && valid の内側でだけ calcNormal（bool は valid==2）と initialized 時の consistency check、valid==2 のときだけ addPoint→成功時 findAdditional 1:1 |

### VV-02I が実装した2行 — PASS（保留3件は下記の通り非ブロッキングと裁定）

| VA | 移植側 | verdict | 再監査で確認した要点 |
|---|---|---|---|
| 00a2b910 | agent_1n + core + tim | PASS（HOLD-1/2/3 裁定済み） | 正典本文（1546-1908行）を全読して照合。ストリーム列挙 (NULL=0, END=1, CALL=2, CALL_FLIPPED=3, TIM=4, TIM_FLIPPED=5, CALL_AGENT=6)、Local1n 比較（== と > はキー B のみ、writeTo は A=0xffffffff）、生成時フィルタは B キーのみ・agentType=(bodyA 形状種別, 子形状 B 種別, predictive)、TIM/通常の生成レイアウト（time=-1.0、法線ゼロ化）、破棄時 agentData オフセット ((cmd&0xe)==4 ? TimEntry+1 : PaddedEntry+1)、CALL_AGENT の進み = 16+16、CALL_FLIPPED の setFlipped 範囲と toi 反転条件（oldToi != 現在値）、TIM 通常版（戻し時間補正→共通計算で上書きされる正典の癖まで再現、非連続 0.1、prevTemp.bodyB への形状設定）、TIM 反転版（戻し時間分岐なし、非連続 0.5、初期化直後の prevFlippedTemp.bodyB へ反転入力 bodyB の形状コピー、その後の bodyA へ modifiedBodyB 形状という交差）、早期終了（dist>=tolerance で法線 w 更新、接触点0→素通り、それ以外→cleanup、numTim++）、セクタ確定条件 (next + used <= capacity-80)、expandAt ガード、終了時の setSize(currentSectorIndex+1)、潜在接触の差替→weld→旧値復元、bodyB の親復元 1:1 |
| 00a2c5b0 | agent_nm + core + tim | PASS（HOLD-1/2/3 裁定済み） | 正典本文の Nm 固有要素を照合。LocalNm（== は両キー、> は B 優先→A、writeTo は両キー）、extractShapes（B 先・A 後、抽出済みキーキャッシュ初期値 0xffffffff 両方、変化時のみ取得）、生成時フィルタは両コンテナ+両キー・agentType=(子形状 A 種別, 子形状 B 種別)、TIM 再導出（通常: bodyB←B・bodyA←A／反転: bodyA←B・bodyB←A の交差は正典通り）、反転時の接触点操作は flip()（1n の setFlipped と区別されている）、許容誤差は input の tolerance、潜在接触/weld 後処理なし。共通骨格は 00a2b910 と同一で上記の通り一致 |

## HOLD 裁定

- **HOLD-1（newKeys 終端センチネル）— 非ブロッキング（PASS を妨げない）**。
  根拠: 正典の両本体は newKeys を無条件に参照し続けるため、呼び出し側が終端なしの配列を渡した場合の正典の挙動は配列外読み＝定義された結果を持たない挙動であり、RULES.md により一致対象外。
  呼び出し側の契約は本ファイルの正典本文からは確認できない（呼び出し側は別ファイル）。ただし、終端センチネル（0xffffffff）が配列の要素として含まれる契約なら移植は正典と完全一致する: センチネルキーは全実キーより大きいため残り全エントリが破棄側に流れ、破棄側ではキー位置が進まない点まで正典通り。移植の「尽きたらコピーフォワード」防御モデルが正典と食い違うのは、終端なし配列が尽きた後の領域だけであり、それは上記の通り正典未定義の領域に限られる。
  条件: 将来、呼び出し側の正典行を検証するレーンが「終端なし配列 + 尽き」を前提とする契約を発見した場合は本裁定を再審すること。
- **HOLD-2（ポインタ寿命の値モデル吸収）— 非ブロッキング（現代化層の範囲内）**。
  根拠: 読みセクタの delete タイミングそのものはメモリ/アロケータ内部であり RULES.md の現代化層に該当。ゲームに見える挙動（最終 track の内容、コールバック順序、未読セクタを上書きしない expandAt ガード）は移植が正典の操作列（take + 空スロット + insert）をそのまま写しており一致する。解放タイミングに依存する計算は正典本体のどこにも無い。
- **HOLD-3（接触点 setFlipped/flip の内部意味論）— 本2行については非ブロッキング**。
  根拠: setFlipped の中身（position への addMul と法線 neg3）および flip() の中身は接触点型側の別 VA の行の計算であり、本行群の計算は「oldResultBegin 以降の新規接触点それぞれへ、順に、反転操作を1回呼ぶ」ことと「toi.time が変わった場合のみ toi を反転する」条件であり、これは移植に完全に表現されている（呼出箇所・対象範囲・順序・toi 条件まで照合済み）。toi flip 自体（法線 neg3 + キャッシュ反転）も移植側にモデルがある。接触点型の行はその行の再監査で setFlipped/flip 内部を別途判定すべき事項として申し送る。

## 対象外3行の確認
- 00a36e30 / 00a3d0e0 / 00a3d5d0: 最終形に存在し未変更であることを確認した。VV-02I のコミット 6b81d85 が触ったのは agent 系ファイル + lib.rs + agent テストのみで、manifold/boxbox ファイルは 6d1d873 時点から byte 単位で不変。3関数（gsk_manifold_convert_feature / box_box_add_additional_edge / box_box_add_additional_edges）とも最終形に存在する。

## テスト実測（独立実行）
- コマンド: vm-drafts/vv-02i で flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + CARGO_TARGET_DIR=target_priv_ra04（private、使用後削除済み）+ cargo test -p fo3_physics
- 結果: exit 0、**66 passed / 0 failed**（lib 42 / agent テスト 14 / b054 統合テスト 7 / cell_unload 1 / world_object 2 / doc 0）。VV-02I の報告値と一致。git status は clean（監査は読み取りのみ、コード変更なし）。
- 逆コンパイル由来識別子の混入: b054_* 全ファイル（src + tests）に該当パターン 0 件を grep で確認。

## 結論
- 対象14行: **PASS 14 / MISMATCH 0 / HOLD-CONFIRMED（ブロッキング）0**。
- 対象外3行の未変更確認と合わせ、本ファイルの17行は全て flip 可能と判定する（flip 自体は台帳側の操作であり本レーンは行わない）。
