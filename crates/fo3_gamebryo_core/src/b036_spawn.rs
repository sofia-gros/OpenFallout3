//! 粒子スポーン修飾子の下書き: 等価判定、9要素デルタ演算、複製、
//! スポーン個数決定、スポーン作業本体、保存順序、閲覧用文字列、リンク。

/// スポーン修飾子の比較対象フィールド群。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnFields {
    /// 生成世代数
    pub generation_count: u16,
    /// スポーン確率
    pub percentage: f32,
    /// 最小スポーン数
    pub min_to_spawn: u16,
    /// 最大スポーン数
    pub max_to_spawn: u16,
    /// 速度カオス
    pub speed_chaos: f32,
    /// 方向カオス
    pub direction_chaos: f32,
    /// 寿命の基準値
    pub life_span: f32,
    /// 寿命のばらつき
    pub life_span_variation: f32,
}

/// 等価判定: 基底の同一判定（シーム）が真で、基底フィールド
/// （名前ハンドル・更新順序・有効フラグ。対象ポインタは比較しない）と
/// 8個のスポーンフィールドが全て等しいときに真。
/// 引数 base は (名前ハンドル, 更新順序, 有効フラグ)。
pub fn spawn_is_equal(
    base_same_as: bool,
    base_a: (u64, u32, bool),
    base_b: (u64, u32, bool),
    a: &SpawnFields,
    b: &SpawnFields,
) -> bool {
    base_same_as && base_a == base_b && a == b
}

/// 9要素コピー加算: 自分の9要素を出力へコピーしてから、デルタを要素ごとに加える。
pub fn add_delta(base: &[f32; 9], delta: &[f32; 9]) -> [f32; 9] {
    let mut out = *base;
    for i in 0..9 {
        out[i] += delta[i];
    }
    out
}

/// 9要素コピー減算: 自分の9要素を出力へコピーしてから、引く側を要素ごとに引く。
pub fn subtract_from(base: &[f32; 9], sub: &[f32; 9]) -> [f32; 9] {
    let mut out = *base;
    for i in 0..9 {
        out[i] -= sub[i];
    }
    out
}

/// 複製時の既定値で初期化されたスポーンフィールド。
/// 生成数=1、確率=1.0、最小=1、最大=1、カオス類と寿命系は 0。
pub fn spawn_clone_defaults() -> (u16, SpawnFields) {
    (
        1,
        SpawnFields {
            generation_count: 1,
            percentage: 1.0,
            min_to_spawn: 1,
            max_to_spawn: 1,
            speed_chaos: 0.0,
            direction_chaos: 0.0,
            life_span: 0.0,
            life_span_variation: 0.0,
        },
    )
}

/// 複製の中核: 割り当て成功時は既定値で生成（シーム: 基底メンバ複製）した後、
/// 自分のフィールド群で上書きする。割り当て失敗時は None
/// （原典は失敗時も基底複製をヌル宛てに呼ぶが、それは未定義動作として扱わない）。
pub fn spawn_clone(allocated: bool, src: &SpawnFields) -> Option<SpawnFields> {
    if !allocated {
        return None;
    }
    let (_, mut new) = spawn_clone_defaults();
    new = *src;
    Some(new)
}

/// スポーン個数決定: 親の世代値が生成世代数未満で、かつ確率抽選
/// （[0,1) 乱数が確率を超えたら不発）を通った場合のみ決まる。
/// 個数 = 最小 + 切り捨て((最大-最小) * 乱数)、小数部が 0.5 を超えたら +1。
/// 結果が 0 なら 1 にする。不発なら None。
pub fn decide_spawn_count(
    parent_generation: u16,
    fields: &SpawnFields,
    rand_percentage: f32,
    rand_amount: f32,
) -> Option<u16> {
    if parent_generation >= fields.generation_count {
        return None;
    }
    if rand_percentage > fields.percentage {
        return None;
    }
    let num = (fields.max_to_spawn - fields.min_to_spawn) as f32 * rand_amount;
    let mut extra = num as u16;
    if num % 1.0 > 0.5 {
        extra += 1;
    }
    let mut total = fields.min_to_spawn + extra;
    if total == 0 {
        total = 1;
    }
    Some(total)
}

/// スポーン作業で使う原典定数群（台帳トレースで値が未解決のものは
/// 名前つきシームとして外部から渡す。推測で埋めない）。
#[derive(Clone, Copy, Debug)]
pub struct SpawnWorkerConstants {
    /// 速度係数の加算項
    pub speed_base: f32,
    /// 偏角の倍率
    pub declination_scale: f32,
    /// 平面角の倍率
    pub planar_scale: f32,
    /// 寿命乱数の中心ずらし
    pub life_center: f32,
    /// 歪み行列の内積で z 成分にかかる係数
    pub cross_z_factor: f32,
    /// 歪み回転を使うかどうかの閾値
    pub skew_epsilon: f32,
    /// 退化時の対角値
    pub fallback_diagonal: f32,
}

