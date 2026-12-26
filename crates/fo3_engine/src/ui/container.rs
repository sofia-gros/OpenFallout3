//! # コンテナメニュー (ContainerMenu) のセッション状態と受け渡し
//!
//! 出荷 `menus/container_menu.xml` (class `&ContainerMenu;`、メニュー
//! 種別 1008) の状態モデル。2 ペイン (左 = プレイヤー所持品、右 =
//! コンテナ) の間でアイテムスタックを受け渡しする。提示は
//! `fo3_game` のタイル提示器が担い、本モジュールは選択・個数指定・
//! 受け渡しの意味操作だけを持つ (Phase 3 Step 8 S8-7 の分離方針)。
//!
//! 意味論の根拠:
//! - 行の作動 (XML のリスト項目、タイル ID 15): 原典
//!   `ContainerMenu::FUN_0063bd00` (f3 0x0063bd00) の case 15。
//!   スタック数が `iInventoryAskQuantityAt` (DAT_00f636d4) を超える
//!   場合は QuantityMenu (出荷 `menus/quantity_menu.xml`、種別 1016、
//!   生成は FUN_0066a700) を開いて個数を選び、そうでなければ 1 個を
//!   移動する。例外: コンテナ側ペインで金 (キャップ) または重量 0 の
//!   アイテムは個数確認を省略して全数移動する (同関数の
//!   `bskipQuantityCheck`)。
//! - 全取り (XML の CM_TakeAllButton、タイル ID 10): 同関数の
//!   case 10。コンテナ側リストを走査して全スタックをプレイヤーへ
//!   移動し、メニューを閉じる。
//! - 終了 (XML の CM_ExitButton、タイル ID 11): 同関数の case 11。
//! - コンテナの初期中身はベース CONT レコードの CNTO 列。
//!   CNTO が LVLI を指す場合はアクター所持品と同じ決定的解決
//!   (`actor_state` の先頭候補規則、レベルはセーブ層の
//!   `PLAYER_LEVEL` 継ぎ目値) で実アイテムへ展開する。
//! - プレイヤー側の増減は `PlayerInventory` とスクリプト VM の
//!   所持品 (`vm.inventory`) の両方へ同期する (床アイテム拾得の
//!   既存経路と同じ二重保持。条件評価 GetItemCount は VM 側を読む)。
//!
//! 継ぎ目:
//! - `iInventoryAskQuantityAt` の既定値は手元の正典 (逆コンパイル
//!   写し・出荷データ) からは同定できないため、値 5 を分離定数
//!   [`ASK_QUANTITY_AT`] として置く。同定できたら本定数 1 箇所の
//!   差し替えで是正できる。
//! - 配置参照ごとの所持品の永続化 (閉じた後の再表示・セーブへの
//!   反映) は、参照別所持品ストア自体が未実装の既存継ぎ目
//!   (アクター所持品も同じ) に属する。本状態は開いている間の
//!   正本であり、殻が閉じる際に保持して再表示へ渡す。
//! - 所有権・窃盗判定は S-MF-5 の管轄であり、本モジュールは
//!   一切行わない (無主・有主を問わず受け渡しが成立する)。

use fo3_esm::records::ContRecord;
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::ScriptVm;

use crate::inventory::PlayerInventory;

/// 個数指定を開く閾値 (`iInventoryAskQuantityAt`、DAT_00f636d4)。
/// 既定値が未同定のため分離定数として置く (モジュール冒頭参照)。
pub const ASK_QUANTITY_AT: u32 = 5;

/// ボトルキャップ (金) の FormID (Fallout3.esm 実測: EDID `Caps001`、
/// MISC)。原典の `IsGold` (FUN_00452670) 判定の対象。
pub const CAPS_FORM_ID: FormId = FormId(0x0000_000F);

/// どちらのペインにフォーカスがあるか。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerPane {
    /// 左ペイン: プレイヤー所持品 (XML の CM_ItemsRect)。
    Player,
    /// 右ペイン: コンテナ (XML の CM_ContainerRect)。
    Container,
}

impl Default for ContainerPane {
    /// 開いた直後のフォーカスはコンテナ側 (原典の初期状態)。
    fn default() -> Self {
        Self::Container
    }
}

