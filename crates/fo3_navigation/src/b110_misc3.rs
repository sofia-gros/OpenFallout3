//! B110 挿入状態スイッチ型の共通形の下書き。
//! 正典トレースの分岐をそのまま写す。検証は後段フェーズ。

use crate::b110_geom::Pt3;

/// 台帳 G013:104 — 挿入状態スイッチ型の共通形その1。
/// status: 0=新規（score/position を書いて登録シーム）, 1=既存, 2=失敗。
pub fn upsert_scored(
    status: u32,
    score: f32,
    position: Pt3,
    current_score: &mut f32,
    current_pos: &mut Pt3,
    register: &mut dyn FnMut(),
) -> Option<bool> {
    match status {
        0 => {
            *current_score = score;
            *current_pos = position;
            register();
            Some(true)
        }
        1 => Some(false),
        _ => None,
    }
}

/// 台帳 G013:144 — 挿入状態スイッチ型の共通形その2（値と位置を書く）。
pub fn upsert_positioned(
    status: u32,
    value: f32,
    position: Pt3,
    current_value: &mut f32,
    current_pos: &mut Pt3,
    register: &mut dyn FnMut(),
) -> Option<bool> {
    match status {
        0 => {
            *current_value = value;
            *current_pos = position;
            register();
            Some(true)
        }
        1 => Some(false),
        _ => None,
    }
}

/// 台帳 G013:304 — 挿入状態スイッチ型の共通形その3（重みとデータを書く）。
pub fn upsert_weighted(
    status: u32,
    weight: f32,
    data: u32,
    current_weight: &mut f32,
    current_data: &mut u32,
    register: &mut dyn FnMut(),
) -> Option<bool> {
    match status {
        0 => {
            *current_weight = weight;
            *current_data = data;
            register();
            Some(true)
        }
        1 => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_cases() {
        let (mut s, mut p) = (0.0f32, Pt3::default());
        let mut reg = 0;
        let r = upsert_scored(0, 2.5, Pt3::new(1.0, 0.0, 0.0), &mut s, &mut p, &mut || reg += 1);
        assert_eq!(r, Some(true));
        assert_eq!(s, 2.5);
        assert_eq!(reg, 1);
        let r2 = upsert_scored(2, 0.0, Pt3::default(), &mut s, &mut p, &mut || reg += 1);
        assert_eq!(r2, None);
    }
}