/// スポーン作業の入力粒子情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnSourceInfo {
    /// 位置
    pub position: [f32; 3],
    /// 運動速度ベクトル
    pub velocity: [f32; 3],
    /// 世代値
    pub generation: u16,
}

/// スポーン作業の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnedInfo {
    /// 新粒子の速度ベクトル
    pub velocity: [f32; 3],
    /// 出現時刻（現在時刻 - 時間差）
    pub birth_time: f32,
    /// 寿命
    pub life_span: f32,
    /// 世代値（親 + 1）
    pub generation: u16,
    /// 経過時間（現在時刻 - 出現時刻）
    pub age: f32,
}

/// 3x3 行列とベクトルの積。
fn mul_mv(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// スポーン作業の中核計算: 速度の長さから速度倍率を決め、偏角・平面角の
/// サイン/コサイン（高速表はシーム）で方向ベクトルを作り、運動方向に
/// 対する歪み回転行列（内積の符号で3分岐）を速度倍率で拡縮して掛ける。
/// 寿命は (乱数 - 中心) * ばらつき + 基準値。
/// 乱数は呼び出し順に [速度用, 偏角用, 平面角用, 寿命用] の4回引く。
#[allow(clippy::too_many_arguments)]
pub fn compute_spawned_velocity_and_life(
    fields: &SpawnFields,
    velocity: [f32; 3],
    time: f32,
    time_delta: f32,
    consts: &SpawnWorkerConstants,
    mut unit_random: impl FnMut() -> f32,
    fast_sin_cos: impl Fn(f32) -> (f32, f32),
) -> SpawnedInfo {
    let len_sq = (velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2]) as f64;
    let len = (len_sq as f32).sqrt();
    let speed_var = fields.speed_chaos * unit_random();
    let speed = (speed_var + consts.speed_base) * len;
    let decl = fields.direction_chaos * unit_random() * consts.declination_scale;
    let rand = unit_random();
    let (sin_decl, cos_decl) = fast_sin_cos(decl);
    let planar = rand * consts.planar_scale;
    let (sin_planar, cos_planar) = fast_sin_cos(planar);
    let mut dir = [sin_decl * cos_planar, sin_decl * sin_planar, cos_decl];
    // 歪み行列: 非ゼロは [2][0]=vx, [2][1]=vy, [0][2]=-vx, [1][2]=-vy
    let mut skew = [[0.0f32; 3]; 3];
    skew[2][0] = velocity[0];
    skew[2][1] = velocity[1];
    skew[0][2] = -velocity[0];
    skew[1][2] = -velocity[1];
    let axis = [velocity[1], -velocity[0], 0.0];
    let cross = [
        dir[1] * velocity[2] - dir[2] * velocity[1],
        dir[2] * velocity[0] - dir[0] * velocity[2],
        dir[0] * velocity[1] - dir[1] * velocity[0],
    ];
    let dot = (cross[0] * axis[0]) as f64 + (axis[1] * cross[1]) as f64 + (cross[2] * consts.cross_z_factor) as f64;
    let dot = dot as f32;
    let mut rot = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let denom = velocity[0] * velocity[0] + velocity[1] * velocity[1];
    let factor = (len - velocity[2]) / denom;
    if dot > consts.skew_epsilon {
        // rot = I + skew * (I + skew * factor) * (1/len)
        let inner = mat_add(&identity3(), &mat_mul(&skew, &scalar_mat(&skew, factor)));
        rot = mat_add(&rot, &scalar_mat(&mat_mul(&skew, &inner), 1.0 / len));
    } else if -dot > consts.skew_epsilon {
        let inner = mat_sub(&identity3(), &mat_mul(&skew, &scalar_mat(&skew, factor)));
        rot = mat_sub(&rot, &scalar_mat(&mat_mul(&skew, &inner), 1.0 / len));
    } else if velocity[2] < axis[2] {
        rot = [
            [consts.fallback_diagonal, 0.0, 0.0],
            [0.0, consts.fallback_diagonal, 0.0],
            [0.0, 0.0, consts.fallback_diagonal],
        ];
    }
    let scaled = scalar_mat(&rot, speed);
    dir = mul_mv(&scaled, dir);
    let birth = time - time_delta;
    let life = (unit_random() - consts.life_center) * fields.life_span_variation + fields.life_span;
    SpawnedInfo { velocity: dir, birth_time: birth, life_span: life, generation: 0, age: time - birth }
}

fn identity3() -> [[f32; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}
fn scalar_mat(m: &[[f32; 3]; 3], s: f32) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = m[r][c] * s;
        }
    }
    o
}
fn mat_mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    o
}
fn mat_add(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][c] + b[r][c];
        }
    }
    o
}
fn mat_sub(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][c] - b[r][c];
        }
    }
    o
}