/// 1 スタック (アイテム種別 × 個数) と表示名。
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerStack {
    /// アイテムのベース FormID。
    pub form_id: FormId,
    /// 個数。
    pub count: u32,
    /// 表示名 (レコード FULL 由来。解決できない場合は EDID / 保持名)。
    pub name: String,
}

/// QuantityMenu を開いている間の保留中の受け渡し。
#[derive(Clone, Debug, PartialEq)]
pub struct PendingQuantity {
    /// 移動元ペイン。
    pub pane: ContainerPane,
    /// 対象アイテム。
    pub form_id: FormId,
    /// 選択可能な最大個数 (スタック数)。
    pub max: u32,
    /// 現在の選択個数 (1..=max)。
    pub amount: u32,
}

/// コンテナメニューのセッション状態。
#[derive(Clone, Debug)]
pub struct ContainerUiState {
    /// 対象コンテナの配置参照 (REFR) FormID。
    pub refr_id: u32,
    /// 対象コンテナのベース (CONT) FormID。
    pub base_id: FormId,
    /// コンテナ表示名 (XML の CM_ContainerTitle へ供給する)。
    pub title: String,
    /// コンテナ側の現在の中身 (名前順)。
    pub items: Vec<ContainerStack>,
    /// フォーカス中ペイン。
    pub pane: ContainerPane,
    /// プレイヤー側ペインの選択行。
    pub player_sel: usize,
    /// コンテナ側ペインの選択行。
    pub container_sel: usize,
    /// 個数指定中なら保留中の受け渡し。
    pub pending: Option<PendingQuantity>,
    /// 画面が閉じたか (終了・全取りのいずれか)。
    pub is_closed: bool,
}

/// アイテムの表示名をレコードから引く (FULL → EDID → 保持名)。
///
/// 引く順序は Pip-Boy の表示名解決と同じマップ群に、今回新設した
/// MISC / BOOK / KEYM / CONT マップを加えたもの。
pub fn item_display_name(ctx: &EsmMasterContext, form_id: FormId) -> Option<String> {
    fn pick(full: &Option<String>, edid: &str) -> Option<String> {
        match full {
            Some(f) if !f.is_empty() => Some(f.clone()),
            _ if !edid.is_empty() => Some(edid.to_string()),
            _ => None,
        }
    }
    if let Some(r) = ctx.weapon_map.get(&form_id) {
        return pick(&r.full_name, r.editor_id.as_deref().unwrap_or(""));
    }
    if let Some(r) = ctx.armor_map.get(&form_id) {
        return pick(&r.full_name, &r.edid);
    }
    if let Some(r) = ctx.alch_map.get(&form_id) {
        return pick(&r.full_name, r.editor_id.as_deref().unwrap_or(""));
    }
    if let Some(r) = ctx.ammo_map.get(&form_id) {
        return pick(&r.full_name, r.editor_id.as_deref().unwrap_or(""));
    }
    if let Some(r) = ctx.misc_map.get(&form_id) {
        return pick(&r.full_name, &r.edid);
    }
    if let Some(r) = ctx.book_map.get(&form_id) {
        return pick(&r.full_name, r.editor_id.as_deref().unwrap_or(""));
    }
    if let Some(r) = ctx.keym_map.get(&form_id) {
        return pick(&r.full_name, r.editor_id.as_deref().unwrap_or(""));
    }
    if let Some(r) = ctx.light_map.get(&form_id) {
        return pick(&r.full_name, &r.edid);
    }
    if let Some(r) = ctx.note_map.get(&form_id) {
        return pick(&r.full_name, &r.edid);
    }
    if let Some(r) = ctx.cont_map.get(&form_id) {
        return pick(&r.full_name, &r.edid);
    }
    ctx.model_map
        .get(&form_id)
        .map(|info| info.edid.clone())
        .filter(|s| !s.is_empty())
}

/// アイテム 1 個の重量をレコードから引く (原典 `GetItemWeight`
/// FUN_0045c010 の供給源)。引けない種別は 0。
pub fn item_weight(ctx: &EsmMasterContext, form_id: FormId) -> f32 {
    if let Some(r) = ctx.weapon_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.armor_map.get(&form_id) {
        return crate::combat::armor_data::armor_data(r)
            .map(|d| d.weight)
            .unwrap_or(0.0);
    }
    if let Some(r) = ctx.alch_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.ammo_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.misc_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.book_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.keym_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.light_map.get(&form_id) {
        return r.weight;
    }
    if let Some(r) = ctx.ingredient_map.get(&form_id) {
        return r.weight;
    }
    0.0
}

