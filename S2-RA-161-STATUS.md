# S2-RA-161 STATUS — 独立再照合: f3blk_00600000_o2.cpp 前半169行 (VV-148 part01–part06)

- 開始: 2026-12-08 09:36 JST
- 対象: part01(36) + part02(31) + part03(28) + part04(21) + part05(30) + part06(23) = 169行
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00600000_o2.cpp / vv-148/notes/canon_dump.txt
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe — md5 cca1519163124089e768cfe336c416a5 を自分で確認済み（一致）
- 重点: seam緩み自己申告行 (0060ee30, 0060ee60, 0060e360 seed dispatch, 00608a70, 0060efe0)、00604aa0 のバイナリ優先主張 (fldl 0xe026f8 / fmull 0xdc8050)

## テスト実測（自分で実行・実読）
- 自分の実行: `flock -w 1800 ~/workspace/.cargo-build.lock` + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR（ra-161-scratch/target、実行後削除）で `cargo test`（toolchain 1.99.1）。結果: コンパイル成功、unit test 0件・doc test 0件、test result ok。VV-148 の主張（コンパイル確認のみ・単体テスト0件）と一致するが、判定根拠には使っていない。
- 最終集計: 169行判定完了 — PASS 152 / MISMATCH 17。MISMATCH は 006030b0, 006061c0, 006078c0, 00608190, 00608510, 0060a610, 0060ba80, 0060d400, 0060ee30, 0060ee60, 0060efe0, 0060f590, 00610ca0, 00611db0, 00612210, 00612e40, 00614060。
- 判定一覧ファイル: ~/workspace/openfallout3/ra-161-scratch/verdicts.tsv（VA・判定・根拠要点。本 STATUS が根拠の正本）。

## 進捗
- 判定済み: 169 / 169 （part01–part06 全行完了）
- PASS: 152 / MISMATCH: 17

## 定数実測 (自分の PE リーダで LE デコード)
- 0xde7c24 f32=180.0 (off 0x9e6624) / 0xf69410 f32=25.0 (0xb67610) / 0xdcb248 f32=128.0 (0x9c9c48)
- 0xdb97e0 f32=2048.0 (0x9b81e0) / 0xe02598 f32=24.0 (0xa00f98) / 0xdfcd00 f32=64.0 (0x9fb700) / 0xdbf408 f32=1024.0 (0x9bde08)
- 0xe026f8 f64=-2.0 (0xa010f8) / 0xdc8050 f64=3.0 (0x9c6a50) — 00604aa0 の主張値と一致（命令レベル確認は part02 で実施）

