//! OBB 葉の衝突記録とスワップテスト。

use super::b039_obb::ObbNodeState;

/// スワップテスト用の形状トークン。
#[derive(Clone, Copy, Default)]
pub struct SwapShape {
    /// テスト対象へのリンク（レジストリ添字、なし = 未設定）
    pub test_target: Option<usize>,
}

/// スワップテストの対象。テスト関数を持つ。
#[derive(Clone, Copy)]
pub struct SwapTarget {
    /// テスト関数（なし = 呼ばない）
    pub test_fn: Option<fn(&mut CollideRecord) -> i32>,
}

/// 衝突記録。スワップテストはこの記録の形状対を入れ替える。
#[derive(Clone, Default)]
pub struct CollideRecord {
    /// 形状 A のトークン
    pub shape_a: Option<usize>,
    /// 形状 B のトークン
    pub shape_b: Option<usize>,
    /// 形状 A の相手ノードのトークン
    pub partner_a: Option<usize>,
    /// 形状 B の相手ノードのトークン
    pub partner_b: Option<usize>,
    /// 保存値 A
    pub saved_a: i32,
    /// 保存値 B
    pub saved_b: i32,
    /// 衝突時刻
    pub time: f32,
    /// 衝突点
    pub point: [f32; 3],
    /// 形状 A 側の法線
    pub normal_a: [f32; 3],
    /// 形状 B 側の法線
    pub normal_b: [f32; 3],
    /// 記録の引数 A
    pub arg_a: i32,
    /// 記録の引数 B
    pub arg_b: i32,
    /// 記録の引数 C
    pub arg_c: i32,
    /// 記録の引数 D
    pub arg_d: i32,
    /// 記録の予備値 E
    pub spare_e: i32,
    /// 記録の予備値 F
    pub spare_f: i32,
}

/// スワップテストを実行する。
///
/// 形状 A のテストをそのままの並びで、形状 B のテストを
/// 形状対と保存値を入れ替えた上で呼ぶ。結果の合成規則:
/// 両方 0 なら 0、いずれかが 2 なら 2、それ以外は 1。
/// 入れ替えは戻されない。
pub fn run_swap_tests(
    record: &mut CollideRecord,
    shapes: &[SwapShape],
    targets: &[SwapTarget],
) -> i32 {
    let mut result0 = 0i32;
    let mut result1 = 0i32;
    if let Some(shape_a) = record.shape_a {
        let mut target = shapes[shape_a].test_target;
        if target.is_none() {
            if let Some(partner) = record.partner_a {
                target = shapes[partner].test_target;
            }
        }
        if let Some(t) = target {
            if let Some(test_fn) = targets[t].test_fn {
                result0 = test_fn(record);
            }
        }
    }
    if let Some(shape_b) = record.shape_b {
        let mut target = shapes[shape_b].test_target;
        if target.is_none() {
            if let Some(partner) = record.partner_b {
                target = shapes[partner].test_target;
            }
        }
        if let Some(t) = target {
            if let Some(test_fn) = targets[t].test_fn {
                std::mem::swap(&mut record.shape_a, &mut record.shape_b);
                std::mem::swap(&mut record.saved_a, &mut record.saved_b);
                result1 = test_fn(record);
            }
        }
    }
    if result0 == 0 {
        if result1 == 0 {
            return 0;
        }
    } else if result0 == 2 {
        return 2;
    }
    let mut result = 1;
    if result1 == 2 {
        result = 2;
    }
    result
}

/// 葉同士の衝突判定。
///
/// 両形状とも静止なら中心の中点を衝突点として即座に衝突とし、
/// そうでなければ文脈衝突シームへ委ねる。衝突したら衝突点の
/// 各形状への射影シームで法線を求め、スワップテストの結果を返す。
/// 戻り値は (結果, 衝突したか, 記録) の順。
#[allow(clippy::too_many_arguments)]
pub fn leaf_collide(
    leaf_a: &ObbNodeState,
    leaf_b: &ObbNodeState,
    arg_a: i32,
    arg_b: i32,
    arg_c: i32,
    arg_d: i32,
    context_collide: &mut dyn FnMut(&ObbNodeState, &ObbNodeState, &mut f32, &mut [f32; 3]) -> i32,
    project_onto_axes: &mut dyn FnMut(&ObbNodeState, [f32; 3], &mut [f32; 3]),
    shapes: &[SwapShape],
    targets: &[SwapTarget],
) -> (i32, bool, CollideRecord) {
    let mut record = CollideRecord {
        shape_a: Some(leaf_a.shape_token),
        shape_b: Some(leaf_b.shape_token),
        arg_a,
        arg_b,
        arg_c,
        arg_d,
        spare_e: 0,
        spare_f: 0,
        ..Default::default()
    };
    let collide = if leaf_a.shape_value == [0.0; 3] && leaf_b.shape_value == [0.0; 3] {
        record.time = 0.0;
        record.point = [
            (leaf_a.center[0] + leaf_b.center[0]) * 0.5,
            (leaf_a.center[1] + leaf_b.center[1]) * 0.5,
            (leaf_a.center[2] + leaf_b.center[2]) * 0.5,
        ];
        1
    } else {
        context_collide(leaf_a, leaf_b, &mut record.time, &mut record.point)
    };
    if collide != 0 {
        project_onto_axes(leaf_a, record.point, &mut record.normal_a);
        project_onto_axes(leaf_b, record.point, &mut record.normal_b);
        let result = run_swap_tests(&mut record, shapes, targets);
        return (result, true, record);
    }
    (0, false, record)
}
