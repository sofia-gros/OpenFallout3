//! エンジン状態 (`ScriptVm`) と .fos の間のマッピング。
//!
//! # マッピングされる面 (V4b の対象)
//! - ヘッダ項目 (プレイヤー名/レベル/カルマ称号/現在地名/プレイ時間)
    //!   とプラグイン列
//! - クエストごとの到達ステージ集合 (QUST 変更レコードのステージブロック)
//! - クエストに付属するスクリプト変数 (TESScript ブロック)
//! - プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1、
//!   [`crate::global_data::PlayerWorldState`])。`ScriptVm` の面では
//!   ないため capture/apply の対象外で、呼び出し側が
//!   `EngineSaveState::player_world` を直接出し入れする。プレイヤーの
//!   向き (回転) は原典のタイプ 1 自体に含まれないため対象外
//!   (根拠は `global_data` モジュール冒頭)。
//!
//! # キャプチャされるがファイルへは未出力の面 (後続フェーズの入力)
//! - グローバル変数値: GLOB (タイプ 4) は変更レコード表に無く、原典では
//!   グローバルデータ側に載る。その payload 形式が未解明のため未出力。
//! - クエスト完了フラグ: 読み取り側では QUST payload の quest_flags 節
//!   (フォーム +0x3C のフラグバイト、bit1 = 完了) から復元される
//!   ([`EngineSaveState::from_save_file`] 参照)。ただし本エンジンの
//!   書き出し (`to_save_file`) は quest_flags 節を出さない (QuestSaveState
//!   は +0x3C バイトの bit0/bit3 を保持しないため、bit1 だけのバイトを
//!   書くと他ビットを捏造になる) ので、自前セーブでは完了は往復しない。
//! - 目標 (objectives) の状態・クエスト遅延: 原典ではステージの
//!   ログエントリ側に載るが、ログエントリのバイト意味が未解明のため、
//!   到達ステージ集合のみを往復させる。現在ステージはロード時に
//!   「到達した最大ステージ」として導出される (原典のモデルと同じく、
//!   ステージ状態はステージ単位で保持される)。
//! - インベントリ、オブジェクトの有効/無効/解錠集合、アクター値、
//!   名前キーで保持されるクエスト変数 (`quest_variables`): 原典では
//!   REFR/ACHR レコードや ExtraDataList 側に載る XL 領域。
//!
//! # 原典が保存するが本エンジンがまだ保持していない面
//! - セル/ワールドスペースの変更状態、アクターのプロセス状態、生成・
//!   移動参照の初期データブロック、天気/時間帯などのグローバルデータ
//!   ペイロード (タイプ 0..=11, 1000)、Pip-Boy 状態、実績など。
//!   これらは PLAN の後続フェーズ (7〜12) の入力である。

use std::collections::{HashMap, HashSet};

use fo3_esm::FormId;
use fo3_script::scda::Value as ScdaValue;
use fo3_script::ScriptVm;

use crate::file::{GlobalDataEntry, SaveFile};
use crate::global_data::{
    GlobalVariablesState, PlayerWorldState, GLOBAL_DATA_TYPE_GLOBAL_VARIABLES,
    GLOBAL_DATA_TYPE_PLAYER_WORLD,
};
use crate::header::SaveHeader;
use crate::payload::{QuestBlock, QuestStageEntry, ScriptBlock, ScriptVar, ScriptVarValue};
use crate::record::{
    form_type_for_index, register_ref_id, ChangeRecord, FORM_TYPE_QUEST, QUEST_TYPE_INDEX,
};
use crate::runtime_block::{EngineRuntimeState, GLOBAL_DATA_TYPE_ENGINE_RUNTIME};

/// ヘッダ項目とプラグイン列 (キャプチャ時に呼び出し側が与える)。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveMeta {
    pub player_name: String,
    pub player_level: u32,
    /// カルマ称号 (ヘッダのソース A)。
    pub karma_title: String,
    /// 現在地名 (ヘッダのソース B)。
    pub location_name: String,
    /// プレイ時間文字列 (ヘッダのソース D)。
    pub play_time: String,
    pub plugins: Vec<String>,
}

