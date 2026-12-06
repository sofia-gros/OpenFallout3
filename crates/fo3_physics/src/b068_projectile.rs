//! 発射体銃まわりの計算の下書き。
//!
//! 中核の条件・順序・代入は台帳トレース通りに実装し、ワールドや
//! エンティティへの作用は名前つきシーム（クロージャ引数）として分離する。

/// 3成分ベクトル。
pub type Vec3 = [f32; 3];
/// 回転行列（列ベクトル3本）。
pub type Rot = [Vec3; 3];

fn len3(v: Vec3) -> f32 { (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt() }
fn norm3(v: Vec3) -> Vec3 { let l=len3(v); if l==0.0 { v } else { [v[0]/l, v[1]/l, v[2]/l] } }
fn cross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }

/// 軸と角度から回転行列を作る（ロドリゲスの公式）。
fn axis_angle(axis: Vec3, angle: f32) -> Rot {
    let (s,c)=(angle.sin(), angle.cos()); let t=1.0-c; let [x,y,z]=axis;
    [[t*x*x+c, t*x*y+s*z, t*x*z-s*y],[t*x*y-s*z, t*y*y+c, t*y*z+s*x],[t*x*z+s*y, t*y*z-s*x, t*z*z+c]]
}
fn mul_rot(a: Rot, b: Rot) -> Rot {
    let mut r=[[0.0;3];3];
    for col in 0..3 { for row in 0..3 { r[col][row]=a[0][row]*b[col][0]+a[1][row]*b[col][1]+a[2][row]*b[col][2]; } }
    r
}

/// 剛体の最小限表現（変換と線形速度）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBodyGeom { pub rotation: Rot, pub linear_velocity: Vec3, pub applied: Option<Rot> }

/// 旋回率の適用。速度の長さが最小速度を超える場合のみ処理する。
/// 外積の長さが 0.00001 を超える場合、角度 = 長さ * 旋回率 * -5.0 で
/// 軸まわりの回転を作り、現在の回転の左から掛けて変換として適用する。
pub fn apply_turn_rate(body: &mut RigidBodyGeom, min_speed: f32, turn_rate: f32) {
    let vel = body.linear_velocity;
    if len3(vel) > min_speed {
        let col0 = body.rotation[0];
        let dir = norm3(vel);
        let cr = cross(dir, col0);
        let len = len3(cr);
        if len > 1e-5 {
            let angle = len * turn_rate * -5.0;
            let axis = norm3(cr);
            let rot = axis_angle(axis, angle);
            let new_rot = mul_rot(rot, body.rotation);
            body.rotation = new_rot;
            body.applied = Some(new_rot);
        }
    }
}

/// 周期タイマ。残り時間が正でない場合に周期へ戻し、発火シームを呼ぶ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElapsedTimer { pub remaining: f32, pub period: f32 }
impl ElapsedTimer {
    /// 経過判定と発火。
    pub fn trigger_if_elapsed(&mut self, a: i32, b: i32, trigger: &mut dyn FnMut(i32, i32)) {
        if !(self.remaining > 0.0) { self.remaining = self.period; trigger(a, b); }
    }
}

/// 減衰する値。値が正なら差分を引いた後、後段シームを常時呼ぶ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecayingValue { pub value: f32 }
impl DecayingValue {
    /// 値の更新。
    pub fn update_value(&mut self, delta: f32, rest: [i32; 5], next: &mut dyn FnMut(f32, [i32; 5])) {
        if self.value > 0.0 { self.value -= delta; }
        next(delta, rest);
    }
}

/// 参照カウンタ付き対象の識別子とカウンタ。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct RefTarget { pub id: u32, pub ref_count: i32 }

