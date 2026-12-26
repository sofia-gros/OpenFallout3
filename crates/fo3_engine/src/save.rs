//! # セーブ/ロードのランタイム接続 (Gemini プラン Phase 2 / Step 6 実証スライス)
//!
//! 原典のセーブ形式モデル `fo3_save` をエンジンの実行経路へ接続する。
//! (Step 8 S8-6 で `fo3_viewer` から移送。ランタイム状態との読み書き
//! 適用は [`crate::save_state`] 側の `GameState` メソッドが担う。)
//! クイックセーブ (F5) は `ScriptVm` の現在状態を
//! `fo3_save::EngineSaveState` でキャプチャし、`.fos` バイト列として
//! ファイルへ書き出す。クイックロード (F9) はその逆で、読み取った
//! 状態を `ScriptVm` へ復元する。ファイル形式・状態マッピングの
//! 実装は全て `fo3_save` 側にあり、本モジュールはランタイム状態から
//! ヘッダメタを組み立て、入出力を担うだけである。
//!
//! ファイルへ往復する面 (`fo3_save::state` のマッピング定義どおり):
//! - ヘッダメタ (プレイヤー名/レベル/現在地名/プレイ時間/プラグイン列)
//! - クエストごとの到達ステージ集合と、クエスト所有のスクリプト変数
//! - プレイヤー配置 (位置・親セル・ワールドスペース・グリッド)。
//!   原典のグローバルデータ タイプ 1 (`FUN_006d13c0` 保存 /
//!   `FUN_006d1490` 読込) に対応し、[`save_game_with_placement`] /
//!   [`load_game_with_placement`] を使った場合に往復する。現行の
//!   F5/F9 経路 (`crate::save_state` の `GameState::quick_save` /
//!   `quick_load`) は配置も渡しており、この往復が実経路になっている。
//!   ロード時は復元配置の所属セル／ワールドスペースを索引で解決し、
//!   殻が世界を再構築する (`crate::save_state::LoadRebuildRequest`。
//!   Step 19 第 2 スライスでシーム S19-2 を解消)。
//!
//! シーム (黙って落とさず明示する):
//! - カルマ称号: 称号文字列そのものは GMST (`sKarmicTitle*`) にあるが、
//!   選択関数 (原典 `FUN_0044f3e0`) のカルマ帯域・レベル帯の対応が
//!   本コードベースで未同定のため、空文字列を書く。
//! - プレイヤーレベル: レベル進行 (XP からの導出) はランタイム未接続で、
//!   追跡するストアが存在しない。確定キャラクターの初期レベルは 1
//!   (`chargen::CharacterSheet`) であり、現行ランタイムのプレイヤーは
//!   常にこのレベルなので、[`PLAYER_LEVEL`] をそのまま書く。
//! - プレイ時間: 殻側が保持するセッション開始時刻からの経過を
//!   呼び出し側が引数で渡す (セッション内)。
//!   ロードしたメタのプレイ時間を加算する累積は未接続で、ロード後に
//!   再セーブするとセッション経過で上書きされる。
//! - 参照 ID 表引き: 読み取りは格納値を保持したまま行い (書き戻しの
//!   バイト一致の前提)、実 FormID への解決は
//!   `EngineSaveState::from_save_file` がファイル自身の formID 配列 1
//!   から行う (原典実セーブの格納値は配列 index であり、Save 34 で
//!   全件実証済み)。本エンジンが書くファイルでは、タイプ 1 の
//!   配置 ID (ワールドスペース/親セル/末尾) は書き出し側
//!   (`EngineSaveState::to_save_file`) が原典の保存側と同様に
//!   配列 1 へ登録して格納値 (index) を書くため、DLC 出自の配置
//!   でもプラグイン byte が往復する。変更レコードとスクリプト
//!   変数の参照値は `encode_ref_id` が生の FormID を格納値とする
//!   恒等名前空間のままで、解決も恒等になって戻る (残るシーム:
//!   DLC 出自のクエストキー・参照値は同じ理由でプラグイン byte
//!   が往復しない。配置とは別面)。残るシーム: 配列の値が持つ
//!   プラグイン index はセーブ時点のもので、実行時のロード
//!   オーダーが異なる場合の再マップは行わない。
//! - クエストフラグバイト (フォーム +0x3C 相当) は quest_flags 節
//!   として往復する (F-19 で書き出し側も接続: 実行中ビットが
//!   落ちるとロード後にクエストスクリプトの GameMode が止まる
//!   ため)。クエストスクリプト変数は SCDA インスタンスの実
//!   ストアからキャプチャする (F-20: 従来は互換ストア
//!   `scda_vars` しか読んでおらず実行中クエストの変数が漏れて
//!   いた)。目標状態・グローバル変数値は
//!   `EngineSaveState` がキャプチャするがファイルへは未出力 (目標は
//!   原典ではステージのログエントリ側に載り、そのバイト意味が
//!   未解明)。ロード後は到達ステージ集合から現在ステージが導出され、
//!   それ以外の面は空に戻る。これは `fo3_save` 側のマッピング定義
//!   どおりの挙動。
//! - プレイヤー配置のうち、タイプ 1 の末尾フィールド群
//!   (`FUN_00657ca0` が書く 4 フィールド) と DataHandler +0x194 は、
//!   役割が未同定でランタイムも追跡していないため 0 を書く
//!   (ロード時も読み捨てる)。原典の実セーブでは実値が入る領域であり、
//!   本エンジンが書いたセーブを原典で読む際の等価性は未検証。
//! - プレイヤーの向き (回転): 原典のタイプ 1 には回転が含まれず、
//!   ロード時もプレイヤーの現在回転がそのまま使われる
//!   (`FUN_006d1490` が移動関数へ現在回転を渡す)。回転の永続化は
//!   ACHR 変更レコード payload 側の領分だが未モデル化のため未保存。
//! - インベントリ・アクター値・オブジェクトの有効/無効/解錠集合・
//!   ゲーム内時計は、原典では REFR/ACHR 変更レコード payload や
//!   ExtraDataList に載るが、payload 本体が未モデル化で、コンテナ
//!   変更の ExtraData も形式側の保存対象タイプとして確認できて
//!   いないため、保存対象に含めない。