/// アイテム 1 個の価値 (キャップ) をレコードから引く。
/// 引けない種別は 0。
pub fn item_value(ctx: &EsmMasterContext, form_id: FormId) -> u32 {
    if let Some(r) = ctx.weapon_map.get(&form_id) {
        return r.value;
    }
    if let Some(r) = ctx.armor_map.get(&form_id) {
        return crate::combat::armor_data::armor_data(r)
            .map(|d| d.value.max(0) as u32)
            .unwrap_or(0);
    }
    if let Some(r) = ctx.alch_map.get(&form_id) {
        return r.value.max(0) as u32;
    }
    if let Some(r) = ctx.ammo_map.get(&form_id) {
        return r.value;
    }
    if let Some(r) = ctx.misc_map.get(&form_id) {
        return r.value;
    }
    if let Some(r) = ctx.book_map.get(&form_id) {
        return r.value;
    }
    if let Some(r) = ctx.keym_map.get(&form_id) {
        return r.value;
    }
    if let Some(r) = ctx.light_map.get(&form_id) {
        return r.value;
    }
    0
}

/// CNTO 1 件を実アイテムのスタック列へ展開する。
///
/// LVLI は `actor_state` の所持品プールと同じ決定的規則 (候補の
/// 先頭、flags & 0x04 では全候補付与) で解決する。レベルは
/// プレイヤーレベルの継ぎ目値 (`save::PLAYER_LEVEL`)。
fn expand_cnto(
    ctx: &EsmMasterContext,
    item: FormId,
    count: u32,
    out: &mut Vec<(FormId, u32)>,
    depth: u32,
) {
    if count == 0 {
        return;
    }
    if let Some(lvli) = ctx.lvli_map.get(&item) {
        if depth >= 8 {
            return;
        }
        let level = crate::save::PLAYER_LEVEL.max(1) as i32;
        let qualifying: Vec<_> = lvli
            .entries
            .iter()
            .filter(|e| e.level as i32 <= level)
            .collect();
        if qualifying.is_empty() {
            return;
        }
        if lvli.flags & 0x04 != 0 {
            for entry in qualifying {
                let n = count.saturating_mul(entry.count.max(0) as u32);
                expand_cnto(ctx, entry.item, n, out, depth + 1);
            }
            return;
        }
        let candidates: Vec<_> = if lvli.flags & 0x01 != 0 {
            qualifying
        } else {
            let best = qualifying.iter().map(|e| e.level).max().unwrap_or(0);
            qualifying
                .into_iter()
                .filter(|e| e.level == best)
                .collect()
        };
        let chosen = candidates[0];
        let n = count.saturating_mul(chosen.count.max(0) as u32);
        expand_cnto(ctx, chosen.item, n, out, depth + 1);
        return;
    }
    if let Some(entry) = out.iter_mut().find(|(id, _)| *id == item) {
        entry.1 = entry.1.saturating_add(count);
    } else {
        out.push((item, count));
    }
}

