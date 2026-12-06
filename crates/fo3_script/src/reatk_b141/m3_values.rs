//! ledger-S008 行 43,45,50,61,62,65,76 の下書き。

use crate::reatk_b141::support::{ParamBag, ParseFn};

// ---- 行43 (0x00521820): アクター値の内訳を印字する ----
#[derive(Clone, Debug)]
pub struct ActorValues {
    pub is_actor: bool,
    pub name: String,
    pub value_name: String,
    pub base: f32,
    pub applied: f32,
    pub base_applied: f32,
    pub delta: (bool, f32),
    pub modifier: (bool, f32),
    pub temp: f32,
    pub perm: f32,
    pub damage: f32,
    pub extra: f32,
    pub is_debug_actor: bool,
    pub info_flag: bool,
    pub is_special: bool,
    pub has_marker: bool,
}
impl ActorValues {
    pub fn sample() -> Self {
        ActorValues {
            is_actor: true,
            name: "Actor".into(),
            value_name: "Strength".into(),
            base: 5.0,
            applied: 6.0,
            base_applied: 5.0,
            delta: (true, 1.0),
            modifier: (true, 2.0),
            temp: 0.5,
            perm: 0.25,
            damage: 0.0,
            extra: 7.0,
            is_debug_actor: true,
            info_flag: true,
            is_special: false,
            has_marker: false,
        }
    }
}
#[derive(Default)]
pub struct ActorValueState {
    pub tls_echo: bool,
    pub actor: Option<ActorValues>,
    /// 印字 callee (006195d0) の呼び出し記録。書式文字列の大半は未同定のため
    /// 引数の要約を順序どおり残す（書式自体は seam）。
    pub prints: Vec<String>,
}
pub fn print_actor_value(st: &mut ActorValueState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // requestedValue2 = 0 初期化
    if !parse(&mut bag) {
        return false;
    }
    let requested = bag.i[0];
    if st.tls_echo {
        if let Some(a) = &st.actor {
            if a.is_actor && requested >= 0 && requested < 0x49 {
                let id = requested;
                st.prints.push(format!("header:{}:{}", a.value_name, a.name));
                st.prints.push(format!("applied:{}:{}", a.applied, a.base as f64));
                st.prints.push(format!("base_applied:{}", a.base_applied));
                let suffix = if a.has_marker { "marker-a" } else if a.is_special { "marker-b" } else { "" };
                st.prints.push(format!("current:{}:{}", a.base_applied, suffix));
                if a.delta.0 {
                    let mark = (!a.is_debug_actor && !a.has_marker && a.info_flag) || a.is_special;
                    st.prints.push(format!("delta:{}:{}", a.delta.1, if mark { "mark" } else { "" }));
                }
                if a.modifier.0 {
                    st.prints.push(format!("modifier:{}", a.modifier.1));
                }
                st.prints.push(format!("temp_perm_damage:{}:{}:{}", a.temp, a.perm, a.damage));
                if a.is_debug_actor {
                    st.prints.push(format!("extra:{}", a.extra));
                }
                let _ = id;
            }
        }
    }
    true
}

// ---- 行45 (0x00521b80): キャストしたオブジェクトの対象へ値を適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum CastEvent {
    Apply { target: u32, value: f32 },
}
#[derive(Default)]
pub struct CastApplyState {
    /// seam: 動的キャスト相当のルックアップ (00c0050a) の結果
    pub cast_object: Option<u32>,
    /// seam: オブジェクトの対象取得 callee (00764ea0) の結果
    pub target: Option<u32>,
    pub events: Vec<CastEvent>,
}
pub fn apply_to_cast_object(st: &mut CastApplyState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // value = 0.0f 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.cast_object.is_some() {
        if let Some(target) = st.target {
            // seam: 対象の適用 callee (008ed3e0)
            st.events.push(CastEvent::Apply { target, value: bag.f[0] });
        }
    }
    true
}

