//! 粒子系コライダの下書き。
//!
//! 衝突時に粒子の生成・消滅を行うコライダの本体群。コライダは
//! 次コライダへの連鎖を持ち、処理は連鎖をたどって委譲される。

use crate::b035_single_interp_controller::{RefCounted, ViewerStringArray};

/// コライダの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct ColliderState {
    /// 跳ね返り係数。
    pub bounce_factor: f32,
    /// 衝突時に生成するかどうか。
    pub spawn_on_collision: bool,
    /// 衝突時に消滅するかどうか。
    pub die_on_collision: bool,
    /// 生成モディファイア（インデックスモデル）。
    pub spawn_modifier: Option<usize>,
    /// 衝突位置。
    pub collision_position: [f32; 3],
    /// 生成率。
    pub spawn_rate: f32,
    /// コライダ管理者（インデックスモデル）。
    pub collider_manager: Option<usize>,
    /// 管理者のユーザデータ。
    pub manager_user_data: usize,
    /// 次コライダ（アリーナ上のインデックス）。
    pub next: Option<usize>,
    /// 種別値（保存用）。
    pub collider_type: i32,
    /// 第 1 フラグ（保存用）。
    pub first_flag: bool,
    /// 第 2 フラグ（保存用）。
    pub second_flag: bool,
}

impl Default for ColliderState {
    fn default() -> Self {
        Self {
            bounce_factor: 0.0,
            spawn_on_collision: false,
            die_on_collision: false,
            spawn_modifier: None,
            collision_position: [0.0; 3],
            spawn_rate: 0.0,
            collider_manager: None,
            manager_user_data: 0,
            next: None,
            collider_type: 0,
            first_flag: false,
            second_flag: false,
        }
    }
}

/// 生成本体。引数をそのまま初期値とし、衝突位置は原点、生成率は
/// 0、管理者は無しで初期化する。
pub fn new_collider(
    bounce: f32,
    spawn: bool,
    die: bool,
    spawn_modifier: Option<usize>,
) -> ColliderState {
    ColliderState {
        bounce_factor: bounce,
        spawn_on_collision: spawn,
        die_on_collision: die,
        spawn_modifier,
        ..Default::default()
    }
}

/// 連鎖衝突判定本体。次コライダがあるとき、その判定フックの
/// 結果が 0 でなければその値を返し、0 なら 0 を返す。次が
/// 無ければ 0 を返す。
pub fn collide_chain(
    arena: &[ColliderState],
    index: usize,
    collide_at: &mut dyn FnMut(usize) -> u32,
) -> u32 {
    if arena[index].next.is_some() {
        let result = collide_at(index);
        if result != 0 {
            return result;
        }
    }
    0
}

/// 衝突時の処理本体。対象粒子の頂点へ衝突位置を書き込み、生成
/// 条件が揃えば生成フックを呼び、消滅フラグがあれば粒子数
/// 設定フックを呼ぶ。
pub fn on_collision(
    state: &ColliderState,
    vertices: &mut [[f32; 3]],
    index: u32,
    time: f32,
    spawn: &mut dyn FnMut(f32, f32, u32, usize),
    set_particle_count: &mut dyn FnMut(u32),
) {
    vertices[(index as u16) as usize] = state.collision_position;
    if state.spawn_on_collision && state.spawn_modifier.is_some() {
        spawn(time, state.spawn_rate, index, state.manager_user_data);
    }
    if state.die_on_collision {
        set_particle_count(index);
    }
}

/// 複製処理本体。基底複製フックの後、複製先について生成
/// モディファイアと管理者を複製マップ引きフックで差し替え
/// （引けなければ元のまま）、次コライダの複製処理を再帰する
/// （部分着地：複製マップは名前つきシーム）。
pub fn process_clone_collider(
    arena: &[ColliderState],
    index: usize,
    clones: &mut Vec<ColliderState>,
    base_clone: &mut dyn FnMut(),
    clone_of: &mut dyn FnMut(usize) -> Option<usize>,
) {
    base_clone();
    let state = arena[index].clone();
    // 複製先は呼び出し側で同インデックスに用意される前提。
    let dest = &mut clones[index];
    if let Some(spawn_mod) = state.spawn_modifier {
        if let Some(c) = clone_of(spawn_mod) {
            dest.spawn_modifier = Some(c);
        } else {
            dest.spawn_modifier = Some(spawn_mod);
        }
    }
    if let Some(manager) = state.collider_manager {
        if let Some(c) = clone_of(manager) {
            dest.collider_manager = Some(c);
        } else {
            dest.collider_manager = Some(manager);
        }
    }
    if let Some(next) = state.next {
        process_clone_collider(arena, next, clones, base_clone, clone_of);
    }
}

/// リンク本体。基底リンクフックの後、読み込み済みオブジェクト
/// 取得フックを 3 回呼んで生成モディファイア、管理者、次
/// コライダの順に差し替える。次コライダの差し替えは参照
/// カウント調整を伴う。
pub fn link_object_collider(
    state: &mut ColliderState,
    next_ref: &mut Option<RefCounted>,
    base_link: &mut dyn FnMut(),
    loaded: &mut dyn FnMut() -> Option<usize>,
    loaded_next: &mut dyn FnMut() -> Option<(usize, RefCounted)>,
) {
    base_link();
    state.spawn_modifier = loaded();
    state.collider_manager = loaded();
    if let Some((next_idx, mut new_ref)) = loaded_next() {
        let old = next_ref.take();
        if old != Some(new_ref) {
            // 旧参照はここで手放され、新参照のカウントが増える。
            new_ref.inc_ref();
            *next_ref = Some(new_ref);
            state.next = Some(next_idx);
        }
    }
}