/// クエスト 1 件のセーブ状態。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestSaveState {
    pub quest: FormId,
    pub current_stage: u16,
    /// 到達したステージの集合 (昇順)。
    pub reached_stages: Vec<u16>,
    pub completed: bool,
    /// ランタイムのクエストフラグバイト (フォーム +0x3C 相当。
    /// bit0 = 実行中、bit1 = 完了)。ファイルでは quest_flags 節
    /// として往復する。従来は書き出し側が節を出さなかったため、
    /// ロード後にクエストが実行中でなくなり、クエストスクリプト
    /// の GameMode が止まっていた (F-19、節目セーブ実測)。
    pub flags: u8,
    pub objectives_displayed: Vec<u32>,
    pub objectives_completed: Vec<u32>,
    pub objectives_failed: Vec<u32>,
}

/// エンジン状態のスナップショット。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EngineSaveState {
    pub meta: SaveMeta,
    pub quests: Vec<QuestSaveState>,
    /// (所有フォーム, 変数 index, 値)。所有者がクエストのものは
    /// ファイル往復の対象、それ以外はキャプチャのみ。
    pub script_vars: Vec<(FormId, u16, ScriptVarValue)>,
    /// グローバル変数値 (キャプチャのみ、未出力 — モジュール冒頭参照)。
    pub globals: Vec<(FormId, f64)>,
    /// プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1)。
    /// `ScriptVm` は保持しないため capture では常に `None` で、
    /// 呼び出し側が保存前に設定し、ロード後に読み取る。
    /// ファイル往復の対象 (to_save_file / from_save_file)。
    /// formID フィールド (ワールドスペース/親セル/末尾) は本層では
    /// 実 ID で保持し、ファイル側の格納値 (24 ビット) との変換は
    /// `to_save_file` (配列 1 への登録) と `from_save_file`
    /// (配列から解決) が担う。
    pub player_world: Option<PlayerWorldState>,
    /// `.fos` の `global_data_1000` (タイプ 1001) に直接格納されるランタイム状態。
    pub runtime: Option<EngineRuntimeState>,
}

/// セーブ格納値 (セーブ名前空間の 24 ビット値) を実 FormID へ解決する。
/// 規則は原典の復号 (`record::decode_ref_id`) と同じ:
/// - 復号済みの生成フォーム (0xFF......) はそのまま。
/// - 生の格納値に生成フォームマーカー (0x800000) が残っていれば
///   (タイプ 1 の formID フィールドはこちらを通る) 0xFF...... へ復元。
/// - それ以外は formID 配列 1 の index として引く。配列に無い場合は
///   格納値をそのまま返す (恒等名前空間の自前ファイル面用 —
///   [`EngineSaveState::from_save_file`] の前提参照)。
fn resolve_stored_ref(array: &[u32], stored: u32) -> u32 {
    if stored >= 0xFF00_0000 {
        return stored;
    }
    if stored & 0x0080_0000 != 0 {
        return (stored & 0x007F_FFFF) | 0xFF00_0000;
    }
    array.get(stored as usize).copied().unwrap_or(stored)
}