/// 発射体オブジェクト。生成時に衝突体の参照を増やす。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectileObject { pub flags: u32, pub damage: f32, pub collision_body: u32, pub gun: u32 }
/// 発射体オブジェクトを生成する（フラグ0、ダメージ0、衝突体の参照加算シームを呼ぶ）。
pub fn new_projectile_object(gun: u32, body: &mut RefTarget) -> ProjectileObject {
    let o = ProjectileObject { flags: 0, damage: 0.0, collision_body: body.id, gun };
    body.ref_count += 1; o
}

/// 一度だけ初期化する対象。バイト0x0cのビット0が未設定なら初期化シームを呼びビットを立てる。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct InitOnce { pub flag_byte: u8 }
impl InitOnce {
    /// 一度だけの初期化。
    pub fn init_once(&mut self, init: &mut dyn FnMut()) {
        if self.flag_byte & 1 == 0 { init(); self.flag_byte |= 1; }
    }
}

/// ワールドへ発射体を追加する対象。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectileEntity { pub flags: u32, pub entity: u32 }
impl ProjectileEntity {
    /// フラグのビット2が立てばスロット追加シームを呼び、常にワールド追加シームを呼ぶ（引数1）。
    pub fn add_to_world(&self, add_slot: &mut dyn FnMut(u32), world_add: &mut dyn FnMut(u32, i32)) {
        if self.flags & 4 != 0 { add_slot(self.entity); }
        world_add(self.entity, 1);
    }
    /// エンティティがある場合にワールド処理シームを呼び、フラグのビット2が立てば除去シームを呼ぶ。
    pub fn process(&self, has_entity: bool, world_process: &mut dyn FnMut(u32), remove_self: &mut dyn FnMut(u32)) {
        if has_entity {
            world_process(self.entity);
            if self.flags & 4 != 0 { remove_self(self.entity); }
        }
    }
}

/// ワールド参照を持つ発射体。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunProjectile { pub world: Option<u32>, pub world_ref_field: i32 }
impl GunProjectile {
    /// ワールド解放。ワールドがあり、その参照フィールドが非0なら処理シームを呼び、
    /// その後に参照解放シームを呼び、ワールドを空にする。
    pub fn release_world(&mut self, process: &mut dyn FnMut(), remove_ref: &mut dyn FnMut(u32)) {
        if let Some(w) = self.world {
            if self.world_ref_field != 0 { process(); }
            remove_ref(w);
            self.world = None;
        }
    }
}

/// 蓄積する対象。フラグのビット0が立っていない場合のみ蓄積し、後段シームを呼ぶ。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Accumulator { pub flags: u32, pub accumulated: f32 }
impl Accumulator {
    /// 値の蓄積。
    pub fn accumulate(&mut self, value: f32, next: &mut dyn FnMut(f32)) {
        if self.flags & 1 == 0 { self.accumulated += value; next(value); }
    }
}

/// 接触リスナの有効化対象。バイト0x0cのビット2が現在の状態。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ContactToggle { pub flag_byte: u8, pub entity: Option<u32>, pub entity_field: i32 }
impl ContactToggle {
    /// 状態が変わる場合のみ、エンティティとそのフィールドが有効なら
    /// 追加／除去シームを切り替え、最後にビット2を設定／解除（マスク 0xfb）する。
    pub fn set_enabled(&mut self, on: bool, add: &mut dyn FnMut(u32), remove: &mut dyn FnMut(u32)) {
        let cur = (self.flag_byte >> 2) & 1 != 0;
        if on != cur {
            if let Some(e) = self.entity {
                if self.entity_field != 0 { if on { add(e); } else { remove(e); } }
            }
            if on { self.flag_byte |= 4; } else { self.flag_byte &= 0xfb; }
        }
    }
}

/// しきい値で初期化する剛体（オフセット0x14の値を持つ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThresholdBody { pub value_at_14: f32, pub init: InitOnce }
/// 値がしきい値を超える剛体だけを順に初期化する。
pub fn init_bodies_above(bodies: &mut [ThresholdBody], value: f32, init: &mut dyn FnMut()) {
    for b in bodies.iter_mut() { if b.value_at_14 > value { b.init.init_once(&mut *init); } }
}