/// 破棄本体。数え上げ対象があるとき参照を減らし 0 で解放フック
/// と基底後片付けフックを呼び、削除フラグのビット 0 があれば
/// 自身の解放フック（大きさ 0x2c）を呼ぶ。自身を返す。
pub fn destroy_collider(
    counted: &mut Option<RefCounted>,
    flags: u8,
    release: &mut dyn FnMut(),
    base_cleanup: &mut dyn FnMut(),
    free_self: &mut dyn FnMut(u32),
) -> bool {
    if let Some(mut c) = counted.take() {
        if c.dec_ref() {
            release();
        }
    }
    base_cleanup();
    if flags & 1 != 0 {
        free_self(0x2c);
    }
    true
}

/// バイナリ保存本体。基底保存フック、種別、2 つのフラグ
/// （各 1 バイト）、3 つのリンク保存フックの順に進む。
pub fn save_binary_collider(
    state: &ColliderState,
    base_save: &mut dyn FnMut(),
    write_i32: &mut dyn FnMut(i32),
    write_u8: &mut dyn FnMut(u8),
    save_link: &mut dyn FnMut(Option<usize>),
) {
    base_save();
    write_i32(state.collider_type);
    write_u8(state.first_flag as u8);
    write_u8(state.second_flag as u8);
    save_link(state.spawn_modifier);
    save_link(state.collider_manager);
    save_link(state.next);
}

/// プロパティ追加本体。基底追加フックの後、見出し、跳ね返り、
/// 生成可否、消滅可否、生成モディファイア名（無ければ空名
/// シーム）、管理者の順に配列へ追加し、対象があるとき対象側
/// フックを呼ぶ（部分着地：書式化は名前つきシーム）。
#[allow(clippy::too_many_arguments)]
pub fn append_properties_collider(
    state: &ColliderState,
    array: &mut ViewerStringArray,
    base_append: &mut dyn FnMut(&mut ViewerStringArray),
    header: String,
    format_bounce: &mut dyn FnMut(f32) -> String,
    format_bool: &mut dyn FnMut(&str, bool) -> String,
    format_spawn_name: &mut dyn FnMut(Option<&str>) -> String,
    format_manager: &mut dyn FnMut(Option<usize>) -> String,
    spawn_name: Option<&str>,
    target_append: &mut dyn FnMut(&mut ViewerStringArray),
) {
    base_append(array);
    array.add(header);
    array.add(format_bounce(state.bounce_factor));
    let s = format_bool("Spawn on Collide", state.spawn_on_collision);
    array.add(s);
    let s = format_bool("Die on Collide", state.die_on_collision);
    array.add(s);
    let s = format_spawn_name(spawn_name);
    array.add(s);
    let s = format_manager(state.collider_manager);
    array.add(s);
    if state.next.is_some() {
        target_append(array);
    }
}

/// 型情報オブジェクトの参照。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderTypeInfo;

/// 型情報取得本体。静的な型情報への参照をそのまま返す。
pub fn collider_type_info() -> &'static ColliderTypeInfo {
    static INFO: ColliderTypeInfo = ColliderTypeInfo;
    &INFO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_collider_defaults() {
        let c = new_collider(0.5, true, false, Some(3));
        assert_eq!(c.bounce_factor, 0.5);
        assert_eq!(c.collision_position, [0.0; 3]);
        assert_eq!(c.spawn_rate, 0.0);
        assert_eq!(c.spawn_modifier, Some(3));
    }

    #[test]
    fn on_collision_writes_position_and_spawns() {
        let state = ColliderState {
            collision_position: [1.0, 2.0, 3.0],
            spawn_on_collision: true,
            spawn_modifier: Some(0),
            die_on_collision: true,
            spawn_rate: 2.0,
            manager_user_data: 77,
            ..Default::default()
        };
        let mut vertices = [[0.0; 3]; 4];
        let mut spawned = None;
        let mut died = None;
        on_collision(
            &state,
            &mut vertices,
            2,
            1.5,
            &mut |t, r, i, u| spawned = Some((t, r, i, u)),
            &mut |i| died = Some(i),
        );
        assert_eq!(vertices[2], [1.0, 2.0, 3.0]);
        assert_eq!(spawned, Some((1.5, 2.0, 2, 77)));
        assert_eq!(died, Some(2));
    }

    #[test]
    fn save_binary_order() {
        let state = ColliderState { collider_type: 7, first_flag: true, ..Default::default() };
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let l1 = log.clone();
        let l2 = log.clone();
        let l3 = log.clone();
        let l4 = log.clone();
        save_binary_collider(
            &state,
            &mut move || l1.borrow_mut().push("base".into()),
            &mut move |v| l2.borrow_mut().push(format!("i32:{}", v)),
            &mut move |v| l3.borrow_mut().push(format!("u8:{}", v)),
            &mut move |_| l4.borrow_mut().push("link".into()),
        );
        assert_eq!(
            *log.borrow(),
            vec!["base", "i32:7", "u8:1", "u8:0", "link", "link", "link"]
        );
    }

    #[test]
    fn destroy_frees_self_with_flag() {
        let mut freed = 0u32;
        let mut counted = None;
        destroy_collider(&mut counted, 1, &mut || {}, &mut || {}, &mut |s| freed = s);
        assert_eq!(freed, 0x2c);
    }
}
