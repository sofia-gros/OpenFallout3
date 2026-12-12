# S2-RA-91 STATUS — 独立再照合 (00556810 修正再判定 / 0054c5c0 Sound名引き確定)

完了: 2026-12-07 22:41 開始 → 同日完了。判定者 RA-91（VV-83/INV-14/RA-89 の記録は出典としてのみ使用し、全判定は自前の正典括弧集計・自前 objdump・自前テスト実行で実施）。
バイナリ: Fallout3.exe VMコピー md5 `cca1519163124089e768cfe336c416a5`（自前確認、原典同一性一致）。PC 不使用。作業: ~/workspace/openfallout3/ra-91/（自前 asm・ログ）。専用 CARGO_TARGET_DIR と検証用コピーは終了後削除済み。

## 判定集計: PASS 2 / MISMATCH 0 / 保留 0

| 件 | 行 | 判定 |
|---|---|---|
| 1 | 00556810 (g1k NPC) 分岐R 修正 (VV-83) | **PASS** |
| 2 | 0054c5c0 (g1j) Sound 名引き要素 (RA-89 保留) | **PASS（保留解消）** |

---

## 件1: 00556810 — PASS

### 正典構造（自前確認、f3blk_00540000_o2.cpp、文字列/コメント除去後の括弧深さ機械集計）
- dialogue 入口条件は行 35128 の `else if (pActivator == player || (pTarget == player && (package FUN_005a6400() || !GetPackType() || GetPackType()==9)))`。`delete pDialogueItem`（行 35262）はその内側。
- その `else`（行 35265）が開くブロック（35266–35315）が分岐R。入口内側の magic 分岐（行 35226 `else if (FUN_006191f0() != 0x3f1)`）とは別物であることを自前集計で確認。

### 要素照合（正典 ↔ 修正後 g1k）
- **R の配置**: 下書きは `npc_branch_r` を `dialogue_entry` の else 側でのみ呼び、この経路に item:delete 無し → 正典一致。
- **入口真＋magic 失敗**: 正典は Q（行 35226 の else-if）を走らせず delete のみ。下書きも P/Q どちらも走らず末尾 item:delete のみ → 一致。
- **R 内 object 経路**: 正典は cast 失敗時のみ RemoveItem(true) → FUN_0070c3b0 → return true（行 35268–35274）。下書き remove-item:1 → take → return true、順序・有無一致。
- **R 内 package 型2 の短絡**: 正典は `GetPackType()==2` の if（行 35277–35280）で SetProcessTarget(activator,2) のみ、残りは else 側。下書きも型2 でそのイベントのみ出し短絡 → 一致。
- **型!=2 else 側**: 正典は package 非null かつ型!=1 で SetProcessTarget(activator,1)（行 35283–84）。下書き一致。
- **target ブロックの条件**: target ブロック・face・v-call は全て `if (pTarget != player)`（行 35285–35313）の内側。下書きも全て `!target_is_player` 内側 → 一致。
- **`target != activator` 条件の正典根拠（VV-83 追加分）**: 正典行 35288 に `pTarget != pActivator && pTarget->FUN_00766020() && GetPackType()!=1 && !=2` → SetProcessTarget(target,1)、行 35291 にも同じ `pTarget != pActivator` 前置（face ゲート）。下書きの `!target_is_activator` 追加は正典どおり → 根拠あり。
- **face**: 正典は target!=activator かつ sit==0 で、activator の FUN_00766ef0() が真なら package の FUN_005a3ce0/FUN_005a3cc0 両方が偽のときだけ face、偽なら無条件 face。下書きの `!package_query || (!block_a && !block_b)` は等価。
- **v-call ブロック**: 正典は `!FUN_00766ef0() && activator IsCharacter && target IsCharacter` で SetProcessTarget(activator,1) → vfn_280 が真なら (activator,2)/(target,2)（行 35303–35311）。下書きは順序・条件とも一致。
- 注記（MISMATCH としない）: 正典の型2 判定は package ポインタを無検査で解参照するが、下書きは `activator_package_present` を前置する seam 表現。型フィールドは package 存在時にのみ意味を持つモデル化入力では区別不能であり、他の分岐の seam とも一貫する。

## 件2: 0054c5c0 Sound 名引き — PASS（RA-89 の要素保留は解消）