## 判定一覧
### part01 (36行: 35 PASS / 1 MISMATCH)
- 006006b0 PASS: count2C=0→要素順に SetAt(key,total)/total+=size40/list.Add、旧buffer解放条件、alloc(total)、0x7f で total バイト充填、true。実装と一致。
- 00600900 PASS: sub初期化→m0=0→m38=0 の順序一致。
- 00600970 PASS: flags&3==3 のみ reference呼出 (target,0,0,1)、他は false。
- 006009a0 PASS: write(id,4,0)→write(point,12,0)→値書込(unk38,0)→member save の順序一致。
- 006009e0 PASS: read(this,4)→read(position,12)→read_id→lookup/cast の評価順、component load 最後。一致。
- 00600a40 PASS: x,y,z コピー後に value 代入。
- 00600a70 PASS: local(arg)→member(結果) の連鎖一致。
- 00600e40 PASS: n==0 無動作、dst<src 前方 / dst>src 後方、36バイト要素コピー。一致。
- 00600eb0 PASS: f68=35,f6c=1,f70=180(実測),f74=25(実測),f78=0、vector=共有零点、f8c/f90/f88=0 の正典順、flags b9b/b9c/b9d のみ true、ia8=3、bac=false。
- 00601480 PASS: キャッシュ有: key一致→slot3 で変換し終了／不一致→slot1生成→copy(pNew,old,arg2)→slot2解放→差替（key不更新）。無: slot1生成＋key=arg1。一致。
- 006015c0 PASS: sub save×2→24書込のオフセット/サイズ列が正典と完全一致→count（list無しで0）書込→反復ごとに list 再読し data+i*0x24 を save。
- 006017f0 PASS: size0/増加/縮小（clear && size<=capacity/4 で realloc）の分岐・代入順が正典と一致。
- 006019c0 PASS: table=e024e0→3語ゼロ→member table=db7764,count=0→increment→table=e02520→member table=e02514 の順序一致。
- 00601cc0 PASS: base→b0=128.0(実測)→table=e02538→b4=2048.0(実測)。
- 00601d60 PASS: base load→4バイト読×2。
- 00601da0 PASS: base load→b0,b4 各4バイト読。
- 00601e10 PASS: 代入順（68,6c,cd,ce,c0,cf,d0,bc,d1,table,c4,c8=50,cc=1,両vector）が正典と一致、定数 24/128/64/1024/180 は実測一致。
- 00602060 PASS: byte@0x4c==2。
- 00602070 PASS: 差分→二乗和は y,x,z の加算順、loLen<hiLen の厳密比較。一致。
- 00602120 PASS: base save→12バイト×3 (0x28,0x34,0x40)→1バイト×7 (0x4c..0x52)。
- 006021d0 PASS: base load→同レイアウト読込。
- 00602370 PASS: manager取得成功時のみ lookup、property==expected で true。解放は item→manager の順、null 時は解放なし。一致。
- 006024a0 PASS: 同フローで property 返し、失敗時 -1。
- 006025c0 PASS: base save→9書込 (b0..c0 float, c4語, c8/d4 各12, e0 1バイト)→語数＋各語→点数＋各点。一致。
- 006027a0 PASS: 本体代入順 b4=1,c4=0,b0,b8,bc=0,c0=1、両点=零点、e0/e1=false、104/108=0。一致。
- 006028b0 PASS: base copy→float5＋c4→c8→has_d4 分岐（有:コピー／無:零点＋flag clear）→e1→record copy×2 の順序一致。
- 00602dd0 PASS / 00602df0 PASS / 00602e20 PASS: base後に 0xb0 の float/語コピー・書込・読込。
- 00602ef0 PASS: 0xb0 へ 0xdc4dc0 格納→base呼出の順序一致。
- 00602f90 PASS: base copy→member copy→value コピー。
- 00602fd0 PASS: base save→embedded slot呼出→value (0xd8) 4バイト書込。
- 00603010 PASS: base load→component table load→value (0xd8) 4バイト読。
- 00603050 PASS: subtable=dc4dc0→base破棄→flags&1 で sized free、サイズ 0xdc は正典構造体サイズと一致。
- 00603080 PASS: 3語＋float を引数順に格納。
- 006030b0 MISMATCH: 要素書込の引数が常に (0,12) で、正典の &arr.pBuffer[i]（要素ごとに12バイト進むアドレス）を表していない。count書込と末尾 0xc4(4)/0xc8(12)/0xd4(4) は一致するが、要素ごとの呼出引数トレースが異なる。