impl EngineSaveState {
    /// `ScriptVm` の現在状態をキャプチャする。
    pub fn capture(vm: &ScriptVm, meta: SaveMeta) -> Self {
        let qm = &vm.quest_manager;
        let mut quest_ids: HashSet<FormId> = HashSet::new();
        quest_ids.extend(qm.current_stages.keys().copied());
        quest_ids.extend(qm.stage_history.keys().copied());
        quest_ids.extend(qm.completed_quests.iter().copied());
        // フラグだけが立つクエスト (開始直後でステージ未到達) も
        // 対象にする。実行中ビットが落ちるとロード後にクエスト
        // スクリプトが止まる (F-19)。
        quest_ids.extend(qm.quest_flags.keys().copied());

        let mut quests: Vec<QuestSaveState> = quest_ids
            .into_iter()
            .map(|quest| {
                let mut reached: HashSet<u16> = qm
                    .stage_history
                    .get(&quest)
                    .map(|s| s.iter().copied().collect())
                    .unwrap_or_default();
                if let Some(&cur) = qm.current_stages.get(&quest) {
                    if cur > 0 {
                        reached.insert(cur);
                    }
                }
                let mut reached: Vec<u16> = reached.into_iter().collect();
                reached.sort_unstable();
                let pick = |map: &HashMap<(FormId, u32), bool>| -> Vec<u32> {
                    let mut v: Vec<u32> = map
                        .iter()
                        .filter(|((q, _), on)| *q == quest && **on)
                        .map(|((_, obj), _)| *obj)
                        .collect();
                    v.sort_unstable();
                    v
                };
                QuestSaveState {
                    quest,
                    current_stage: qm.current_stages.get(&quest).copied().unwrap_or(0),
                    reached_stages: reached,
                    completed: qm.completed_quests.contains(&quest),
                    flags: qm.quest_flags.get(&quest).copied().unwrap_or(0),
                    objectives_displayed: pick(&qm.objectives_displayed),
                    objectives_completed: pick(&qm.objectives_completed),
                    objectives_failed: pick(&qm.objectives_failed),
                }
            })
            .collect();
        quests.sort_by_key(|q| q.quest.0);

        // 文字列型の変数 (ScdaValue::Str) は原典の保存形式に文字列
        // エンコーディングが無いため永続化対象外 (キャプチャしない)。
        //
        // 実ストアは SCDA インスタンス側にある (scda.rs の
        // read_var / write_var: 所有者のインスタンスが実ストアで、
        // `scda_vars` は解決できない所有者向けの互換ストア)。
        // 従来は互換ストアしか読んでおらず、実行中クエストの
        // 変数は丸ごと保存から漏れていた (F-20、節目セーブ実測:
        // CG04 の runTimer / RadioTimer 等が保存されなかった)。
        // 両ストアを統合し、インスタンス側を優先する。
        let mut var_map: HashMap<(FormId, u16), ScriptVarValue> = HashMap::new();
        let mut put = |owner: FormId, index: u16, value: &ScdaValue| {
            let v = match value {
                ScdaValue::Ref(f) => ScriptVarValue::Ref(f.0),
                ScdaValue::Num(n) => ScriptVarValue::Float(*n),
                ScdaValue::Str(_) => return,
            };
            var_map.insert((owner, index), v);
        };
        for ((owner, index), value) in &vm.scda_vars {
            put(*owner, *index, value);
        }
        for ((_, owner), inst) in &vm.scda_instances {
            for (i, value) in inst.vars.iter().enumerate() {
                // 既定値 0.0 のスロットは未設定と区別がつかず、
                // 書いても同じ値へ戻るため対象外 (ファイル節約)。
                if *value == ScdaValue::Num(0.0) {
                    continue;
                }
                put(*owner, (i + 1) as u16, value);
            }
        }
        let mut script_vars: Vec<(FormId, u16, ScriptVarValue)> =
            var_map.into_iter().map(|((o, i), v)| (o, i, v)).collect();
        script_vars.sort_by_key(|(owner, index, _)| (owner.0, *index));

        let mut globals: Vec<(FormId, f64)> =
            vm.globals_by_id.iter().map(|(id, v)| (*id, *v)).collect();
        globals.sort_by_key(|(id, _)| id.0);

        Self {
            meta,
            quests,
            script_vars,
            globals,
            // プレイヤー位置は ScriptVm の面ではない (冒頭参照)。
            player_world: None,
            runtime: Some(EngineRuntimeState::capture(vm)),
        }
    }

    /// スナップショットを `ScriptVm` へ復元する (キャプチャ面すべて)。
    /// `player_world` は `ScriptVm` の面ではないため、ここでは触らない
    /// (呼び出し側が読み取ってプレイヤーへ適用する)。
    pub fn apply(&self, vm: &mut ScriptVm) {
        if let Some(rt) = &self.runtime {
            rt.apply(vm);
        }
        vm.globals_by_id = self.globals.iter().copied().collect();
        // 変数の実ストアは SCDA インスタンス側のため、書き戻しは
        // 実行器の write_var と同じストア選択で行う
        // (ScriptVm::restore_script_variable)。両ストアとも
        // 保存時点の内容へ置き換える (F-20)。
        vm.scda_vars.clear();
        vm.scda_instances.clear();
        for (owner, index, value) in &self.script_vars {
            let v = match value {
                ScriptVarValue::Ref(f) => ScdaValue::Ref(FormId(*f)),
                ScriptVarValue::Float(n) => ScdaValue::Num(*n),
            };
            vm.restore_script_variable(*owner, *index, v);
        }

        let qm = &mut vm.quest_manager;
        qm.current_stages.clear();
        qm.stage_history.clear();
        qm.completed_quests.clear();
        qm.quest_flags.clear();
        qm.objectives_displayed.clear();
        qm.objectives_completed.clear();
        qm.objectives_failed.clear();
        for q in &self.quests {
            if q.current_stage > 0 || !q.reached_stages.is_empty() {
                qm.current_stages.insert(q.quest, q.current_stage);
            }
            if !q.reached_stages.is_empty() {
                qm.stage_history
                    .insert(q.quest, q.reached_stages.iter().copied().collect());
            }
            if q.completed {
                qm.completed_quests.insert(q.quest);
            }
            if q.flags != 0 {
                qm.quest_flags.insert(q.quest, q.flags);
            }
            for obj in &q.objectives_displayed {
                qm.objectives_displayed.insert((q.quest, *obj), true);
            }
            for obj in &q.objectives_completed {
                qm.objectives_completed.insert((q.quest, *obj), true);
            }
            for obj in &q.objectives_failed {
                qm.objectives_failed.insert((q.quest, *obj), true);
            }
        }
    }

