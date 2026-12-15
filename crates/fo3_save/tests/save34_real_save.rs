//! Save 34 (オーナーの実セーブ、後半データ) の恒久回帰テスト。
//!
//! 対象: `~/workspace/openfallout3/real-saves/save34.fos`
//! ("Save 34 - sofiad, The Capital Wasteland, 04.06.20"、
//! 2,691,457 バイト、sha1 は Steam Cloud マニフェストと一致を実測)。
//! 2026-12-04 に検証した 10 件 (Operation: Anchorage 期) より後の
//! セーブで、DLC 全域 + Mod 23 件を含むロードオーダー 29 件の実データ。
//! 実ファイルが無い環境ではスキップする (他の実データテストと同じ方式)。
//!
//! ここで固定する実測値 (2026-12-15、全て本ファイルの読み取り実測):
//! - 全体パース成功 + 書き戻しバイト完全一致 (パーサの ground truth)
//! - 変更レコード 9,746 件の格納値は「生成フォーム 77 件 / formID
//!   配列 1 の index 9,669 件 / 範囲外 0 件」に全件分類できる。
//!   格納値が配列 index である根拠: FUN_006d6d10 は FUN_006cdf40 の
//!   戻りの下位 24 ビットだけを書き、タイプ 1 の worldspace 格納値 1 が
//!   配列 [1] = 0x0000003C (Wasteland) を指すことと矛盾なく整合する
//!   (phase6-notes/FORMAT.md の formID 配列節も参照)。
//! - QUST payload は 196 件全件が spacer 文法で完全消費できる。

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_save::payload::QuestBlock;
use fo3_save::{EngineSaveState, PlayerWorldState, SaveFile, QUEST_TYPE_INDEX};

const SAVE_PATH: &str = "/home/hatch/workspace/openfallout3/real-saves/save34.fos";
const PLUGINS: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
];

fn load_save() -> Option<(Vec<u8>, SaveFile)> {
    let path = Path::new(SAVE_PATH);
    if !path.exists() {
        eprintln!("実セーブが無いためスキップ: {SAVE_PATH}");
        return None;
    }
    let bytes = std::fs::read(path).expect("read save34");
    // 読み取り時の表引きは恒等写像: 格納値 (配列 index) をそのまま
    // 保持することが書き戻しのバイト一致の前提 (実証済みの方式)。
    let file = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse save34");
    Some((bytes, file))
}

fn load_ctx() -> Option<EsmMasterContext> {
    let dir = std::env::var("FO3_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/home/hatch/workspace/openfallout3/p12-6-scratch/esm"));
    let paths: Vec<PathBuf> = PLUGINS.iter().map(|p| dir.join(p)).collect();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!("ESM が無いためスキップ: {}", dir.display());
        return None;
    }
    let order = LoadOrder::from_paths(&paths).expect("load order");
    Some(EsmMasterContext::load_from_load_order(&order).expect("context load"))
}

/// 格納値 → 実 FormId (セーブ名前空間)。生成フォーム (0xFF......) は
/// 表を引かず、それ以外は formID 配列 1 の index として引く。
/// 配列値の上位バイトはセーブ時のプラグイン index で、本テストの
/// ロードオーダーはセーブの先頭 6 件と同順のため 0..=5 はそのまま
/// 実 FormId になる。6 以降は Mod 由来で本コンテキストでは解決しない。
fn resolve(file: &SaveFile, stored: u32) -> Option<u32> {
    if stored & 0xFF00_0000 == 0xFF00_0000 {
        return Some(stored);
    }
    file.form_id_array_1.get(stored as usize).copied()
}

#[test]
fn parse_and_byte_roundtrip() {
    let Some((bytes, file)) = load_save() else { return };
    assert_eq!(file.write(), bytes, "書き戻しはバイト完全一致すること");
}