impl ContainerUiState {
    /// ベース CONT レコードからセッションを開始する。
    /// 中身は CNTO を展開・名前解決し、名前順に並べる
    /// (原典のリストは名前順に提示される)。
    pub fn from_record(refr_id: u32, cont: &ContRecord, ctx: &EsmMasterContext) -> Self {
        let mut flat: Vec<(FormId, u32)> = Vec::new();
        for (item, count) in &cont.items {
            if *count > 0 {
                expand_cnto(ctx, *item, *count as u32, &mut flat, 0);
            }
        }
        let mut items: Vec<ContainerStack> = flat
            .into_iter()
            .map(|(form_id, count)| ContainerStack {
                form_id,
                count,
                name: item_display_name(ctx, form_id)
                    .unwrap_or_else(|| format!("{:08X}", form_id.0)),
            })
            .collect();
        items.sort_by(|a, b| a.name.cmp(&b.name).then(a.form_id.0.cmp(&b.form_id.0)));
        let title = cont
            .full_name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| cont.edid.clone());
        Self {
            refr_id,
            base_id: cont.form_id,
            title,
            items,
            pane: ContainerPane::Container,
            player_sel: 0,
            container_sel: 0,
            pending: None,
            is_closed: false,
        }
    }

    /// NPC / クリーチャーの CNTO 所持品リストからセッションを開始する (死体漁り用)。
    /// `expand_cnto` と `item_display_name` で LVLI 展開と名前解決を共有する。
    pub fn from_inventory_items(
        refr_id: u32,
        base_id: FormId,
        title: String,
        entries: &[fo3_esm::records::npc::InventoryItem],
        ctx: &EsmMasterContext,
    ) -> Self {
        let mut flat: Vec<(FormId, u32)> = Vec::new();
        for entry in entries {
            if entry.count > 0 {
                expand_cnto(ctx, entry.item, entry.count, &mut flat, 0);
            }
        }
        let mut items: Vec<ContainerStack> = flat
            .into_iter()
            .map(|(form_id, count)| ContainerStack {
                form_id,
                count,
                name: item_display_name(ctx, form_id)
                    .unwrap_or_else(|| format!("{:08X}", form_id.0)),
            })
            .collect();
        items.sort_by(|a, b| a.name.cmp(&b.name).then(a.form_id.0.cmp(&b.form_id.0)));
        Self::with_items(refr_id, base_id, title, items)
    }

    /// 保持中の中身でセッションを再開する (殻が閉じる際に保持した
    /// スタック列の復元。モジュール冒頭の永続化継ぎ目参照)。
    pub fn with_items(
        refr_id: u32,
        base_id: FormId,
        title: String,
        items: Vec<ContainerStack>,
    ) -> Self {
        Self {
            refr_id,
            base_id,
            title,
            items,
            pane: ContainerPane::Container,
            player_sel: 0,
            container_sel: 0,
            pending: None,
            is_closed: false,
        }
    }

    /// プレイヤー側ペインの行列 (名前順スナップショット)。
    /// 提示と選択解決の両方がこの並びを使う。
    pub fn player_rows(inventory: &PlayerInventory) -> Vec<ContainerStack> {
        let mut rows: Vec<ContainerStack> = inventory
            .iter()
            .map(|e| ContainerStack {
                form_id: e.form_id,
                count: e.count,
                name: e.name.clone(),
            })
            .collect();
        rows.sort_by(|a, b| a.name.cmp(&b.name).then(a.form_id.0.cmp(&b.form_id.0)));
        rows
    }

    /// フォーカス中ペインの行数。
    pub fn row_count(&self, inventory: &PlayerInventory) -> usize {
        match self.pane {
            ContainerPane::Player => inventory.len(),
            ContainerPane::Container => self.items.len(),
        }
    }

    /// フォーカス中ペインの選択行。
    pub fn selection(&self) -> usize {
        match self.pane {
            ContainerPane::Player => self.player_sel,
            ContainerPane::Container => self.container_sel,
        }
    }

    /// 選択を 1 行上へ (先頭で末尾へ回る。原典リストの巡回規則)。
    pub fn select_up(&mut self, inventory: &PlayerInventory) {
        let n = self.row_count(inventory);
        if n == 0 {
            return;
        }
        let sel = match self.pane {
            ContainerPane::Player => &mut self.player_sel,
            ContainerPane::Container => &mut self.container_sel,
        };
        *sel = if *sel == 0 { n - 1 } else { *sel - 1 };
    }

    /// 選択を 1 行下へ (末尾で先頭へ回る)。
    pub fn select_down(&mut self, inventory: &PlayerInventory) {
        let n = self.row_count(inventory);
        if n == 0 {
            return;
        }
        let sel = match self.pane {
            ContainerPane::Player => &mut self.player_sel,
            ContainerPane::Container => &mut self.container_sel,
        };
        *sel = (*sel + 1) % n;
    }

    /// フォーカス中ペインで選択中のスタック。
    pub fn selected_stack(&self, inventory: &PlayerInventory) -> Option<ContainerStack> {
        match self.pane {
            ContainerPane::Player => Self::player_rows(inventory)
                .get(self.player_sel)
                .cloned(),
            ContainerPane::Container => self.items.get(self.container_sel).cloned(),
        }
    }

    /// 選択行を作動する (XML リスト項目 ID 15 の意味操作)。
    ///
    /// 個数指定が必要なら `pending` を立てて false を返す
    /// (呼び出し側は QuantityMenu 提示へ切り替える)。移動が即時に
    /// 完了したら true。原典 FUN_0063bd00 case 15 の規則:
    /// - スタック数 > 閾値なら個数指定。ただしコンテナ側の金 /
    ///   重量 0 アイテムは全数移動で確認を省略する。
    /// - それ以外は 1 個移動。
    pub fn activate_selected(
        &mut self,
        inventory: &mut PlayerInventory,
        vm: &mut ScriptVm,
        ctx: &EsmMasterContext,
    ) -> bool {
        if self.is_closed || self.pending.is_some() {
            return false;
        }
        let Some(stack) = self.selected_stack(inventory) else {
            return false;
        };
        let skip_quantity = self.pane == ContainerPane::Container
            && (stack.form_id == CAPS_FORM_ID || item_weight(ctx, stack.form_id) <= 0.0);
        if stack.count > ASK_QUANTITY_AT && !skip_quantity {
            self.pending = Some(PendingQuantity {
                pane: self.pane,
                form_id: stack.form_id,
                max: stack.count,
                amount: stack.count,
            });
            return false;
        }
        let amount = if skip_quantity { stack.count } else { 1 };
        self.transfer(inventory, vm, self.pane, stack.form_id, amount, &stack.name);
        true
    }

    /// 個数指定の選択量を増減する (QuantityMenu の左右矢印)。
    pub fn adjust_quantity(&mut self, delta: i32) {
        if let Some(p) = &mut self.pending {
            let next = (p.amount as i32 + delta).clamp(1, p.max as i32);
            p.amount = next as u32;
        }
    }

    /// 個数指定を確定し、保留中の受け渡しを実行する。
    pub fn confirm_quantity(
        &mut self,
        inventory: &mut PlayerInventory,
        vm: &mut ScriptVm,
    ) -> bool {
        let Some(p) = self.pending.take() else {
            return false;
        };
        let name = match p.pane {
            ContainerPane::Player => inventory
                .iter()
                .find(|e| e.form_id == p.form_id)
                .map(|e| e.name.clone())
                .unwrap_or_default(),
            ContainerPane::Container => self
                .items
                .iter()
                .find(|s| s.form_id == p.form_id)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
        };
        self.transfer(inventory, vm, p.pane, p.form_id, p.amount, &name);
        true
    }

    /// 個数指定を取り消す (受け渡しは行わない)。
    pub fn cancel_quantity(&mut self) {
        self.pending = None;
    }

    /// 1 スタックを指定個数だけ移動する中核操作。
    ///
    /// プレイヤー側の増減は `PlayerInventory` と VM 所持品の両方へ
    /// 同期する。実際に移動できた個数を返す (在庫不足は在庫分まで)。
    pub fn transfer(
        &mut self,
        inventory: &mut PlayerInventory,
        vm: &mut ScriptVm,
        from: ContainerPane,
        form_id: FormId,
        amount: u32,
        name: &str,
    ) -> u32 {
        if amount == 0 {
            return 0;
        }
        let moved = match from {
            ContainerPane::Container => {
                let Some(stack) = self.items.iter_mut().find(|s| s.form_id == form_id) else {
                    return 0;
                };
                let moved = amount.min(stack.count);
                stack.count -= moved;
                moved
            }
            ContainerPane::Player => {
                let have = inventory.get_count(form_id);
                amount.min(have)
            }
        };
        if moved == 0 {
            return 0;
        }
        match from {
            ContainerPane::Container => {
                self.items.retain(|s| s.count > 0);
                inventory.add_item(form_id, moved, name);
                vm.add_item_quiet(form_id, moved);
            }
            ContainerPane::Player => {
                inventory.remove_item(form_id, moved);
                vm.remove_item_quiet(form_id, moved);
                if let Some(stack) = self.items.iter_mut().find(|s| s.form_id == form_id) {
                    stack.count = stack.count.saturating_add(moved);
                } else {
                    self.items.push(ContainerStack {
                        form_id,
                        count: moved,
                        name: name.to_string(),
                    });
                    self.items
                        .sort_by(|a, b| a.name.cmp(&b.name).then(a.form_id.0.cmp(&b.form_id.0)));
                }
            }
        }
        // 選択行が範囲外にならないよう丸める。
        let n = self.items.len();
        if self.container_sel >= n {
            self.container_sel = n.saturating_sub(1);
        }
        moved
    }

    /// 全取り (XML の CM_TakeAllButton、ID 10)。
    /// コンテナ側の全スタックをプレイヤーへ移動し、画面を閉じる。
    /// 移動した総個数を返す。
    pub fn take_all(&mut self, inventory: &mut PlayerInventory, vm: &mut ScriptVm) -> u32 {
        let stacks = std::mem::take(&mut self.items);
        let mut total = 0;
        for stack in &stacks {
            inventory.add_item(stack.form_id, stack.count, &stack.name);
            vm.add_item_quiet(stack.form_id, stack.count);
            total += stack.count;
        }
        self.container_sel = 0;
        self.is_closed = true;
        total
    }

    /// 画面を閉じる (XML の CM_ExitButton、ID 11)。
    pub fn close(&mut self) {
        self.is_closed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> EsmMasterContext {
        EsmMasterContext::new()
    }

    fn state_with(items: Vec<(u32, u32, &str)>) -> ContainerUiState {
        ContainerUiState::with_items(
            0x1000,
            FormId(0x2000),
            "Test Container".to_string(),
            items
                .into_iter()
                .map(|(id, count, name)| ContainerStack {
                    form_id: FormId(id),
                    count,
                    name: name.to_string(),
                })
                .collect(),
        )
    }

    #[test]
    fn transfer_both_ways_syncs_vm() {
        let mut state = state_with(vec![(0xA, 3, "Apple")]);
        let mut inv = PlayerInventory::new();
        let mut vm = ScriptVm::new();
        // コンテナ -> プレイヤー (1 個)
        assert_eq!(
            state.transfer(&mut inv, &mut vm, ContainerPane::Container, FormId(0xA), 1, "Apple"),
            1
        );
        assert_eq!(inv.get_count(FormId(0xA)), 1);
        assert_eq!(vm.get_item_count(FormId(0xA)), 1);
        assert_eq!(state.items[0].count, 2);
        // プレイヤー -> コンテナ (全数)
        assert_eq!(
            state.transfer(&mut inv, &mut vm, ContainerPane::Player, FormId(0xA), 1, "Apple"),
            1
        );
        assert_eq!(inv.get_count(FormId(0xA)), 0);
        assert_eq!(vm.get_item_count(FormId(0xA)), 0);
        assert_eq!(state.items[0].count, 3);
    }

    #[test]
    fn quantity_gate_for_large_stacks() {
        let mut state = state_with(vec![(0xB, 10, "Bullets")]);
        let mut inv = PlayerInventory::new();
        let mut vm = ScriptVm::new();
        // 重量のあるアイテムとして解決させる (重量 0 だと原典の
        // skipQuantityCheck で全数移動になるため)。
        let mut ctx = ctx();
        ctx.misc_map.insert(
            FormId(0xB),
            fo3_esm::records::MiscRecord {
                form_id: FormId(0xB),
                edid: "Bullets".to_string(),
                full_name: None,
                model: String::new(),
                value: 1,
                weight: 1.0,
                unknown_subrecords: Vec::new(),
            },
        );
        // 閾値超のスタックは個数指定が開き、即時移動しない。
        assert!(!state.activate_selected(&mut inv, &mut vm, &ctx));
        let pending = state.pending.clone().expect("pending");
        assert_eq!(pending.max, 10);
        assert_eq!(inv.get_count(FormId(0xB)), 0);
        state.adjust_quantity(-7);
        assert_eq!(state.pending.as_ref().unwrap().amount, 3);
        assert!(state.confirm_quantity(&mut inv, &mut vm));
        assert_eq!(inv.get_count(FormId(0xB)), 3);
        assert_eq!(state.items[0].count, 7);
    }

    #[test]
    fn caps_skip_quantity_and_take_all() {
        let mut state = state_with(vec![(CAPS_FORM_ID.0, 100, "Caps"), (0xC, 2, "Can")]);
        let mut inv = PlayerInventory::new();
        let mut vm = ScriptVm::new();
        state.container_sel = state
            .items
            .iter()
            .position(|s| s.form_id == CAPS_FORM_ID)
            .expect("caps stack");
        // 金は個数確認なしで全数移動する。
        assert!(state.activate_selected(&mut inv, &mut vm, &ctx()));
        assert_eq!(inv.get_count(CAPS_FORM_ID), 100);
        // 全取りで残りを移動して閉じる。
        assert_eq!(state.take_all(&mut inv, &mut vm), 2);
        assert!(state.is_closed);
        assert!(state.items.is_empty());
    }
}
