//! B033 ドラフト: 球-三角形エージェントとその呼び出しラッパ群。
//!
//! 中核は三角形ローカル空間への球中心の射影と半径和との比較。
//! 最近接距離の実計算・プロファイル記録・各ディスパッチ先は
//! 名前付きシーム (引数) として明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 変換 (回転 3 行 + 平行移動)。
#[derive(Clone, Copy, Debug)]
pub struct AgentTransform {
    /// 回転行 0
    pub row0: Vec4,
    /// 回転行 1
    pub row1: Vec4,
    /// 回転行 2
    pub row2: Vec4,
    /// 平行移動
    pub translation: Vec4,
}

/// 剛体ホルダ (対象オブジェクトの半径と変換)。
#[derive(Clone, Copy, Debug)]
pub struct BodyHolder {
    /// オブジェクト半径 (オフセット 0x10 相当)
    pub radius: f32,
    /// 変換
    pub transform: AgentTransform,
    /// 形状キャッシュ (三角形データ先頭 +0x20 相当)
    pub shape_cache: Vec4,
}

/// 差分を相手の回転で射影する (平行移動差を行列行と内積)。
pub fn project_into_frame(a: &AgentTransform, b: &AgentTransform) -> Vec4 {
    let dx = a.translation[0] - b.translation[0];
    let dy = a.translation[1] - b.translation[1];
    let dz = a.translation[2] - b.translation[2];
    [
        b.row0[0] * dx + b.row0[1] * dy + b.row0[2] * dz,
        b.row1[0] * dx + b.row1[1] * dy + b.row1[2] * dz,
        b.row2[0] * dx + b.row2[1] * dy + b.row2[2] * dz,
        0.0,
    ]
}

/// 球-三角形エージェント。本体同士の射影距離が半径和未満なら
/// シンクシームを呼ぶ。エージェント固有ベクトル (unk10) を
/// 距離計算シームへ渡す。
pub fn sphere_triangle_process(
    agent_extra: &Vec4,
    a: &BodyHolder,
    b: &BodyHolder,
    closest_distance: &dyn Fn(&Vec4, &Vec4, &Vec4) -> f32,
    sink: &mut dyn FnMut(&BodyHolder, &BodyHolder),
) {
    let projected = project_into_frame(&a.transform, &b.transform);
    let distance = closest_distance(&projected, &b.shape_cache, agent_extra);
    let combined = a.radius + b.radius;
    if distance < combined {
        sink(a, b);
    }
}

/// 汎用エージェント処理 (四元数つき)。対象の回転ベクトルから
/// シームで四元数を得て距離計算へ渡し、距離が半径和未満なら
/// コールバックシームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn agent_process_with_quaternion(
    shape_radius: f32,
    shape_transform: &AgentTransform,
    object_radius: f32,
    object_transform: &AgentTransform,
    object_rotation: &Vec4,
    quaternion_of: &dyn Fn(&Vec4) -> Vec4,
    closest_distance: &dyn Fn(&Vec4, &Vec4, &Vec4) -> f32,
    callback: &mut dyn FnMut(),
) {
    let quaternion = quaternion_of(object_rotation);
    let projected = project_into_frame(shape_transform, object_transform);
    let distance = closest_distance(&projected, object_rotation, &quaternion);
    let sum = object_radius + shape_radius;
    if distance < sum {
        callback();
    }
}

/// カプセル系エージェントの生成レコード。確保サイズ 0x28 /
/// アライン 0x1f で確保し、添字 3 つを 0xffff、参照数を 1 とし、
/// 三角形キャッシュを初期化シームで取り込んでから vtable 段階を
/// 進める。確保そのものはシーム側の責務で、本関数は初期化済み
/// レコードを返す。
#[derive(Clone, Copy, Debug)]
pub struct TargetAgentRecord {
    /// 添字 0
    pub index0: u16,
    /// 添字 1
    pub index1: u16,
    /// 添字 2
    pub index2: u16,
    /// 接触マネージャ ID
    pub contact_manager: u64,
    /// メモリサイズ (0x28)
    pub memory_size: usize,
    /// 参照数 (1)
    pub reference_count: u32,
    /// vtable 段階 (初期化後に 1)
    pub vtable_stage: u8,
    /// 三角形キャッシュ
    pub cache: Vec4,
}

/// 対象エージェントレコードを生成する。
pub fn create_target_agent(contact_manager: u64, triangle_cache: Vec4) -> TargetAgentRecord {
    TargetAgentRecord {
        index0: 0xffff,
        index1: 0xffff,
        index2: 0xffff,
        contact_manager,
        memory_size: 0x28,
        reference_count: 1,
        vtable_stage: 1,
        cache: triangle_cache,
    }
}

/// 収集器 (データ値を保持)。
#[derive(Clone, Copy, Debug)]
pub struct D3dCollector {
    /// データ値
    pub data: i32,
}