#[test]
fn header_ground_truth() {
    let Some((_, file)) = load_save() else { return };
    let h = &file.header;
    assert_eq!(h.player_name, b"sofiad");
    assert_eq!(h.player_level, 5);
    assert_eq!(h.karma_title, b"Dignitary");
    assert_eq!(h.location_name, b"The Capital Wasteland");
    assert_eq!(h.play_time, b"004.06.20");
    assert_eq!(h.save_counter, 34);
    assert_eq!((h.shot_width, h.shot_height), (512, 288));
    // ロードオーダー 29 件: 先頭 6 件が GOTY マスター、残りは Mod。
    assert_eq!(file.plugins.len(), 29);
    for (i, name) in PLUGINS.iter().enumerate() {
        assert_eq!(file.plugins[i], *name);
    }
    assert_eq!(file.plugins[6], "BobbleHead Collectors Book.esm");
    assert_eq!(file.plugins[28], "JPPatch.esp");
}

#[test]
fn section_counts_and_record_classification() {
    let Some((_, file)) = load_save() else { return };
    // グローバルデータ表 1 はタイプ 0..=11 の 12 件、タイプ 1000 は
    // 空 payload 1 件 (p12save-findings.md: t1000 は 3 バイト no-op の
    // ハンドラで payload 長 0 が構造)。
    let types: Vec<u32> = file.global_data.iter().map(|e| e.type_id).collect();
    assert_eq!(types, (0..=11).collect::<Vec<u32>>());
    assert_eq!(file.global_data_1000.len(), 1);
    assert_eq!(file.global_data_1000[0].type_id, 1000);
    assert!(file.global_data_1000[0].data.is_empty());
    // formID 配列と末尾文字列表 (文字列表は空)。
    assert_eq!(file.form_id_array_1.len(), 16261);
    assert_eq!(file.form_id_array_2.len(), 8);
    assert_eq!(file.form_id_array_1[1], 0x0000_003C);
    assert!(file.string_table.is_empty());
    assert!(file.directory_reserved.iter().all(|&b| b == 0));
    // 変更レコード 9,746 件は全件が「生成フォーム」か「配列 index」に
    // 分類でき、範囲外は 0 件。
    assert_eq!(file.change_records.len(), 9746);
    let mut created = 0usize;
    let mut indexed = 0usize;
    for r in &file.change_records {
        if r.ref_id & 0xFF00_0000 == 0xFF00_0000 {
            created += 1;
        } else {
            assert!(
                (r.ref_id as usize) < file.form_id_array_1.len(),
                "格納値 {:08X} が配列範囲外",
                r.ref_id
            );
            indexed += 1;
        }
    }
    assert_eq!((created, indexed), (77, 9669));
}

#[test]
fn player_world_state_ground_truth() {
    let Some((_, file)) = load_save() else { return };
    let entry = file
        .global_data
        .iter()
        .find(|e| e.type_id == 1)
        .expect("タイプ 1 エントリ");
    let pw = PlayerWorldState::decode(&entry.data).expect("タイプ 1 デコード");
    // worldspace / 親セルは配列 index 1 = 0x0000003C (Wasteland)。
    // ヘッダの現在地名 "The Capital Wasteland" と整合する。
    assert_eq!(resolve(&file, pw.worldspace), Some(0x0000_003C));
    assert_eq!(resolve(&file, pw.parent_cell), Some(0x0000_003C));
    // 位置とグリッドの内部整合 (セル一辺 4096、グリッド = floor)。
    assert_eq!(pw.position, [45002.445, -78923.02, 10564.431]);
    // グリッドはモデル上 u32 のビットパターンのため i32 で解釈する。
    assert_eq!((pw.grid_x as i32, pw.grid_y as i32), (10, -20));
    assert_eq!((pw.position[0] / 4096.0).floor() as i32, pw.grid_x as i32);
    assert_eq!((pw.position[1] / 4096.0).floor() as i32, pw.grid_y as i32);
    // 末尾 formID (役割未同定) も配列 index で、解決先は実在フォーム。
    assert_eq!(resolve(&file, pw.tail_form_id), Some(0x0400_5846));
}

