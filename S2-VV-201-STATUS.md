# S2-VV-201 STATUS — 004e3dc0 (f3blk_004e0000_o2.cpp) 専任照合

- 開始: 2026-12-08 16:07 JST
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe を自分で md5sum、期待値と一致)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp の @f3 0x004e3dc0 区間 = ファイル行 26381–27296、自分で切り出し・計数して 916 行 ✓ (vv-201/canon_004e3dc0.txt)。プリアンブル (forceinline ヘルパ・inline 定義) も同区間内で読了。
- 下書き (実在確認済): vm-drafts/reatk-b1-e0000f/crates/fo3_gamebryo_core/src/reatk_b1_e0000f/m06.rs::add_to_cell (215行) + tests/reatk_b1_e0000f_t06.rs
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。
- 段階: [x] 開始 [x] 正典切出・読解 [x] 下書き読解 [x] 要素比較 [ ] 修正 [ ] テスト+mutant ← **ブロック (下記)**

## バイナリ裏付け (自分で実施、読み取りのみ)
- 書式文字列 "Trying to add placeable water reference %08X to waterless cell %08X '%s'. This will cause a crash.\n" が .rdata ファイルオフセット 0x9cc448 に正典本文と完全一致で存在 ✓
- "Portal Shared Geometry" が .rdata ファイルオフセット 0x9cc42c に存在 ✓
- DAT_00f4fa44 (.data, ファイルオフセット 0xb4dc44) = LE 9a99993f = f32 1.2 — 正典の `unkC8 = DAT_00f4fa44` は 1.2f の格納 ✓
- DAT_0116d6e0 は .data の未初期化領域 (raw 範囲外) にあり、ファイルからは値を取得できない (実行時初期化)。静的デコード不能として記録。

## 要素単位比較結果 — 差異あり (mismatch)。構造 (分岐順序・早期 return・dir 選択順) は概ね保存されているが、以下の差異を確認:

### D1. 呼出の snapshot 化 (全体を通じた主因)
正典で位置を持って呼ばれる呼出が、下書きでは事前計算済み bool 入力に畳まれている:
Get3D (TLS 判定込み: this==g_tlsRef なら g_tls3D、他は loaded->obj), IsFlag40, FUN_004e8880, GetWorld, FUN_004371b0, IsInterior, IsFlag2, FUN_00405070 のポインタ参照 (*DAT_0106fdc8.FUN_00405070()), v100, FUN_00411f20, FUN_004120f0, FUN_004ecab0, FUN_0040cdd0, v1f4, FUN_00412000, FUN_0040ce60 の各リンク, FUN_00412360, FUN_00424ee0, FUN_004d3260, v224, v1d0, FUN_00824a50, HasFlagOne, FUN_004eb950, FUN_00432b00, FUN_0040d980, FUN_004da900, FUN_004ec740, FUN_00724400, FUN_00424eb0, v10, FUN_004e6ad0, FUN_0061a040, IsFlag2 (Settings858), CountsMatch。
→ 修正方針: 各呼出を seam (クロージャ/トレイト) として正典位置で呼ぶ形に変える。

### D2. 呼出回数の喪失 (snapshot 化の帰結として個別に弁別可能)
- FUN_00501cc0: 正典は flag40 ブロックで **2回** 呼ばれる (FUN_00615df0(ref,1) 用と unk28=true 格納用に別々に取得)。下書きは "notify_obj" 1イベントに圧縮。
- FUN_004120f0 (G54): 正典は作成判定で1回 + 作成ブロック後に **再取得** して portal を使う (計2回)。下書きは再取得なし。
- v1f4 (G54): 正典は multi->v90 と shape->vb8 で **2回**。下書きは回数なし。
- FUN_00424ee0: 正典は 0x1e 分岐で1回、失敗時は次の else-if で **再評価** (最大2回)。下書きは check_24ee0 を1回だけ読む。
- v1d0: 正典は FUN_00824a50 用と FUN_004eb950 用で **2回**。下書きは extra_flag_one に圧縮。
- FUN_0076ff40 (player): 正典は index0 を **3回** (vdc / FUN_008268a0 / v10)、index1 を **2回** (vdc / FUN_008268a0)。下書きは attach/refresh 各1イベントに圧縮。
- GetWorld と FUN_004371b0: 正典は water ブロックで GetWorld()->unk2C を見てから FUN_004371b0()->unk2C->unk08=true と **別呼出** で取得し直す。下書きは world_toggle 1 bool。

