//! B079 エージェント系 (前半): 委譲ラッパ・構築子・MOPP 線形キャスト準備・レイコレクタ。
//!
//! 仮想関数呼び出しや他エージェントへの委譲は名前つきシームとして明示し、
//! 自前で完結する計算 (入力組み立て・AABB 拡張・接触点生成) を着地させる。

use crate::b079_core::{Aabb, ContactPoint, MonitorLog, ShapeRayCastOutput, Transform, Vec4};

/// 回転を持つボディ (ledger-G029:35)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RotBody {
    /// 回転。
    pub rotation: Transform,
}

/// サポート入力 (方向を持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SupportInput {
    /// 方向。
    pub dir: Vec4,
    /// その他ペイロード (不透明)。
    pub payload: i32,
}

/// サポート委譲ラッパ (ledger-G029:35)。
/// 入力を複写し、方向をボディ回転で回してから対象シームへ渡す。
pub fn rotated_support_delegate(
    body: &RotBody,
    input: &SupportInput,
    target: &dyn Fn(&RotBody, &SupportInput),
) {
    let mut local = *input;
    local.dir = body.rotation.rotated_dir(&input.dir);
    target(body, &local);
}

/// 作用ディスパッチ (ledger-G029:89) の対象オブジェクトシーム。
pub struct ActionTarget {
    /// オブジェクト識別子 (オフセット +0x110 からベクトルを読む)。
    pub object: usize,
    /// 保持ベクトル (インターフェース呼び出しへ参照で渡す)。
    pub held: Vec4,
}

/// 作用引数。
#[derive(Clone, Copy, Debug, Default)]
pub struct ActionArg {
    /// 受け渡しスカラ。
    pub scalar08: f32,
}

/// 作用の適用ディスパッチ (ledger-G029:89)。
/// `read_vec` は対象オブジェクトの +0x110 読み出し、`clear` は事前処理、
/// `iface_call` は +0xd0 インターフェースの呼び出しを表すシーム。
pub fn action_apply_dispatch(
    target_obj: &ActionTarget,
    arg: &ActionArg,
    read_vec: &dyn Fn(usize) -> Vec4,
    clear: &mut dyn FnMut(usize),
    iface_call: &mut dyn FnMut(f32, &Vec4, &Vec4),
) {
    let o = target_obj.object;
    let v = read_vec(o);
    let t = arg.scalar08;
    clear(o);
    iface_call(t, &target_obj.held, &v);
}

/// ストリームエージェント (ledger-G029:148)。
#[derive(Clone, Debug)]
pub struct StreamAgent {
    /// 基底のユーザデータ。
    pub user_data: i32,
    /// キー。
    pub key: i32,
    /// ベクトルA。
    pub a: Vec4,
    /// ベクトルB。
    pub b: Vec4,
    /// キャッシュ配列が初期化済みか。
    pub cache_initialized: bool,
}

/// ストリームエージェントの構築 (ledger-G029:148)。
/// `reset_cache` はキャッシュ初期化 (別関数のシーム)。
pub fn stream_agent_new(p1: i32, p2: i32, key: i32, user_data: i32, reset_cache: &mut dyn FnMut()) -> StreamAgent {
    let _ = (p1, p2);
    reset_cache();
    StreamAgent { user_data, key, a: Vec4::zero(), b: Vec4::zero(), cache_initialized: true }
}

/// BVツリーエージェント (ledger-G029:165)。
#[derive(Clone, Debug)]
pub struct BvTreeAgent {
    /// コンタクトマネージャ識別子。
    pub contact_mgr: usize,
    /// キャッシュ済み AABB。
    pub cached_aabb: Aabb,
}

/// BVツリーエージェントの構築 (ledger-G029:165)。
/// キャッシュ AABB は min/max とも最大値で初期化される (最初の問い合わせで必ず外れるため)。
pub fn bv_tree_agent_new(contact_mgr: usize) -> BvTreeAgent {
    BvTreeAgent {
        contact_mgr,
        cached_aabb: Aabb { min: Vec4::all(3.40282e38), max: Vec4::all(3.40282e38) },
    }
}

