
// ================================================================
// Phase 12-B: 汎用インタポレータ評価 (float / bool / point3 / path /
// tread / morph / visibility) — シーケンス外コントローラと
// NiVisController / NiGeomMorpherController の駆動に使う。
//
// 意味論の出典 (f3_decomp, Gamebryo 2.2):
// - bool キーはステップ評価 (InterpolateBooleanKey @fnv 0x00a29250:
//   時刻以下の最後のキーの値)
// - ブレンド float は normalized_weight > 0 の寄与者で再正規化した
//   重み付き平均 (NiBlendFloatInterpolator::UpdateSingleInterpolator)、
//   ブレンド bool は最大重みの寄与者が勝つ
// - モーフは NiGeomMorpherController::UpdateMorphWeights @fnv 0x00a3aa10:
//   頂点をゼロ初期化し Σ w_i・target_i を加算。relative targets の場合
//   ターゲット 0 の重みは 1.0 固定 (そのインタポレータは無視される)
// - パスは NiPathInterpolator::UpdateTransform: percent データ
//   (NiFloatData) で時刻→パス時刻へ写像し、NiPosData をその時刻で
//   サンプリングする (FindKeyPair はパス側キーの時刻で区間を選ぶ)
// ================================================================

use fo3_nif::{
    NiBlendBoolInterpolator, NiBlendFloatInterpolator, NiBlendPoint3Interpolator,
    NiBSplineCompFloatInterpolator, NiBSplineCompPoint3Interpolator, NiBSplineTransformInterpolator,
    NiFloatData, NiGeomMorpherController, NiMorphData, NiPathInterpolator, NiTimeController,
};

fn block_at<'a>(kf: &'a NifFile, idx: i32) -> Option<&'a NifBlock> {
    if idx < 0 {
        None
    } else {
        kf.blocks.get(idx as usize)
    }
}

/// コントローラのローカル時刻。`particles::KeyTrack::local_time` と同一規則
/// (phase + frequency・t を cycle で [start, stop] へ写像)。
pub fn controller_local_time(ctlr: &NiTimeController, time: f32) -> f32 {
    if ctlr.stop_time <= ctlr.start_time {
        return ctlr.start_time;
    }
    let span = ctlr.stop_time - ctlr.start_time;
    let lt = ctlr.phase + ctlr.frequency * time;
    match (ctlr.flags >> 1) & 0x3 {
        0 => (lt - ctlr.start_time).rem_euclid(span) + ctlr.start_time,
        1 => {
            let x = (lt - ctlr.start_time).rem_euclid(2.0 * span);
            if x <= span {
                ctlr.start_time + x
            } else {
                ctlr.start_time + 2.0 * span - x
            }
        }
        _ => lt.clamp(ctlr.start_time, ctlr.stop_time),
    }
}