/// 収集器を作って照会シームを呼ぶ。引数順は (第 2, 第 1, 第 3)。
pub fn query_d3d_collector(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    data: i32,
    query: &mut dyn FnMut(i32, i32, i32, &D3dCollector),
) {
    let collector = D3dCollector { data };
    query(arg2, arg1, arg3, &collector);
}

/// フラグ転送。フラグが 0xffff でなければ内部シームへ
/// (フラグ, 引数) を転送し、その後に自身へ 1 を渡すシームを呼ぶ。
pub fn forward_if_flag_set(
    flags: u16,
    param: u64,
    inner: &mut dyn FnMut(u16, u64),
    self_call: &mut dyn FnMut(u64),
) {
    if flags != 0xffff {
        inner(flags, param);
    }
    self_call(1);
}

/// ディスパッチ用コールデータ。
#[derive(Clone, Copy, Debug)]
pub struct CallData {
    /// 値
    pub value: u32,
    /// フラグ (0)
    pub flag: u32,
    /// バウンド値 (CpuObject 側のみ意味を持つ)
    pub bound: f32,
}

/// オブジェクトディスパッチ (値つき)。データを作り、引数を
/// (第 2, 第 1, 第 3) の順で処理シームへ渡す。
pub fn d3d_object_dispatch(
    p0: u32,
    p1: u32,
    p2: u32,
    value: u32,
    process: &mut dyn FnMut(u32, u32, u32, &CallData),
) {
    let data = CallData {
        value,
        flag: 0,
        bound: 0.0,
    };
    process(p1, p0, p2, &data);
}

/// CPU オブジェクトディスパッチ。データへバウンド定数 (引数) を
/// 入れ、引数を (第 2, 第 1, 第 3) の順で処理シームへ渡す。
pub fn cpu_object_dispatch(
    first: u64,
    second: u64,
    third: u32,
    value: u32,
    bound_value: f32,
    process: &mut dyn FnMut(u64, u64, u32, &CallData),
) {
    let data = CallData {
        value,
        flag: 0,
        bound: bound_value,
    };
    process(second, first, third, &data);
}

/// 関数オブジェクト (ヒット割合の初期値は単精度最大値相当)。
#[derive(Clone, Copy, Debug)]
pub struct HitFunctor {
    /// ヒット割合 (初期値 3.40282e38)
    pub hit_fraction: f32,
    /// フィルタ値
    pub filter_value: i32,
}

/// 関数オブジェクトを作り、引数を (第 2, 第 1, 第 3) の順で
/// 処理シームへ渡す。
pub fn dispatch_with_functor(
    a: i32,
    b: i32,
    arg3: i32,
    filter: i32,
    process: &mut dyn FnMut(i32, i32, i32, &HitFunctor),
) {
    let functor = HitFunctor {
        hit_fraction: 3.40282e38,
        filter_value: filter,
    };
    process(b, a, arg3, &functor);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_transform(t: Vec4) -> AgentTransform {
        AgentTransform {
            row0: [1.0, 0.0, 0.0, 0.0],
            row1: [0.0, 1.0, 0.0, 0.0],
            row2: [0.0, 0.0, 1.0, 0.0],
            translation: t,
        }
    }

    #[test]
    fn projection_and_sink() {
        let a = BodyHolder {
            radius: 1.0,
            transform: identity_transform([3.0, 0.0, 0.0, 0.0]),
            shape_cache: [0.0; 4],
        };
        let b = BodyHolder {
            radius: 2.0,
            transform: identity_transform([0.0; 4]),
            shape_cache: [0.0; 4],
        };
        let projected = project_into_frame(&a.transform, &b.transform);
        assert_eq!(projected, [3.0, 0.0, 0.0, 0.0]);
        let mut sunk = false;
        sphere_triangle_process(&[0.0; 4], &a, &b, &|_, _, _| 2.5, &mut |_, _| sunk = true);
        assert!(sunk);
        let mut sunk2 = false;
        sphere_triangle_process(&[0.0; 4], &a, &b, &|_, _, _| 3.0, &mut |_, _| sunk2 = true);
        assert!(!sunk2);
    }

    #[test]
    fn wrappers_argument_order() {
        let mut seen: Vec<i32> = Vec::new();
        query_d3d_collector(1, 2, 3, 4, &mut |x, y, z, c| {
            seen = vec![x, y, z, c.data];
        });
        assert_eq!(seen, vec![2, 1, 3, 4]);
        let agent = create_target_agent(9, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(agent.index0, 0xffff);
        assert_eq!(agent.memory_size, 0x28);
        assert_eq!(agent.reference_count, 1);
        let mut inner_calls = 0;
        let mut self_arg = 0u64;
        forward_if_flag_set(
            0xffff,
            7,
            &mut |_, _| inner_calls += 1,
            &mut |v| self_arg = v,
        );
        assert_eq!(inner_calls, 0);
        assert_eq!(self_arg, 1);
        forward_if_flag_set(5, 7, &mut |f, p| {
            inner_calls += 1;
            assert_eq!((f, p), (5, 7));
        }, &mut |_| {});
        assert_eq!(inner_calls, 1);
    }
}
