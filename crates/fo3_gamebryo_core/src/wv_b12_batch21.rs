//! バッチ21: 後処理（参照解決とエントリ処理）、装備キューの処理。

use crate::wv_b12_batch20::fixup_ref_list;

/// VA 00762750 の参照フィールド群。
#[derive(Default)]
pub struct PostLoadFields {
    pub f158: Option<usize>,
    pub f140: Option<usize>,
    pub f164: Option<usize>,
    pub f160: Option<usize>,
    pub f1bc: Option<usize>,
    pub f13d: bool,
    pub f1a8: i32,
    pub f040: Option<usize>,
}

/// VA 00762750 のエントリ。
#[derive(Clone, Copy)]
pub struct PostEntry {
    pub token: usize,
    pub inner: Option<usize>,
}

/// VA 00762750: 読み込み後の後処理。参照を解決し、対象の種別で分岐し、
/// 版数 15 以上ではエントリ列を解決（内部が無いものは破棄）する。
#[allow(clippy::too_many_arguments)]
pub fn post_load_process(
    fields: &mut PostLoadFields,
    list: &mut Vec<Option<usize>>,
    entries: &mut Vec<Option<PostEntry>>,
    buffer_version: u32,
    player: usize,
    mut buffer_actor: impl FnMut() -> Option<usize>,
    mut base_load: impl FnMut(),
    mut resolve_id: impl FnMut(usize) -> usize,
    mut cast_actor: impl FnMut(usize) -> Option<usize>,
    mut cast_ref: impl FnMut(usize) -> Option<usize>,
    mut sub_load: impl FnMut(),
    mut register: impl FnMut(),
    mut base_type_of: impl FnMut(usize) -> i32,
    mut notify: impl FnMut(Option<usize>),
    mut actor_check: impl FnMut(usize) -> bool,
    mut parent_cell_of: impl FnMut(usize) -> usize,
    mut player_reset_timer: impl FnMut(),
    mut field_call: impl FnMut(usize, i32, bool),
    mut update_weapon_flags: impl FnMut(),
    mut actor_call_a: impl FnMut(usize),
    mut actor_call_b: impl FnMut(usize),
    mut resolve_a: impl FnMut(usize) -> usize,
    mut resolve_b: impl FnMut(usize) -> usize,
    mut delete_entry: impl FnMut(usize),
    mut entry_load: impl FnMut(usize, Option<usize>),
) {
    let actor = buffer_actor();
    base_load();
    if let Some(v) = fields.f158 {
        fields.f158 = cast_actor(resolve_id(v));
    }
    if let Some(v) = fields.f140 {
        fields.f140 = cast_ref(resolve_id(v));
    }
    fixup_ref_list(list, |obj| cast_ref(resolve_id(obj)));
    sub_load();
    register();
    if let Some(f140) = fields.f140 {
        if base_type_of(f140) != 39 {
            notify(actor);
        } else if let Some(a) = actor {
            if actor_check(a) || parent_cell_of(a) != parent_cell_of(f140) {
                notify(actor);
            }
        }
    } else if fields.f13d {
        fields.f13d = false;
        if actor == Some(player) {
            player_reset_timer();
        }
    }
    if fields.f1a8 >= 0 {
        if let Some(f) = fields.f040 {
            field_call(f, fields.f1a8, true);
        }
    }
    if actor.is_some() {
        update_weapon_flags();
        actor_call_a(actor.unwrap());
    }
    if let Some(a) = actor {
        actor_call_b(a);
    }
    if let Some(v) = fields.f164 {
        fields.f164 = Some(resolve_a(v));
    }
    if let Some(v) = fields.f160 {
        fields.f160 = Some(resolve_a(v));
    }
    if let Some(v) = fields.f1bc {
        fields.f1bc = Some(resolve_b(v));
    }
    if buffer_version >= 15 {
        let mut i = 0;
        while i < entries.len() {
            match entries[i] {
                None => {
                    entries.remove(i);
                }
                Some(e) => {
                    if e.inner.is_none() {
                        delete_entry(e.token);
                        entries.remove(i);
                    } else {
                        entry_load(e.token, actor);
                        i += 1;
                    }
                }
            }
        }
    }
}

