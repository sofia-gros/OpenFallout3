//! バッファ統計走査とラグドール原子の既定構築の下書き。

/// 統計カウンタ群。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BufferStats {
    /// バイト数累計。
    pub bytes: u32,
    /// カウンタ 0x08。
    pub count_08: u32,
    /// カウンタ 0x0c。
    pub count_0c: u32,
}

/// u32 バッファを先頭から走査し、コードごとに統計を加算する。
///
/// 走査規則（ポインタ進行まで原典どおり）:
/// - 0: その場で終了（残りは読まない）。
/// - 6: 1 つ進め、bytes+=0x30, 両カウンタ+=1。
/// - 7: bytes+=0x90, 両カウンタ+=3（追加の進行なし）。
/// - 12: 1 つ進め、bytes+=0x60, 両カウンタ+=2。
/// - 13: bytes+=0x90, 両カウンタ+=3（追加の進行なし）。
/// - 16,17,18: 1 つ進め、bytes+=0x40/0x30/0x30, 両カウンタ+=1。
/// - 19: 2 つ進め、bytes+=0x30, 両カウンタ+=1。
/// - 14: 1 つ進め、bytes+=0x40, count_08+=1, count_0c+=3。
/// - 15: 1 つ進め、bytes+=0x50, count_08+=1, count_0c+=3。
/// - 20: 1 つ進め、bytes+=0x30, count_08+=1, count_0c+=2。
/// - 21: 1 つ進め、bytes+=0x40, count_08+=1, count_0c+=2。
/// - 3,4,5,24: 1 つ進めるだけ。
/// - その他: 何もしない。
/// 各反復の最後に必ず 1 つ進む。
pub fn accumulate_buffer_stats(data: &[u32], stats: &mut BufferStats) {
    let mut p = 0usize;
    while p < data.len() {
        match data[p] {
            0 => return,
            6 => {
                p += 1;
                stats.bytes += 0x30;
                stats.count_08 += 1;
                stats.count_0c += 1;
            }
            7 => {
                stats.bytes += 0x90;
                stats.count_08 += 3;
                stats.count_0c += 3;
            }
            12 => {
                p += 1;
                stats.bytes += 0x60;
                stats.count_08 += 2;
                stats.count_0c += 2;
            }
            13 => {
                stats.bytes += 0x90;
                stats.count_08 += 3;
                stats.count_0c += 3;
            }
            16 => {
                p += 1;
                stats.bytes += 0x40;
                stats.count_08 += 1;
                stats.count_0c += 1;
            }
            17 => {
                p += 1;
                stats.bytes += 0x30;
                stats.count_08 += 1;
                stats.count_0c += 1;
            }
            18 => {
                p += 1;
                stats.bytes += 0x30;
                stats.count_08 += 1;
                stats.count_0c += 1;
            }
            19 => {
                p += 2;
                stats.bytes += 0x30;
                stats.count_08 += 1;
                stats.count_0c += 1;
            }
            14 => {
                p += 1;
                stats.bytes += 0x40;
                stats.count_08 += 1;
                stats.count_0c += 3;
            }
            15 => {
                p += 1;
                stats.bytes += 0x50;
                stats.count_08 += 1;
                stats.count_0c += 3;
            }
            20 => {
                p += 1;
                stats.bytes += 0x30;
                stats.count_08 += 1;
                stats.count_0c += 2;
            }
            21 => {
                p += 1;
                stats.bytes += 0x40;
                stats.count_08 += 1;
                stats.count_0c += 2;
            }
            3 | 4 | 5 | 24 => {
                p += 1;
            }
            _ => {}
        }
        p += 1;
    }
}

/// ねじれ制限原子の既定値。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TwistLimit {
    /// ねじれ軸。
    pub twist_axis: u8,
    /// 参照軸。
    pub reference_axis: u8,
    /// 最小角度。
    pub min_angle: f32,
    /// 最大角度。
    pub max_angle: f32,
    /// 角度制限の tau 係数。
    pub tau_factor: f32,
}

