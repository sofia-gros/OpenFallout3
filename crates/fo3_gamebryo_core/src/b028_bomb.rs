//! B028 ドラフト: 粒子系の爆発モディファイア (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

/// ベクトルの差。
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// ベクトルの長さ。
fn length(a: Vec3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// 内積。
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 爆発モディファイアのモデル。
#[derive(Clone, Debug, Default)]
pub struct BombModifier {
    /// コピー対象フィールド群 (+0x1c から 4 バイト刻み 7 個)。
    pub copied_fields: [f32; 7],
    /// 爆発オブジェクトのトークン。
    pub bomb_object: Option<u32>,
    /// 爆発オブジェクトの名前。
    pub bomb_object_name: Option<String>,
    /// 爆発軸方向。
    pub bomb_direction: Vec3,
    /// 距離減衰。
    pub distance_decay: f32,
    /// 速度増分。
    pub delta_velocity: f32,
    /// 減衰種別 (0 なし、1 線形、2 指数)。
    pub decay_type: u32,
    /// 対称種別 (0 球状、1 軸放射、2 軸方向) ※切替番号はトレースに無く部分着地。
    pub symmetry_type: u32,
    /// 対象トークン (保存時のリンク先)。
    pub target: Option<u32>,
    /// 霧色調の保存値トークン。
    pub fog_tint: u32,
    /// 係数 A。
    pub coefficient_a: f32,
    /// 係数 B。
    pub coefficient_b: f32,
    /// 係数 C。
    pub coefficient_c: f32,
    /// 係数 D。
    pub coefficient_d: f32,
}

impl BombModifier {
    /// 複製: 新規オブジェクトを作り複製シーム (引数付き) を呼んだ後、
    /// 7 フィールドを順にコピーして返す。
    pub fn clone_modifier(&self, arg: i32, events: &mut Vec<String>) -> BombModifier {
        events.push(format!("copy_member_data:{}", arg));
        let mut clone = BombModifier::default();
        clone.copied_fields = self.copied_fields;
        clone
    }

    /// 複製処理: 基底の複製処理の後、自分の複製を引き、爆発オブジェクトの
    /// 複製が見つかればそれを、無ければ元の参照を複製先へ入れる。
    pub fn process_clone(
        &self,
        self_clone: u32,
        bomb_clone_found: bool,
        bomb_clone: u32,
        events: &mut Vec<String>,
    ) -> (u32, Option<u32>) {
        events.push("base_process_clone".to_string());
        events.push("map_get_at:self".to_string());
        events.push("map_get_at:bomb_object".to_string());
        let dest_bomb = if bomb_clone_found { Some(bomb_clone) } else { self.bomb_object };
        (self_clone, dest_bomb)
    }

    /// 粒子更新: 粒子があり爆発オブジェクトがある場合のみ処理する。
    /// 対象中心と爆発軸は変換シーム (引数で与える) で得る。各粒子について
    /// 時刻が粒子の Z 値を超えた場合のみ、差分ベクトルと距離を求め、
    /// 減衰種別が 0 でなく距離が減衰距離を超える粒子は飛ばす。
    /// 対称種別で方向と距離を決め (球状: 差分正規化、軸放射: 軸成分を除いた
    /// 放射方向、軸方向: 軸の正負)、体積スケール (線形: (減衰-距離)/減衰、
    /// 指数: exp(-距離/減衰)、なし: 1) を掛け、
    /// 粒子値 += 速度増分 * スケール * 時間差 * 方向 とする。
    pub fn update_particles(
        &self,
        time: f32,
        target_center: Vec3,
        bomb_axis: Vec3,
        positions: &[Vec3],
        z_values: &[f32],
        values: &mut [Vec3],
    ) {
        if positions.is_empty() || self.bomb_object.is_none() {
            return;
        }
        for i in 0..positions.len() {
            let z = z_values[i];
            if time > z {
                let delta_t = time - z;
                let diff = sub(positions[i], target_center);
                let mut dist = length(diff);
                if self.decay_type != 0 && !(dist <= self.distance_decay) {
                    continue;
                }
                let direction: Vec3;
                match self.symmetry_type {
                    1 => {
                        let axial = dot(bomb_axis, diff);
                        let radial = sub(diff, [bomb_axis[0] * axial, bomb_axis[1] * axial, bomb_axis[2] * axial]);
                        let mut dir = radial;
                        dist = length(radial);
                        if dist != 0.0 {
                            dir = [dir[0] / dist, dir[1] / dist, dir[2] / dist];
                        }
                        direction = dir;
                    }
                    2 => {
                        let mut f = dot(bomb_axis, diff);
                        if f < 0.0 {
                            f = -f;
                            direction = [-bomb_axis[0], -bomb_axis[1], -bomb_axis[2]];
                        } else {
                            direction = bomb_axis;
                        }
                        dist = f;
                    }
                    _ => {
                        direction = [diff[0] / dist, diff[1] / dist, diff[2] / dist];
                    }
                }
                let volume_scale = match self.decay_type {
                    1 => (self.distance_decay - dist) / self.distance_decay,
                    2 => (-dist / self.distance_decay).exp(),
                    _ => 1.0,
                };
                let scale = self.delta_velocity * volume_scale * delta_t;
                values[i] = [
                    values[i][0] + scale * direction[0],
                    values[i][1] + scale * direction[1],
                    values[i][2] + scale * direction[2],
                ];
            }
        }
    }

    /// 読み込み: 基底読み込み、ストリーム準備、軸の読み込み、減衰、
    /// 速度増分、減衰種別、対称種別の順に読む。
    pub fn load_binary(&mut self, axis: Vec3, decay: f32, delta: f32, decay_type: u32, symmetry_type: u32, events: &mut Vec<String>) {
        events.push("base_load_binary".to_string());
        events.push("stream_prepare".to_string());
        self.bomb_direction = axis;
        events.push("load_axis".to_string());
        self.distance_decay = decay;
        self.delta_velocity = delta;
        self.decay_type = decay_type;
        self.symmetry_type = symmetry_type;
    }

    /// 保存 (エミッタ側): 基底保存、対象のリンク ID、霧色調の保存、
    /// 係数 A、B、C、D の順に保存する。
    pub fn save_binary(&self, events: &mut Vec<String>) {
        events.push("base_save_binary".to_string());
        events.push(format!("save_link_id:{:?}", self.target));
        events.push(format!("save_fog_tint:{}", self.fog_tint));
        events.push(format!("save_f32:{}", self.coefficient_a));
        events.push(format!("save_f32:{}", self.coefficient_b));
        events.push(format!("save_f32:{}", self.coefficient_c));
        events.push(format!("save_f32:{}", self.coefficient_d));
    }

    /// 表示文字列: 基底追加の後、型名、Bomb Object (名前か "None")、
    /// Bomb Axis、Decay、DeltaV、Decay Type、Symmetry Type の順に追加する。
    /// 種別名は名称シーム (引数で与える) で得る。
    pub fn append_to_strings(&self, type_name: &str, decay_type_name: &str, symmetry_type_name: &str, out: &mut Vec<String>, events: &mut Vec<String>) {
        events.push("base_append".to_string());
        out.push(type_name.to_string());
        let obj_name = self.bomb_object_name.as_deref().unwrap_or("None");
        out.push(format!("Bomb Object = {}", obj_name));
        out.push(format!(
            "Bomb Axis = ({},{},{})",
            self.bomb_direction[0], self.bomb_direction[1], self.bomb_direction[2]
        ));
        out.push(format!("Decay = {}", self.distance_decay));
        out.push(format!("DeltaV = {}", self.delta_velocity));
        out.push(format!("Decay Type = {}", decay_type_name));
        out.push(format!("Symmetry Type = {}", symmetry_type_name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifier() -> BombModifier {
        BombModifier {
            bomb_object: Some(1),
            distance_decay: 10.0,
            delta_velocity: 2.0,
            decay_type: 0,
            symmetry_type: 0,
            ..Default::default()
        }
    }

    #[test]
    fn spherical_push() {
        let m = modifier();
        let mut values = vec![[0.0; 3]];
        m.update_particles(3.0, [0.0; 3], [0.0, 0.0, 1.0], &[[3.0, 0.0, 0.0]], &[1.0], &mut values);
        // delta_t = 2, direction = (1,0,0), scale = 2*1*2 = 4
        assert_eq!(values[0], [4.0, 0.0, 0.0]);
    }

    #[test]
    fn time_gate_and_decay_gate() {
        let mut m = modifier();
        let mut values = vec![[0.0; 3]];
        m.update_particles(1.0, [0.0; 3], [0.0, 0.0, 1.0], &[[3.0, 0.0, 0.0]], &[1.0], &mut values);
        assert_eq!(values[0], [0.0; 3]);
        m.decay_type = 1;
        m.update_particles(3.0, [0.0; 3], [0.0, 0.0, 1.0], &[[30.0, 0.0, 0.0]], &[1.0], &mut values);
        assert_eq!(values[0], [0.0; 3]);
    }

    #[test]
    fn linear_decay_scale() {
        let mut m = modifier();
        m.decay_type = 1;
        let mut values = vec![[0.0; 3]];
        m.update_particles(2.0, [0.0; 3], [0.0, 0.0, 1.0], &[[5.0, 0.0, 0.0]], &[1.0], &mut values);
        // scale factor (10-5)/10 = 0.5 ; delta_v 2 * 0.5 * dt 1 = 1
        assert_eq!(values[0], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn axial_symmetry_negative_side() {
        let mut m = modifier();
        m.symmetry_type = 2;
        let mut values = vec![[0.0; 3]];
        m.update_particles(2.0, [0.0; 3], [0.0, 0.0, 1.0], &[[0.0, 0.0, -4.0]], &[1.0], &mut values);
        // direction = -axis, scale = 2*1*1 = 2
        assert_eq!(values[0], [0.0, 0.0, -2.0]);
    }

    #[test]
    fn append_strings_none_object() {
        let m = BombModifier::default();
        let mut out = vec![];
        let mut ev = vec![];
        m.append_to_strings("Bomb", "NoneT", "SymT", &mut out, &mut ev);
        assert_eq!(out[1], "Bomb Object = None");
        assert_eq!(out.len(), 7);
    }

    #[test]
    fn clone_copies_fields() {
        let mut m = modifier();
        m.copied_fields = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let mut ev = vec![];
        let c = m.clone_modifier(42, &mut ev);
        assert_eq!(c.copied_fields, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert_eq!(ev, vec!["copy_member_data:42"]);
    }
}
