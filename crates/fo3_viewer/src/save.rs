//! # セーブ/ロードのランタイム接続 (Gemini プラン Phase 2 / Step 6 実証スライス)
//!
//! 原典のセーブ形式モデル `fo3_save` をビューアの実行経路へ接続する。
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
//!
//! シーム (黙って落とさず明示する):
//! - カルマ称号: 称号文字列そのものは GMST (`sKarmicTitle*`) にあるが、
//!   選択関数 (原典 `FUN_0044f3e0`) のカルマ帯域・レベル帯の対応が
//!   本コードベースで未同定のため、空文字列を書く。
//! - プレイヤーレベル: レベル進行 (XP からの導出) はランタイム未接続で、
//!   追跡するストアが存在しない。確定キャラクターの初期レベルは 1
//!   (`chargen::CharacterSheet`) であり、現行ランタイムのプレイヤーは
//!   常にこのレベルなので、[`PLAYER_LEVEL`] をそのまま書く。
//! - プレイ時間: `ViewerState::start_time` からの経過 (セッション内)。
//!   ロードしたメタのプレイ時間を加算する累積は未接続で、ロード後に
//!   再セーブするとセッション経過で上書きされる。
//! - 参照 ID 表引き: 本ビューアが書く変更レコードは `encode_ref_id` が
//!   生の FormID を格納値とするため、恒等写像でそのまま戻る
//!   (`fo3_save` 自身の往復テストと同じ前提)。原典実セーブの変更
//!   レコードはプラグインインデックス経由の格納値であり、その読み
//!   込みにはファイル内 FormID 配列からの表構築が別途必要 (対象外)。
//! - クエスト完了フラグ・目標状態・グローバル変数値は `EngineSaveState`
//!   がキャプチャするが、ファイルへは未出力 (原典ではステージの
//!   ログエントリ側に載り、そのバイト意味が未解明)。ロード後は
//!   到達ステージ集合から現在ステージが導出され、それ以外の面は
//!   空に戻る。これは `fo3_save` 側のマッピング定義どおりの挙動。
//! - プレイヤー位置・現在セル自体・インベントリ・アクター値・
//!   オブジェクトの有効/無効/解錠集合・ゲーム内時計は、原典では
//!   ACHR/REFR 変更レコードやグローバルデータ payload に載るが、
//!   `fo3_save` がそれらをモデル化していないため本スライスでは
//!   保存対象に含めない (ロードでプレイヤーが移動することはない)。

use std::path::PathBuf;
use std::time::Duration;

use fo3_save::{EngineSaveState, SaveFile, SaveMeta};
use fo3_script::ScriptVm;

/// プレイヤーレベルのシーム値 (モジュール冒頭参照)。
pub const PLAYER_LEVEL: u32 = 1;

/// クイックセーブの保存先。原典は `My Games/Fallout3/Saves` 配下を
/// 使うが、本ビューアは起動カレントディレクトリ配下の `saves/`
/// に置く (ビューア側の保存先都合であり、ゲームデータではない)。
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

/// ランタイム状態からヘッダメタを組み立てる。
/// `cell` は現在セルレコードの (FULL, EDID)、未ロード時は `None`。
pub fn build_meta(
    player_name: &str,
    cell: Option<(Option<&str>, &str)>,
    elapsed: Duration,
    plugins: Vec<String>,
) -> SaveMeta {
    SaveMeta {
        player_name: player_name.to_string(),
        player_level: PLAYER_LEVEL,
        // シーム: カルマ称号の選択関数は未同定のため空 (冒頭参照)。
        karma_title: String::new(),
        location_name: cell
            .map(|(full, edid)| location_name(full, edid))
            .unwrap_or_default(),
        play_time: format_play_time(elapsed),
        plugins,
    }
}

/// `ScriptVm` の現在状態を `.fos` バイト列へ書き出す。
pub fn save_game(vm: &ScriptVm, meta: SaveMeta) -> Vec<u8> {
    EngineSaveState::capture(vm, meta).to_save_file().write()
}

/// `.fos` バイト列を `ScriptVm` へ復元し、復元したヘッダメタを返す。
/// 復元される面はモジュール冒頭の「ファイルへ往復する面」のとおり。
pub fn load_game(bytes: &[u8], vm: &mut ScriptVm) -> fo3_save::Result<SaveMeta> {
    // 表引きは恒等写像 (シーム: モジュール冒頭参照)。
    let file = SaveFile::read(bytes, &|v| Some(v))?;
    let state = EngineSaveState::from_save_file(&file);
    let meta = state.meta.clone();
    state.apply(vm);
    Ok(meta)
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
        vm.scda_vars.insert((quest, 3), ScdaValue::Num(2.5));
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
        // グローバル変数値はファイル未出力面: ロード後は空に戻る
        // (fo3_save のマッピング定義どおりであることを固定する)。
        assert!(vm2.globals_by_id.is_empty());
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
