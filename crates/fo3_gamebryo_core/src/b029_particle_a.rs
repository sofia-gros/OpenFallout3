//! パーティクルモディファイアコントローラの計算モデル（下書き）。
//!
//! ストリーム読み込み・複製・対象設定・対象判定・ビューア文字列追加の
//! 各処理を、台帳トレースの計算順序そのままにモデル化する。
//! 外部オブジェクトへの実際の呼び出しは名前つきシームとして残す。

use std::collections::HashMap;

/// 文字列配列のモデル（容量・成長量つき）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerStringArray {
    /// 格納済み文字列。
    pub items: Vec<String>,
    /// 容量。
    pub capacity: usize,
    /// 成長量。
    pub grow_by: usize,
    /// SetSize 呼び出し記録（新しい容量の列）。
    pub set_size_calls: Vec<usize>,
}

impl ViewerStringArray {
    /// トレース共通の追加手順: サイズが容量以上なら SetSize(成長量+サイズ) で
    /// 伸ばしてから、その位置へ書き込む。
    pub fn append_entry(&mut self, value: String) {
        let index = self.items.len();
        if index >= self.capacity {
            let new_size = self.grow_by + index;
            self.set_size_calls.push(new_size);
            self.capacity = new_size;
        }
        if index == self.items.len() {
            self.items.push(value);
        } else {
            self.items[index] = value;
        }
    }
}

/// モディファイアコントローラのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModifierController {
    /// 基底読み込みが済んだか。
    pub base_loaded: bool,
    /// 基底複製が済んだか。
    pub base_cloned: bool,
    /// 対象モディファイア名。
    pub target_modifier_name: String,
    /// 対象オブジェクトの識別子（0 = 無し）。
    pub target_id: usize,
    /// オフセット 0x2c の対象ポインタ識別子（0 = 無し）。
    pub target_slot_2c: usize,
    /// オフセット 0x3c のモディファイア識別子（0 = 無し）。
    pub modifier_slot_3c: usize,
    /// 基底の対象設定へ渡した識別子の記録。
    pub base_set_target_calls: Vec<usize>,
    /// FindModifier 呼び出し回数。
    pub find_modifier_calls: usize,
    /// 対象再リンク呼び出し回数。
    pub relink_calls: usize,
}

/// 読み込み: 基底の読み込みを行い、続いて対象モディファイア名の文字列を
/// ストリームから直列化する。
pub fn modifier_ctlr_load(ctlr: &mut ModifierController, stream_name: &str) {
    ctlr.base_loaded = true;
    ctlr.target_modifier_name = stream_name.to_string();
}

/// 複製マップ（元オブジェクト識別子 → 複製先識別子）。
pub type CloneMap = HashMap<usize, usize>;

/// 複製処理: 基底の複製を行い、自分の複製先を取り出す。自分の対象と
/// 複製先の対象が両方存在する場合だけ、対象モディファイアの複製先を
/// 引いて複製先へ書き込む。
pub fn modifier_ctlr_process_clone(
    ctlr: &ModifierController,
    self_id: usize,
    clone_map: &CloneMap,
    clones: &mut HashMap<usize, ModifierController>,
) {
    let mut dest = match clone_map.get(&self_id) {
        Some(&dest_id) => clones.get(&dest_id).cloned().unwrap_or_default(),
        None => ModifierController::default(),
    };
    dest.base_cloned = true;
    if ctlr.target_id != 0 && dest.target_id != 0 {
        if let Some(&mapped) = clone_map.get(&ctlr.modifier_slot_3c) {
            dest.modifier_slot_3c = mapped;
        }
    }
    if let Some(&dest_id) = clone_map.get(&self_id) {
        clones.insert(dest_id, dest);
    }
}

/// 対象設定: モディファイアスロットを 0 に戻し、基底の対象設定を行い、
/// 対象スロットが存在すれば対象側のモディファイア探索を行う。
pub fn modifier_ctlr_set_target(ctlr: &mut ModifierController, target_id: usize) {
    ctlr.modifier_slot_3c = 0;
    ctlr.base_set_target_calls.push(target_id);
    ctlr.target_id = target_id;
    if ctlr.target_slot_2c != 0 {
        ctlr.find_modifier_calls += 1;
    }
}

/// RTTI ノードのモデル（識別子と基底へのリンク）。
#[derive(Clone, Debug, PartialEq)]
pub struct RttiNode {
    /// 型識別子。
    pub id: usize,
    /// 基底 RTTI（無ければ None）。
    pub base: Option<Box<RttiNode>>,
}

/// パーティクルシステム型の RTTI 識別子トークン。
pub const PARTICLE_SYSTEM_RTTI_ID: usize = 0x0120_24e0;
/// 空名トークン（この値と等しい名前は「名前なし」として扱う）。
pub const EMPTY_NAME_TOKEN: usize = 0x0109_b220;