/// チェーン内の次のコントローラへの参照。コントローラでないブロックは -1。
pub fn next_controller_of(block: &NifBlock) -> i32 {
    match block {
        NifBlock::NiTransformController(c) => c.next_controller,
        NifBlock::NiVisController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiGeomMorpherController(c) => c.ctlr.next_controller,
        NifBlock::NiMaterialColorController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiLightColorController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiLightDimmerController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiFlipController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiAlphaController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiTextureTransformController(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysUpdateCtlr(c) => c.ctlr.next_controller,
        NifBlock::NiPSysModifierActiveCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterSpeedCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysGravityStrengthCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterLifeSpanCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterInitialRadiusCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterDeclinationVarCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::NiPSysEmitterPlanarAngleVarCtlr(c) => c.ctlr.ctlr.next_controller,
        NifBlock::BSPSysMultiTargetEmitterCtlr(c) => c.ctlr.ctlr.next_controller,
        _ => -1,
    }
}

/// bool キーのステップ評価: 時刻以下の最後のキーの値。
/// 区間の右端ちょうどでは次のキーの値になる (エンジンの境界規則)。
pub fn sample_bool_keys(keys: &KeyGroup<bool>, time: f32) -> Option<bool> {
    let ks = &keys.keys;
    if ks.is_empty() {
        return None;
    }
    if time < ks[0].time {
        return Some(ks[0].value);
    }
    let mut cur = ks[0].value;
    for k in ks.iter() {
        if k.time <= time {
            cur = k.value;
        } else {
            break;
        }
    }
    Some(cur)
}

/// float 制御点版 B-Spline チャネル評価。compact 版
/// (`evaluate_bspline_channel`) と同じノット/重み計算で、制御点の
/// 量子化解除だけが無い。制御点レイアウトは compact 版と同一
/// (点優先インターリーブ: handle + k・components + i)。
/// Gamebryo 側も同じレイアウト (NiBSplineData::CalculateSplineValue は
/// handle + dimension・iCount から dimension・(degree+1) 個を連続読みする)。
fn evaluate_bspline_channel_f32(
    points: &[f32],
    handle: u32,
    degree: usize,
    interval: f32,
    num_points: u32,
    components: usize,
) -> Option<Vec<f32>> {
    if handle == u16::MAX as u32 {
        return None;
    }
    let handle = handle as usize;
    let t = degree + 1;
    let n = num_points as usize - 1;
    let l = components;
    if interval >= (num_points as f32 - degree as f32) {
        let mut out: Vec<f32> = vec![0.0; l];
        let base = handle + n * l;
        for i in 0..l {
            out[i] = points.get(base + i).copied().unwrap_or(0.0);
        }
        return Some(out);
    }
    let u = compute_knots(n, t);
    let mut out: Vec<f32> = vec![0.0; l];
    for k in 0..=n {
        let weight = bspline_blend(k, t, &u, interval);
        if weight == 0.0 {
            continue;
        }
        let base = handle + k * l;
        for i in 0..l {
            out[i] += points.get(base + i).copied().unwrap_or(0.0) * weight;
        }
    }
    Some(out)
}

fn bspline_interval(start: f32, stop: f32, num_control: u32, time: f32) -> f32 {
    let span = stop - start;
    if span > 1e-6 {
        ((time - start) / span) * (num_control as f32 - 3.0)
    } else {
        0.0
    }
}

/// NiBSplineTransformInterpolator (float 制御点版) のサンプリング。
/// チャネル未定義 (handle == u16::MAX) の場合はポーズ値を使う
/// (NiBSplineCompTransformInterpolator と同じ規則)。
pub fn sample_bspline_transform_float(
    kf: &NifFile,
    interp: &NiBSplineTransformInterpolator,
    time: f32,
) -> Option<BoneTransformOverride> {
    let (spline, basis) = match (
        block_at(kf, interp.base.spline_data),
        block_at(kf, interp.base.basis_data),
    ) {
        (
            Some(NifBlock::NiBSplineData(s)),
            Some(NifBlock::NiBSplineBasisData(b)),
        ) => (s, b),
        _ => return None,
    };
    let pose = &interp.transform;
    let mut out = BoneTransformOverride {
        translation: Some(pose.translation.to_glam()),
        rotation: Some(pose.rotation.to_glam()),
        scale: Some(pose.scale),
    };
    if spline.float_control_points.is_empty() {
        return Some(out);
    }
    let n = basis.num_control_points;
    let interval = bspline_interval(
        interp.base.start_time,
        interp.base.stop_time,
        n,
        time,
    );
    if let Some(v) = evaluate_bspline_channel_f32(
        &spline.float_control_points,
        interp.translation_handle,
        3,
        interval,
        n,
        3,
    ) {
        out.translation = Some(Vec3::new(v[0], v[1], v[2]));
    }
    if let Some(q) = evaluate_bspline_channel_f32(
        &spline.float_control_points,
        interp.rotation_handle,
        3,
        interval,
        n,
        4,
    ) {
        // 制御点は (w, x, y, z) 順 (compact 版と同じ)
        out.rotation = Some(Quat::from_xyzw(q[1], q[2], q[3], q[0]));
    }
    if let Some(s) = evaluate_bspline_channel_f32(
        &spline.float_control_points,
        interp.scale_handle,
        3,
        interval,
        n,
        1,
    ) {
        out.scale = Some(s[0]);
    }
    Some(out)
}

/// 任意の float インタポレータを評価する (再帰深さ制限付き)。
pub fn sample_float_interpolator(kf: &NifFile, interp_idx: i32, time: f32) -> Option<f32> {
    sample_float_interpolator_depth(kf, interp_idx, time, 0)
}

fn sample_float_interpolator_depth(
    kf: &NifFile,
    interp_idx: i32,
    time: f32,
    depth: u32,
) -> Option<f32> {
    if depth > 4 {
        return None;
    }
    match block_at(kf, interp_idx)? {
        NifBlock::NiFloatInterpolator(fi) => {
            if let Some(NifBlock::NiFloatData(d)) = block_at(kf, fi.data) {
                sample_float(&d.data, time).or(Some(fi.value))
            } else {
                Some(fi.value)
            }
        }
        NifBlock::NiBSplineCompFloatInterpolator(cf) => {
            let v = sample_comp_float_channel(kf, cf, time);
            Some(v.unwrap_or(cf.value))
        }
        NifBlock::NiBlendFloatInterpolator(b) => sample_blend_float(kf, b, time, depth),
        NifBlock::BSTreadTransfInterpolator(t) => {
            if let Some(NifBlock::NiFloatData(d)) = block_at(kf, t.data) {
                sample_float(&d.data, time)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn sample_comp_float_channel(
    kf: &NifFile,
    cf: &NiBSplineCompFloatInterpolator,
    time: f32,
) -> Option<f32> {
    let (spline, basis) = match (
        block_at(kf, cf.base.spline_data),
        block_at(kf, cf.base.basis_data),
    ) {
        (
            Some(NifBlock::NiBSplineData(s)),
            Some(NifBlock::NiBSplineBasisData(b)),
        ) => (s, b),
        _ => return None,
    };
    let interval = bspline_interval(
        cf.base.start_time,
        cf.base.stop_time,
        basis.num_control_points,
        time,
    );
    evaluate_bspline_channel(
        &spline.compact_control_points,
        cf.handle,
        3,
        interval,
        basis.num_control_points,
        1,
        cf.float_half_range,
        cf.float_offset,
    )
    .map(|v| v[0])
}

/// ブレンド float: normalized_weight > 0 の寄与者を再正規化した重み付き平均。
/// 正規化重みが全て 0 のファイル状態では生の weight を使う。
fn sample_blend_float(
    kf: &NifFile,
    b: &NiBlendFloatInterpolator,
    time: f32,
    depth: u32,
) -> Option<f32> {
    let use_norm = b.blend.items.iter().any(|i| i.normalized_weight > 0.0);
    let mut sum = 0.0f32;
    let mut wsum = 0.0f32;
    let mut single: Option<f32> = None;
    let mut count = 0usize;
    for item in &b.blend.items {
        let w = if use_norm {
            item.normalized_weight
        } else {
            item.weight
        };
        if w <= 0.0 {
            continue;
        }
        if let Some(v) = sample_float_interpolator_depth(kf, item.interpolator, time, depth + 1) {
            sum += w * v;
            wsum += w;
            single = Some(v);
            count += 1;
        }
    }
    if count == 1 {
        single
    } else if wsum > 0.0 {
        Some(sum / wsum)
    } else {
        None
    }
}

/// 任意の bool インタポレータを評価する。
pub fn sample_bool_interpolator(kf: &NifFile, interp_idx: i32, time: f32) -> Option<bool> {
    sample_bool_interpolator_depth(kf, interp_idx, time, 0)
}

fn sample_bool_interpolator_depth(
    kf: &NifFile,
    interp_idx: i32,
    time: f32,
    depth: u32,
) -> Option<bool> {
    if depth > 4 {
        return None;
    }
    match block_at(kf, interp_idx)? {
        NifBlock::NiBoolInterpolator(bi) => {
            if let Some(NifBlock::NiBoolData(d)) = block_at(kf, bi.data) {
                sample_bool_keys(&d.data, time).or(Some(bi.value))
            } else {
                Some(bi.value)
            }
        }
        NifBlock::NiBoolTimelineInterpolator(bi) => {
            if let Some(NifBlock::NiBoolData(d)) = block_at(kf, bi.data) {
                sample_bool_keys(&d.data, time).or(Some(bi.value))
            } else {
                Some(bi.value)
            }
        }
        NifBlock::NiBlendBoolInterpolator(b) => {
            // 最大重みの寄与者が勝つ (NormalizeWeights + 単一選択)
            let use_norm = b.blend.items.iter().any(|i| i.normalized_weight > 0.0);
            let mut best: Option<(f32, bool)> = None;
            for item in &b.blend.items {
                let w = if use_norm {
                    item.normalized_weight
                } else {
                    item.weight
                };
                if w <= 0.0 {
                    continue;
                }
                if let Some(v) =
                    sample_bool_interpolator_depth(kf, item.interpolator, time, depth + 1)
                {
                    if best.map(|(bw, _)| w > bw).unwrap_or(true) {
                        best = Some((w, v));
                    }
                }
            }
            best.map(|(_, v)| v).or(Some(b.value))
        }
        _ => None,
    }
}

/// 任意の point3 インタポレータを評価する。
pub fn sample_point3_interpolator(kf: &NifFile, interp_idx: i32, time: f32) -> Option<Vec3> {
    sample_point3_interpolator_depth(kf, interp_idx, time, 0)
}

fn sample_point3_interpolator_depth(
    kf: &NifFile,
    interp_idx: i32,
    time: f32,
    depth: u32,
) -> Option<Vec3> {
    if depth > 4 {
        return None;
    }
    match block_at(kf, interp_idx)? {
        NifBlock::NiPoint3Interpolator(pi) => {
            if let Some(NifBlock::NiPosData(d)) = block_at(kf, pi.data) {
                sample_vector3(&d.data, time).or(Some(pi.value.to_glam()))
            } else {
                Some(pi.value.to_glam())
            }
        }
        NifBlock::NiBSplineCompPoint3Interpolator(cp) => {
            sample_comp_point3_channel(kf, cp, time).or(Some(cp.value.to_glam()))
        }
        NifBlock::NiBlendPoint3Interpolator(b) => {
            let use_norm = b.blend.items.iter().any(|i| i.normalized_weight > 0.0);
            let mut sum = Vec3::ZERO;
            let mut wsum = 0.0f32;
            let mut single: Option<Vec3> = None;
            let mut count = 0usize;
            for item in &b.blend.items {
                let w = if use_norm {
                    item.normalized_weight
                } else {
                    item.weight
                };
                if w <= 0.0 {
                    continue;
                }
                if let Some(v) =
                    sample_point3_interpolator_depth(kf, item.interpolator, time, depth + 1)
                {
                    sum += w * v;
                    wsum += w;
                    single = Some(v);
                    count += 1;
                }
            }
            if count == 1 {
                single
            } else if wsum > 0.0 {
                Some(sum / wsum)
            } else {
                Some(b.value.to_glam())
            }
        }
        NifBlock::NiPathInterpolator(p) => sample_path_position(kf, p, time),
        _ => None,
    }
}

fn sample_comp_point3_channel(
    kf: &NifFile,
    cp: &NiBSplineCompPoint3Interpolator,
    time: f32,
) -> Option<Vec3> {
    let (spline, basis) = match (
        block_at(kf, cp.base.spline_data),
        block_at(kf, cp.base.basis_data),
    ) {
        (
            Some(NifBlock::NiBSplineData(s)),
            Some(NifBlock::NiBSplineBasisData(b)),
        ) => (s, b),
        _ => return None,
    };
    let interval = bspline_interval(
        cp.base.start_time,
        cp.base.stop_time,
        basis.num_control_points,
        time,
    );
    evaluate_bspline_channel(
        &spline.compact_control_points,
        cp.handle,
        3,
        interval,
        basis.num_control_points,
        3,
        cp.position_half_range,
        cp.position_offset,
    )
    .map(|v| Vec3::new(v[0], v[1], v[2]))
}

/// パス位置: percent データで時刻をパス時刻へ写像し NiPosData を引く。
/// percent データが無ければ時刻をそのままパス時刻として使う。
pub fn sample_path_position(kf: &NifFile, p: &NiPathInterpolator, time: f32) -> Option<Vec3> {
    let path_time = if let Some(NifBlock::NiFloatData(d)) = block_at(kf, p.percent_data) {
        sample_float(&d.data, time)?
    } else {
        time
    };
    if let Some(NifBlock::NiPosData(d)) = block_at(kf, p.path_data) {
        sample_vector3(&d.data, path_time)
    } else {
        None
    }
}

/// パスの接線 (有限差分)。
fn sample_path_tangent(kf: &NifFile, p: &NiPathInterpolator, time: f32) -> Option<Vec3> {
    let span = if let Some(NifBlock::NiPosData(d)) = block_at(kf, p.path_data) {
        let ks = &d.data.keys;
        if ks.len() < 2 {
            return None;
        }
        (ks[ks.len() - 1].time - ks[0].time).abs().max(1e-4)
    } else {
        return None;
    };
    let dt = span * 0.01;
    let a = sample_path_position(kf, p, time - dt)?;
    let b = sample_path_position(kf, p, time + dt)?;
    let t = b - a;
    if t.length_squared() < 1e-12 {
        None
    } else {
        Some(t.normalize())
    }
}

/// NiPathInterpolator のトランスフォーム評価。Follow フラグがある場合、
/// 接線方向を向く回転 (EvaluateBasis のフレネ構成: follow 軸を接線へ、
/// 他軸はワールド Z との外積で直交化) を返す。Bank フラグがある場合は
/// 曲率に応じたロールを接線軸まわりに加える
/// (bank_dir・max_bank_angle・atan(κ/κmax) — 係数は κ=κmax で連続になる
/// 4/π を使う。f3_decomp EvaluateBasis @fnv 0x00a3de50 の式形に従う)。
pub fn sample_path_transform(
    kf: &NifFile,
    p: &NiPathInterpolator,
    time: f32,
) -> Option<BoneTransformOverride> {
    let pos = sample_path_position(kf, p, time)?;
    let mut out = BoneTransformOverride {
        translation: Some(pos),
        rotation: None,
        scale: None,
    };
    const FLAG_BANK: u16 = 0x08;
    const FLAG_FOLLOW: u16 = 0x20;
    if p.flags & FLAG_FOLLOW != 0 {
        if let Some(tangent) = sample_path_tangent(kf, p, time) {
            // follow 軸 (0=X, 1=Y, 2=Z) を接線へ向ける基底を作る
            let up_ref = Vec3::Z;
            let side = up_ref.cross(tangent);
            let side = if side.length_squared() < 1e-8 {
                Vec3::Y
            } else {
                side.normalize()
            };
            let up = tangent.cross(side).normalize();
            // 既定 (follow=X): 列 = (tangent, side, up) を軸順に並べ替える
            let (c0, c1, c2) = match p.follow_axis {
                1 => (up, tangent, side),
                2 => (side, up, tangent),
                _ => (tangent, side, up),
            };
            let mut rot = Quat::from_mat3(&Mat3::from_cols(c0, c1, c2));
            if p.flags & FLAG_BANK != 0 {
                // 曲率 κ: 接線の変化率。κmax はパス全域の最大値 (読み込み時
                // 計算の再現として 33 点サンプルで求める)
                let kappa = path_curvature(kf, p, time);
                let kappa_max = path_max_curvature(kf, p);
                if kappa_max > 1e-6 {
                    let ratio = (kappa / kappa_max).min(1.0);
                    let roll = p.bank_dir as f32
                        * p.max_bank_angle
                        * (4.0 / std::f32::consts::PI)
                        * ratio.atan();
                    let bank_q = Quat::from_axis_angle(tangent, roll);
                    rot = bank_q * rot;
                }
            }
            out.rotation = Some(rot.normalize());
        }
    }
    Some(out)
}

fn path_curvature(kf: &NifFile, p: &NiPathInterpolator, time: f32) -> f32 {
    let (Some(t0), Some(t1)) = (
        sample_path_tangent(kf, p, time - 0.01),
        sample_path_tangent(kf, p, time + 0.01),
    ) else {
        return 0.0;
    };
    t0.angle_between(t1) / 0.02
}

fn path_max_curvature(kf: &NifFile, p: &NiPathInterpolator) -> f32 {
    let Some(NifBlock::NiPosData(d)) = block_at(kf, p.path_data) else {
        return 0.0;
    };
    let ks = &d.data.keys;
    if ks.len() < 2 {
        return 0.0;
    }
    let (t0, t1) = (ks[0].time, ks[ks.len() - 1].time);
    let mut max = 0.0f32;
    for i in 0..=32 {
        let t = t0 + (t1 - t0) * (i as f32 / 32.0);
        max = max.max(path_curvature(kf, p, t));
    }
    max
}

/// BSTreadTransfInterpolator の評価: 駆動スカラ α で各トレッドの
/// transform_1 → transform_2 を補間する。(名前インデックス, 上書き) の列。
///
/// 注記 (seam): 原典の BSMultiTargetTreadTransfController はループする
/// 0..1 トラックの増分を累積するステートフルな機構だが、そのコントローラは
/// FO3 データに存在しない。ここではファイルに記録された α そのもので
/// 2 姿勢間を補間するステートレス評価を行う。
pub fn sample_tread_transforms(
    kf: &NifFile,
    interp_idx: i32,
    time: f32,
) -> Vec<(i32, BoneTransformOverride)> {
    let Some(NifBlock::BSTreadTransfInterpolator(t)) = block_at(kf, interp_idx) else {
        return Vec::new();
    };
    let alpha = match block_at(kf, t.data) {
        Some(NifBlock::NiFloatData(d)) => sample_float(&d.data, time).unwrap_or(0.0),
        _ => 0.0,
    };
    let a = alpha.clamp(0.0, 1.0);
    t.tread_transforms
        .iter()
        .map(|tt| {
            let t1 = &tt.transform_1;
            let t2 = &tt.transform_2;
            let tr = t1.translation.to_glam().lerp(t2.translation.to_glam(), a);
            let ro = t1.rotation.to_glam().slerp(t2.rotation.to_glam(), a);
            let sc = t1.scale + (t2.scale - t1.scale) * a;
            (
                tt.name_index,
                BoneTransformOverride {
                    translation: Some(tr),
                    rotation: Some(ro),
                    scale: Some(sc),
                },
            )
        })
        .collect()
}

/// NiGeomMorpherController の現在モーフ重み。
/// インタポレータが値を返せばそれ、返せなければ保存済み重みを使う
/// (UpdateMorphWeights の規則)。
pub fn evaluate_morph_weights(kf: &NifFile, ctlr_idx: i32, time: f32) -> Option<Vec<f32>> {
    let Some(NifBlock::NiGeomMorpherController(c)) = block_at(kf, ctlr_idx) else {
        return None;
    };
    let lt = controller_local_time(&c.ctlr, time);
    let mut weights: Vec<f32> = c
        .interpolator_weights
        .iter()
        .map(|mw| {
            if mw.interpolator >= 0 {
                sample_float_interpolator(kf, mw.interpolator, lt).unwrap_or(mw.weight)
            } else {
                mw.weight
            }
        })
        .collect();
    // relative targets ではターゲット 0 の重みは 1.0 固定
    if let Some(NifBlock::NiMorphData(d)) = block_at(kf, c.data) {
        if d.relative_targets != 0 && !weights.is_empty() {
            weights[0] = 1.0;
        }
    }
    Some(weights)
}

/// モーフ適用: out = Σ w_i・target_i (relative でない場合は絶対ターゲット
/// のブレンド、relative の場合は target 0 が基礎形状で他は差分)。
/// 頂点数がターゲットと合わない場合は None。
pub fn apply_morph_targets(
    data: &NiMorphData,
    weights: &[f32],
    vertex_count: usize,
) -> Option<Vec<[f32; 3]>> {
    if data.morphs.len() != weights.len() {
        return None;
    }
    let mut out = vec![[0.0f32; 3]; vertex_count];
    for (target, &w) in data.morphs.iter().zip(weights.iter()) {
        if target.vectors.len() != vertex_count {
            return None;
        }
        if w == 0.0 {
            continue;
        }
        for (o, v) in out.iter_mut().zip(target.vectors.iter()) {
            o[0] += w * v.x;
            o[1] += w * v.y;
            o[2] += w * v.z;
        }
    }
    Some(out)
}

/// NiObjectNET のコントローラチェーンから NiVisController を探し、
/// 可視性 (AppCulled の元になる bool 値) を評価する。チェーンに
/// NiVisController が無ければ None。
pub fn evaluate_visibility(kf: &NifFile, controller_head: i32, time: f32) -> Option<bool> {
    let mut cur = controller_head;
    let mut guard = 0;
    while cur >= 0 && guard < 64 {
        guard += 1;
        let block = block_at(kf, cur)?;
        if let NifBlock::NiVisController(c) = block {
            let lt = controller_local_time(&c.ctlr.ctlr, time);
            return sample_bool_interpolator(kf, c.ctlr.interpolator, lt);
        }
        cur = next_controller_of(block);
    }
    None
}