### part02 (31行: 30 PASS / 1 MISMATCH)
- 00603140 PASS: base→table=e02644（owner初期化子効果）→value=500.0→last=0.0 の順序一致。
- 00603350 PASS: base copy→reference代入 seam→member copy→distance→SetValues(position, GetWeight()) の順序・getter 1回一致。
- 00603520 PASS: 初期化子 b0=128 の後、本体 b4=2048→bc=2048→b8=128 の順序一致。
- 00603630 PASS / 00603670 PASS / 006036a0 PASS: base後に table=e026a4＋末尾語コピー／context書込(flag 0)／0xb8 の int 書込。
- 006036d0 PASS: formID!=0 のみ lookup+cast、結果を field へ戻し返却。
- 00603720 PASS: base (00601cc0)→table=e026a4→value=0。
- 00603800 PASS: table=e026e0→+0x2c へ dc4dc0→+4 へ dc4dc0 の格納順一致。
- 00603850 PASS: lower=FLT_MAX/upper=-FLT_MAX 初期化、要素の second を x,y,z 順に min/max、最後に自位置を同順で fold。min/max の同値時挙動も一致。
- 00603b90 PASS: ShouldShrink の分岐構造（capacity>0x400 時は quarter 判定に落ちない）、新容量式、head copy→destruct→tail copy 数 size-1（正典クセ再現）、size-- の両経路。一致。
- 00603e50 PASS: pool 保存→TLS thread→selected へ保存値→current と一致時のみ Select→pool=0→object 破棄＋aligned free＋0→buffer aligned free＋0 の順序一致。
- 006042c0 PASS: steps=(int)(length(dir)/step)、各歩 next=cur+dir*step の後 z を cur.z に戻し probe、最終 probe は to の z を cur.z に差替え、|dz|<64.0（0xdfcd00 実測）で成功。
- 00604aa0 PASS（バイナリ優先主張を自分で検証し確認）: 逆アセンブル 0x604aa0 で fldl 0xe026f8（f64 -2.0、LE実測 off 0xa010f8）が t3 に、fmull 0xdc8050（f64 3.0、off 0x9c6a50）が t2 に乗ることを確認。a=3.0*t²+(-2.0)*t³、h3=a、h1=1-a、h4=t3-t2、h2=b-t2+t、fstp は全て m32（float 格納）。積和は f64 で厳密（f32入力×3.0/-2.0 は f64 で正確）。正典テキストの DAT 名（01021928/0106d4c8）とは異なるがバイナリが勝つという VV-148 の主張は正しい。
- 00604b00 PASS: 0x14..0x40 の12語へ零点 x,y,z を4回反復格納。
- 00604b70 PASS / 00604bd0 PASS / 00604c50 PASS: segment 代入×2、count 個の in-place 構築（両変種）。
- 00604cd0 PASS（バイナリで検証）: 逆アセンブル 0x604cd0 で x/y とも中間格納なしの拡張精度累積（x: b*u1→+a*x1→+x2*c→+u2*d、y: ((b*v + a*y) + y2*c) + v2*d の左結合）、z は float 式。正典の double 記述・実装の f64 累積と一致。
- 00604d50 PASS: count>1 で count-1 回の do-while、flags&4 のペアを除外、2D 長 sqrt(dx²+dy²) を加算。
- 00604e00 PASS / 00604ec0 PASS: 隣接 3D 長の累積／index>=count-1 で 0、差は [i]-[i+1] 方向。
- 00605820 PASS: clamp（>1 を先に判定）→target=t*length→segment を順に呼び target<=acc+len で index と fraction（len 0 時は 0）、到達しなければ t=1/index=count-2、返値は index+t。
- 00605920 PASS: keys 無しで零点、parameter>=count-1 で最終 key 点、segment 前進ループ（length<remaining の間のみ、fraction リセットと長さ再測）、length>remaining で search（forward=1, tolerance=10.0 は呼出定数）、失敗時は segment 終点、最後は最終 key 点。一致。
- 00605fe0 PASS / 00606110 PASS: resize 4分岐（0→clear、成長→alloc/realloc 後 tail 構築、縮小→tail 解放後 size 設定し quarter 条件で realloc、等→tail 構築）の順序・引数一致。
- 006061c0 MISMATCH: 正典は要素ごとに [head語コピー→member copy呼出→tail語コピー] を交互に実行するが、実装は resize の後に全要素を一括コピー（extend_from_slice）してから member_copy を全件呼ぶ。代入と呼出の交互順序が異なる（member copy 実行時点で正典では後続要素は未コピー、実装では全要素コピー済み）。
- 00606230 PASS: resize(count,true) 後に要素代入 seam を順に呼出。
- 00606430 PASS: 2語＋末尾バイトのコピー後に sub copy×2 の順序一致。
- 00606880 PASS: 快速路（distance<=tolerance で hermite→blend→成功）、二乗 bounds（maxDist を先に計算し tolerance を (d-tol)² で置換）、t clamp、区間 [t,1]/[0,t] と遠端 probe、Set の重み式（-2t³+3t² を double で計算し float 格納、w1=t+(w3-t2)）、Eval の x/y/z 累積順、0.99/0.01 edge で break し low/high 更新、probe=(float)(0.5*(high+low))、枯渇時は forward で終点/1・backward で始点/0＋false。blend へ渡す係数 (w1,w2,w3,w4) の対応も正典 FUN_00604cd0 の (a,b,c,d) と一致。
- 00608a70 PASS（重点確認）: 正典本体は EnterCriticalSection（DAT_00d9b09c 経由）→do-while で FUN_006080e0(&iter,&value,&key,1) を呼び、true の時だけ value->unk60==wanted（ループ前に保存した元引数）を比較し、一致すれば unk60=0→unk5c=0 の順に零化、終了条件は iterator.unk0c&2、最後に LeaveCriticalSection。実装の seam 抽象（lock/next/unlock）はこの行自身のトレース要素（呼出順、比較、零化順、do-while の最低1回、終了 flag）を全て保持する。iterator 内部は別行 006080e0 の責務であり、定数返し・状態フィールド返しへの置換はこの行には無い。