    /// ファイル化する (マッピングされる面のみ)。
    pub fn to_save_file(&self) -> SaveFile {
        let mut file = SaveFile {
            header: SaveHeader {
                player_name: self.meta.player_name.clone().into_bytes(),
                karma_title: self.meta.karma_title.clone().into_bytes(),
                player_level: self.meta.player_level,
                location_name: self.meta.location_name.clone().into_bytes(),
                play_time: self.meta.play_time.clone().into_bytes(),
                ..SaveHeader::default()
            },
            plugins: self.meta.plugins.clone(),
            ..SaveFile::default()
        };

        for quest in &self.quests {
            let vars: Vec<ScriptVar> = self
                .script_vars
                .iter()
                .filter(|(owner, _, _)| *owner == quest.quest)
                .map(|(_, index, value)| ScriptVar {
                    id: *index as u32,
                    value: *value,
                })
                .collect();
            // 実セーブの文法: payload は spacer フレーミングの
            // セクション列 (クエスト本体 + スクリプトは同一 payload 内)。
            // quest_flags 節 (フォーム +0x3C のフラグバイト) は
            // 実行中/完了の往復に必須 (F-19)。完了集合との不整合を
            // 防ぐため完了ビットは completed からも合成する。
            let flags_byte = quest.flags | if quest.completed { 0x02 } else { 0 };
            let quest_block = QuestBlock {
                base_data: None,
                quest_flags: if flags_byte != 0 {
                    Some(flags_byte)
                } else {
                    None
                },
                float_field: None,
                stages: if quest.reached_stages.is_empty() {
                    None
                } else {
                    Some(
                        quest
                            .reached_stages
                            .iter()
                            .filter(|s| **s <= u8::MAX as u16)
                            .map(|s| QuestStageEntry {
                                stage_index: *s as u8,
                                byte2: 0,
                                log_entries: Vec::new(),
                            })
                            .collect(),
                    )
                },
                script: if vars.is_empty() {
                    None
                } else {
                    Some(ScriptBlock { vars, tail: None })
                },
                pairs: None,
            };
            let flags = quest_block.change_flags();
            if flags == 0 {
                continue;
            }
            let data = quest_block
                .encode()
                .expect("quest payload counts always fit the u8 count fields");
            file.change_records.push(ChangeRecord {
                ref_id: quest.quest.0,
                change_flags: flags,
                form_type_index: QUEST_TYPE_INDEX,
                version: crate::header::BODY_VERSION,
                data,
            });
        }

        // グローバルデータ タイプ 1 (プレイヤー／ワールド位置状態)。
        // 原典の表 1 はタイプ 0..=11 の列で、本エンジンが書き出す
        // グローバルデータは現状この 1 件のみ。
        // formID フィールド (ワールドスペース/親セル/末尾) は本層
        // では実 ID のため、原典の保存側 (FUN_006cdf40) と同様に
        // formID 配列 1 へ登録し、格納値 (配列 index) へ変換して
        // から書き出す。これにより DLC 出自の配置でもプラグイン
        // byte が往復する。従来は配列が空で格納値も生 ID 前提
        // だったため、24 ビット格納への切り詰めで出自 byte が
        // 落ちていた (実測: 親セル 0x050085FC → 0x000085FC)。
        if let Some(player_world) = &self.player_world {
            let mut stored = *player_world;
            stored.worldspace =
                register_ref_id(&mut file.form_id_array_1, player_world.worldspace);
            stored.parent_cell =
                register_ref_id(&mut file.form_id_array_1, player_world.parent_cell);
            stored.tail_form_id =
                register_ref_id(&mut file.form_id_array_1, player_world.tail_form_id);
            file.global_data.push(GlobalDataEntry {
                type_id: GLOBAL_DATA_TYPE_PLAYER_WORLD,
                data: stored.encode(),
            });
        }
        // グローバルデータ タイプ 3 (グローバル変数表; 原典 FUN_006d1e80)。
        if !self.globals.is_empty() {
            let entries = self
                .globals
                .iter()
                .map(|(id, val)| (register_ref_id(&mut file.form_id_array_1, id.0), *val as f32))
                .collect();
            file.global_data.push(GlobalDataEntry {
                type_id: GLOBAL_DATA_TYPE_GLOBAL_VARIABLES,
                data: GlobalVariablesState { entries }.encode(),
            });
        }
        // グローバルデータ 1000 表 (タイプ 1001: サイドカー廃止後のネイティブ .fos 格納)。
        if let Some(rt) = &self.runtime {
            file.global_data_1000.push(GlobalDataEntry {
                type_id: GLOBAL_DATA_TYPE_ENGINE_RUNTIME,
                data: rt.encode(),
            });
        }
        file
    }

