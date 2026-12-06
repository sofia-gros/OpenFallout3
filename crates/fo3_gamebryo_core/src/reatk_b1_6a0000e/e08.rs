//! 0x006a4b20: 装備バウンド効果の後片付け状態機械。

/// フォーム種別。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FormKind {
    Weapon,
    Armor,
    Other,
}

/// 在庫エントリの要約。
#[derive(Clone, Debug, PartialEq)]
pub struct CEntry {
    pub id: i32,
    pub object: i32,
    pub extra_head: Option<i32>,
    pub has_list: bool,
    /// 武器として解釈したときのモデル情報 (件数, 選択 id)。
    pub prev_model: Option<(u32, i32)>,
    /// 双脚モデルとして解釈したときのモデル id。
    pub biped_model: Option<i32>,
}

/// 後片付け状態。
#[derive(Clone, Debug, PartialEq)]
pub struct Cleanup {
    pub active: bool,
    pub clear5: bool,
    pub clear6: bool,
    pub clear7: bool,
    pub controller: Option<i32>,
    pub entry: Option<CEntry>,
    pub entries: [Option<CEntry>; 20],
}

/// actor の要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CleanupActor {
    pub ready: bool,
    /// None=process 無し、Some(b)=process のフィールド 0x28。
    pub process_field28: Option<bool>,
    pub npc_index: Option<i32>,
}

/// 終端の選択ツリー要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FinalPick {
    pub sel_key: i32,
    pub selected_key: i32,
    pub detail_count: u32,
    pub task_valid: bool,
    pub root_select: i32,
}

/// 0x006a4b20: アクティブで actor がいなければ即 return。
/// 武器: 在庫検索の extra 呼び出し→外し処理→装備仮想呼び出し→対象エントリの
/// 個数確認付き外し、モデル解放（clear6）、extra 終了、エントリ破棄、通知。
/// 防具: 性別指標を求め、同様の装備処理の後、20 スロットを順に走査し
/// スロット使用中のエントリだけ後片付け（現行エントリとの照合と reconcile を含む）。
/// 最後に ready かつ process 条件とツリー選択が揃えばタスク投入と消失音。
/// どの経路でも controller と active を落として終わる。
#[allow(clippy::too_many_arguments)]
pub fn cleanup_run(
    st: &mut Cleanup,
    actor: Option<CleanupActor>,
    kind: FormKind,
    inv_found: Option<i32>,
    has_slot: [bool; 20],
    mut count_of: impl FnMut(i32) -> i32,
    mut current_at: impl FnMut(i32) -> Option<CEntry>,
    mut reconcile: impl FnMut(i32) -> bool,
    fin: Option<FinalPick>,
    mut ev: impl FnMut(String),
) {
    let actor = match actor {
        Some(a) if st.active => a,
        _ => return,
    };
    match kind {
        FormKind::Weapon => {
            if let Some(found) = inv_found {
                ev(format!("inv_b9a0:{}", found));
            }
            ev("unequip133e0".to_string());
            ev("equip_virtual".to_string());
            if let Some(entry) = st.entry.take() {
                let extra = if entry.has_list { entry.extra_head } else { None };
                if count_of(entry.object) >= 1 {
                    ev(format!("count198e0:{}", entry.object));
                }
                if st.clear6 {
                    if let Some((count, select)) = entry.prev_model {
                        if count > 0 {
                            ev(format!("release_model:{}", select));
                        }
                    }
                    st.clear6 = false;
                }
                if let Some(x) = extra {
                    ev(format!("extra_b940:{}", x));
                }
                ev(format!("entry_ce10:{}", entry.id));
                ev(format!("entry_fd30:{}", entry.id));
                ev(format!("free:{}", entry.id));
                ev("notify:1".to_string());
            }
        }
        FormKind::Armor => {
            let sex = actor.npc_index.unwrap_or(0);
            let _ = sex;
            if let Some(found) = inv_found {
                ev(format!("inv_b9a0:{}", found));
            }
            ev("unequip133e0".to_string());
            ev("equip_virtual".to_string());
            for index in 0..20 {
                if !has_slot[index] {
                    continue;
                }
                if let Some(entry) = st.entries[index].take() {
                    let extra = entry.extra_head;
                    let mut changed = false;
                    if count_of(entry.object) >= 1 {
                        ev(format!("count198e0:{}", entry.object));
                        let current = current_at(index as i32);
                        if current.as_ref().map(|c| c.object) != Some(entry.object) {
                            changed = reconcile(entry.id);
                        }
                        if let Some(cur) = current {
                            ev(format!("entry_fd30:{}", cur.id));
                            ev(format!("free:{}", cur.id));
                        }
                    }
                    if st.clear7 && !changed {
                        if let Some(model) = entry.biped_model {
                            ev(format!("release_model:{}", model));
                        }
                    }
                    if let Some(x) = extra {
                        ev(format!("extra_b940:{}", x));
                    }
                    ev(format!("entry_ce10:{}", entry.id));
                    ev(format!("entry_fd30:{}", entry.id));
                    ev(format!("free:{}", entry.id));
                } else {
                    st.entries[index] = None;
                }
            }
            st.clear7 = false;
        }
        FormKind::Other => {}
    }
    if actor.ready && actor.process_field28 == Some(false) {
        if let Some(f) = fin {
            if f.sel_key == f.selected_key && f.detail_count > 0 {
                if f.task_valid {
                    ev("task_submit".to_string());
                } else {
                    ev("task_delete".to_string());
                }
                if st.clear5 {
                    ev(format!("release_model:{}", f.root_select));
                    st.clear5 = false;
                }
            }
            if f.sel_key == f.selected_key {
                ev("sound:ITMBoundDisappear".to_string());
            }
        }
    }
    st.controller = None;
    st.active = false;
}