### part03 (28行: 24 PASS / 4 MISMATCH)
- 00606df0 PASS: flag で queue 選択し slot-1 push、両経路 true。
- 00606e30 PASS / 00606e50 PASS: inner value==2 / active count==0。
- 00606fd0 PASS: head 格納→CAS(1,0) スピン→count-1 回 next 連結→末尾 null→CAS(0,1) の順序一致。
- 00607210 PASS / 00607260 PASS: 語コピー後に pointer 代入 seam／0x18,0x60 へ引数順に代入 seam。
- 00607340 PASS: 存在時のみ decrement、0 到達で delete。
- 00607450 PASS: lock→全 entry 走査（ready 0 で unlock+false）→unlock+true。
- 006074b0 PASS: CS 内で state 0→1＋companion 0、3→2、他は無変更。
- 006075e0 PASS: 明示デストラクタ呼出 seam。
- 006077a0 PASS: table を e027e8 に替えて do-while（CAS 失敗で break、pop 結果で継続）、終了時に e02774 へ復元。定数 e027e8/e02774 は正典 DAT 名と一致。
- 006078c0 MISMATCH: pool へ戻す node が違う。正典は pop した node 自身を pool->FUN_0073a610(&node) へ渡すが、実装は return_node(next) と後継 node の id を渡している（pop された node の同一性がモデルに無く、next と混同）。値コピーと head 前進は一致。
- 00607970 PASS: count>0 で out 代入→slot 破棄→head=(head+1)&0xff→count-- の順序一致。
- 00607cd0 PASS: task 構築→Insert(key, replace=true)→manager 提出、拒否時に Remove→delete→false。tasklet table e01b54 は構築 seam 内の効果。
- 00608080 PASS: pool 無しで false、値2語を先に読み、node 取得後に格納→tail 連結（head 無し時は head へ）→next=null→tail 前進。
- 00608190 MISMATCH: CAS 引数の mark マスクが無い。正典は CASNext の expect を MarkedPtr(next.GetPtr(), false)（mark を落とした値）、CASPrev の value を同じ unmarkedNext で明示的に構築するが、実装は cas_next(next, next|1) / cas_prev(cur, next) と生の next を渡す。find が mark 付き next を返した場合に両 CAS の引数が正典と異なる。なお find 失敗時 false、CASNext 失敗時 continue（epilogue 無し）、成功/失敗後の epilogue 呼出、link 零化→旧 freeList 書込→freeCount++→threshold で retire、hazard 全消去の構造は一致。
- 00608510 MISMATCH: 挿入経路の呼出が圧縮されている。正典は new pair 構築で GetOwner() 読取→FUN_005fc480 による location コピー呼出→FUN_005ece20 による view 構築呼出→key byte 格納、の順に3操作を行い、その後 Small 生成と両 array への Add をする。実装は build_view() 1回の seam 呼出に畳み、(key_byte, state) だけの pair を push する。走査経路（key byte==!mode、link test 0.1、state 0→owner flag=1／1→locations コピー／2→無動作／他→戻り値のみ 2 にし未書戻し、unlock して state 返却）と末尾の owner tail=1・返値 0 は一致。
- 00608b20 PASS / 00608b80 PASS: +0x1478 の Find 成功で4引数転送・失敗で 2／table slot の lookup 成功で (a を volatile 再読として) 3引数呼出・失敗で 2。
- 00608d50 PASS / 00608da0 PASS: TLS context 取得（生成 fallback 含む seam）→source slot-8 呼出→context 呼出 (result, a, b, c) / (result, a) の順序一致。
- 00609300 PASS: manager query（fresh fetch）→unregister（fresh fetch）→handle 再読→存在すれば teardown＋heap free→全経路で field を 0 に。
- 00609350 PASS: 存在時のみ teardown＋heap free、field は消さない。
- 006096b0 PASS: DAT_00f72598 = (1.0, 0.0, 0.0) を自分で実測（off 0xb70798〜）。end=start+offset*0.01+(1,0,0)、start2=start-offset+(1,0,0)、各構築で cell→worldspace の順に取得、probe 成功時は output=start の後に startLocation 対 first/second の可視判定（else-if 構造）、不可視で output=start+offset＋true、可視なら false。probe 失敗時は output=hit+offset＋true。
- 00609a20 PASS: 全 entry の firstPosition/secondPosition を source から再読込。
- 00609a90 PASS: center = (first+second) を成分ごとに float 和→double で 0.5 倍→float 格納（正典 operator*(double) と一致、x の volatile 読も値不変）。
- 0060a610 MISMATCH: 長さ計算の sqrt 幅が違う。正典 FUN_00432c00 は (float)sqrt(x*x+y*y+z*z)（double sqrt）、バイナリ 0x432c00 も和を float 格納した後に double sqrt 呼出（call 0xbff9a0）→float 格納であり、実装の f32 sqrt とは二重丸めの差が出る。差分・min・tangent=(d2+d1)*m*0.5 の左結合評価は一致。
- 0060a7c0 PASS: 両 array を順に走査、entry の (unk04+0xc) を a、(unk00+0xc) を b とし SegmentsIntersect(p1, p2, b, a) の引数順（正典 (d,c,b,a)）で呼出、交差で false、全通過で true。