    /// ファイルから復元する (マッピングされる面のみ)。
    /// QUST レコード以外は対象外で、壊れたブロックはそのレコードを
    /// スキップする (ファイル読み取り自体の厳密さは `SaveFile::read` が担う)。
    ///
    /// 前提: `file` は恒等表で読まれたもの (変更レコードの `ref_id` と
    /// タイプ 1 の formID フィールドがセーブ格納値のまま保持されている)
    /// であること。格納値は原典の保存 (`FUN_006d6d10` が
    /// `FUN_006cdf40` の戻りの下位 24 ビットを書く) では formID 配列 1
    /// への index であり、実 FormID はファイル自身の配列が持つ
    /// (Save 34 で全件実証: 格納値 1 → 配列 [1] = 0x0000003C 等)。
    /// 本関数はその配列から解決する。生成フォームは格納時の
    /// マーカー符号化 (0x800000 ビット) から復元し、表は引かない
    /// (`record::decode_ref_id` と同じ規則)。タイプ 1 の formID
    /// フィールドは、本エンジンの書き出し (`to_save_file`) も
    /// 原典と同様に配列 1 へ登録して index を書くため、配列経由で
    /// 解決される。配列に無い値は格納値をそのまま実 ID として
    /// 扱う — 本エンジンが書いたファイルの変更レコードと
    /// スクリプト変数の参照値、およびタイプ 1 の配列登録より前に
    /// 書かれた自前ファイルは、格納値自体が実 ID の恒等名前空間
    /// であり、その往復を壊さないための規則 (残るシーム:
    /// 変更レコード側の DLC 出自 ID は今もこの恒等名前空間で、
    /// プラグイン byte は往復しない)。原典実セーブでは範囲外は
    /// 存在しない (Save 34 で 9,669 件全件が範囲内)。
    /// 配列の値が持つプラグイン index はセーブ時点のもので、実行時の
    /// ロードオーダーが異なる場合の再マップは行わない (シーム)。
    pub fn from_save_file(file: &SaveFile) -> Self {
        let meta = SaveMeta {
            player_name: String::from_utf8_lossy(&file.header.player_name).into_owned(),
            player_level: file.header.player_level,
            karma_title: String::from_utf8_lossy(&file.header.karma_title).into_owned(),
            location_name: String::from_utf8_lossy(&file.header.location_name).into_owned(),
            play_time: String::from_utf8_lossy(&file.header.play_time).into_owned(),
            plugins: file.plugins.clone(),
        };
        let mut state = EngineSaveState {
            meta,
            ..Default::default()
        };
        let resolve = |stored: u32| resolve_stored_ref(&file.form_id_array_1, stored);

        // グローバルデータ タイプ 1 (プレイヤー／ワールド位置状態)。
        // 壊れたエントリはクエストレコードと同様に読み飛ばす
        // (ファイル自体の厳密さは `SaveFile::read` が担う)。
        // formID フィールド (ワールドスペース/親セル/末尾) は格納値の
        // ため、デコード後に配列で解決する。グリッドと位置は素の値。
        state.player_world = file
            .global_data
            .iter()
            .find(|e| e.type_id == GLOBAL_DATA_TYPE_PLAYER_WORLD)
            .and_then(|e| PlayerWorldState::decode(&e.data).ok())
            .map(|mut pw| {
                pw.worldspace = resolve(pw.worldspace);
                pw.parent_cell = resolve(pw.parent_cell);
                pw.tail_form_id = resolve(pw.tail_form_id);
                pw
            });
        // グローバルデータ タイプ 3 (グローバル変数表; 原典 FUN_006d1e80)。
        if let Some(gv) = file
            .global_data
            .iter()
            .find(|e| e.type_id == GLOBAL_DATA_TYPE_GLOBAL_VARIABLES)
            .and_then(|e| GlobalVariablesState::decode(&e.data).ok())
        {
            state.globals = gv
                .entries
                .into_iter()
                .map(|(stored_id, val)| (FormId(resolve(stored_id)), val as f64))
                .collect();
        }

        state.runtime = file
            .global_data_1000
            .iter()
            .find(|e| e.type_id == GLOBAL_DATA_TYPE_ENGINE_RUNTIME)
            .and_then(|e| EngineRuntimeState::decode(&e.data).ok());

        for record in &file.change_records {
            if form_type_for_index(record.form_type_index) != Some(FORM_TYPE_QUEST) {
                continue;
            }
            let Ok(quest_block) =
                QuestBlock::decode(&record.data, record.change_flags)
            else {
                continue;
            };
            let quest_id = FormId(resolve(record.ref_id));
            let mut reached: Vec<u16> = quest_block
                .stages
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .map(|s| s.stage_index as u16)
                .collect();
            reached.sort_unstable();
            reached.dedup();
            state.quests.push(QuestSaveState {
                quest: quest_id,
                current_stage: reached.last().copied().unwrap_or(0),
                reached_stages: reached,
                // 完了は quest_flags 節 (フォーム +0x3C のフラグバイト)
                // の bit1。GetQuestCompleted (FUN_0050fc30) がそのまま
                // 返すビットで、fo3_script::quest の
                // QUEST_FLAG_COMPLETED と同じ。
                completed: quest_block
                    .quest_flags
                    .map(|f| f & 0x02 != 0)
                    .unwrap_or(false),
                // フラグバイト自体も保持する (実行中ビットの往復、
                // F-19)。
                flags: quest_block.quest_flags.unwrap_or(0),
                ..Default::default()
            });
            if let Some(script) = &quest_block.script {
                for var in &script.vars {
                    // 参照型変数の値もセーブ名前空間の格納値のため解決する。
                    let value = match var.value {
                        ScriptVarValue::Ref(stored) => {
                            ScriptVarValue::Ref(resolve(stored))
                        }
                        other => other,
                    };
                    state
                        .script_vars
                        .push((quest_id, var.id as u16, value));
                }
            }
        }
        state.quests.sort_by_key(|q| q.quest.0);
        state
            .script_vars
            .sort_by_key(|(owner, index, _)| (owner.0, *index));
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_ref_resolution() {
        // Save 34 の実測形: 配列 [1] = Wasteland、[3] = Baby Steps。
        let array = vec![0, 0x0000_003C, 0x0000_0014, 0x0001_4E83];
        assert_eq!(resolve_stored_ref(&array, 1), 0x0000_003C);
        assert_eq!(resolve_stored_ref(&array, 3), 0x0001_4E83);
        // 復号済みの生成フォームは表を引かない。
        assert_eq!(resolve_stored_ref(&array, 0xFF01_2345), 0xFF01_2345);
        // 生の格納値の生成フォームマーカーは 0xFF...... へ復元する。
        assert_eq!(resolve_stored_ref(&array, 0x0081_2345), 0xFF01_2345);
        // 配列に無い値は恒等 (自前ファイルの空配列での往復前提)。
        assert_eq!(resolve_stored_ref(&[0], 0x0000_0777), 0x0000_0777);
        assert_eq!(resolve_stored_ref(&array, 99), 99);
    }
}