/// サイズ検証用構造体 (ledger-G029:193): 先頭4ワード + 16要素ステージ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizeAssertBlock {
    /// ワード0..3。
    pub head: [f32; 4],
    /// ステージ要素16個。
    pub stage: [f32; 16],
}

/// 代入演算 (ledger-G029:193)。
/// ステージ部は整数として読み直してから浮動小数へ戻す (ビット保存コピー)。
pub fn size_assert_assign(dst: &mut SizeAssertBlock, src: &SizeAssertBlock) {
    dst.head = src.head;
    for i in 0..16 {
        let bits = src.stage[i].to_bits() as i32;
        dst.stage[i] = f32::from_bits(bits as u32);
    }
}

/// MOPP 線形キャスト入力 (組み立て結果)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MoppCastInput {
    /// キャスト側ボディ識別子。
    pub cast_body: usize,
    /// MOPP 側ボディ識別子。
    pub mopp_body: usize,
    /// 始点 (AABB 中心)。
    pub from: Vec4,
    /// 終点 (中心 + 経路)。
    pub to: Vec4,
    /// extent (AABB サイズの半分 + 許容誤差)。
    pub extents: Vec4,
    /// 許容誤差。
    pub tolerance: f32,
}

/// MOPP 線形キャスト (ledger-G029:162)。
/// 相対変換で AABB を取り、経路を回し、キャスト入力を組み立てて機械シームへ渡す。
/// `get_aabb` は形状の AABB 取得シーム。
#[allow(clippy::too_many_arguments)]
pub fn mopp_linear_cast(
    body_a: usize,
    body_b: usize,
    transform_a: &Transform,
    transform_b: &Transform,
    path: &Vec4,
    tolerance: f32,
    monitor: &mut MonitorLog,
    get_aabb: &dyn Fn(&Transform, f32, &mut Aabb),
    machine: &mut dyn FnMut(&MoppCastInput),
) {
    monitor.timer("Mopp");
    let b_ta = Transform::set_mul_inverse_mul(transform_a, transform_b);
    let mut aabb = Aabb::default();
    get_aabb(&b_ta, tolerance, &mut aabb);
    let path_b = transform_b.rotated_dir(path);
    let mut ai = MoppCastInput::default();
    ai.cast_body = body_a;
    ai.mopp_body = body_b;
    ai.from = Vec4::interpolate4(&aabb.min, &aabb.max, 0.5);
    ai.to = Vec4::new(ai.from.x() + path_b.x(), ai.from.y() + path_b.y(), ai.from.z() + path_b.z(), ai.from.w() + path_b.w());
    ai.extents = aabb.max.sub(&aabb.min).mul_scalar(0.5);
    ai.tolerance = tolerance;
    let tol4 = Vec4::all(tolerance);
    ai.extents = ai.extents.add(&tol4);
    machine(&ai);
    monitor.timer("end");
}

/// 形状シーム (AABB 取得)。
pub trait ShapeAabbSource {
    /// 指定変換での AABB を返す。
    fn get_aabb(&self, t: &Transform, tolerance: f32, out: &mut Aabb);
}

/// AABB + 経路拡張 (ledger-G029:170)。
/// 相対変換で AABB を取得し、経路ベクトルの負成分を min へ、正成分を max へ加える
/// (原典では参照経由で out へ書き戻されることを decomp 本体で確認済み)。
pub fn aabb_expand_by_path<S: ShapeAabbSource>(
    shape_a: &S,
    transform_a: &Transform,
    transform_b: &Transform,
    vec_path: &Vec4,
    tolerance: f32,
    out: &mut Aabb,
) {
    let composed = Transform::set_mul_inverse_mul(transform_a, transform_b);
    shape_a.get_aabb(&composed, tolerance, out);
    let dir = transform_b.rotated_dir(vec_path);
    let mut neg = Vec4::zero();
    let mut pos = Vec4::zero();
    for i in 0..4 {
        let d = dir.comp(i);
        neg.v[i] = if 0.0 < d { 0.0 } else { d };
        pos.v[i] = if 0.0 > d { 0.0 } else { d };
    }
    out.min = out.min.add(&neg);
    out.max = out.max.add(&pos);
}