#[test]
fn quest_payload_coverage() {
    let Some((_, file)) = load_save() else { return };
    let qust: Vec<_> = file
        .change_records
        .iter()
        .filter(|r| r.form_type_index == QUEST_TYPE_INDEX)
        .collect();
    assert_eq!(qust.len(), 196);
    let mut with_stages = 0usize;
    let mut stage_entries = 0usize;
    let mut script_vars = 0usize;
    let mut with_flags = 0usize;
    let mut completed = 0usize;
    for r in &qust {
        // QUST payload は全件が完全消費でデコードできること。
        let qb = QuestBlock::decode(&r.data, r.change_flags)
            .unwrap_or_else(|e| panic!("QUST {:08X} のデコード失敗: {e}", r.ref_id));
        if let Some(stages) = &qb.stages {
            with_stages += 1;
            stage_entries += stages.len();
        }
        if let Some(script) = &qb.script {
            script_vars += script.vars.len();
        }
        if let Some(flags) = qb.quest_flags {
            with_flags += 1;
            // 完了ビット: TESQuest +0x3C bit1 (GetQuestCompleted
            // FUN_0050fc30 がそのまま返す。fo3_script::quest の正典)。
            if flags & 0x02 != 0 {
                completed += 1;
            }
        }
    }
    assert_eq!(with_stages, 29);
    assert_eq!(stage_entries, 489);
    assert_eq!(script_vars, 350);
    assert_eq!(with_flags, 34);
    assert_eq!(completed, 8);
}

/// プレイヤーの ACHR 変更レコード (所持品・アクター値の器) の実測。
/// payload 本体は未モデル化 (FORMAT.md の未モデル化リスト) のため、
/// ここでは「器」の位置と大きさだけを固定し、中身の検証は
/// SAVE34-PIPBOY-REPORT.md で parser coverage の欠落として分類する。
#[test]
fn player_record_container_facts() {
    let Some((_, file)) = load_save() else { return };
    // プレイヤー (formID 0x00000014) は配列 index 241 に登録され、
    // そのレコードはフォームタイプ index 1 (タイプ ID 59 = ACHR)。
    let idx = file
        .form_id_array_1
        .iter()
        .position(|&v| v == 0x0000_0014)
        .expect("プレイヤーが配列に登録されている");
    assert_eq!(idx, 241);
    let rec = file
        .change_records
        .iter()
        .find(|r| r.ref_id == idx as u32)
        .expect("プレイヤーの変更レコード");
    assert_eq!(rec.form_type_index, 1);
    assert_eq!(fo3_save::record::form_type_for_index(1), Some(59));
    assert_eq!(rec.change_flags, 0xB040_0832);
    assert_eq!(rec.data.len(), 28365);
    // 同タイプ (ACHR) のレコード総数。
    assert_eq!(
        file.change_records
            .iter()
            .filter(|r| r.form_type_index == 1)
            .count(),
        2501
    );
}