// ---- 行50 (0x00522030): パッケージ適用（抽出の成否は無視される） ----
#[derive(Clone, Debug, PartialEq)]
pub struct PackageTarget {
    pub unk04: i32,
    pub unk00: i32,
    pub unk08: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PackageEvent {
    ClearSchedule(u32),
    SetDirect { actor: u32, v1: i32 },
    SetTriple { actor: u32, v2: i32, v0: i32, v1: i32 },
    ManagerApply { actor: u32, target: Option<PackageTarget> },
}
#[derive(Default)]
pub struct PackageState {
    /// seam: 動的キャスト相当のルックアップ結果
    pub cast_actor: Option<u32>,
    pub player_id: u32,
    /// seam: アクターの仮想チェック（ベース側スロット相当）
    pub check010: bool,
    /// seam: アクターの仮想チェック (slot 0x1a0 相当、引数 0)
    pub check1a0: bool,
    /// seam: 大域チェック callee (00724400)
    pub global_check: bool,
    pub field_fc: i32,
    pub actor_field_b8: Option<i32>,
    pub events: Vec<PackageEvent>,
}
pub fn apply_package(st: &mut PackageState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.i = [0, -1, -1, 0]; // v1=0, v0=-1, v2=-1 初期化
    // 正典はこの抽出の戻り値を無視する
    let _ = parse(&mut bag);
    let (v1, mut v0, v2) = (bag.i[0], bag.i[1], bag.i[2]);
    if let Some(actor) = st.cast_actor {
        if !st.check010 {
            if actor == st.player_id && st.check1a0 {
                v0 = -1;
            }
            let b = st.global_check;
            if st.field_fc == 6 {
                // seam: アクター callee (006fd990) を 0 で
                st.events.push(PackageEvent::ClearSchedule(actor));
            }
            if !b {
                // seam: アクター callee (0071ac50) を (v1, 0.0f) で
                st.events.push(PackageEvent::SetDirect { actor, v1 });
                if v0 != -1 {
                    // seam: アクター callee (0071c280) を (v2, v0, v1) で
                    st.events.push(PackageEvent::SetTriple { actor, v2, v0, v1 });
                }
            } else {
                // seam: 割当 callee (0086b930)。12バイト側が対象、4バイト側は 0.0f を書く
                let target = if v0 != -1 {
                    Some(PackageTarget { unk04: v2, unk00: v0, unk08: v1 })
                } else {
                    None
                };
                st.actor_field_b8 = Some(v1);
                // seam: マネージャ callee (006f2910)
                st.events.push(PackageEvent::ManagerApply { actor, target });
            }
        }
    }
    true
}

// ---- 行61 (0x00522380): シェーダ名ブロックへ値を書く ----
#[derive(Default)]
pub struct ShaderState {
    /// seam: 名前取得の結果が存在するか
    pub name_present: bool,
    pub flag18: bool,
    pub name_float11: f32,
    pub name_float12: f32,
}
pub fn set_shader_values(st: &mut ShaderState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // v12=0, v11=0 初期化
    if !parse(&mut bag) {
        return false;
    }
    if st.name_present {
        st.flag18 = bag.i[0] == 0 && bag.i[1] == 0;
        let second = bag.i[1] as f32;
        st.name_float11 = bag.i[0] as f32;
        st.name_float12 = second;
    }
    true
}

// ---- 行62 (0x00522420): 大域ベクトルを X,Z,Y の順で設定する ----
#[derive(Clone, Debug, PartialEq)]
pub enum VecEvent {
    SetX(f32),
    SetZ(f32),
    SetY(f32),
}
#[derive(Default)]
pub struct VecGlobalsState {
    pub g1: f32,
    pub g2: f32,
    pub g3: f32,
    pub events: Vec<VecEvent>,
}
pub fn set_global_vector(st: &mut VecGlobalsState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default();
    bag.f = [st.g1, st.g2, st.g3, 0.0, 0.0]; // 大域値で初期化される3値
    if !parse(&mut bag) {
        return false;
    }
    // seam: 設定 callee 群。呼び出し順は X, Z, Y
    st.events.push(VecEvent::SetX(bag.f[0]));
    st.events.push(VecEvent::SetZ(bag.f[1]));
    st.events.push(VecEvent::SetY(bag.f[2]));
    true
}

// ---- 行65 (0x00522670): 色をスケールして格納する ----
#[derive(Default)]
pub struct ColorState {
    /// seam: スケール定数（値未同定のため入力として受ける）
    pub scale: f32,
    pub stored: [f32; 4],
}
pub fn set_color(st: &mut ColorState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // red=green=blue=0 初期化
    if !parse(&mut bag) {
        return false;
    }
    st.stored = [
        bag.i[0] as f32 * st.scale,
        bag.i[1] as f32 * st.scale,
        bag.i[2] as f32 * st.scale,
        1.0,
    ];
    true
}

// ---- 行76 (0x00522ed0): 内部オブジェクトへ (first, third, second, -1) で適用する ----
#[derive(Clone, Debug, PartialEq)]
pub enum InnerEvent {
    Apply { first: i32, third: i32, second: i32, neg: i32 },
    SetFlag(bool),
}
#[derive(Default)]
pub struct InnerState {
    pub actor_present: bool,
    /// seam: 内部オブジェクト取得＋述語 callee (00461690 の対象取得側) の合成結果
    pub inner_check: bool,
    pub events: Vec<InnerEvent>,
}
pub fn inner_apply(st: &mut InnerState, parse: &mut ParseFn) -> bool {
    let mut bag = ParamBag::default(); // second=0, third=0 初期化（first は未初期化相当）
    if !parse(&mut bag) {
        return false;
    }
    if st.actor_present && st.inner_check {
        // seam: 内部 callee (00461690)。引数順は first, third, second, -1
        st.events.push(InnerEvent::Apply { first: bag.i[0], third: bag.i[2], second: bag.i[1], neg: -1 });
        // seam: 内部のフラグ設定 callee (unkC8 相当) を true で
        st.events.push(InnerEvent::SetFlag(true));
    }
    true
}
