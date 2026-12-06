//! 0x006a5010: 装備復元。リスト除去ヘルパを含む。
use crate::reatk_b1_6a0000e::e08::FormKind;

/// 復元リストのノード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListNode {
    pub first: Option<i32>,
    pub next: Option<usize>,
    pub destroyed: bool,
    pub freed: bool,
}

/// 0x006a5010 のヘルパ: 値を持つ要素をリストから除去する。
/// 空値・空リストでは何もしない。先頭ノードが対象なら次ノードの内容を引き継ぎ
/// 次ノードを破棄・解放、そうでなければ対象ノードを繋ぎ替えて破棄・解放する。
pub fn list_remove(nodes: &mut Vec<ListNode>, head: usize, value: i32, mut ev: impl FnMut(String)) {
    if nodes[head].next.is_none() && nodes[head].first.is_none() {
        return;
    }
    let mut prev = head;
    let mut cur = head;
    loop {
        if nodes[cur].first == Some(value) {
            break;
        }
        prev = cur;
        match nodes[cur].next {
            Some(n) => cur = n,
            None => return,
        }
    }
    if cur == head {
        if let Some(n) = nodes[head].next {
            nodes[head].next = nodes[n].next;
            nodes[head].first = nodes[n].first;
            nodes[n].next = None;
            nodes[n].destroyed = true;
            ev(format!("destroy:{}", n));
            nodes[n].freed = true;
            ev(format!("free:{}", n));
        } else {
            nodes[head].first = None;
        }
    } else {
        nodes[prev].next = nodes[cur].next;
        nodes[cur].next = None;
        nodes[cur].destroyed = true;
        ev(format!("destroy:{}", cur));
        nodes[cur].freed = true;
        ev(format!("free:{}", cur));
    }
}

/// 追加情報の要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraInfo {
    pub ty: u32,
    pub count: i16,
    pub field04: i32,
    pub id: i32,
}

/// 装備中エントリの要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquippedInfo {
    pub form: i32,
    pub extra: Option<ExtraInfo>,
    pub old_model_count: u32,
    pub old_model: i32,
    pub old_is_weapon: bool,
}

/// 防具スロットのエントリ要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorEntryInfo {
    pub form: Option<i32>,
    pub biped_model: Option<i32>,
    pub selected: Option<ExtraInfo>,
}

/// 復元状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestoreState {
    pub weapon_loaded: bool,
    pub armor_loaded: bool,
    pub needs_update: bool,
    pub saved_weapon: Option<i32>,
    pub saved_armor: [Option<i32>; 20],
}

/// 0x006a5010: 武器なら、装備中があれば extra の型・個数条件で引き継ぎ可否を決め、
/// 旧武器モデルを未読込なら使用し、外して旧装備を保存（extra は新規作成して連結）、
/// 新武器を装備し、装備できていなければ装備アイテム処理、装備リスト先頭へ
/// フラグを立てる（無ければ要更新）、更新と武器設定を行う。
/// 防具なら、20 スロットを走査して各エントリのモデル使用・フラグ解除・
/// 条件付きリスト除去・コピー保存・破棄を行い、新規 extra 付きで装備し、
/// 検索で見つかればフラグ、無ければ要更新とする。
/// どちらでもなければクリア処理。
#[allow(clippy::too_many_arguments)]
pub fn restore_run(
    st: &mut RestoreState,
    has_actor: bool,
    kind: FormKind,
    item_id: i32,
    equipped: Option<EquippedInfo>,
    npc_index: Option<i32>,
    has_slot: [bool; 20],
    armor_entries: [Option<ArmorEntryInfo>; 20],
    has_inventory: bool,
    after_equip_form: Option<i32>,
    after_equip_has_list: bool,
    lookup_found: Option<i32>,
    mut ev: impl FnMut(String),
) {
    let _ = has_actor;
    match kind {
        FormKind::Weapon => {
            if let Some(eq) = equipped {
                let selected = eq.extra;
                let kept = match selected {
                    Some(x) if x.ty < 2 || (x.ty == 2 && x.count > 1) => None,
                    other => other,
                };
                if eq.form != 0 && !st.weapon_loaded && eq.old_is_weapon && eq.old_model_count > 0 {
                    ev(format!("use_model:{}", eq.old_model));
                    st.weapon_loaded = true;
                }
                ev(format!("unequip:{}", eq.form));
                ev(format!("save_weapon:{}", eq.form));
                st.saved_weapon = Some(eq.form);
                if let Some(x) = kept {
                    ev(format!("extra_new_add:{}", x.id));
                    ev("append_saved".to_string());
                }
            }
            ev("equip".to_string());
            if after_equip_form != Some(item_id) {
                ev("equip_item".to_string());
            }
            if after_equip_has_list {
                ev("set_flag".to_string());
            } else {
                st.needs_update = true;
            }
            ev("update:1".to_string());
            ev("set_weapon".to_string());
        }
        FormKind::Armor => {
            let model_index = npc_index.unwrap_or(0);
            let _ = model_index;
            let loaded_snapshot = st.armor_loaded;
            for slot in 0..20 {
                if !has_slot[slot] {
                    continue;
                }
                if !has_inventory {
                    continue;
                }
                if let Some(entry) = armor_entries[slot] {
                    if entry.form.is_some() && !loaded_snapshot {
                        if let Some(model) = entry.biped_model {
                            ev(format!("use_model:{}", model));
                            st.armor_loaded = true;
                        }
                    }
                    if let Some(sel) = entry.selected {
                        ev(format!("extra_clear_flag:{}", sel.id));
                        if sel.field04 == 0 {
                            ev(format!("list_remove:{}", sel.id));
                        }
                    }
                    ev(format!("save_entry:{}", slot));
                    st.saved_armor[slot] = entry.form;
                    ev(format!("delete_entry:{}", slot));
                }
            }
            ev("equip_new_extra".to_string());
            ev("equip_item".to_string());
            if let Some(id) = lookup_found {
                ev(format!("lookup_set_flag:{}", id));
            } else {
                st.needs_update = true;
            }
        }
        FormKind::Other => {
            ev("clear:0".to_string());
        }
    }
}