/// 対象がパーティクルシステムか判定する: 対象が無ければ false。
/// RTTI 連鎖を基底へ辿り、パーティクルシステム型に一致したら、
/// 名前が空名トークンでなく対象が存在し、対象側で名前つきモディファイアが
/// 見つかる場合に true、それ以外は false を返す。連鎖が尽きたら false。
pub fn is_target_particle_system(
    target_rtti_chain: Option<&RttiNode>,
    target_modifier_name_token: usize,
    has_target: bool,
    find_modifier_by_name: &dyn Fn(usize) -> bool,
) -> bool {
    if target_rtti_chain.is_none() {
        return false;
    }
    let mut node = target_rtti_chain;
    while let Some(current) = node {
        if current.id == PARTICLE_SYSTEM_RTTI_ID {
            if target_modifier_name_token != EMPTY_NAME_TOKEN && has_target {
                if find_modifier_by_name(target_modifier_name_token) {
                    return true;
                }
            }
            return false;
        }
        node = current.base.as_deref();
    }
    false
}

/// 読み込み（対象つき）: 基底読み込みを行い、対象スロットが存在すれば
/// 対象再リンクを行う。
pub fn modifier_ctlr_load_with_target(ctlr: &mut ModifierController) {
    ctlr.base_loaded = true;
    if ctlr.target_slot_2c != 0 {
        ctlr.relink_calls += 1;
    }
}

/// モディファイア情報のビューア文字列追加: 型名文字列を 1 件追加し、
/// 続いて "Modifier Name" とモディファイア名から作る文字列を 1 件追加する。
/// どちらも容量不足なら成長させてから書き込む。
pub fn append_modifier_info(
    array: &mut ViewerStringArray,
    type_name: &str,
    modifier_name: &str,
    format_name_entry: &dyn Fn(&str, &str) -> String,
) {
    array.append_entry(type_name.to_string());
    let entry = format_name_entry("Modifier Name", modifier_name);
    array.append_entry(entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_sets_base_then_name() {
        let mut c = ModifierController::default();
        modifier_ctlr_load(&mut c, "Gravity");
        assert!(c.base_loaded);
        assert_eq!(c.target_modifier_name, "Gravity");
    }

    #[test]
    fn clone_maps_target_modifier_only_when_both_targets_exist() {
        let mut ctlr = ModifierController::default();
        ctlr.target_id = 10;
        ctlr.modifier_slot_3c = 30;
        let mut map = CloneMap::new();
        map.insert(1, 2);
        map.insert(30, 40);
        let mut clones = HashMap::new();
        let mut dest = ModifierController::default();
        dest.target_id = 20;
        clones.insert(2, dest);
        modifier_ctlr_process_clone(&ctlr, 1, &map, &mut clones);
        assert_eq!(clones[&2].modifier_slot_3c, 40);
        assert!(clones[&2].base_cloned);
        // 複製先に対象が無い場合は書き換えない
        let mut clones2 = HashMap::new();
        clones2.insert(2, ModifierController::default());
        modifier_ctlr_process_clone(&ctlr, 1, &map, &mut clones2);
        assert_eq!(clones2[&2].modifier_slot_3c, 0);
    }

    #[test]
    fn set_target_clears_slot_and_finds_modifier() {
        let mut c = ModifierController::default();
        c.modifier_slot_3c = 99;
        c.target_slot_2c = 7;
        modifier_ctlr_set_target(&mut c, 5);
        assert_eq!(c.modifier_slot_3c, 0);
        assert_eq!(c.base_set_target_calls, vec![5]);
        assert_eq!(c.find_modifier_calls, 1);
    }

    #[test]
    fn is_target_walks_rtti_chain() {
        let chain = RttiNode {
            id: 111,
            base: Some(Box::new(RttiNode {
                id: PARTICLE_SYSTEM_RTTI_ID,
                base: None,
            })),
        };
        assert!(is_target_particle_system(Some(&chain), 42, true, &|_| true));
        assert!(!is_target_particle_system(Some(&chain), EMPTY_NAME_TOKEN, true, &|_| true));
        assert!(!is_target_particle_system(Some(&chain), 42, false, &|_| true));
        assert!(!is_target_particle_system(Some(&chain), 42, true, &|_| false));
        assert!(!is_target_particle_system(None, 42, true, &|_| true));
        let other = RttiNode { id: 1, base: None };
        assert!(!is_target_particle_system(Some(&other), 42, true, &|_| true));
    }

    #[test]
    fn append_modifier_info_grows_then_writes() {
        let mut arr = ViewerStringArray { capacity: 0, grow_by: 4, ..Default::default() };
        append_modifier_info(&mut arr, "TypeName", "Grav", &|label, name| format!("{label}: {name}"));
        assert_eq!(arr.items, vec!["TypeName".to_string(), "Modifier Name: Grav".to_string()]);
        assert_eq!(arr.set_size_calls, vec![4]);
    }
}