/// 円錐／平面制限原子の既定値。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ConeLimit {
    /// 角度オフセットへのメモリオフセット。
    pub mem_offset_to_angle_offset: u8,
    /// 旧角度オフセットへのメモリオフセット。
    pub mem_offset_to_old_angle_offset: u8,
    /// 最初に拘束される自由度へのメモリオフセット。
    pub mem_offset_to_first_constrained_dof: u8,
    /// 最小角度。
    pub min_angle: f32,
    /// 最大角度。
    pub max_angle: f32,
    /// 角度制限の tau 係数。
    pub tau_factor: f32,
}

/// ブリッジ用ラグドール原子群（部分着地）。
///
/// 回転 A/B は 12 要素を全て 0 にした後、対角 3 要素（添字 0, 5, 10 相当の
/// 列成分）へ 1.0 を書く単位回転。制限原子の数値は原典の大域定数由来で、
/// ねじれ制限は ±0.5236 rad（原典側の検証済みコメントによる）、
/// 円錐の最小は -100.0、平面の最大は 0.1。平面の最小も同じ大域定数群の
/// 1 つで -0.5236 と置くが、この 3 定数の正確なビット値は RA で要確認の
/// 名前つきシームとして定数に分離してある。
#[derive(Clone, PartialEq, Debug)]
pub struct RagdollBridgeAtoms {
    /// 回転 A の 12 要素（列優先 3x4）。
    pub rotation_a: [f32; 12],
    /// 回転 B の 12 要素（列優先 3x4）。
    pub rotation_b: [f32; 12],
    /// ねじれ制限。
    pub twist_limit: TwistLimit,
    /// 円錐制限。
    pub cone_limit: ConeLimit,
    /// 平面制限。
    pub plane_limit: ConeLimit,
    /// 円錐安定化フラグ（setConeStab(true) の結果、測定モード 16 相当）。
    pub cone_stab_mode: u8,
}

/// ねじれ最小角度の大域定数シーム（要 RA 確認）。
pub const TWIST_MIN_ANGLE: f32 = -0.5236;
/// ねじれ最大角度の大域定数シーム（要 RA 確認）。
pub const TWIST_MAX_ANGLE: f32 = 0.5236;
/// 平面最小角度の大域定数シーム（要 RA 確認）。
pub const PLANE_MIN_ANGLE: f32 = -0.5236;