### D3. 無条件呼出のガード化 / ガードの相違
- G54 作成ブロック: 正典は `ref->GetExtra()->FUN_0040cdd0()->v14(&pos)` と portal 取得後の `portal->unkAC->unk0C` を **無ガードで参照**。下書きはイベント発行のみ。
- G58: 正典は `FUN_0040cdd0()->v1c()` と fallback の `FUN_00417440()->FUN_004ecab0()` を無ガード参照。下書きは g58_portal / link_dest bool でガード化。
- 非 player attach: 正典は `ref->FUN_00424eb0()->v10()` で FUN_00424eb0 の結果を **無ガード参照** し、v10() の結果だけを null 判定する。下書きは node_present 1 bool で両方をガード化 (00424eb0 が null を返すケースで正典=クラッシュ / 下書き=スキップ と分岐)。

### D4. 値・引数・格納の欠落 (イベント名への圧縮で失われている要素)
- water 警告: FUN_00887da0 の引数 (refID, cellID, v130()) と書式文字列そのもの (バイナリ裏付け済) が下書きに無い ("water_warn" のみ)。
- fade 適用ブロック: 正典の格納 `unkC8 = DAT_00f4fa44 (=1.2f)`, `unkCE=0`, `unkCF=0`, `unkD0=1`、FUN_00aeeec0(node, 1.0f)、FUN_00476ab0 の中身 (flags30|=0x4000, unkB4=unkB8=1.0f) が下書きでは "node_set_fade_params" 1イベントで値が無い。
- else 側: FUN_00ad33e0(DAT_0107a224->unkAC, fade) の引数 (unkAC の値と fade) が "node_init" に圧縮。
- node->flags30 |= 0x8000 / node->unkC4 = 6 の定数はイベント名に残るが格納先・対象が状態として無い。
- G58 リンク: 正典は dest 確定時に portal->unkFC (i==0) / portal->unk100 (i==1) へ dest を格納し、dest->list.FUN_006e9670(portal) はプリアンブル定義どおり **head 側へ挿入し count++** する。下書きは格納先の区別なく link イベントのみ。
- G50: Pt2 size は (center.x, center.z) — **z を第2成分に使う**。下書きは "plane_set_size" のみで成分の裏付けが無い。
- 割当サイズ: ClassEC はフィールド末尾 unkE8 までで 0xEC バイト、ObjC4 は 0xC4、ClassFC は 0xFC、SmallRef は vtable+0x0C で 0x10 — いずれも operator new (FUN_0089eb90) 経由。下書きは割当自体をモデル化していない (イベントのみ)。

### D5. 構造は一致していた点 (参考)
分岐チェーンの順序 (v100 → G4c → G54 → G58&&!flag4000 → G50 → G5c → 24ee0&&type0x1e → 24ee0||prim の switch 0xe/default → type0xd → else 群)、else 群内の 0x25 / v224 / 0x1e&&!d3260 / fade 判定の順序、dir 未確定時の setting→key→lookup→Named(3) の順序、FUN_004ec740→FUN_004d4fe0 が dir 選択後・type0x23 の head 追加前にあること、type0x23 の AddValueToHead→FUN_0049b050 の順序、player 分岐が通常 attach+fade 処理を置換すること、d3ef0 条件 (unkAA>0 && CountsMatch && unk26) の左から右への短絡順序 — これらは下書きと一致。

## ブロッカー (重要)
作業中に、他レーン (vv-190) の後継コピー内容を含むツール結果が実行リスクチェックに失敗した旨のシステム通知を受けた。その通知は、その種の内容 (コピーされた下書きツリー) について実行・ビルド・テスト・編集・コピーを禁止し、必要な場合はユーザーの明示承認を求めるよう求めている。VV-190 レーンも同一状況で修正適用以降をブロックとして報告済み。
このため VV-201 では、後継コピー (~/workspace/openfallout3/vv-201/crate) の作成・修正適用・cargo テスト・mutant 検証は **一切行っていない** (下書きツリーも無編集)。読み取りによる要素比較とバイナリの読み取り専用裏付けのみ完了した。
続行にはユーザーの明示承認が必要。承認が得られれば、上記 D1–D4 を seam 化で修正し、弁別テスト + mutant (スクラッチ側コピーのみ) を flock/CARGO_BUILD_JOBS=2/専用 target で実施する。