### part04 (21行: 17 PASS / 4 MISMATCH)
- 0060a910 PASS: 空で true、head 判定は (b,a)＋180.0（0xde7c24 実測）×2、隣接ペアは a 一致を先に判定し (a,b,相手の他端)、tail 判定は最終 edge の (a,b) で結果を返す。
- 0060ae60 PASS: table=e02934→data 有れば free seam＋data/capacity/count の順に 0→table=e028e4（base dtor は data が既に null で追加動作なし）。
- 0060aef0 PASS: append 経路は grow→construct→copy で count を増やさない（正典どおり）。full 時は next=capacity>1024?+1024:×2、head move→construct→tail move→free→capacity 更新。余裕時は tail move→construct。両挿入経路とも最後に ++count と copy。
- 0060b0b0 PASS / 0060b8d0 PASS: alloc(count<<4, flags) / alloc(n*40, flags)、結果破棄。flags は DAT_00e27ed4 を自分で実測し u32=4（off 0xa268d4）。
- 0060b0d0 PASS / 0060b8f0 PASS: alloc(newCount*16/40, 4)→copy(result, count*16/40)→free(old)→return new。
- 0060b120 PASS: 明示デストラクタ呼出 seam。
- 0060b370 PASS: alloc(sizeof, 4)→placement 構築（member は (0,0,arena) 初期化）→pointer 返却。
- 0060b680 PASS: flag1 で先頭要素から Local 構築し提出、i=1..limit-1（limit=count-1 を wrapping で計算）で record 提出、flag2 で末尾要素から構築し提出。提出回数・順序・zero point 引数の省略は seam 側の定数として保持。
- 0060ba80 MISMATCH: renumber ループの上限が違う。正典は挿入呼出 FUN_0060b790 の後に array の m_uiSize を読み（反復ごとに再評価）、実装は呼出側が挿入前に用意した sizes スナップショットを上限に使う。挿入で size が変わるため、正典の読む値と一致しない。
- 0060bbf0 PASS: Local 構築 seam→submit（zero point 付き）。
- 0060bc60 PASS: packet 構築（0060b370）→item の生産 pointer（FUN_005b84c0 の結果）→value→owner 3語の順に格納→2つの list へ Append の順。
- 0060c0d0 PASS: vertex 生成→meshInfo/triangle/position、link 生成（previous=secondVertices.Last、index=(corner+2)%3、active は attribute[triangle*8+index+3]!=0xffff、extra=secondLinks.size）、connection 生成（corner 全体を格納、extra=connections.size、両 link 端、current と adjacency への登録）、normal は record[index] と [index+1] から取得し A.x*B.x + B.y*A.y + B.z*A.z（正典の y/z 因子入替を再現）、最後に3 list へ Append。attribute の index 計算と meshInfo 生産（FUN_005b84c0 ×3）は入力として供給される形。
- 0060d400 MISMATCH: end 点の計算の丸め位置が違う。正典は delta*(double)0.1f を成分ごとに float へ落としてから p->pos と float 加算する（Vec::operator*(double) が float へ窄め、operator+ が float 加算）。実装は pos+delta*0.1 を全て f64 で計算してから窄める。交差判定→delta→query test（pos+delta 対象、a、b の短絡 &&）→out 取得し start=pos を格納する構造自体は一致。
- 0060e360 PASS（重点確認）: seed（0060bc60 seam）→各 edge の2点取得→edge0 は cross=e.x*d.y-d.x*e.y（d=a-origin, e=a-b）の符号で seed pair の引数順を決定→以降は a==first末尾→c0d0(b,i)、a==second末尾→bef0(b,i)、b==first末尾→c0d0(a,i)、b==second末尾→bef0(a,i) の正典順 dispatch→不一致時は前 face 経由で (mesh,tri,corner) を解決し2点取得、second末尾==c で (e,f)=(d,c) に入替、a/b と e/f の比較順も正典どおり→最後に c2b0 finalise。dispatch の判断ロジック（この行自身の計算）は完全に実装されており、遷移先が seam 供給である点は crate 全体の様式と同じ（0060c0d0 は同一 crate 内に bridge_vertex として実在）。
- 0060e6c0 PASS: 両 list の先頭 pos0→posC コピー→step ループ（i<size-1 の間、flag true/false、m_2c は seam 側で捕捉される field 値）→両 list の末尾コピーの順序一致。
- 0060edc0 PASS: restriction==3 では world 有無にかかわらず data 取得呼出を先に行い（w 無しで null）、exterior && data && a && b。else は exterior→cell→world の順に比較。
- 0060ee30 MISMATCH（重点確認、VV-148 の自己申告を確認）: (1) 第1 patch の条件が違う: 正典は node->previous（前任 slot へのポインタ）が非 null の時に *previous = node->next を書くが、実装は next が Some の時に patch_prev(next) を呼ぶ（previous が有って next が無い場合、正典は slot へ 0 を書くが実装は何もしない）。(2) 第2 patch の値が定数代用: 正典は node->next が有れば next->previous = node->previous（slot ポインタそのもの）を書くが、実装は patch_next(0) と定数 0 を書く。seam の背後に正典計算を行う生産者は無く、この関数自身が引数を誤って計算している。末尾の node->previous=0 / node->next=0 のみ一致。
- 0060ee60 MISMATCH（重点確認、VV-148 の自己申告を確認）: (1) 後継がいる場合、正典は後継の next link を保持したまま slot を後継へ進めるが、実装は slots[i] = Some((n, None)) と後継の next を None に落とす（実装コメント自体がこの喪失を認めている）。同じ slot への再取得で正典と分岐する。(2) 正典は取得 node の previousSlot=0 と next=0 を書くが、実装には node の link を保持する構造が無く、この零化が表現されていない。20 slot の走査順・空で 0 返却・後継の previousSlot=slot の設定（set_prev_slot(n, i)）は一致。
- 0060ef20 PASS: table=e029a0 格納→sub 初期化 seam の順序一致。