/// 追跡対象へ一括で値を適用する。
pub fn apply_to_all(items: &mut [Accumulator], value: f32, next: &mut dyn FnMut(f32)) {
    for it in items.iter_mut() { it.accumulate(value, next); }
}

/// フラグを持つ剛体列。ビット1（値2）を全件で解除する。
pub fn clear_projectile_flags(flags: &mut [u32]) { for f in flags.iter_mut() { *f &= !2; } }

/// フラグのビット0が立っていない最初の対象の添字を返す。無ければ None。
pub fn find_first_unflagged(flags: &[u32]) -> Option<usize> {
    let mut i = 0;
    while i < flags.len() { if flags[i] & 1 == 0 { return Some(i); } i += 1; }
    None
}

/// 仮想テーブル識別子の差し替え順序を記録する対象。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct VtableReset { pub v0: u32, pub v8: u32, pub log: Vec<&'static str> }
impl VtableReset {
    /// 順序: 第一テーブル設定、第二テーブル設定、ワールド解放シーム、
    /// 第二テーブルへインタフェース設定、第一テーブル設定。
    pub fn reset_vtables(&mut self, release: &mut dyn FnMut()) {
        self.v0 = 1; self.log.push("v0=primary");
        self.v8 = 2; self.log.push("v8=secondary");
        release(); self.log.push("release_world");
        self.v8 = 3; self.log.push("v8=interface1");
        self.v0 = 4; self.log.push("v0=global");
    }
}

/// 発射体（初期化と参照解放のカウンタを持つ）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ProjectileEntry { pub init: InitOnce, pub ref_count: i32, pub destroyed: bool }
/// 発射体列を全件初期化＋参照解放し、件数を0にする。
pub fn clear_projectiles(list: &mut Vec<ProjectileEntry>, init: &mut dyn FnMut()) {
    for p in list.iter_mut() { p.init.init_once(&mut *init); p.ref_count -= 1; }
    list.clear();
}
/// 破棄済み発射体を除去する。除去時は添字と件数を共に1減らし、同じ位置を再検査する。
pub fn cleanup_destroyed(list: &mut Vec<ProjectileEntry>, release: &mut dyn FnMut(u32)) {
    let mut i = 0;
    while i < list.len() {
        if list[i].destroyed { release(i as u32); list.remove(i); } else { i += 1; }
    }
}

/// 一括適用・フラグ解除・後片付けをこの順で呼ぶ段。
pub fn projectile_step(items: &mut [Accumulator], flags: &mut [u32], list: &mut Vec<ProjectileEntry>, a: f32, next: &mut dyn FnMut(f32), release: &mut dyn FnMut(u32)) {
    apply_to_all(items, a, next);
    clear_projectile_flags(flags);
    cleanup_destroyed(list, release);
}

/// アイランドへのエンティティ追加。参照加算シーム、末尾追加、所有者オフセット付き追加シームの順。
pub fn island_add(entries: &mut Vec<u32>, entity: u32, owner_offset: i32, add_ref: &mut dyn FnMut(u32), add_with_offset: &mut dyn FnMut(u32, i32)) {
    add_ref(entity);
    entries.push(entity);
    add_with_offset(entity, owner_offset);
}

/// 項目コンテナ。生成時にフィールド0x20へ5、項目初期化、引数2件を0x38／0x3cへ入れる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemContainer { pub field_20: i32, pub items_initialized: bool, pub field_38: i32, pub field_3c: i32 }
/// コンテナを生成する。
pub fn new_item_container(a: i32, b: i32) -> ItemContainer { ItemContainer { field_20: 5, items_initialized: true, field_38: a, field_3c: b } }

/// 基底へ8バイト手前から転送するシーム表現。調整済み識別子で基底シームを呼ぶ。
pub fn forward_from_offset_8(this_id: u32, x: i32, base_call: &mut dyn FnMut(u32, i32)) { base_call(this_id.wrapping_sub(8), x); }