/// ラグドール原子群を既定値で構築する。
///
/// 代入順序は原典どおり: 回転 A の 12 要素 0 化→対角 1 化、回転 B も同様、
/// ねじれ軸=0、ねじれ最小、参照軸=1、円錐オフセット=0、ねじれ最大、
/// 円錐の旧/自由度オフセット=0、ねじれ tau=0.8、円錐最小=-100.0、
/// 円錐最大=1.0、円錐 tau=0.8、円錐安定化 ON、平面最小、平面の旧=1、
/// 平面最大=0.1、平面の自由度=1、平面の角度オフセット=0、平面 tau=0.8。
pub fn new_ragdoll_bridge_atoms() -> RagdollBridgeAtoms {
    let mut atoms = RagdollBridgeAtoms {
        rotation_a: [0.0; 12],
        rotation_b: [0.0; 12],
        twist_limit: TwistLimit {
            twist_axis: 0,
            reference_axis: 0,
            min_angle: 0.0,
            max_angle: 0.0,
            tau_factor: 0.0,
        },
        cone_limit: ConeLimit {
            mem_offset_to_angle_offset: 0,
            mem_offset_to_old_angle_offset: 0,
            mem_offset_to_first_constrained_dof: 0,
            min_angle: 0.0,
            max_angle: 0.0,
            tau_factor: 0.0,
        },
        plane_limit: ConeLimit {
            mem_offset_to_angle_offset: 0,
            mem_offset_to_old_angle_offset: 0,
            mem_offset_to_first_constrained_dof: 0,
            min_angle: 0.0,
            max_angle: 0.0,
            tau_factor: 0.0,
        },
        cone_stab_mode: 0,
    };
    for v in atoms.rotation_a.iter_mut() {
        *v = 0.0;
    }
    atoms.rotation_a[0] = 1.0;
    atoms.rotation_a[5] = 1.0;
    atoms.rotation_a[10] = 1.0;
    for v in atoms.rotation_b.iter_mut() {
        *v = 0.0;
    }
    atoms.rotation_b[0] = 1.0;
    atoms.rotation_b[5] = 1.0;
    atoms.rotation_b[10] = 1.0;
    atoms.twist_limit.twist_axis = 0;
    atoms.twist_limit.min_angle = TWIST_MIN_ANGLE;
    atoms.twist_limit.reference_axis = 1;
    atoms.cone_limit.mem_offset_to_angle_offset = 0;
    atoms.twist_limit.max_angle = TWIST_MAX_ANGLE;
    atoms.cone_limit.mem_offset_to_old_angle_offset = 0;
    atoms.cone_limit.mem_offset_to_first_constrained_dof = 0;
    atoms.twist_limit.tau_factor = 0.8;
    atoms.cone_limit.min_angle = -100.0;
    atoms.cone_limit.max_angle = 1.0;
    atoms.cone_limit.tau_factor = 0.8;
    atoms.cone_stab_mode = 16;
    atoms.plane_limit.min_angle = PLANE_MIN_ANGLE;
    atoms.plane_limit.mem_offset_to_old_angle_offset = 1;
    atoms.plane_limit.max_angle = 0.1;
    atoms.plane_limit.mem_offset_to_first_constrained_dof = 1;
    atoms.plane_limit.mem_offset_to_angle_offset = 0;
    atoms.plane_limit.tau_factor = 0.8;
    atoms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_stop_at_zero() {
        let mut s = BufferStats::default();
        accumulate_buffer_stats(&[6, 99, 7, 0, 6, 99], &mut s);
        // 6: +1skip, bytes 0x30, +1/+1 ; 7: bytes 0x90, +3/+3 ; 0: stop
        assert_eq!(s, BufferStats { bytes: 0x30 + 0x90, count_08: 4, count_0c: 4 });
    }

    #[test]
    fn stats_skip_codes() {
        let mut s = BufferStats::default();
        // 19 skips 2 extra + final 1 => consumes [19, 1, 1] then 14 at index 3
        accumulate_buffer_stats(&[19, 1, 1, 14, 0], &mut s);
        assert_eq!(s.bytes, 0x30 + 0x40);
        assert_eq!(s.count_08, 2);
        assert_eq!(s.count_0c, 1 + 3);
    }

    #[test]
    fn stats_plain_codes() {
        let mut s = BufferStats::default();
        accumulate_buffer_stats(&[3, 99, 20, 88], &mut s);
        // 3: skip one extra (consumes 99), 20: bytes 0x30, +1/+2, 88 consumed as its operand skip? no:
        // after 3 (p+=1, then final p+=1) index=2 -> 20: p+=1 ->3, final ->4 end. 88 never read as code.
        assert_eq!(s, BufferStats { bytes: 0x30, count_08: 1, count_0c: 2 });
    }

    #[test]
    fn ragdoll_defaults() {
        let a = new_ragdoll_bridge_atoms();
        assert_eq!(a.rotation_a, [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        assert_eq!(a.rotation_b, a.rotation_a);
        assert_eq!(a.twist_limit.twist_axis, 0);
        assert_eq!(a.twist_limit.reference_axis, 1);
        assert_eq!(a.twist_limit.min_angle, -0.5236);
        assert_eq!(a.twist_limit.max_angle, 0.5236);
        assert_eq!(a.twist_limit.tau_factor, 0.8);
        assert_eq!(a.cone_limit.min_angle, -100.0);
        assert_eq!(a.cone_limit.max_angle, 1.0);
        assert_eq!(a.cone_limit.tau_factor, 0.8);
        assert_eq!(a.cone_stab_mode, 16);
        assert_eq!(a.plane_limit.max_angle, 0.1);
        assert_eq!(a.plane_limit.mem_offset_to_old_angle_offset, 1);
        assert_eq!(a.plane_limit.mem_offset_to_first_constrained_dof, 1);
        assert_eq!(a.plane_limit.mem_offset_to_angle_offset, 0);
    }
}
