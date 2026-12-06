use crate::b020_shared::RefCountedModel;
use crate::b020_particle_a::*;
use std::cell::Cell;

/// 空気摩擦値は -0.5→0.0、0.5→0.5、1.5→1.0 と丸められる。
#[test]
fn air_friction_clamps() {
    let mut v = 0.0;
    set_air_friction(&mut v, -0.5);
    assert_eq!(v, 0.0);
    set_air_friction(&mut v, 0.5);
    assert_eq!(v, 0.5);
    set_air_friction(&mut v, 1.5);
    assert_eq!(v, 1.0);
}

/// 後続走査: 対象トークンが 2 つ先にあれば真、無ければ偽。
#[test]
fn has_modifier_after_walks_chain() {
    let next = |id: u32| match id {
        10 => Some(20),
        20 => Some(AIR_FRICTION_TARGET_TOKEN),
        _ => None,
    };
    assert!(has_modifier_after(true, Some(10), &next));
    assert!(!has_modifier_after(false, Some(10), &next));
    assert!(!has_modifier_after(true, None, &next));
}

/// スケール計算: 成長途中の粒子は年齢比で縮む。
/// 基準 0.2、年齢 1.0／成長時間 4.0 → 係数 0.25、
/// スケール = 0.25×0.8+0.2 = 0.4。
#[test]
fn grow_fade_scale_mid_growth() {
    let m = GrowFadeModifier {
        growth_time: 4.0,
        grow_generation_limit: 1,
        fade_duration: 2.0,
        fade_generation_limit: 9,
        initial_scale: 0.2,
    };
    let particles = [GrowFadeParticle { generation: 1, age: 1.0, life_span: 10.0 }];
    let mut scales = [0.0];
    compute_particle_scales(&m, &particles, &mut scales, 0.0);
    assert!((scales[0] - 0.4).abs() < 1e-6);
}

/// スケール計算: フェード側が小さい場合はフェード係数が勝つ。
/// 残り寿命 0.5／フェード時間 2.0 → 係数 0.25 で同じく 0.4。
#[test]
fn grow_fade_scale_fade_wins() {
    let m = GrowFadeModifier {
        growth_time: 4.0,
        grow_generation_limit: 9,
        fade_duration: 2.0,
        fade_generation_limit: 1,
        initial_scale: 0.2,
    };
    let particles = [GrowFadeParticle { generation: 1, age: 9.5, life_span: 10.0 }];
    let mut scales = [0.0];
    compute_particle_scales(&m, &particles, &mut scales, 0.0);
    assert!((scales[0] - 0.4).abs() < 1e-6);
}

/// 下限値で丸められる。
#[test]
fn grow_fade_scale_floor() {
    let m = GrowFadeModifier {
        growth_time: 4.0,
        grow_generation_limit: 1,
        fade_duration: 0.0,
        fade_generation_limit: 9,
        initial_scale: 0.2,
    };
    let particles = [GrowFadeParticle { generation: 1, age: 0.0, life_span: 10.0 }];
    let mut scales = [0.0];
    compute_particle_scales(&m, &particles, &mut scales, 0.3);
    assert_eq!(scales[0], 0.3);
}

/// 有効化バイト設定は現在値と異なる場合のみシームを呼ぶ。
#[test]
fn set_active_byte_only_on_change() {
    let mut bytes = [0u8; 0x20];
    bytes[0x14] = 3;
    let called = Cell::new(0u32);
    set_active_byte(&bytes, 3, &|_| called.set(1));
    assert_eq!(called.get(), 0);
    set_active_byte(&bytes, 4, &|v| called.set(v));
    assert_eq!(called.get(), 4);
    let mut out = 0u8;
    get_active_byte(&bytes, &mut out);
    assert_eq!(out, 3);
}

/// 版数が上限以上なら所有差し替えは行われない。
#[test]
fn replace_owned_blocked_by_version() {
    let mut slot = Some(RefCountedModel::new(1));
    replace_owned_object(&mut slot, 0x0a010068, &|| {}, &|| 5, &|id| {
        Some(RefCountedModel::new(id))
    });
    assert_eq!(slot.as_ref().unwrap().id, 1);
    replace_owned_object(&mut slot, 0x0a010067, &|| {}, &|| 5, &|id| {
        Some(RefCountedModel::new(id))
    });
    assert_eq!(slot.as_ref().unwrap().id, 5);
}