### part05 (30行: 26 PASS / 4 MISMATCH)
- 0060efe0 MISMATCH（重点確認、VV-148 の自己申告を確認）: (1) value->slot の格納値が代用エンコーディング: 正典は link slot の実アドレス（&bucket[hash] または &node->next）を格納するが、実装は bucket を一律 0、前任 node を owner+1 とする合成 index を格納し、256 bucket の区別も hash 結果も捨てている（hash は呼ぶが結果を破棄）。(2) 格納順: 正典は value->next → value->slot → *link=value の順、実装は value->next → *link → value->slot と slot 格納が後ろにずれている。walk 条件（nodeSum<valueSum の間前進、nodeSum は y+x で計算され impl の x+y と IEEE 可換で同値）、後続 node の slot を &value->next へ付け替える set_slot_of、value->next=*link の連結自体は一致。
- 0060f0c0 PASS: 0060ae60 の鏡像（table e029c4→e029b0、zero 順も同じ）。
- 0060f590 MISMATCH: rotation 配列の要素数が違う。正典は positions を count、rotations を count-1 に resize するが、実装は resize seam を呼んだ後に自前で clear+push し直し、rotations にも count 個を入れる（最終要素は未充填の零 quat が残る）。逆順充填（position at i、i>0 で rotation at i-1、i を decrement）の走査自体は一致。
- 0060fa20 PASS: probe code 0 で value→position 格納、container へ link（0060efe0 = 同一 crate の insert_sorted_node が生産者として実在）、latest 更新し返却。1 で node そのまま、2/他で 0。
- 0060fe20 PASS: 2つの array を順に Clear（buffer 有れば slot-2 free し buffer/storage/size を 0）。
- 00610240 PASS: member 初期化→count=0→member position コピー→tag=3 の順序一致。
- 00610310 PASS / 00610350 PASS: head語書込→値書込→member transfer／head語読込→id 読→lookup+cast→member load。
- 006103f0 PASS: format 文字列 0xe02a78 を自分でバイト照合（off 0xa01478、完全一致）。editor name を2回取得し (name, name, level, cellX, cellY) の順で format、出力幅 0x104 は seam 側。
- 00610440 PASS / 00611900 PASS: byte=1 の後に refresh 呼出（同一 callee FUN_00aa5a60）。
- 00610480 PASS: old!=value の時のみ release（dec→0 で destroy）→格納→add-ref の順序一致。
- 006104d0 PASS: owned pointer の代入 seam。
- 00610520 PASS: global list を head から走査し item 有り・未 skip・object 有りの node の link->value->value を 0 に。
- 00610550 PASS: !force && gate byte (DAT_0107a104+0x9a6) clear で helper 経路（trees/ plain）、それ以外は直接 format（trees=e02a78、plain=e02ab8、plain では fs 無し又は open 失敗（|| 短絡も一致）で plain helper へ fallback）、name は path+5、flag clear。両 format 文字列はバイト照合済み（off 0xa01478 / 0xa014b8）。
- 00610810 PASS: diffuse (e02b04) → submit、world 再読、normals (e02b3c) → submit、ready=1、m10 の順序一致。submit 引数は flags pair の bits 16..23。world name は format ごとに2回取得（計4回）も一致。文字列はバイト照合済み（off 0xa01504 / 0xa0153c）。
- 00610900 PASS: guard(36)→existing 取得→無ければ open (mode 6, flag true) し失敗で unavailable→stream load→node 有れば container 採用＋container の子0を first へ、無ければ object を first へ→失敗かつ listener active で failed flag。guard 終了は最後。
- 00610c40 PASS: object 有れば 00610480→006104d0 の順に実行、object を clear、done=true。
- 00610ca0 MISMATCH（新規発見、VV-148 未申告）: child 構築の引数が定数 0 で置き換えられている。正典は Child(this, a, c, d, b, 1, 1)（引数順の permutation 付き）で構築するが、実装の start_child は a/b/c/d を引数としてすら受け取らず、construct_child(0, 0, 0, 0) を呼ぶ。guard(0x24)、current=base の代入、Start、両 flag clear の骨格は一致。
- 00611110 PASS: first 有り・未完了で helper finish→pending=true→first の trigger、完了時は first/second を両方 clear。
- 00611370 PASS: second||first の時のみ unregister→counter decrement→Detach(second)→Detach(first)→Detach(third)→Reset×4（second,first,third,fourth は reset_all seam 内）、active=false は全経路。
- 006118f0 PASS: byte@0x34=1→virtual slot 10 呼出。
- 00611960 PASS: table=e02cb8 格納→member 有れば heap free（field は消さない）。
- 00611a00 PASS: kind→6 floats の順にコピー→pointer 代入 seam。
- 00611a70 PASS: record 配列を順に release+slot clear、その後4つの global slot を正典順 (010757c4, 010757c8, 010757d0, 01176544) に release+clear、最後に global flag を false。
- 00611d80 PASS: 00607340 と同型（存在時のみ decrement、0 で delete）。
- 00611db0 MISMATCH（VV-148 の doc 主張「3回目の呼出は無い」はバイナリと相違）: 正典テキストの第2ループ条件 i<FUN_00b38030() は毎回再評価され、バイナリ 0x611db0 でも 0xb38030 への call が 0x611dbb（初回）・0x611e2b（第2ループ入口）・0x611e57（各反復の後、cmp の前）と3箇所以上に現れることを自分で確認。実装は capacity() を計2回だけ呼び、2回目の結果を固定 bound に使うため、getter 呼出回数とループ bound の評価トレースが異なる。第1ループ（limit=min(count,capacity)、disabled で値 0）と dirty 設定は一致。
- 00611e70 PASS: !done && node の entry ごとに type 3 で object 生産、成功時のみ upload (00611db0) 呼出。
- 00611ec0 PASS: map hit で item の selected を 0、次に item->index 経由で owner 配列側の selected を 0（index 読取は selected 格納の後という正典順序も一致）。
- 00611f30 PASS: range 無しで empty=1、有れば begin==end（end は volatile 読としてモデル化）、byte へ truncate、empty && enabled の時のみ state 無しで manager handler／有りで local 呼出。part06 の 00614170 と同一 trace の別行であることも確認（part06 側で判定）。

