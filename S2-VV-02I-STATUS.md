# S2-VV-02I STATUS (実装レーン VV-02I / VV-02 の named hold 2行の実装)

- 開始: 2026-12-07 15:06 JST / VM only / clone: vm-drafts/vv-02i (branch vv-02i, base = vv-02 commit 6d1d873)
- 対象: canon src/f3staging/f3blk_00a20000_od.cpp (台帳 G031) の 00a2b910 (1n機械) と 00a2c5b0 (Nm機械)
- 自己判定はしない (合格判定は別レーンの再監査)。成果物 = 実装 + テスト + 要素レベル自己対応表。
- 実行リスク通知について: クローン作成時の exec 結果に execution-risk 通知が付いたが、本プロジェクトの
  ワークツリー内 git/build/test はオーナーが 2026-12-07 14:57 JST に明示承認済み (ブリーフ記載の
  standing rule)。その旨をここに記録し、作業を継続する。

## 正典読み (完了)
- 00a2b910 本体 (canon scratch 行 1546-1908) + 型定義 (hkpAgentEntry 4B / MachineEntry 12B /
  PaddedEntry 16B / TimEntry 32B (time f32 @12, sepNormal Vec4 @16) / Sector 512B・実効 496B /
  MAX_MEMORY_INCREASE=80) を全文読了。
- 00a2c5b0 本体 (scratch 行 1561-1908) + LocalNm ペア比較 (== は両キー、> は B 優先→A) /
  extractShapes のキーキャッシュ (初期値 0xffffffff 両方) を全文読了。
- 両機械の差分 (Nm 固有): potentialContacts/weld 後処理なし、filter は両コンテナ+両キー、
  agentType は (子形状A, 子形状B)、反転時接触点は flip() (1n は setFlipped)、TIM_FLIPPED の
  prevTemp 形状設定が A/B 両方 (A には modifiedBodyB の形状、B には modifiedBodyA の形状という
  正典通りの交差あり)、許容誤差は input->getTolerance()。

## named hold (実装前に確定した保留)
- HOLD-1: newKeys 配列の終端センチネル意味論。両本体とも *newKeys を無条件に参照するため、
  read ストリームより先に newKeys が尽きた場合の挙動は本体だけでは決定不能。移植では
  「尽きたら newKeys 無しモード (コピーフォワード) に落とす」防御的モデルを採用し、ここに明記する。
  再監査でセンチネル解釈 (例: 0xffffffff 終端) が確定すれば差し替えること。

## 進捗
- [x] 規則・検証手順・VV-02 要素記録の読了
- [x] 正典2本体 + 型定義の全文読了
- [ ] 実装 (b054_havok_agent.rs 型/シーム基盤, _core.rs 機械本体, _1n.rs, _nm.rs)
- [ ] テスト (新規 b054_agent_tests.rs + 既存 52 件の回帰確認)
- [ ] コミット + 要素レベル自己対応表

## 進捗 (完了)
- [x] 実装: b054_havok_agent.rs (型/シーム/反転・補間ヘルパー, 358行) /
  b054_havok_agent_entry.rs (バイトレイアウト操作, 82行) /
  b054_havok_agent_core.rs (機械本体+マージ+生成+通常配送, 390行) /
  b054_havok_agent_tim.rs (TIM 両版配送, 252行) /
  b054_havok_agent_1n.rs (96行) / b054_havok_agent_nm.rs (91行)。全て 400 行以下。
  旧 run_agent_machine (ヘッダ列モデル) と AgentEntryHeader / AgentMachineSummary は撤去。
  AgentStreamCommand 列挙は VV-02 の正典値のまま温存。
- [x] テスト: 新規 tests/b054_agent_tests.rs 14 件 + 既存分 = 計 66 passed / 0 failed
  (lib 42 / agent 14 / b054統合 7 / cell_unload 1 / world_object 2 / doc 0)。
  VV-02 基準 52 件から回帰なし。target_priv_vv は削除済み。
- [x] 逆コンパイル由来識別子 grep (FUN_/DAT_/Cls_/GlobalObjectO2): 触った全ファイル 0 件。
- [x] コミット (push なし): 下記参照。

## 要素レベル自己対応表 (再監査レーン向け自己記録。合格主張ではない)