/// レイ→接触点コレクタ (ledger-G029:184)。
pub struct RayPointCollector {
    /// キャスト側ボディ識別子。
    pub cast_body: usize,
    /// レイ始点。
    pub from: Vec4,
    /// レイ経路。
    pub path: Vec4,
    /// 半径。
    pub radius: f32,
    /// 早期終了ヒット割合。
    pub early_out_hit_fraction: f32,
    /// 内側コレクタの早期終了距離 (シーム)。
    pub inner_early_out_distance: f32,
    /// 収集した接触点 (シーム出力)。
    pub points: Vec<(usize, ContactPoint)>,
}

/// ヒット情報を接触点へ変換して内側へ渡す (ledger-G029:184)。
pub fn ray_collector_add_hit(
    collector: &mut RayPointCollector,
    cd_body: usize,
    cd_rotation: &Transform,
    hit_info: &ShapeRayCastOutput,
) {
    let mut event = ContactPoint::default();
    event.position = collector.from.add_mul(&collector.path, hit_info.hit_fraction);
    event.separating_normal = cd_rotation.rotated_dir(&hit_info.normal);
    event.position = event.position.add_mul(&event.separating_normal, -collector.radius);
    event.separating_normal.v[3] = hit_info.hit_fraction;
    collector.points.push((cd_body, event));
    collector.early_out_hit_fraction = crate::b079_core::min2(collector.inner_early_out_distance, collector.early_out_hit_fraction);
}

/// スクラッチブロック (0x40 バイト、16 バイト整列想定の作業領域)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScratchBlock {
    /// 生バイト列 (オフセット 0x00..0x40)。
    pub data: [u8; 0x40],
}

impl Default for ScratchBlock {
    fn default() -> Self {
        Self { data: [0u8; 0x40] }
    }
}