use std::path::PathBuf;
use std::time::Duration;

use fo3_save::{EngineSaveState, PlayerWorldState, SaveFile, SaveMeta};
use fo3_script::ScriptVm;

/// プレイヤーレベルのシーム値 (モジュール冒頭参照)。
pub const PLAYER_LEVEL: u32 = 1;

/// クイックセーブの保存先。原典は `My Games/Fallout3/Saves` 配下を
/// 使うが、本エンジンは起動カレントディレクトリ配下の `saves/`
/// に置く (実行環境側の保存先都合であり、ゲームデータではない)。
pub fn quicksave_path() -> PathBuf {
    PathBuf::from("saves").join("quicksave.fos")
}

/// プレイ時間文字列を組み立てる。書式は原典ヘッダの
/// `"%03i.%02i.%02i"` (時.分.秒、`FUN_006d4510`)。
pub fn format_play_time(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    format!(
        "{:03}.{:02}.{:02}",
        secs / 3600,
        (secs / 60) % 60,
        secs % 60
    )
}

/// 現在地名を解決する。原典ヘッダのソース B (`FUN_006d5d20`) は
/// 現在セル/ワールドの表示名であり、セルレコードの FULL (表示名) を
/// 優先し、無い場合は EDID を使う。セル未ロード時は空文字列。
pub fn location_name(full_name: Option<&str>, edid: &str) -> String {
    full_name.unwrap_or(edid).to_string()
}

