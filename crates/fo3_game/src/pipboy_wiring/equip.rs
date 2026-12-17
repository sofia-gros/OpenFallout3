//! # Pip-Boy の装備/使用配線 (S-MF-1)
//!
//! 所持品のアクティベート (決定キー) とホットキー割り当て/発動を
//! 実エンジン (`GameState::activate_inventory_item`) へ接続する
//! 補助群。`pipboy_wiring` 本体から呼ばれる。

use fo3_engine::item_use::ItemActivation;
use fo3_engine::GameState;
use fo3_esm::FormId;
use winit::keyboard::KeyCode;

use crate::pipboy::PipBoyState;

/// Items ページで選択中の行の FormID (現在のサブタブで絞った
/// 行列に対する selection の解決。データモデルの row_count と同じ規則)。
pub fn selected_item_form_id(state: &PipBoyState) -> Option<FormId> {
    state
        .item_rows
        .iter()
        .filter(|r| r.category == state.items_tab)
        .nth(state.selection)
        .map(|r| r.form_id)
}

/// アイテムの表示名 (インベントリ保持名。無ければ FormID 表記)。
pub fn item_display_name(game: &GameState, form_id: FormId) -> String {
    game.inventory
        .iter()
        .find(|e| e.form_id == form_id)
        .map(|e| e.name.clone())
        .unwrap_or_else(|| format!("{:08X}", form_id.0))
}

/// アイテムアクティベート結果のフィード表示 (ログ)。
pub fn log_activation(game: &GameState, form_id: FormId, result: &ItemActivation) {
    use fo3_engine::item_use::ItemActivation as A;
    let name = item_display_name(game, form_id);
    match result {
        A::WeaponEquipped => println!("[Pip-Boy] 武器を装備: {}", name),
        A::WeaponUnequipped => println!("[Pip-Boy] 武器を外した: {}", name),
        A::ArmorEquipped { displaced } => {
            println!("[Pip-Boy] 防具を装備: {}", name);
            for d in displaced {
                println!(
                    "[Pip-Boy] スロット競合で外れた防具: {}",
                    item_display_name(game, *d)
                );
            }
        }
        A::ArmorUnequipped => println!("[Pip-Boy] 防具を外した: {}", name),
        A::IngestibleUsed { outcome } => {
            println!(
                "[Pip-Boy] アイテムを使用: {} (未モデル効果 {} 件 / 解決不能 {} 件)",
                name, outcome.applied.unmodelled, outcome.applied.unresolved
            );
            if let Some((spel, _)) = &outcome.addiction {
                println!("[Pip-Boy] 中毒が成立: {:08X}", spel.0);
            }
        }
        A::NotOwned => println!("[Pip-Boy] 所持していないアイテム: {}", name),
        A::NotUsable => println!("[Pip-Boy] 使用/装備できないアイテム: {}", name),
    }
}

/// ゲーム中のホットキー押下 (数字キー 1..8) を実エンジンへ作用させる。
/// 割り当て済みアイテムを Pip-Boy の決定キーと同じ経路で
/// アクティベートする (S-MF-1)。
pub fn activate_hotkey(game: &mut GameState, slot: usize) {
    let Some(form_id) = game.combat.player_equipment().hotkey_item(slot) else {
        println!("[Hotkey] キー {} は未割り当て", slot + 1);
        return;
    };
    let result = game.activate_inventory_item(form_id);
    log_activation(game, form_id, &result);
}

/// 数字キーからホットキースロット (0..=7) を引く。対象外は None。
pub fn hotkey_slot_of(key: KeyCode) -> Option<usize> {
    Some(match key {
        KeyCode::Digit1 | KeyCode::Numpad1 => 0,
        KeyCode::Digit2 | KeyCode::Numpad2 => 1,
        KeyCode::Digit3 | KeyCode::Numpad3 => 2,
        KeyCode::Digit4 | KeyCode::Numpad4 => 3,
        KeyCode::Digit5 | KeyCode::Numpad5 => 4,
        KeyCode::Digit6 | KeyCode::Numpad6 => 5,
        KeyCode::Digit7 | KeyCode::Numpad7 => 6,
        KeyCode::Digit8 | KeyCode::Numpad8 => 7,
        _ => return None,
    })
}