/// フラグのビット1を立てる。
pub fn set_flag_bit1(byte: &mut u8) { *byte |= 2; }

/// 削除デストラクタ相当。テーブルリセット後、フラグのビット0が立てば割当解放シームを呼ぶ。
pub fn cpu_deleting_destructor(v: &mut VtableReset, flags: u32, release: &mut dyn FnMut(), alloc_free: &mut dyn FnMut()) -> bool {
    v.reset_vtables(release);
    if flags & 1 != 0 { alloc_free(); }
    true
}
/// スカラ削除相当。デストラクタシーム後、フラグのビット0が立てば解放シームを呼ぶ。
pub fn scalar_deleting_destructor(flags: i32, destroy: &mut dyn FnMut(), deallocate: &mut dyn FnMut()) -> bool {
    destroy();
    if flags & 1 != 0 { deallocate(); }
    true
}

/// 仕上げ中フラグ付き生成。基底生成シーム後、仕上げ中なら印を1にし、
/// ヘルパを生成して所有ワールドで初期化シームを呼ぶ。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FinishingObject { pub unk08: u8, pub helper_created: bool }
/// 仕上げ付きで生成する。
pub fn new_finishing_object(finishing: bool, owning_world: u32, base: &mut dyn FnMut(), helper_init: &mut dyn FnMut(u32)) -> FinishingObject {
    base();
    let mut o = FinishingObject::default();
    if finishing { o.unk08 = 1; o.helper_created = true; helper_init(owning_world); }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn turn_rate_rotates_when_fast() {
        let mut b = RigidBodyGeom { rotation: [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]], linear_velocity: [0.0,10.0,0.0], applied: None };
        apply_turn_rate(&mut b, 1.0, 0.1);
        assert!(b.applied.is_some());
        // 外積 dir(0,1,0) x col0(1,0,0) = (0,0,-1), 長さ1, 角度=-0.5
        assert!((b.rotation[0][0]-(-0.5f32).cos()).abs() < 1e-5);
    }
    #[test] fn turn_rate_noop_when_slow() {
        let mut b = RigidBodyGeom { rotation: [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]], linear_velocity: [0.5,0.0,0.0], applied: None };
        apply_turn_rate(&mut b, 1.0, 0.1); assert!(b.applied.is_none());
    }
    #[test] fn timer_only_when_not_positive() {
        let mut t = ElapsedTimer { remaining: 0.0, period: 2.5 }; let mut n=0;
        t.trigger_if_elapsed(3,4,&mut |a,b| { assert_eq!((a,b),(3,4)); n+=1; });
        assert_eq!(t.remaining,2.5); assert_eq!(n,1);
        t.trigger_if_elapsed(3,4,&mut |_,_| n+=1); assert_eq!(n,1);
    }
    #[test] fn decaying_and_first_unflagged() {
        let mut d=DecayingValue{value:1.0}; let mut calls=0;
        d.update_value(0.25,[0;5],&mut |_,_| calls+=1); assert_eq!(d.value,0.75); assert_eq!(calls,1);
        assert_eq!(find_first_unflagged(&[1,3,0,2]),Some(2));
        assert_eq!(find_first_unflagged(&[1,1]),None);
    }
    #[test] fn cleanup_removes_only_destroyed() {
        let mut v=vec![ProjectileEntry{destroyed:true,..Default::default()},ProjectileEntry::default(),ProjectileEntry{destroyed:true,..Default::default()}];
        cleanup_destroyed(&mut v,&mut |_| {}); assert_eq!(v.len(),1);
    }
    #[test] fn container_and_bits() {
        assert_eq!(new_item_container(7,9),ItemContainer{field_20:5,items_initialized:true,field_38:7,field_3c:9});
        let mut byte=0u8; set_flag_bit1(&mut byte); assert_eq!(byte,2);
    }
}
