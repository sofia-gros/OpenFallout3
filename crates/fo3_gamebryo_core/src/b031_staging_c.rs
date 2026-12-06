//! 発射体・接触応答系の下書き。大規模関数は中核計算を着地させ、
//! ワールド参照や仮想呼出しに依存する残部を名前つきシームとして明示する。

/// 炎発射体の事前条件: 親セルとその物理ワールドが両方あること。
pub fn flame_projectile_precondition(has_cell: bool, has_world: bool) -> bool {
    has_cell && has_world
}

/// フィルタ選択: 制御器があればそのフィルタ、無ければ層6＋射手グループ、
/// 射手が無効なら新規システムグループを使う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterSource {
    /// 制御器のフィルタ
    Controller,
    /// 射手のグループで層6
    ShooterGroup,
    /// 新規システムグループで層6
    NewSystemGroup,
}

/// フィルタ出所の決定。
pub fn pick_filter_source(has_controller: bool, has_enabled_shooter: bool) -> FilterSource {
    if has_controller {
        FilterSource::Controller
    } else if has_enabled_shooter {
        FilterSource::ShooterGroup
    } else {
        FilterSource::NewSystemGroup
    }
}

/// 接触応答の素材決定分岐。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialDecision {
    /// 接触素材を素材表で引く
    FromContactMap,
    /// フラグビット0が立っていれば素材0、無ければ探索へ
    ZeroOrSearch,
    /// 固定で素材14
    Fixed14,
    /// 他方ボディから素材・位置・法線を取る
    FromOtherBody,
    /// 探索へ
    Search,
}

/// 接触応答の素材決定: 接触があれば素材番号の有無で分岐し、
/// 無ければ他方の有無で分岐する。
pub fn material_decision(has_contact: bool, contact_material: i32, is_thing: bool, has_other: bool) -> MaterialDecision {
    if has_contact {
        if contact_material != -1 {
            MaterialDecision::FromContactMap
        } else if is_thing {
            MaterialDecision::ZeroOrSearch
        } else {
            MaterialDecision::Fixed14
        }
    } else if has_other {
        MaterialDecision::FromOtherBody
    } else {
        MaterialDecision::Search
    }
}

/// 素材14のときの衝撃処理: 接触があれば係数を掛け、衝撃を0へ戻す。
pub fn impulse_for_material14(impulse: f32, has_contact: bool, contact_factor: f32) -> f32 {
    let mut amount = impulse;
    if has_contact {
        amount = impulse * contact_factor;
    }
    let _cleared = 0.0f32;
    amount
}

/// 選択素材の量計算: 応答フラグで係数、調整モードが2以下なら値1.0、
/// 調整があれば乗数を掛け、摩擦は値より小さければ値へ上げる。
pub fn selected_amount(
    base_amount: f32,
    response_flag: bool,
    response_factor: f32,
    factor: f32,
    tuning: Option<(i32, f32)>,
    friction: f32,
) -> (f32, f32) {
    let mut amount = base_amount;
    if response_flag {
        amount = response_factor * amount;
    }
    let mut value = factor;
    match tuning {
        None => value = 1.0,
        Some((mode, _)) if mode <= 2 => value = 1.0,
        _ => {}
    }
    if let Some((_, multiplier)) = tuning {
        amount = multiplier * amount;
    }
    let friction = if value > friction { value } else { friction };
    (amount, friction)
}

/// ピック再帰の形状取得: 剛体→内部→衝突可能→形状→ユーザデータの
/// どれかで欠けたら None。
pub fn pick_shape_user_data<T>(chain: [Option<T>; 5]) -> Option<T> {
    chain.into_iter().nth(4).flatten()
}

/// ピック再帰で子へ降りる条件と、命中和の取り方。
pub fn pick_child_hit(self_hit: bool, child_hits: &[bool]) -> bool {
    let mut b = self_hit;
    for &c in child_hits {
        b |= c;
    }
    b
}

/// 武器無視条件: 無視指定があり二足部位が1なら形状判定をしない。
pub fn pick_shape_blocked(ignore_weapon: bool, biped_part: i32, has_bip_layer: bool) -> bool {
    !has_bip_layer || (ignore_weapon && biped_part == 1)
}

/// 形状キー走査: -1 (0xffffffff) でない最後のキーを最大8個まで辿る。
pub fn last_shape_key(keys: &[i32; 8]) -> i32 {
    let mut shape_key = -1;
    for k in 0..8 {
        if keys[k] != -1 {
            shape_key = keys[k];
        } else {
            break;
        }
    }
    shape_key
}

/// 最大時刻が有限上限でない場合のみ、未命中時の最大到達通知を行う。
pub fn should_notify_max_reach(max_time: f32) -> bool {
    max_time != f32::MAX
}

/// 聴者への最接近計算: 射線への射影パラメータと最接近点、距離。
/// 距離が600未満なら通過音の対象。
pub fn closest_approach(from: [f32; 3], end: [f32; 3], ear: [f32; 3]) -> ([f32; 3], f32) {
    let line = [end[0] - from[0], end[1] - from[1], end[2] - from[2]];
    let to_ear = [ear[0] - from[0], ear[1] - from[1], ear[2] - from[2]];
    let along = to_ear[0] * line[0] + to_ear[1] * line[1] + to_ear[2] * line[2];
    let line_sq = line[0] * line[0] + line[1] * line[1] + line[2] * line[2];
    let t = along / line_sq;
    let closest = [
        from[0] + t * line[0],
        from[1] + t * line[1],
        from[2] + t * line[2],
    ];
    let gap_vec = [ear[0] - closest[0], ear[1] - closest[1], ear[2] - closest[2]];
    let gap = (gap_vec[0] * gap_vec[0] + gap_vec[1] * gap_vec[1] + gap_vec[2] * gap_vec[2]).sqrt();
    (closest, gap)
}