/// VA 00763190 の装備アイテム。
#[derive(Clone, Copy)]
pub struct EquipItem {
    pub token: usize,
    pub task: Option<usize>,
    pub equip: bool,
    pub object: usize,
    pub extra: usize,
    pub count: i32,
    pub flag_0d: bool,
    pub flag_0e: bool,
    pub flag_0f: bool,
    pub unequip_10: bool,
    pub unequip_11: bool,
}

/// VA 00763190 の対象オブジェクト。
#[derive(Clone, Copy)]
pub struct EquipObject {
    pub ty: i32,
    pub weapon_type: u8,
}

/// VA 00763190: 装備キューの処理。先頭から順に、完了したタスクのアイテムを
/// 装備/解除し、タスク参照を解放して節点を引き継ぐ。末尾で空ならリスト自体を破棄する。
#[allow(clippy::too_many_arguments)]
pub fn process_equip_queue(
    list: &mut Option<Vec<EquipItem>>,
    objects: &mut Vec<EquipObject>,
    actor: usize,
    mut task_inner: impl FnMut(usize) -> Option<usize>,
    mut task_finished: impl FnMut(usize) -> i32,
    mut anim_action: impl FnMut(usize) -> i32,
    mut current_weapon: impl FnMut(usize) -> Option<usize>,
    mut set_block: impl FnMut(usize, bool),
    mut equip_object: impl FnMut(usize, usize, usize, i32, bool, bool, bool),
    mut unequip_object: impl FnMut(usize, usize, usize, i32, bool, bool, bool),
    mut get_animation: impl FnMut() -> Option<usize>,
    mut anim_check: impl FnMut(usize) -> bool,
    mut load_model: impl FnMut(usize) -> usize,
    mut anim_attach: impl FnMut(usize, usize),
    mut dec_ref: impl FnMut(usize) -> i32,
    mut delete_task: impl FnMut(usize),
    mut pool_free: impl FnMut(usize),
    mut clear_list: impl FnMut(),
) {
    let items = match list {
        None => return,
        Some(v) => v,
    };
    let mut i = 0;
    while i < items.len() {
        let h = items[i];
        let p: i32 = match h.task {
            None => 1,
            Some(t) => match task_inner(t) {
                None => 1,
                Some(inner) => task_finished(inner),
            },
        };
        if (p as i8) != 0 {
            if h.equip {
                if anim_action(actor) == 7 && current_weapon(actor).is_none() {
                    set_block(actor, false);
                }
                equip_object(actor, h.object, h.extra, h.count, h.flag_0d, h.flag_0e, h.flag_0f);
                let obj = &mut objects[h.object];
                if obj.ty == 0x28 {
                    let wt = obj.weapon_type;
                    if wt == 10 || wt == 11 || wt == 12 {
                        obj.ty = 0x29;
                        equip_object(actor, h.object, h.extra, h.count, h.flag_0d, h.flag_0e, false);
                        objects[h.object].ty = 0x28;
                    }
                }
            } else {
                unequip_object(actor, h.object, h.extra, h.count, h.unequip_10, h.unequip_11, h.flag_0f);
                if let Some(anim) = get_animation() {
                    if !anim_check(anim) {
                        let model = load_model(actor);
                        anim_attach(anim, model);
                    }
                }
            }
            if let Some(t) = h.task {
                if dec_ref(t) == 0 {
                    delete_task(t);
                }
            }
            pool_free(h.token);
            items.remove(i);
        } else {
            i += 1;
        }
    }
    if items.is_empty() {
        clear_list();
        clear_list();
        *list = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equip_queue_processes_finished() {
        let mut list = Some(vec![EquipItem {
            token: 1, task: None, equip: true, object: 0, extra: 0, count: 1,
            flag_0d: false, flag_0e: false, flag_0f: false,
            unequip_10: false, unequip_11: false,
        }]);
        let mut objects = vec![EquipObject { ty: 0x28, weapon_type: 10 }];
        let mut equips = 0;
        process_equip_queue(&mut list, &mut objects, 9,
            |_| None, |_| 1, |_| 0, |_| Some(1), |_, _| {},
            |_, _, _, _, _, _, _| equips += 1,
            |_, _, _, _, _, _, _| {},
            || None, |_| false, |_| 0, |_, _| {},
            |_| 1, |_| {}, |_| {}, || {});
        assert_eq!(equips, 2); // 種別切替でもう 1 回装備する
        assert!(list.is_none());
        assert_eq!(objects[0].ty, 0x28);
    }
}