### 証拠チェーン（全段を自前 objdump で再確認、ra-91/my_*.asm）
1. FUN_0043bcc0 (0x43bcc0): 引数を FUN_004551c0 へ渡し、結果が非null かつ byte[form+4]==0x0d のときだけ返す。
2. FUN_004551c0 (0x4551c0): key が null/空なら 0、グローバル map [0x106dd1c] が null なら 0、さもなくば call 0xbea7b0 (GetAt)。
3. GetAt (0xbea7b0): vtable+4 を呼んでバケット添字を得て buckets=[map+8] のノード鎖（+0 next / +4 key / +8 value）を辿り、vtable+8 (equals) が真のノードの value を返す。
4. map 生成: 0x4560fa で push 0xfa1 (=4001), push 1 → ctor FUN_00455ff0。ctor は arg1 を [obj+4] に格納し最終 vtable [obj]=0x00dbd304 を書く。.rdata の vtable 0x00dbd304 を自前実読: +4=0x007fadb0 (hash), +8=0x005544e0 (equals)。
5. **ハッシュ (0x7fadb0)**: h=0、各バイトを movsx して 0xc00b52 (_tolower) を呼び、`h = h*33 + tolower(c)`（shl 5 + add + add を実読）、最後に unsigned div で `h % [map+4]` の余り = %4001。
6. **_tolower (0xc00b52)**: ロケール未初期化経路は `'A'<=c<='Z'`（c-0x41<=0x19）のときだけ +0x20、他は不変。初期化済み経路は _tolower_l (0xc00a3b) へ委譲。
7. **equals (0x5544e0)**: FUN_00c009eb を呼び neg/sbb/+1 で「戻り値==0 のとき真」に変換。0xc009eb (_stricmp) はロケールフラグ [0x1179b64] が立てば _stricmp_l (0xc00918)、さもなくば C ロケール worker 0xc008e3 へ tail-jump。C worker は**両オペランド**の各バイトを A–Z のときだけ +0x20 で小文字化して比較し NUL で終了。大小文字を区別する経路は存在しない。
8. **挿入側の自己整合（自前確認）**: SetAt (0x402e60) も同じ vtable+4/+8 を使い、equals が真の既存キーは value を置換する。よって _stricmp 等価なキーは map 内に重複して存在せず、かつ hash と equals は同じ _tolower/_tolower_l で折るため等価キーは必ず同一バケットに入る。

### 自前トレースによる一致判定
- 正典の「見つかるか」は「_stricmp で等しいキーが map にあるか」と等価で、「どのエントリか」はその唯一のエントリ。下書き g1j.rs:516 の `eq_ignore_ascii_case` 線形探索は、モデル化入力（ASCII の EditorID 名）では found/not-found と返るエントリの両方が正典と一致する。
- 判別プローブ（自前、ra-91/probe-b-pass.log / probe-b-discrim.log）: 格納名 "Boom" に対し大小文字の違う照会 "bOOm" で下書きが preload+entry を出すことを確認し、下書きを完全一致比較へ変異させると同プローブが失敗することを確認（照合方式が実際に効いていることの裏付け）。

### 境界注記の切り分け（いずれも本行の判定を制限しない）
- (a) 空名ガード: 正典 FUN_004551c0 は空の照会を lookup 前に弾く。下書きが空名で一致するのは入力リストに空名エントリを置いた場合のみで、そのようなエントリはこの seam がモデル化する map 内容には存在しない（照会側の空名は Sound: 行の空トークンからのみ生じ、対応する map エントリはモデル域に無い）。モデル化入力の範囲では判定に影響しない。
- (b) 非 ASCII のロケール依存: EditorID の文字種は ASCII であり、その範囲では正典（C ロケール経路・_tolower_l 経路とも A–Z の折り）と Rust の eq_ignore_ascii_case は一致する。ロケール初期化済み経路の非 ASCII 折りは EditorID 名では到達しない。判定を制限しない。

## テスト（自前実行・ログ裏付け）
- 全体: `ra-91/test-run.log` — **67 passed / 0 failed**（flock + CARGO_BUILD_JOBS=2 + 専用 target、自分の手で実行しログを読んで確認）。vv83 新規3件と書き換え済み vv80 テストはいずれも `ok` を個別確認。※VV-83 報告の 64 件との差は現行スクラッチの総数が 67 件に増えているため（vv83 対象テスト自体は全て合格）。
- 判別力（件1）: `ra-91/probe-a.log` — コピー上で型2 短絡を外す変異を入れると vv83_npc_branch_r_package_type2_short_circuits が **FAILED** になることを確認。
- 判別力（件2）: 上記 probe-b 2ログ（現行実装で pass / 完全一致変異で FAILED）。
- 検証用コピーと専用 target は検証後削除済み。スクラッチ本体・PC・凍結ペイロードには一切触れていない。