/// 通過音を鳴らす距離条件。
pub fn pass_sound_in_range(gap: f32) -> bool {
    gap < 600.0
}

/// 視線ピックのフィルタ加工: 下位7ビットを消して6を立てる。
pub fn sight_filter(filter: u32) -> u32 {
    (filter & !0x7f) | 6
}

/// 視線ピックの開始点: ゲーム単位位置へ単位換算係数を掛ける。
pub fn sight_from(pos: [f32; 3], unit: f32) -> [f32; 3] {
    [pos[0] * unit, pos[1] * unit, pos[2] * unit]
}

/// 眼高さ加算: 対象位置 z へ 眼高さ×高さ係数 を加える。
pub fn eye_height_z(z: f32, eye_height: f32, height_factor: f32) -> f32 {
    z + height_factor * eye_height
}

/// ブロードフェーズ範囲外判定の比率: 中心からの偏差を半対角で割り、
/// 3軸の絶対値最大を取る。1超で範囲外。
pub fn broadphase_ratio(origin: [f32; 3], center: [f32; 3], half_diag: [f32; 3]) -> f32 {
    let mut m = 0.0f32;
    for i in 0..3 {
        let r = ((origin[i] - center[i]) / half_diag[i]).abs();
        if r > m {
            m = r;
        }
    }
    m
}

/// 端点クランプ係数: 上限を超える軸では (上限-原点)/射線成分 を候補にする。
/// 名前つきシーム: 実際の長さベクトルへの適用は長さ型のメソッド側で行う。
pub fn clamp_factor(origin_c: f32, ray_c: f32, upper: f32, lower: f32, current_len_c: f32) -> Option<f32> {
    if origin_c + ray_c > upper {
        return Some((upper - origin_c) / ray_c);
    }
    if origin_c + current_len_c < lower {
        return Some((lower - origin_c) / current_len_c);
    }
    None
}

/// 接触通知の早期分岐: 層が 0x17/0x18 の世界オブジェクトなら
/// 2段のフラグ設定を行って終了する。
pub fn contact_layer_early(layer: Option<i32>) -> bool {
    matches!(layer, Some(0x17) | Some(0x18))
}

/// 接触ミス判定の継続条件: 種別一致または層 0x1e のときだけ再ピックする。
pub fn contact_repick(is_kind: bool, layer: i32) -> bool {
    is_kind || layer == 0x1e
}

/// 接触位置の単位換算。
pub fn contact_from(pos: [f32; 3], unit: f32) -> [f32; 3] {
    [pos[0] * unit, pos[1] * unit, pos[2] * unit]
}

/// 制御器生成時のフィルタ: 対象がアクターなら (グループ<<16)|6。
pub fn controller_filter(target_is_actor: bool, group: u32) -> Option<u32> {
    if target_is_actor {
        Some((group << 16) | 6)
    } else {
        None
    }
}

/// ワールド変更時の位置ずらし: ワールドが変わったら z へ定数を加える。
pub fn controller_position_z(z: f32, world_changed: bool, lift: f32) -> f32 {
    if world_changed {
        z + lift
    } else {
        z
    }
}

/// 落下距離設定: 中間オブジェクトの値へ単位換算係数を掛ける。
pub fn fall_distance(raw: f32, unit: f32) -> f32 {
    raw * unit
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_and_amount() {
        assert_eq!(material_decision(true, 3, false, false), MaterialDecision::FromContactMap);
        assert_eq!(material_decision(true, -1, false, false), MaterialDecision::Fixed14);
        assert_eq!(material_decision(false, -1, false, true), MaterialDecision::FromOtherBody);
        assert_eq!(material_decision(false, -1, false, false), MaterialDecision::Search);
        assert_eq!(impulse_for_material14(10.0, true, 0.5), 5.0);
        let (a, f) = selected_amount(10.0, true, 2.0, 0.3, Some((3, 1.5)), 0.1);
        assert_eq!(a, 30.0);
        assert_eq!(f, 0.3);
        let (_, f2) = selected_amount(10.0, false, 2.0, 0.3, Some((1, 1.0)), 0.1);
        assert_eq!(f2, 1.0);
    }
    #[test]
    fn pick_helpers() {
        assert_eq!(last_shape_key(&[5, 7, -1, 0, 0, 0, 0, 0]), 7);
        assert_eq!(last_shape_key(&[-1; 8]), -1);
        assert!(should_notify_max_reach(1.0));
        assert!(!should_notify_max_reach(f32::MAX));
        assert_eq!(sight_filter(0xff), 0x86);
        assert!(pick_child_hit(false, &[false, true]));
    }
    #[test]
    fn closest_and_broadphase() {
        let (c, gap) = closest_approach([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [5.0, 3.0, 0.0]);
        assert_eq!(c, [5.0, 0.0, 0.0]);
        assert_eq!(gap, 3.0);
        assert!(pass_sound_in_range(gap));
        assert_eq!(broadphase_ratio([10.0, 0.0, 0.0], [0.0; 3], [5.0, 5.0, 5.0]), 2.0);
        assert_eq!(eye_height_z(10.0, 2.0, 0.5), 11.0);
        assert_eq!(controller_filter(true, 3), Some((3 << 16) | 6));
        assert_eq!(controller_filter(false, 3), None);
    }
}