/// セーブのクエスト状態を 6 マスターの実データへ解決し、
/// Pip-Boy が消費する QuestManager の状態形と突き合わせる。
#[test]
fn quest_resolution_and_manager_feed() {
    let Some((_, file)) = load_save() else { return };
    let Some(ctx) = load_ctx() else { return };

    // 解決: バニラ (プラグイン 0..=5) は全件 quest_map に存在し、
    // Mod 由来 (6 以降) は 20 件。未解決・不在は 0 件。
    let mut vanilla: Vec<(u32, &fo3_save::ChangeRecord, QuestBlock)> = Vec::new();
    let mut mod_owned = 0usize;
    for r in file
        .change_records
        .iter()
        .filter(|r| r.form_type_index == QUEST_TYPE_INDEX)
    {
        let fid = resolve(&file, r.ref_id).expect("QUST 格納値は解決できる");
        if fid >> 24 >= 6 {
            mod_owned += 1;
            continue;
        }
        assert!(
            ctx.quest_map.contains_key(&FormId(fid)),
            "解決先 {:08X} が quest_map に無い",
            fid
        );
        let qb = QuestBlock::decode(&r.data, r.change_flags).expect("QUST デコード");
        vanilla.push((fid, r, qb));
    }
    assert_eq!(vanilla.len(), 176);
    assert_eq!(mod_owned, 20);

    // 完了クエスト (フラグバイト bit1) は実測の 8 件ちょうど。
    let completed: HashSet<u32> = vanilla
        .iter()
        .filter(|(_, _, qb)| qb.quest_flags.map(|f| f & 0x02 != 0).unwrap_or(false))
        .map(|(fid, _, _)| *fid)
        .collect();
    let expected: HashSet<u32> = [
        0x0001_4E83, // Baby Steps
        0x0001_4E84, // Growing Up Fast
        0x0001_4E85, // Future Imperfect
        0x0001_4E86, // Escape!
        0x0100_14F6, // Operation: Anchorage!
        0x0100_09BE, // Aiding the Outcasts
        0x0100_09BF, // The Guns of Anchorage
        0x0100_09C0, // Paving the Way
    ]
    .into_iter()
    .collect();
    assert_eq!(completed, expected);

    // ステージ到達があるバニラクエストは 28 件。主要クエストの
    // 現在ステージ (到達最大) を実測で固定する。
    let staged: Vec<&(u32, &fo3_save::ChangeRecord, QuestBlock)> = vanilla
        .iter()
        .filter(|(_, _, qb)| qb.stages.as_ref().map(|s| !s.is_empty()).unwrap_or(false))
        .collect();
    assert_eq!(staged.len(), 28);
    let max_stage = |fid: u32| -> u16 {
        vanilla
            .iter()
            .find(|(f, _, _)| *f == fid)
            .and_then(|(_, _, qb)| qb.stages.as_ref())
            .map(|s| s.iter().map(|e| e.stage_index as u16).max().unwrap_or(0))
            .unwrap_or(0)
    };
    assert_eq!(max_stage(0x0001_4E83), 100); // Baby Steps
    assert_eq!(max_stage(0x0001_4E86), 200); // Escape!
    assert_eq!(max_stage(0x0001_4E87), 250); // Following in His Footsteps
    assert_eq!(max_stage(0x0100_14F6), 200); // Operation: Anchorage!
    assert_eq!(max_stage(0x0001_4E96), 250); // Wasteland Survival Guide

    // MS02 はレコード自体は存在する (ステージ到達なし)。
    assert!(vanilla.iter().any(|(f, _, _)| *f == 0x0001_4E95));

    // QuestManager へセーブ状態をそのまま供給する (Pip-Boy の
    // refresh_quests が消費する状態形): フラグバイトは +0x3C の
    // 全バイト、ステージは到達集合と現在値 (最大)。
    let mut qm = fo3_script::QuestManager::new();
    qm.register_all_quests(ctx.quest_map.clone(), ctx.quest_edid_map.clone());
    for (fid, _, qb) in &vanilla {
        let id = FormId(*fid);
        if let Some(flags) = qb.quest_flags {
            qm.quest_flags.insert(id, flags);
        }
        if let Some(stages) = &qb.stages {
            let reached: HashSet<u16> =
                stages.iter().map(|e| e.stage_index as u16).collect();
            if let Some(&max) = reached.iter().max() {
                qm.current_stages.insert(id, max);
            }
            qm.stage_history.insert(id, reached);
        }
    }
    // 完了判定はセーブの 8 件と一致し、それ以外は完了でない。
    for (fid, _, qb) in &vanilla {
        let expect = qb.quest_flags.map(|f| f & 0x02 != 0).unwrap_or(false);
        assert_eq!(
            qm.is_quest_completed(FormId(*fid)),
            expect,
            "完了判定の不一致: {:08X}",
            fid
        );
    }
    assert_eq!(qm.current_stages.get(&FormId(0x0001_4E87)), Some(&250));
    assert_eq!(qm.current_stages.get(&FormId(0x0001_4E83)), Some(&100));
}