/// スクラッチブロックを初期化して所有者へ登録する (ledger-G029 追加行 009bada0)。
///
/// 引数の block はスタック上の初期内容 (呼び出し側が用意した値) を表す。
/// 原典の順序どおり: バイト 0x30,0x31,0x32 とワード 0x18,0x1C,0x20,0x24,0x28 を 0 化し、
/// 先頭初期化シーム (別関数) を呼んでから AddEntry(block, -1, 10) で登録する。
/// 0 化されないフィールド (0x2C, 0x33, 0x34 以降など) には触れない。
pub fn scratch_block_register(
    block: &mut ScratchBlock,
    init_head: &mut dyn FnMut(&mut ScratchBlock),
    add_entry: &mut dyn FnMut(&ScratchBlock, i32, i32),
) {
    block.data[0x30] = 0;
    block.data[0x31] = 0;
    block.data[0x32] = 0;
    for off in [0x18usize, 0x1c, 0x20, 0x24, 0x28] {
        block.data[off..off + 4].copy_from_slice(&0i32.to_le_bytes());
    }
    init_head(block);
    add_entry(block, -1, 10);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_block_register_zeroes_named_fields() {
        let mut block = ScratchBlock { data: [0xffu8; 0x40] };
        let mut seen: Option<(ScratchBlock, i32, i32)> = None;
        scratch_block_register(
            &mut block,
            &mut |b| {
                b.data[0] = 7;
            },
            &mut |b, a, c| seen = Some((*b, a, c)),
        );
        let (b, a, c) = seen.unwrap();
        assert_eq!((a, c), (-1, 10));
        // 0化対象: 0x30..0x32 バイトと 0x18,0x1C,0x20,0x24,0x28 ワード
        assert_eq!(&b.data[0x30..0x33], &[0, 0, 0]);
        assert_eq!(b.data[0x33], 0xff);
        for off in [0x18usize, 0x1c, 0x20, 0x24, 0x28] {
            assert_eq!(&b.data[off..off + 4], &[0, 0, 0, 0]);
        }
        // 非対象フィールドは保持される (0x2C ワード、先頭は init シームが書いた 7)
        assert_eq!(&b.data[0x2c..0x30], &[0xff, 0xff, 0xff, 0xff]);
        assert_eq!(b.data[0], 7);
    }

    #[test]
    fn bv_tree_agent_cached_aabb() {
        let a = bv_tree_agent_new(42);
        assert_eq!(a.cached_aabb.min, Vec4::all(3.40282e38));
        assert_eq!(a.cached_aabb.max, Vec4::all(3.40282e38));
    }

    #[test]
    fn size_assert_bit_preserving() {
        let src = SizeAssertBlock { head: [1.0, 2.0, 3.0, 4.0], stage: [f32::from_bits(0x7fc0_0001); 16] };
        let mut dst = SizeAssertBlock::default();
        size_assert_assign(&mut dst, &src);
        assert_eq!(dst.head, src.head);
        assert!(dst.stage.iter().all(|f| f.to_bits() == 0x7fc0_0001));
    }

    #[test]
    fn mopp_input_assembly() {
        let mut mon = MonitorLog::default();
        let mut seen: Option<MoppCastInput> = None;
        mopp_linear_cast(
            1,
            2,
            &Transform::identity(),
            &Transform::identity(),
            &Vec4::new(2.0, 0.0, 0.0, 0.0),
            0.5,
            &mut mon,
            &|_, _, out| {
                out.min = Vec4::new(-1.0, -2.0, -3.0, 0.0);
                out.max = Vec4::new(3.0, 2.0, 1.0, 0.0);
            },
            &mut |ai| seen = Some(*ai),
        );
        let ai = seen.unwrap();
        assert_eq!(ai.from, Vec4::new(1.0, 0.0, -1.0, 0.0));
        assert_eq!(ai.to, Vec4::new(3.0, 0.0, -1.0, 0.0));
        // extents = (4,4,4,0)/2 + 0.5 = (2.5,2.5,2.5,0.5)
        assert_eq!(ai.extents, Vec4::new(2.5, 2.5, 2.5, 0.5));
        assert_eq!(mon.commands, vec!["Mopp", "end"]);
    }

    struct FixedShape;
    impl ShapeAabbSource for FixedShape {
        fn get_aabb(&self, _t: &Transform, _tol: f32, out: &mut Aabb) {
            out.min = Vec4::new(0.0, 0.0, 0.0, 0.0);
            out.max = Vec4::new(1.0, 1.0, 1.0, 0.0);
        }
    }

    #[test]
    fn aabb_expand_by_path_signs() {
        let mut out = Aabb::default();
        aabb_expand_by_path(
            &FixedShape,
            &Transform::identity(),
            &Transform::identity(),
            &Vec4::new(-2.0, 3.0, 0.0, -1.0),
            0.0,
            &mut out,
        );
        assert_eq!(out.min, Vec4::new(-2.0, 0.0, 0.0, -1.0));
        assert_eq!(out.max, Vec4::new(1.0, 4.0, 1.0, 0.0));
    }

    #[test]
    fn ray_collector_point() {
        let mut col = RayPointCollector {
            cast_body: 1,
            from: Vec4::new(0.0, 0.0, 0.0, 0.0),
            path: Vec4::new(0.0, 0.0, 10.0, 0.0),
            radius: 0.5,
            early_out_hit_fraction: 1.0,
            inner_early_out_distance: 0.8,
            points: vec![],
        };
        let hit = ShapeRayCastOutput { normal: Vec4::new(0.0, 0.0, -1.0, 0.0), hit_fraction: 0.25, ..Default::default() };
        ray_collector_add_hit(&mut col, 2, &Transform::identity(), &hit);
        let (_, cp) = col.points[0];
        // position = from + path*0.25 = (0,0,2.5); normal*(−0.5) を加えて (0,0,3.0)
        assert_eq!(cp.position, Vec4::new(0.0, 0.0, 3.0, 0.0));
        assert_eq!(cp.separating_normal, Vec4::new(0.0, 0.0, -1.0, 0.25));
        assert_eq!(col.early_out_hit_fraction, 0.8);
    }
}