### part06 (23行: 20 PASS / 3 MISMATCH)
- 00612050 PASS: flag=true→inner dirty→obj 有れば decrement（0 で delete）し field を 0 に、の順序一致。
- 00612090 PASS: flag45 && !flag44 の時のみ 00612050 を呼出（同一 crate に mark_and_release として実在）。
- 00612210 MISMATCH（新規発見）: (1) 本体の input = in 格納が無い（実装は input pointer を引数としてすら受け取らない）。(2) child 構築の引数が落ちている: 正典は context = *in->indirect を読み Child(this, context, x, y, value, 0) を構築するが、実装の construct_child() は引数なしで、x/y も関数引数に無い。guard(37)、global counter ++、global value への value 格納、両 flag false、parent.Set（adopt seam）、Start の骨格は一致。
- 00612e40 MISMATCH: 2つの異なる対象が1つの値に混同されている。正典は map で見つけた object 自身に SetActive(true) をし、その後 object->index（活性化の後に読む）で owner list の別 object に SetActive(false) をする。実装は lookup() が返す単一の u32 を両方の set_active 呼出に使い、found object と list[index] を区別できない。miss 時に append flag が有れば queue.Add(key) の部分は一致。
- 00612ea0 PASS: key ごとに map lookup、hit で entry の flag を volatile store で true、entry->index（volatile 読）で slot の flag を false、最後に keys.Clear()。set_entry_flag へ key を渡す形は同一 map で entry を一意に引けるため対象の同一性は保たれる。
- 00613220 PASS: entry ごとに values.Clear()→object 有れば manager slot 58 で Detach し Reset→entry 有れば destruct＋heap free→最後に entries.Clear()。destruct/free の存在判定は index 解決 seam 側に委ねられる形（entry_object seam と同じ様式）。
- 006136f0 PASS: open (mode 0, size 0x800, flag 1 は seam 内定数)→file 有り && !cancelled で process→delete file→complete=true→key 処理 (00612ea0)、他は complete=false。
- 00613880 PASS / 006138a0 PASS: override で 1・他は格納値／flag=1 後に refresh。
- 006138e0 PASS: position をコピーし、global list を head から走査、record 有り・source 非 hidden の node で3つの sub-object を順に (point, flags) 付きで submit。
- 00613a10 PASS: root 無しで 0、produce (FUN_00826590(3)) の type が 7..=11 の時のみ変換し which==0 で first word・他で second word。
- 00613cc0 PASS / 00613cf0 PASS: 3対象を順に存在確認し bit0 を set／clear。
- 00614060 MISMATCH（新規発見）: 提出 trace が大幅に欠けている。正典は 00610810 と同型で world->Name() を format ごとに2回（計4回）呼び、Level()/X()/Y() を読み、sprintf した文字列を flags byte（bits 16..23）と共に submit する。実装は flags byte を計算して破棄し（let _ = arg;）、format 文字列定数だけを submit_formatted に渡す。Name 呼出・level/座標の読取・整形結果・提出 byte がいずれも trace に無い。format 文字列自体は自分でバイト照合し一致（0xe02e50 off 0xa01850 / 0xe02e90 off 0xa01890）。ready=1 と m10 は一致。
- 00614170 PASS: 正典テキスト同士でも 00611f30 と同一 body であることを確認。part05 の dispatch_when_empty への委譲で trace 一致。
- 00614650 PASS: parent の4 pointer を a,b,c,d の順に Assign（release-old/add-new）→parent が有れば decrement し 0 で delete（正典の `==0 && old` 条件付き）→parent=0→ready=true→master inner の ready=true。Assign が parent null チェック前に parent を参照する正典の形も含め骨格一致。
- 00614be0 PASS（注記付き）: global list を head から走査し、末尾かつ item 無しで return、owner flag 有りで3 part の bit を Clear・無しで Set（part ごとの存在確認は helper 内）。実装は canon が void の所に bool 戻り値（末尾 return で true／完走で false）を追加しているが、副作用の trace は一致する。
- 00614c50 PASS: 末尾かつ entry 無しで break、source の両 byte が set かつ query(0) 成功（&& 短絡の順序も一致）で3 part に bit set、他は clear。
- 00615300 PASS / 00615340 PASS / 00615350 PASS: member 有りで呼出／引数 7 で呼出／inner 有りで結果を返し無しで 0。
- 00615310 PASS: 2つの global byte が共に非零かつ object 有りで param を転送。
- 006153c0 PASS: guard 構築 (値 0)→owner 設定→data 登録→enabled で broadcast (006138e0) と global clear (00610520)→guard 破棄の順序一致。両 callee は同一 crate に実在。