/// 原典 `FUN_0044f380` + `FUN_0044f3e0` (`f3blk_00440000_o2.cpp:10105,17829`) に準拠し、
/// プレイヤーレベル (1..=30) とカルマ値 (AV 0x17 = 23) から GMST 称号文字列を引く。
pub fn resolve_karma_title(
    level: u32,
    karma: f32,
    gmst_map: &std::collections::HashMap<String, fo3_esm::GmstValue>,
) -> String {
    let gmst_f32 = |key: &str, default: f32| -> f32 {
        match gmst_map.get(key) {
            Some(fo3_esm::GmstValue::Float(v)) => *v,
            Some(fo3_esm::GmstValue::Int(v)) => *v as f32,
            _ => default,
        }
    };
    let evil_thresh = gmst_f32("iKarmaEvil", -250.0);
    let good_thresh = gmst_f32("iKarmaGood", 250.0);
    let prefix = if karma <= evil_thresh {
        "sAlignmentBadTitle"
    } else if karma >= good_thresh {
        "sAlignmentGoodTitle"
    } else {
        "sAlignmentNeutralTitle"
    };
    let lvl = level.clamp(1, 30);
    let key = format!("{prefix}{lvl}");
    match gmst_map.get(&key) {
        Some(fo3_esm::GmstValue::String(s)) => s.clone(),
        _ => String::new(),
    }
}

/// ランタイム状態からヘッダメタを組み立てる (レベル・カルマ称号指定版; 02節 M2/M3 是正)。
pub fn build_meta_with_stats(
    player_name: &str,
    player_level: u32,
    karma_title: String,
    cell: Option<(Option<&str>, &str)>,
    elapsed: Duration,
    plugins: Vec<String>,
) -> SaveMeta {
    SaveMeta {
        player_name: player_name.to_string(),
        player_level: player_level.max(1),
        karma_title,
        location_name: cell
            .map(|(full, edid)| location_name(full, edid))
            .unwrap_or_default(),
        play_time: format_play_time(elapsed),
        plugins,
    }
}

/// ランタイム状態からヘッダメタを組み立てる。
/// `cell` は現在セルレコードの (FULL, EDID)、未ロード時は `None`。
pub fn build_meta(
    player_name: &str,
    cell: Option<(Option<&str>, &str)>,
    elapsed: Duration,
    plugins: Vec<String>,
) -> SaveMeta {
    build_meta_with_stats(player_name, PLAYER_LEVEL, String::new(), cell, elapsed, plugins)
}

/// プレイヤー配置 (位置と所属セル) のランタイム表現。
/// 原典のグローバルデータ タイプ 1 のうち、ランタイムが実際に
/// 保持する面だけを持つ。formID は実 ID で持ち、ファイル側の
/// セーブ名前空間値 (24 ビット) との対応は `fo3_save` の
/// 書き出しが formID 配列 1 への登録で担う (モジュール冒頭参照)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPlacement {
    /// プレイヤー位置 (親セル座標系、原典 Player +0x2C..0x38)。
    pub position: [f32; 3],
    /// プレイヤーの親セルの formID。
    pub parent_cell: u32,
    /// ワールドスペースの formID (屋内セルでは 0)。
    pub worldspace: u32,
    /// 現在地のグリッド X / Y (屋外でのみ意味を持つ)。
    pub grid_x: u32,
    pub grid_y: u32,
}

impl PlayerPlacement {
    /// 形式モデルへ写す。ランタイムが追跡しない末尾フィールド群と
    /// DataHandler +0x194 は 0 (シーム: モジュール冒頭参照)。
    fn to_world_state(&self) -> PlayerWorldState {
        PlayerWorldState {
            data_handler_field_194: 0,
            worldspace: self.worldspace,
            grid_x: self.grid_x,
            grid_y: self.grid_y,
            parent_cell: self.parent_cell,
            position: self.position,
            tail_form_id: 0,
            tail_object_field_04: 0,
            tail_float: 0.0,
            tail_player_value: 0,
            tail_flag: 0,
        }
    }

    /// 形式モデルから戻す。末尾フィールド群はランタイム表現に
    /// 対応する面が無いため捨てる (シーム: モジュール冒頭参照)。
    fn from_world_state(state: &PlayerWorldState) -> Self {
        Self {
            position: state.position,
            parent_cell: state.parent_cell,
            worldspace: state.worldspace,
            grid_x: state.grid_x,
            grid_y: state.grid_y,
        }
    }
}