### 共通 (両関数)
| 正典要素 | 移植要素 |
|---|---|
| hkpAgentEntry 4B (cmd/type/numCP/size) | entry_* ヘルパー (agent_entry.rs), オフセット 0/1/2/3 |
| MachineEntry 12B / PaddedEntry 16B / TimEntry 32B (time@12, sepNormal@16) | MACHINE/PADDED/TIM_ENTRY_SIZE 定数 + time/normal 読み書きヘルパー |
| Sector 512B・実効 496B, bytesAllocated | AgentSector { bytes_allocated, data[496] } |
| MAX_MEMORY_INCREASE=80 の収容判定 (next + used <= capacity - 80) | core ループ末尾の判定、そのままの式 |
| セクタ確定→ track[currentSectorIndex] へ格納、必要なら expandAt(nextRead,1) して nextRead++ | track.insert(next_read, default) + next_read++ (値モデルでは take 済み読みセクタの空スロットが相当) |
| 終了時: bytesUsed 確定、setSize(currentSectorIndex+1)、sectors[currentSectorIndex]=currentSector | truncate/push で同形 |
| memCpy16NonEmpty の前方コピー (entrySize>>4 ブロック) | copy_forward: (size>>4)<<4 バイト複写 |
| 破棄時 agentData = (cmd & 0xe)==4 ? TimEntry+1 : PaddedEntry+1 | destroy_agent_data_offset (32 / 16) |
| dispatcher の create/destroy/process/cleanup/sepNormal、getAgent3Type/Symmetric/SepNormalFunc有無、filter、getChildShape、calcTimInfo、lerp2、Weld | AgentDispatcher トレイトの同名シーム群 (別 VA のためシーム化、呼び順と引数は本文通り) |
| flipInput (ボディ入替/linearTimInfo neg3/aTb 逆/distAtT1 は写らない) | flip_process_input |
| initInputAtTime (lerp2→一時ボディ構築→aTb = inv(transA)*transB) | init_input_at_time (lerp2 は swept_transform_at_start シーム) |
| dot4xyz1 = x*x+y*y+z*z + 相手.w / dot3 | dot4xyz1 / dot3 (演算順そのまま) |
| TIM: time != start の分岐 (戻し時間補正 >= end / 非連続 0.1 / 前回入力で再導出)、time=end 設定、共通 dist = w - dot4xyz1、>= tolerance で早期終了 (接触点0→素通り、それ以外→cleanup)、numTim++ | agent_tim.rs dispatch_tim_normal (戻し時間分岐の dist は正典通り共通計算で上書きされる点も再現) |
| TIM_FLIPPED: 戻し時間分岐なし、非連続 0.5、前回反転入力の初期化直後に bodyB 形状コピー、処理後に新規接触点反転 + toi 変化時のみ toi.flip | dispatch_tim_flipped |
| CALL: extract→process→size 確定 / CALL_FLIPPED: 反転入力で process→新規接触点反転→toi 反転 / CALL_AGENT: agentData のポインタで processCollision、進み = agentData+16 / NULL・END: +16 / default: 進まない | dispatch_simple (値モデルでは反転入力のボディは抽出後に同期し直し、正典のポインタ共有と観測等価にした) |

### 00a2b910 (1n) 固有
| 正典要素 | 移植要素 |
|---|---|
| potentialContacts: 無し+溶接有効→ローカル受け皿を差す、それ以外は 0。終了時: 受け皿があり1件以上→Weld、最後に旧値へ復元 | run_agent_machine_1n の冒頭/末尾 (AgentPotentialContacts, has_any, weld シーム) |
| input コピーは memCpy16 (>>4 ブロック)、bodyB を複製へ差替、終了時に親へ復元 | input.clone() + parent 付き複製、parent_body() で復元 |
| Local1n: == と > はキー B のみ、writeTo は A=0xffffffff | Key1n |
| 生成時 filter は B キーのみ、agentType = (bodyA 形状種別, 子形状 B 種別, predictive) | Machine1n::create_enabled / create_agent_type |
| TIM 再導出時: prevTemp.bodyB へ modifiedBodyB の形状 / 反転版: prevFlippedTemp.bodyA へ modifiedBodyB の形状 | Machine1n::set_prev_shapes_tim / _flipped |
| 反転時の接触点操作は setFlipped | flip_new_contacts_set_flipped_style (印付けとしてモデル化) |
| numTim はモニタ出力のみ → 戻り値として返す | run_agent_machine_1n の戻り値 |

### 00a2c5b0 (Nm) 固有
| 正典要素 | 移植要素 |
|---|---|
| LocalNm: == は両キー、> は B 優先→A、writeTo は両キー | KeyNm |
| extractShapes: 抽出済みキーキャッシュ (初期 0xffffffff 両方)、B 先・A 後、変化時のみ取得 | MachineNm::extract_shapes + MachineContext::extracted_keys |
| bodyA/bodyB 両方を複製へ差替 | run_agent_machine_nm |
| 生成時 filter は両コンテナ+両キー、agentType = (子形状 A 種別, 子形状 B 種別, predictive) | collision_enabled_nm シーム / MachineNm::create_agent_type |
| TIM 再導出時: prevTemp.bodyB←B形状、bodyA←A形状 / 反転版: bodyA←B形状、bodyB←A形状 (交差は正典通り) | MachineNm::set_prev_shapes_tim / _flipped |
| 反転時の接触点操作は flip() | flip_new_contacts_flip_style |
| 許容誤差は input->getTolerance() (= m_tolerance フィールドと同値) | input.tolerance を共用 |
| potentialContacts/weld 後処理なし | ラッパーに後処理なし |

## 残る named hold
- HOLD-1 (継続): newKeys 終端センチネルの意味論は両本体から決定不能。移植は「尽きたら
  コピーフォワードへ落とす」防御モデル。再監査で確定すれば create/destroy 側へ差し替えること。
- HOLD-2 (モデル注記): 読みセクタの delete と書き込みセクタの格納が同じ track スロットで
  交錯する正典のポインタ寿命は、値モデルでは mem::take + 空スロットで吸収した。最終 track の
  内容とコールバック順序は一致するが、解放タイミングそのものは再現対象外 (メモリ規格は現代化層)。
- HOLD-3 (モデル注記): 接触点の setFlipped/flip の内部意味論は接触点型側の別 VA。本関数群の
  範囲では「新規接触点への反転印 (flip_count)」としてモデル化し、呼び出し箇所と対象範囲
  (oldResultBegin 以降) と toi 反転条件は正典通り。
