//! 爆発の解決 (EXPL レコードに基づく)。
//!
//! 実測値 (Fallout3.esm): 破片グレネード force 185 / damage 100 / radius 450、
//! ミサイル 450 / 150 / 450、FatMan 核 550 / 1600 / 800。
//! 減衰形状は原典バイナリから未抽出のため線形モデル (seam S-expl-falloff)。

use fo3_esm::ExplosionData;

/// 爆心からの距離に対する爆発の影響。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExplosionOutcome {
    /// ダメージ (減衰適用後)
    pub damage: f32,
    /// 吹き飛ばし力 (減衰適用後)
    pub force: f32,
    /// 放射線量の基礎値 (field_44 を減衰させたもの。核系のみ非 0)
    pub radiation: f32,
    /// 爆発半径内か
    pub within_radius: bool,
}

/// 距離に対する減衰率 (線形モデル: 中心 1.0 → 縁 0.0)。
pub fn falloff(distance: f32, radius: f32) -> f32 {
    if radius <= 0.0 || distance >= radius {
        return 0.0;
    }
    if distance <= 0.0 {
        return 1.0;
    }
    1.0 - distance / radius
}

/// 爆発の解決。
pub fn explosion_at(expl: &ExplosionData, distance: f32) -> ExplosionOutcome {
    let f = falloff(distance, expl.radius);
    ExplosionOutcome {
        damage: expl.damage * f,
        force: expl.force * f,
        radiation: expl.field_44 * f,
        within_radius: f > 0.0 || distance <= 0.0 && expl.radius > 0.0,
    }
}

/// 放射線の持続側フィールド (field_40)。核系で 10〜24、それ以外は 0。
/// 意味 (線量率/持続) の確定は動的検証待ちのため生値として公開する。
pub fn radiation_field_40(expl: &ExplosionData) -> f32 {
    expl.field_40
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_esm::FormId;

    fn expl(force: f32, damage: f32, radius: f32) -> ExplosionData {
        ExplosionData {
            force,
            damage,
            radius,
            light: FormId(0),
            sound1: FormId(0),
            flags: 0,
            image_space_radius: 0.0,
            impact_dataset: FormId(0),
            sound2: FormId(0),
            field_36: 0,
            field_40: 0.0,
            field_44: 0.0,
            field_48: 0,
        }
    }

    #[test]
    fn frag_grenade_profile() {
        // 実測: GrenadeFragExplosion 185 / 100 / 450
        let e = expl(185.0, 100.0, 450.0);
        let center = explosion_at(&e, 0.0);
        assert_eq!(center.damage, 100.0);
        assert_eq!(center.force, 185.0);
        let mid = explosion_at(&e, 225.0);
        assert_eq!(mid.damage, 50.0);
        let edge = explosion_at(&e, 450.0);
        assert_eq!(edge.damage, 0.0);
        assert!(!edge.within_radius);
        let outside = explosion_at(&e, 900.0);
        assert_eq!(outside.damage, 0.0);
    }
}

/// Runtime explosion object state: the field-access layer of the
/// Explosion class (distinct from the ESM record data above).
/// Its proven field is the pointer-sized member at 0xc8, proven
/// by a value-returning accessor that loads the dword at 0xc8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExplosionState {
    _pad_0x0: [u8; 200],
    /// Field at byte offset 0xc8.
    pub field_0xc8: i32,
}

impl Default for ExplosionState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ExplosionState {
    /// Value of the field at byte offset 0xc8.
    pub fn field_0xc8(&self) -> i32 {
        self.field_0xc8
    }
}

#[cfg(test)]
mod acc6_tests {
    use super::*;

    #[test]
    fn acc6_explosion_field() {
        let mut s = ExplosionState::default();
        s.field_0xc8 = 0x0102_0304;
        assert_eq!(s.field_0xc8(), 0x0102_0304);
        let base = &s as *const ExplosionState as usize;
        let addr = &s.field_0xc8 as *const i32 as usize;
        assert_eq!(addr - base, 0xc8);
        assert_eq!(std::mem::size_of::<ExplosionState>(), 0xcc);
    }
}
