//! 汎用ステージング領域その 3 の下書き（ヒット照会ラッパ、
//! 再帰スケール適用、キー文字列列挙、拘束の取り付け、速度適用）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];
/// 3 成分ベクトル。
pub type Vec3 = [f32; 3];

/// ヒット照会の結果モデル。
#[derive(Debug, Clone, Copy)]
pub struct HitResult {
    /// ヒットしたか。
    pub hit: bool,
}

/// ヒット照会をラップする。
///
/// 内部照会シームへ (第1, 第2, オプション) を渡し、結果の hit
/// だけを返す。
pub fn wrap_hit_query<Inner>(first: usize, second: usize, option: bool, inner: Inner) -> bool
where
    Inner: FnOnce(usize, usize, bool) -> HitResult,
{
    inner(first, second, option).hit
}

/// スケール適用の対象ノード。
#[derive(Debug)]
pub struct ScaleNode {
    /// 衝突バックエンドの 2 ベクトル（無い場合は None）。
    pub backend_vectors: Option<(Vec4, Vec4)>,
    /// 子ノード。
    pub children: Vec<ScaleNode>,
}

/// スケール適用のシーム記録。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScaleOp {
    /// ラッパの参照取得。
    Acquire,
    /// トリガへ第 1 ベクトルを渡す。
    OnTrigger(Vec4),
    /// 第 2 ベクトルを適用する。
    ApplySecond(Vec4),
}

/// 木を再帰的にたどり、衝突ベクトルへスケールを適用する。
///
/// ノードに衝突があり、その状態に物理があり、バックエンドの
/// 有無で 2 ベクトル（無ければ既定ベクトル）を決めて両方へ
/// スケールを掛ける。バックエンドがある場合だけ、取得→トリガ→
/// 取得、取得→適用→取得の順にシームを呼ぶ。その後、子へ再帰する。
/// 衝突・状態の有無はノードモデルへ寄せてある。
pub fn apply_scale_recursive<Sink>(
    node: &ScaleNode,
    scale: f32,
    default_vector: Vec4,
    sink: &mut Sink,
) where
    Sink: FnMut(ScaleOp),
{
    if let Some((first, second)) = node.backend_vectors {
        let mut v0 = first;
        let mut v1 = second;
        for c in v0.iter_mut() {
            *c *= scale;
        }
        for c in v1.iter_mut() {
            *c *= scale;
        }
        sink(ScaleOp::Acquire);
        sink(ScaleOp::OnTrigger(v0));
        sink(ScaleOp::Acquire);
        sink(ScaleOp::Acquire);
        sink(ScaleOp::ApplySecond(v1));
        sink(ScaleOp::Acquire);
    }
    // バックエンドが無い場合は既定ベクトルで計算するだけで、
    // シーム呼び出しは発生しない。
    let _ = default_vector;
    for child in &node.children {
        apply_scale_recursive(child, scale, default_vector, sink);
    }
}

/// キー文字列列挙のシーム記録。
#[derive(Debug, Clone, PartialEq)]
pub enum KeyStringOp {
    /// 基底の列挙。
    Base,
    /// 文字列を追加する。
    Add(String),
    /// 文字列を末尾へ追加する。
    Append(String),
}

/// キーデータの文字列を列挙する。
///
/// 基底列挙シーム → 第 1 文字列（シーム生成）を追加 → 件数から
/// 第 2 文字列を作って追加 → 各キーについて書式シームで整形した
/// 文字列を確保して末尾へ追加する、の順。
pub fn enumerate_key_strings<First, Second, Format>(
    keys: &[Vec3],
    first: First,
    second: Second,
    format: Format,
    sink: &mut impl FnMut(KeyStringOp),
) where
    First: FnOnce() -> String,
    Second: FnOnce(usize) -> String,
    Format: Fn(usize, &Vec3) -> String,
{
    sink(KeyStringOp::Base);
    sink(KeyStringOp::Add(first()));
    let n = keys.len();
    sink(KeyStringOp::Add(second(n)));
    for (i, key) in keys.iter().enumerate() {
        sink(KeyStringOp::Append(format(i, key)));
    }
}

/// 拘束取り付けのボディモデル。
#[derive(Debug, Clone, Copy)]
pub struct AttachBody {
    /// 種別（対象判定に使う）。
    pub kind: i32,
    /// フィルタ値。
    pub filter_value: u32,
    /// 移動カテゴリ値（比較シーム相当の値）。
    pub category: i32,
    /// ワールドに属しているか。
    pub in_world: bool,
    /// ワールド側の受け入れ可否。
    pub world_accepts: bool,
}

/// 拘束取り付けのシーム記録。
#[derive(Debug, Clone, PartialEq)]
pub enum AttachOp {
    /// オブジェクトを切り離す。
    Detach(usize),
    /// エントリを進める。
    AdvanceEntry(usize),
    /// 運動種別を設定する。
    SetMotion(i32),
    /// 拘束情報を構築する（方向つき）。
    BuildInfo { axis: Vec3 },
    /// 拘束をボディへ追加する。
    AddConstraint,
    /// フィルタを設定する。
    SetFilter(u32),
    /// ボディをワールドへ加える。
    AddToWorld,
    /// ボディをワールドへ移す。
    MoveToWorld,
    /// 省略された側の後処理。
    SkippedFollowup,
}

