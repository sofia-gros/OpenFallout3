//! B026 ドラフト: 重力ガン (ピック対象の選択・保持更新・生成時定数) の関数群。
//!
//! いずれも台帳トレースの計算順序 (条件評価・反復・代入・呼び出し順) を
//! そのまま写したもので、外部オブジェクトへの作用は名前つきシーム
//! (クロージャ) として明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// ピック候補ボディの要約。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickCandidate {
    /// ボディ識別子。
    pub id: u32,
    /// ワールド空間での重心。
    pub center_of_mass: Vec4,
    /// 質量値。
    pub mass: f32,
}

/// ピックに使うパラメータ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickParameters {
    /// 拾える最大距離。
    pub max_pick_distance: f32,
    /// この質量を超えると評価値へ 0.1 を加算する閾値。
    pub max_pick_mass: f32,
}

/// 視点変換で候補を評価し、最も評価値の小さいボディを選ぶ。
///
/// 評価順序: アクティブ島→非アクティブ島の順に走査し、候補ごとに
/// 視点空間位置を求め、x が 0.1 未満・最大距離超・操作キャラ自身なら
/// 除外する。評価値 = (|z| + |y|) / (x + 1.0) で、質量超過なら +0.1。
/// 現在の最良値 (初期値 0.35) より大きい候補と掴み済み候補を除外し、
/// レイキャストで遮蔽が無い (最接近ヒットの根が無いか候補自身) 場合に
/// 最良候補を更新する。
#[allow(clippy::too_many_arguments)]
pub fn pick_body(
    params: &PickParameters,
    active_island: &[PickCandidate],
    inactive_island: &[PickCandidate],
    character_id: u32,
    view_translation: Vec4,
    mut to_view_space: impl FnMut(Vec4) -> Vec4,
    mut is_grabbed: impl FnMut(u32) -> bool,
    mut raycast_blocked: impl FnMut(Vec4, Vec4, u32) -> bool,
) -> Option<u32> {
    let mut picked: Option<u32> = None;
    let mut best_value: f32 = 0.35;
    for island in [active_island, inactive_island] {
        for body in island {
            let pos_in_view = to_view_space(body.center_of_mass);
            let x = pos_in_view[0];
            if x < 0.1 || x > params.max_pick_distance || body.id == character_id {
                continue;
            }
            let mut value = (pos_in_view[2].abs() + pos_in_view[1].abs()) / (x + 1.0);
            if body.mass > params.max_pick_mass {
                value += 0.1;
            }
            if value > best_value {
                continue;
            }
            if is_grabbed(body.id) {
                continue;
            }
            if !raycast_blocked(view_translation, body.center_of_mass, body.id) {
                best_value = value;
                picked = Some(body.id);
            }
        }
    }
    picked
}

/// 保持中参照 (オフセット 0x24 のワード) が残っていれば解放シームを
/// 引数 0 で呼ぶ。
pub fn clear_pending_reference(pending_word: i32, mut release: impl FnMut(i32)) {
    if pending_word != 0 {
        release(0);
    }
}

/// 外部リンクの参照を先頭から順に外し、最後に参照数を 0 にする。
pub fn remove_all_references(reference_count: &mut i16, mut remove_reference: impl FnMut(i32)) {
    let mut i: i32 = 0;
    if *reference_count > 0 {
        loop {
            remove_reference(i);
            i += 1;
            if i >= *reference_count as i32 {
                break;
            }
        }
    }
    *reference_count = 0;
}

/// ワールドへ実体を登録する: 有効化シームを呼び、アクター一覧へ追加し、
/// 第 1 ベクトルの w 成分を 100 倍した値を実体へ設定する。
pub fn register_entity(
    entries: &mut Vec<u32>,
    entity_id: u32,
    first_vector_w: f32,
    mut activate: impl FnMut(u32),
    mut set_scaled_value: impl FnMut(u32, f32),
) {
    activate(entity_id);
    entries.push(entity_id);
    let scaled = first_vector_w * 100.0;
    set_scaled_value(entity_id, scaled);
}

/// 重力ガンの保持更新ディスパッチに使うシーム群。
pub struct GravityGunSeams<'a> {
    /// 離す処理 (b1 の経路)。
    pub release: &'a mut dyn FnMut(),
    /// 拾う処理 (容量に空きがある経路)。
    pub pick: &'a mut dyn FnMut(),
    /// 満杯時に呼ぶ処理。
    pub full: &'a mut dyn FnMut(),
    /// 保持中ボディの毎フレーム更新。末尾で必ず呼ばれる。
    pub update_held: &'a mut dyn FnMut(f32),
    /// リスナー通知 (位置, 任意の第 2 位置)。
    pub notify: &'a mut dyn FnMut(Vec4, Option<Vec4>),
}