/// 保存順序: 基底（名前リンク、順序、対象保存、有効）の後、スポーン側の
/// 8フィールドを世代数・確率・最小・最大・速度カオス・方向カオス・寿命・寿命ばらつきの順に書く。
pub fn spawn_save_order() -> [&'static str; 12] {
    [
        "name_link", "order", "target", "active", "generation_count", "percentage", "min_to_spawn",
        "max_to_spawn", "speed_chaos", "direction_chaos", "life_span", "life_span_variation",
    ]
}

/// 閲覧用文字列の追加順序: 基底の後に型名、続いて7件の名前つき項目。
/// 値は (見出し, 数値種別) で返す。種別は "ushort" / "float"。
pub fn spawn_viewer_string_items() -> [(&'static str, &'static str); 8] {
    [
        ("<type_name>", "name"),
        ("Num Spawn Generations", "ushort"),
        ("Percentage Spawned", "float"),
        ("Min Num to Spawn", "ushort"),
        ("Max Num to Spawn", "ushort"),
        ("Spawn Speed Chaos", "float"),
        ("Spawn Dir Chaos", "float"),
        ("Life Span", "float"),
    ]
}

/// 寿命ばらつき項目は閲覧用文字列の最後に追加される。
pub fn spawn_viewer_last_item() -> (&'static str, &'static str) {
    ("Life Span Variation", "float")
}

/// 境界更新修飾子のリンク順序: 基底リンクのみ。
pub fn bound_update_link_order() -> [&'static str; 1] {
    ["base_link"]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> SpawnFields {
        SpawnFields {
            generation_count: 3,
            percentage: 0.5,
            min_to_spawn: 2,
            max_to_spawn: 6,
            speed_chaos: 0.25,
            direction_chaos: 0.5,
            life_span: 2.0,
            life_span_variation: 0.4,
        }
    }

    #[test]
    fn delta_ops() {
        let base = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let d = [0.5; 9];
        assert_eq!(add_delta(&base, &d), [1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5]);
        assert_eq!(subtract_from(&base, &d), [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5]);
    }

    #[test]
    fn equal_ignores_nothing_in_spawn_fields() {
        let f = fields();
        assert!(spawn_is_equal(true, (7, 2, true), (7, 2, true), &f, &f));
        let mut g = f;
        g.percentage = 0.6;
        assert!(!spawn_is_equal(true, (7, 2, true), (7, 2, true), &f, &g));
        assert!(!spawn_is_equal(false, (7, 2, true), (7, 2, true), &f, &f));
    }

    #[test]
    fn count_rules() {
        let f = fields();
        // 世代到達で不発
        assert_eq!(decide_spawn_count(3, &f, 0.0, 0.0), None);
        // 確率超過で不発
        assert_eq!(decide_spawn_count(0, &f, 0.75, 0.0), None);
        // (6-2)*0.4=1.6 → 切り捨て1、小数0.6>0.5で+1 → 2+2=4
        assert_eq!(decide_spawn_count(0, &f, 0.25, 0.4), Some(4));
        // (6-2)*0.1=0.4 → 0、小数0.4<=0.5 → 2+0=2
        assert_eq!(decide_spawn_count(0, &f, 0.25, 0.1), Some(2));
        // 最小0・抽選0なら0→1に強制
        let mut z = f;
        z.min_to_spawn = 0;
        z.max_to_spawn = 0;
        assert_eq!(decide_spawn_count(0, &z, 0.0, 0.0), Some(1));
    }

    #[test]
    fn clone_defaults_then_copy() {
        let (flag, d) = spawn_clone_defaults();
        assert_eq!(flag, 1);
        assert_eq!((d.percentage, d.min_to_spawn, d.max_to_spawn), (1.0, 1, 1));
        let f = fields();
        assert_eq!(spawn_clone(true, &f), Some(f));
        assert_eq!(spawn_clone(false, &f), None);
    }

    #[test]
    fn worker_zero_velocity() {
        // 速度ゼロ: 長さ0、歪み分母0の分岐は dot=0・vz<0 でないため単位行列のまま、
        // 速度は speed= (0.25*0 + 1.0)*0 = 0 で方向ベクトルはゼロ拡縮される
        let f = fields();
        let consts = SpawnWorkerConstants {
            speed_base: 1.0,
            declination_scale: 3.0,
            planar_scale: 6.0,
            life_center: 0.5,
            cross_z_factor: 1.0,
            skew_epsilon: 0.001,
            fallback_diagonal: -1.0,
        };
        let mut seq = [0.0f32, 0.0, 0.0, 1.0].into_iter();
        let out = compute_spawned_velocity_and_life(
            &f,
            [0.0, 0.0, 0.0],
            10.0,
            0.25,
            &consts,
            move || seq.next().unwrap(),
            |a| (a.sin(), a.cos()),
        );
        assert_eq!(out.velocity, [0.0, 0.0, 0.0]);
        assert_eq!(out.birth_time, 9.75);
        assert_eq!(out.age, 0.25);
        // 寿命 = (1.0-0.5)*0.4+2.0 = 2.2
        assert!((out.life_span - 2.2).abs() < 1e-6);
    }
}