/// 拘束を取り付ける（部分着地）。
///
/// 両ノードが無ければ戻る。関連付けシームの後、実体を解決し、
/// どちらか欠ければ戻る。元ボディのオブジェクト列をたどり、
/// 種別 A のものは実体ボディの種別が 100 超・18・19 のものを
/// 飛ばし（skipped を立てる）、切り離し条件を満たせば切り離す。
/// 種別 B で条件を満たすものも切り離す。各エントリで前進シーム。
/// 生成フラグが無ければここまで。運動種別は強制なら 6、カテゴリ
/// が異なればコントローラ末尾キー（1.0 未満で 1、他は 6）か
/// 対象カテゴリ（非 0 で 1、0 で 6）で決める。情報構築、拘束
/// 追加、フィルタ合成（(filter & 0xffff1400) | (元 & 0xe080) |
/// 0x1400、層は対象の低 7 ビットへ差し替え）、ワールド登録、
/// skipped 時の後処理までを順に行う。解決・関連付け・コント
/// ローラ参照は名前つきシームとして残す。
#[allow(clippy::too_many_arguments)]
pub fn attach_constraint<Sink>(
    create: bool,
    force: bool,
    filter_value: u32,
    objects: &[(usize, i32, Option<i32>, bool, bool)],
    source: &AttachBody,
    target: &AttachBody,
    controller_last_key: Option<f32>,
    host_axis_column: Vec3,
    sink: &mut Sink,
) where
    Sink: FnMut(AttachOp),
{
    let mut skipped = false;
    for &(token, kind_flag, body_kind, detachable, entry_flag) in objects {
        match kind_flag {
            1 => {
                if let Some(kind) = body_kind {
                    if kind > 100 || kind == 18 || kind == 19 {
                        skipped = true;
                        continue;
                    }
                }
                if detachable {
                    sink(AttachOp::Detach(token));
                }
            }
            2 => {
                if entry_flag {
                    sink(AttachOp::Detach(token));
                }
            }
            _ => {}
        }
        sink(AttachOp::AdvanceEntry(token));
    }
    if !create {
        return;
    }
    if force {
        sink(AttachOp::SetMotion(6));
    } else if source.category != target.category {
        let motion = match controller_last_key {
            Some(v) => {
                if v < 1.0 {
                    1
                } else {
                    6
                }
            }
            None => {
                if target.category != 0 {
                    1
                } else {
                    6
                }
            }
        };
        sink(AttachOp::SetMotion(motion));
    }
    let mut axis = host_axis_column;
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len != 0.0 {
        axis = [axis[0] / len, axis[1] / len, axis[2] / len];
    }
    sink(AttachOp::BuildInfo { axis });
    sink(AttachOp::AddConstraint);
    let layer = target.filter_value & 0x7f;
    let mut bits = filter_value;
    bits &= 0xffff_1400;
    bits |= source.filter_value & 0xe080;
    bits |= 0x1400;
    bits = (bits & !0x7fu32) | (layer & 0x7f);
    sink(AttachOp::SetFilter(bits));
    if target.in_world && target.world_accepts {
        if !source.in_world {
            sink(AttachOp::AddToWorld);
        } else {
            sink(AttachOp::MoveToWorld);
        }
    }
    if skipped {
        sink(AttachOp::SkippedFollowup);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_wrap() {
        assert!(wrap_hit_query(1, 2, true, |_, _, _| HitResult { hit: true }));
        assert!(!wrap_hit_query(1, 2, false, |_, _, _| HitResult { hit: false }));
    }

    #[test]
    fn scale_recursive_order() {
        let node = ScaleNode {
            backend_vectors: Some(([1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0])),
            children: vec![ScaleNode {
                backend_vectors: None,
                children: Vec::new(),
            }],
        };
        let mut ops = Vec::new();
        apply_scale_recursive(&node, 2.0, [9.0; 4], &mut |op| ops.push(op));
        assert_eq!(
            ops,
            vec![
                ScaleOp::Acquire,
                ScaleOp::OnTrigger([2.0, 0.0, 0.0, 0.0]),
                ScaleOp::Acquire,
                ScaleOp::Acquire,
                ScaleOp::ApplySecond([0.0, 4.0, 0.0, 0.0]),
                ScaleOp::Acquire,
            ]
        );
    }

    #[test]
    fn key_strings_sequence() {
        let keys = vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
        let mut ops = Vec::new();
        enumerate_key_strings(
            &keys,
            || "first".to_string(),
            |n| format!("count={n}"),
            |i, _| format!("key{i}"),
            &mut |op| ops.push(op),
        );
        assert_eq!(ops.len(), 5);
        assert_eq!(ops[0], KeyStringOp::Base);
        assert_eq!(ops[1], KeyStringOp::Add("first".to_string()));
        assert_eq!(ops[2], KeyStringOp::Add("count=2".to_string()));
        assert_eq!(ops[3], KeyStringOp::Append("key0".to_string()));
    }

    #[test]
    fn attach_filter_bits() {
        let source = AttachBody {
            kind: 0,
            filter_value: 0xffff_ffff,
            category: 1,
            in_world: false,
            world_accepts: false,
        };
        let target = AttachBody {
            kind: 0,
            filter_value: 0x55,
            category: 1,
            in_world: false,
            world_accepts: false,
        };
        let mut ops = Vec::new();
        attach_constraint(true, true, 0xaaaa_ffff, &[], &source, &target, None, [0.0, 3.0, 0.0], &mut |op| ops.push(op));
        // bits = 0xaaaa1400 | 0xe080 | 0x1400 = 0xaaaaf480、
        // 低 7 ビットだけを層 0x55 へ差し替え → 0xaaaaf4d5。
        assert!(ops.contains(&AttachOp::SetFilter(0xaaaa_f4d5)));
        assert!(ops.contains(&AttachOp::SetMotion(6)));
    }
}
