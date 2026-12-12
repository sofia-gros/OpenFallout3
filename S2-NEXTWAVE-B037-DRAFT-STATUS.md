# S2-NEXTWAVE-B037-DRAFT — STATUS: DONE (VM-only draft, local commit only)

- Lane: S2-NEXTWAVE-B037-DRAFT (STEP2 draft-first, bundle B037 = 73 rows / 8 canon files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b037 (git clone --local from vm-drafts/BASE, branch `nextwave-b037-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use.
- Extraction: step2-scratch-nextwave-b037/{extract_rows.py,rows.json,traces.txt} — directly from the typefamily.tsv bundle=B037 ledger:line set (73 rows). GEN-CLEAR rows in B037: 0 (nothing excluded).
- Held: ledger-G289.tsv:8 (SET-ARGSTORE, census held=HELD) — hold, not drafted.
- Commit: 31a3571 (local only, no push).
- Tests: scoped `cargo test -p fo3_physics -p fo3_render b037` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, deleted after): **32 passed / 0 failed** (fo3_physics 28, fo3_render 4). Two initial failures were wrong test-side expectations (capacity rounding, pointer-key search), fixed to trace-derived values and re-run green. Warnings in touched b037_* files: 0 (warnings seen were pre-existing in other files). A final cargo check re-run was abandoned after ~14 min waiting on the shared flock; the test compile already built all touched files.
- Mode: DRAFT — no RA, no PASS self-certification.

## Modules
- fo3_physics: b037_motion.rs, b037_chain.rs, b037_agentnn.rs, b037_dispatcher.rs, b037_mopp_vm.rs, b037_mopp_query.rs, b037_staging_geom.rs (all <400 lines)
- fo3_render: b037_shader_property.rs

## Row results (73): 実装 23 / 部分 34 / 保留 16

### src/bsshader/bsshaderpplightingproperty.cpp (G007, fo3_render/b037_shader_property)
| row | result |
|---|---|
| 270 | 保留: ジオメトリ/レンダラ全体への副作用が大半で分離可能な中核計算なし |
| 271 | 部分: フェードしきい値跨ぎ判定 + パス ID 後処理を着地、パス構築本体はシーム |
| 274 | 実装: テクスチャセット割り当て (Grow/圧縮判定/要素数走査) |
| 275 | 実装: シェーダフラグ伝播 (再帰) |
| 276 | 保留: 共有グローバルフラグと生成分岐依存で中核分離不可 |
| 277 | 保留: テクスチャセット内部レイアウト依存のフラグ更新、本レーン未着地 |
| 278 | 実装: レンダーパス ID 選択表 + 返却条件 |
| 281 | 実装: ストリーム読み込み (版数分岐含む) |
| 282 | 実装: リンク ID 付き読み込み |
| 283 | 部分: アルファクランプ着地、テクスチャセット生成条件はシーム |

### src/havok/physics/collide/agent3/machine/nn/hkpagentnnmachine.cpp (G196, b037_agentnn)
| row | result |
|---|---|
| 2 | 部分: スロットディスパッチ着地、コールバックテーブル表現はモデル化 |
| 3 | 実装: 小さい側からのエントリ検索 |
| 4 | 部分: レコード走査着地、上限計算は近似 |
| 5 | 保留: swept transform 取得と配置構築の外部シームのみで構成 |
| 6 | 実装: ノードペア値参照 |
| 7 | 部分: 容量計算着地、プール取り出し/アロケータはシーム |
| 8 | 部分: swap-remove + 縮小容量着地、破棄関数はシーム |
| 9 | 保留: セクタ移動本体がアロケータ/検索シーム依存で未着地 |
| 10 | 部分: スタック排出ループ着地、破棄はシーム |

### src/havok/physics/collide/dispatch/hkpcollisiondispatcher.cpp (G204, b037_dispatcher)
| row | result |
|---|---|
| 3 | 実装: 状態リセット |
| 5 | 実装: 継承展開つきエージェント種別登録 |
| 6 | 実装: ビット再帰マージ |
| 7 | 部分: 品質情報初期化シーム |
| 8 | 部分: レコード型 + 登録本体 (register_agent_type) 共有、コピー/カウンタは未着地 |
| 9 | 部分: 同上 (スポーン登録) |
| 10 | 部分: 同上 (エントリ追加) |
| 11 | 部分: ビット初期化 (1<<k) と状態リセット共有、本体ゼロ初期化は未着地 |
| 12 | 保留: グローバルロック/仮想関数シームのみで中核分離不可 |

### src/havok/physics/dynamics/constraint/chain/powered/hkppoweredchaindata.cpp (G274, b037_chain)
| row | result |
|---|---|
| 3 | 部分: サイズ情報着地 (ワード4 の自己アドレス格納は対象外) |
| 4 | 実装: 2 ビットフィールド書き込み |
| 5 | 実装: ベクトル変換 |
| 6 | 部分: 既定値着地、リンク登録はシーム |
| 10 | 実装: ストライド/オフセット算出 |
| 11 | 実装: ベクトル変換 (5 の重複行) |
| 12 | 部分: 制約情報追加着地、予備フレーム既定値はシーム |
| 13 | 部分: 終了時登録条件 |
| 14 | 実装: 破棄時の解放走査 |

### src/havok/physics/dynamics/motion/hkpmotion.cpp (G289, b037_motion)
| row | result |
|---|---|
| 2 | 部分: 質量→逆質量計算着地、仮想関数通知はシーム |
| 3 | 部分: デルタ適用ラッパ (+16) 着地、本体はシーム |
| 4 | 部分: 転送アクセサシーム |
| 5 | 部分: 転送アクセサシーム |
| 6 | 部分: 2 引数転送シーム |
| 7 | 部分: モーション状態転送シーム |
| 8 | 保留: census HELD (SET-ARGSTORE) |
| 9 | 実装: 逆質量からの質量取得 |
| 11 | 部分: スイープ変換評価シーム |

### src/havok/physics/internal/collide/mopp/machine/hkpmoppkdopgeometriesvirtualmachine.cpp (G313, b037_mopp_vm / b037_mopp_query)
| row | result |
|---|---|
| 4 | 部分: ソルバ委譲シーム |
| 5 | 実装: ヒットエントリ追加 |
| 6 | 部分: 重複なし追加着地、スタンドイン追加はシーム |
| 7 | 部分: クエリ VM (ジャンプ/スケール/プロパティ/終端/ヒット) 着地、斜め軸分割 0x13-0x1c は近似、DOP はシーム |
| 8 | 実装: 状態リセット値 |
| 9 | 部分: ソルバ初期化計算着地、共有定数はシーム |
| 10 | 部分: 全件検索 VM の大半の命令着地、再帰意味論と 0x53 デコードはシーム |
| 23 | 部分: ソルバ委譲シーム (4 の重複行) |
| 24 | 実装: 配列クリア |

### src/havok/physics/utilities/deprecated/disableentity/hkpdisableentitycollisionfilter.cpp (G327)
| row | result |
|---|---|
| 6 | 保留: 単純判定だが本レーン未着地 |
| 7 | 部分: swap-remove 共有 (b037_agentnn)、フィルタ本体への適用は未着地 |
| 8 | 保留: 7 とエンティティ通知シームのみで未着地 |
| 11 | 保留: 削除デストラクタのメモリ管理シームのみ |
| 12-16 | 保留: 原典ユニット内に宣言のみで関数本体なし (5 行) |

### src/staging/blk_00e40000_od_o2_nood_variant.cpp (G351, b037_staging_geom / b037_mopp_vm)
| row | result |
|---|---|
| 407 | 部分: 形状処理シーム |
| 408 | 部分: 3 引数処理シーム |
| 409 | 部分: ブロック処理シーム |
| 1515 | 実装: 点・三角形の軸判定 |
| 1516 | 実装: 浮動小数クイックソート |
| 1517 | 実装: クォータニオン圧縮 |
| 1518 | 実装: クォータニオン展開 |
| 1519 | 保留: ツリーデコーダは境界分類シーム依存で中核未着地 |
| 1520 | 部分: 解釈処理シーム |