/// 状態マッピングの解決テスト (旧「既知の欠落の標識」を是正側へ反転)。
///
/// `EngineSaveState::from_save_file` は変更レコードの格納値 (formID
/// 配列の index) をファイル自身の配列で実 FormID へ解決し、完了は
/// quest_flags 節 (+0x3C bit1) から、プレイヤーワールドの formID
/// フィールドも同じ配列で解決する。以下はその ground truth 固定。
#[test]
fn state_mapping_resolves_stored_indices() {
    let Some((_, file)) = load_save() else { return };
    let state = EngineSaveState::from_save_file(&file);
    assert_eq!(state.quests.len(), 196);
    // Baby Steps は実 FormID 0x00014E83 のキーで、到達ステージ 20 件と
    // 完了が載る (旧標識: キー 0x00000003・完了全件 false)。
    let baby = state
        .quests
        .iter()
        .find(|q| q.quest == FormId(0x0001_4E83))
        .expect("実 FormID キーの Baby Steps 状態");
    assert_eq!(
        baby.reached_stages,
        vec![0, 5, 10, 12, 14, 16, 18, 20, 30, 40, 50, 60, 70, 72, 73, 74, 75, 80, 90, 100]
    );
    assert_eq!(baby.current_stage, 100);
    assert!(baby.completed);
    // 全クエストキーは配列の値 (実 FormID) か生成フォームであり、
    // 裸の index がキーに残ることはない。
    let array_values: HashSet<u32> = file.form_id_array_1.iter().copied().collect();
    for q in &state.quests {
        assert!(
            q.quest.0 >= 0xFF00_0000 || array_values.contains(&q.quest.0),
            "未解決のキーが残っている: {:08X}",
            q.quest.0
        );
    }
    // 完了集合は quest_flags 実測の 8 件ちょうど。
    let completed: HashSet<u32> = state
        .quests
        .iter()
        .filter(|q| q.completed)
        .map(|q| q.quest.0)
        .collect();
    let expected: HashSet<u32> = [
        0x0001_4E83, // Baby Steps
        0x0001_4E84, // Growing Up Fast
        0x0001_4E85, // Future Imperfect
        0x0001_4E86, // Escape!
        0x0100_14F6, // Operation: Anchorage!
        0x0100_09BE, // Aiding the Outcasts
        0x0100_09BF, // The Guns of Anchorage
        0x0100_09C0, // Paving the Way
    ]
    .into_iter()
    .collect();
    assert_eq!(completed, expected);
    // プレイヤーワールド: worldspace/親セルは解決値 0x0000003C
    // (Wasteland)、グリッドと位置はタイプ 1 の実測どおり。
    let pw = state.player_world.expect("タイプ 1 が復元される");
    assert_eq!(pw.worldspace, 0x0000_003C);
    assert_eq!(pw.parent_cell, 0x0000_003C);
    assert_eq!(pw.tail_form_id, 0x0400_5846);
    assert_eq!((pw.grid_x as i32, pw.grid_y as i32), (10, -20));
    assert_eq!(pw.position, [45002.445, -78923.02, 10564.431]);
    // スクリプト変数は 350 件、所有者キーも解決済み。
    assert_eq!(state.script_vars.len(), 350);
    for (owner, _, _) in &state.script_vars {
        assert!(
            owner.0 >= 0xFF00_0000 || array_values.contains(&owner.0),
            "未解決の変数所有者が残っている: {:08X}",
            owner.0
        );
    }
}
