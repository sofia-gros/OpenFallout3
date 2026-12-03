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