/// 保持更新: b1 なら離して操作位置を通知、そうでなく b2 なら容量に
/// 空きがあれば拾ってガン位置と操作位置を通知し、満杯なら満杯処理を
/// 呼んで操作位置だけを通知する。どの経路でも最後に保持更新を行う。
/// リスナー通知は登録順に全リスナーへ行う。
#[allow(clippy::too_many_arguments)]
pub fn gravity_gun_update(
    dt: f32,
    action_pressed: bool,
    pick_pressed: bool,
    picked_count: usize,
    max_picked: i32,
    listener_count: usize,
    action_position: Vec4,
    gun_translation: Vec4,
    seams: &mut GravityGunSeams<'_>,
) {
    if action_pressed {
        (seams.release)();
        for _ in 0..listener_count {
            (seams.notify)(action_position, None);
        }
    } else if pick_pressed {
        if picked_count != max_picked as usize {
            (seams.pick)();
            for _ in 0..listener_count {
                (seams.notify)(gun_translation, Some(action_position));
            }
        } else {
            (seams.full)();
            for _ in 0..listener_count {
                (seams.notify)(action_position, None);
            }
        }
    }
    (seams.update_held)(dt);
}

/// 重力ガンの生成時状態。
#[derive(Debug, Clone, PartialEq)]
pub struct GravityGun {
    /// 同時に拾える最大数。
    pub max_picked_bodies: i32,
    /// 拾える最大質量。
    pub max_pick_mass: f32,
    /// 拾える最大距離。
    pub max_pick_distance: f32,
    /// ピック角度。
    pub pick_angle: f32,
    /// 保持距離。
    pub hold_distance: f32,
    /// 種別値。
    pub kind: i32,
    /// 名称。
    pub name: &'static str,
    /// 掴み位置。
    pub grab_position: Vec4,
    /// 目標位置。
    pub target_position: Vec4,
}

impl Default for GravityGun {
    /// 生成時定数: 最大 10 体・質量 200・距離 50・角度 100・保持距離 50、
    /// 種別 3、名称 "GravityGun"、掴み位置 (2.5, 0.6, 0)、目標 (0, 1, 0)。
    fn default() -> Self {
        GravityGun {
            max_picked_bodies: 10,
            max_pick_mass: 200.0,
            max_pick_distance: 50.0,
            pick_angle: 100.0,
            hold_distance: 50.0,
            kind: 3,
            name: "GravityGun",
            grab_position: [2.5, 0.6, 0.0, 0.0],
            target_position: [0.0, 1.0, 0.0, 0.0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_gun_defaults_match_trace() {
        let gun = GravityGun::default();
        assert_eq!(gun.max_picked_bodies, 10);
        assert_eq!(gun.max_pick_mass, 200.0);
        assert_eq!(gun.max_pick_distance, 50.0);
        assert_eq!(gun.pick_angle, 100.0);
        assert_eq!(gun.hold_distance, 50.0);
        assert_eq!(gun.kind, 3);
        assert_eq!(gun.name, "GravityGun");
        assert_eq!(gun.grab_position, [2.5, 0.6, 0.0, 0.0]);
        assert_eq!(gun.target_position, [0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn pick_body_scores_and_filters() {
        let params = PickParameters { max_pick_distance: 50.0, max_pick_mass: 200.0 };
        // 視点空間位置をそのまま返す (x=正面距離, y/z=ずれ) シーム。
        let active = [
            PickCandidate { id: 1, center_of_mass: [0.05, 0.0, 0.0, 0.0], mass: 10.0 },
            PickCandidate { id: 2, center_of_mass: [9.0, 1.0, 1.0, 0.0], mass: 10.0 },
            PickCandidate { id: 3, center_of_mass: [4.0, 0.0, 0.0, 0.0], mass: 10.0 },
        ];
        let picked = pick_body(
            &params,
            &active,
            &[],
            99,
            [0.0; 4],
            |v| v,
            |_| false,
            |_, _, _| false,
        );
        // id1 は x<0.1 で除外、id2 は (1+1)/(9+1)=0.2、id3 は 0/5=0 で勝つ。
        assert_eq!(picked, Some(3));
    }

    #[test]
    fn pick_body_mass_penalty_and_grabbed_skip() {
        let params = PickParameters { max_pick_distance: 50.0, max_pick_mass: 200.0 };
        let active = [PickCandidate { id: 7, center_of_mass: [4.0, 1.75, 0.0, 0.0], mass: 300.0 }];
        // 評価値 = 1.75/5 + 0.1 = 0.45 > 0.35 なので拾えない。
        let picked = pick_body(&params, &active, &[], 99, [0.0; 4], |v| v, |_| false, |_, _, _| false);
        assert_eq!(picked, None);
        // 掴み済みなら評価値内でも拾えない。
        let active2 = [PickCandidate { id: 8, center_of_mass: [4.0, 0.0, 0.0, 0.0], mass: 1.0 }];
        let picked2 = pick_body(&params, &active2, &[], 99, [0.0; 4], |v| v, |id| id == 8, |_, _, _| false);
        assert_eq!(picked2, None);
    }

    #[test]
    fn remove_all_references_counts_down() {
        let mut count: i16 = 3;
        let mut removed = Vec::new();
        remove_all_references(&mut count, |i| removed.push(i));
        assert_eq!(removed, vec![0, 1, 2]);
        assert_eq!(count, 0);
    }

    #[test]
    fn register_entity_scales_w_by_100() {
        let mut entries = Vec::new();
        let mut scaled = 0.0f32;
        register_entity(&mut entries, 5, 1.5, |_| {}, |_, f| scaled = f);
        assert_eq!(entries, vec![5]);
        assert_eq!(scaled, 150.0);
    }
}