/// `ScriptVm` の現在状態を `.fos` バイト列へ書き出す。
pub fn save_game(vm: &ScriptVm, meta: SaveMeta) -> Vec<u8> {
    save_game_with_placement(vm, meta, None)
}

/// [`save_game`] にプレイヤー配置の保存を加えたもの。
/// `placement` が `Some` の場合、グローバルデータ タイプ 1 として
/// ファイルへ往復する。
pub fn save_game_with_placement(
    vm: &ScriptVm,
    meta: SaveMeta,
    placement: Option<PlayerPlacement>,
) -> Vec<u8> {
    let mut state = EngineSaveState::capture(vm, meta);
    state.player_world = placement.map(|p| p.to_world_state());
    state.to_save_file().write()
}

/// `.fos` バイト列を `ScriptVm` へ復元し、復元したヘッダメタを返す。
/// 復元される面はモジュール冒頭の「ファイルへ往復する面」のとおり。
pub fn load_game(bytes: &[u8], vm: &mut ScriptVm) -> fo3_save::Result<SaveMeta> {
    Ok(load_game_with_placement(bytes, vm)?.0)
}

/// [`load_game`] にプレイヤー配置の復元を加えたもの。
/// 戻り値の配置は、保存時に [`save_game_with_placement`] へ渡した
/// もの (タイプ 1 が無いファイルでは `None`)。配置をプレイヤーへ
/// 適用するのは呼び出し側の責務。
pub fn load_game_with_placement(
    bytes: &[u8],
    vm: &mut ScriptVm,
) -> fo3_save::Result<(SaveMeta, Option<PlayerPlacement>)> {
    // 読み取り時の表引きは恒等写像で格納値を保持し、実 FormID への
    // 解決は from_save_file がファイル内 formID 配列から行う
    // (シーム: モジュール冒頭参照)。
    let file = SaveFile::read(bytes, &|v| Some(v))?;
    let state = EngineSaveState::from_save_file(&file);
    let meta = state.meta.clone();
    let placement = state
        .player_world
        .as_ref()
        .map(PlayerPlacement::from_world_state);
    state.apply(vm);
    Ok((meta, placement))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::FormId;
    use fo3_script::scda::Value as ScdaValue;

    /// クエスト進行とスクリプト変数を持つ VM を構築する。
    fn progressed_vm() -> ScriptVm {
        let mut vm = ScriptVm::new();
        let quest = FormId(0x0000_0777);
        vm.quest_manager.current_stages.insert(quest, 20);
        vm.quest_manager
            .stage_history
            .insert(quest, [10, 20].into_iter().collect());
        // 実行中フラグ (F-19: quest_flags 節として往復する)。
        vm.quest_manager.quest_flags.insert(quest, 0x01);
        vm.scda_vars.insert((quest, 3), ScdaValue::Num(2.5));
        // SCDA インスタンス側の実ストアにある変数 (F-20:
        // キャプチャは両ストアを読む)。
        let mut inst = fo3_script::scda::ScriptInstance::new(8);
        inst.set(5, ScdaValue::Num(7.25));
        vm.scda_instances
            .insert((FormId(0x0000_0888), quest), inst);
        vm.globals_by_id.insert(FormId(0x0000_2222), 9.0);
        vm
    }

    fn sample_meta() -> SaveMeta {
        build_meta(
            "Albert",
            Some((Some("Megaton"), "MegatonWorld")),
            Duration::from_secs(3723),
            vec!["Fallout3.esm".to_string()],
        )
    }

    #[test]
    fn play_time_format_matches_header_format() {
        assert_eq!(format_play_time(Duration::from_secs(0)), "000.00.00");
        assert_eq!(format_play_time(Duration::from_secs(3723)), "001.02.03");
        assert_eq!(
            format_play_time(Duration::from_secs(360_000 + 61)),
            "100.01.01"
        );
    }

    #[test]
    fn location_name_prefers_full_then_edid() {
        assert_eq!(location_name(Some("Megaton"), "MegatonWorld"), "Megaton");
        assert_eq!(location_name(None, "Vault101d"), "Vault101d");
    }

    #[test]
    fn save_then_load_restores_vm_state() {
        let vm = progressed_vm();
        let bytes = save_game(&vm, sample_meta());
        assert!(bytes.starts_with(b"FO3SAVEGAME"));

        // 状態を変えてからロードすると、保存時点へ戻る。
        let mut vm2 = progressed_vm();
        let quest = FormId(0x0000_0777);
        vm2.quest_manager.current_stages.insert(quest, 99);
        vm2.quest_manager.stage_history.clear();
        vm2.scda_vars.insert((quest, 3), ScdaValue::Num(-7.0));
        let meta = load_game(&bytes, &mut vm2).expect("load quicksave bytes");
        assert_eq!(meta.player_name, "Albert");
        assert_eq!(meta.player_level, PLAYER_LEVEL);
        assert_eq!(meta.location_name, "Megaton");
        assert_eq!(meta.play_time, "001.02.03");
        assert_eq!(meta.plugins, vec!["Fallout3.esm".to_string()]);
        assert_eq!(vm2.quest_manager.current_stages.get(&quest), Some(&20));
        assert_eq!(
            vm2.quest_manager
                .stage_history
                .get(&quest)
                .map(|s| s.len()),
            Some(2)
        );
        assert_eq!(
            vm2.scda_vars.get(&(quest, 3)),
            Some(&ScdaValue::Num(2.5))
        );
        // インスタンス実ストアの変数も往復する (F-20)。本テストの
        // VM はスクリプト未登録のため、復元は互換ストア側へ落ちる
        // (登録済み環境ではインスタンスへ戻る)。
        assert_eq!(
            vm2.scda_vars.get(&(quest, 5)),
            Some(&ScdaValue::Num(7.25))
        );
        // 実行中フラグが往復する (F-19)。
        assert_eq!(vm2.quest_manager.quest_flags.get(&quest), Some(&0x01));
        assert!(vm2.quest_manager.is_quest_running(quest));
        // グローバル変数値は原典 Global Data Type 3 (FUN_006d1e80) として .fos 内で往復する。
        assert_eq!(vm2.globals_by_id.get(&FormId(0x0000_2222)), Some(&9.0));
    }

    #[test]
    fn save_then_load_restores_player_placement() {
        // 位置・セルを含む保存 → 位置を変えてロード → 配置が戻る。
        let vm = progressed_vm();
        let placement = PlayerPlacement {
            position: [100.0, -200.5, 300.25],
            parent_cell: 0x0001_9ABC,
            worldspace: 0x0000_003C,
            grid_x: 5,
            grid_y: 7,
        };
        let bytes = save_game_with_placement(&vm, sample_meta(), Some(placement));
        assert!(bytes.starts_with(b"FO3SAVEGAME"));

        let mut vm2 = ScriptVm::new();
        let (meta, restored) =
            load_game_with_placement(&bytes, &mut vm2).expect("load with placement");
        assert_eq!(meta.player_name, "Albert");
        assert_eq!(restored, Some(placement));
        // VM 側の面も従来どおり復元される。
        let quest = FormId(0x0000_0777);
        assert_eq!(vm2.quest_manager.current_stages.get(&quest), Some(&20));

        // 配置なしで保存したファイルからは配置は戻らない。
        let bytes = save_game(&progressed_vm(), sample_meta());
        let mut vm3 = ScriptVm::new();
        let (_, restored) =
            load_game_with_placement(&bytes, &mut vm3).expect("load without placement");
        assert_eq!(restored, None);
    }

    #[test]
    fn load_rejects_corrupt_bytes() {
        let mut vm = ScriptVm::new();
        assert!(load_game(b"not a save file", &mut vm).is_err());
        let bytes = save_game(&progressed_vm(), sample_meta());
        let truncated = &bytes[..bytes.len() / 2];
        assert!(load_game(truncated, &mut vm).is_err());
    }
}
